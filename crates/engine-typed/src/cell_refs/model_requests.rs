//! File queue ordering, model lifetime and background loading.
use engine_core::prelude::*;
use engine_core::types::NiFixedString;
layout! {



    pub struct Model: 0x10 {

        0x00 pFilename: u32,

        0x04 iRefCount: i32,

        0x08 iManualRefCount: i32,

        0x0C spObject3D: Ptr,
    }



    pub struct KFModel: 0x14 {

        0x00 pFilename: u32,

        0x04 spSequence: Ptr,

        0x08 spAnimGroup: Ptr,

        0x0C iRefCount: i32,

        0x10 iManualRefCount: i32,
    }
}
layout! {


    pub struct LoadedFile: 0x10 {

        0x00 iRefCount: i32,

        0x04 pFileName: u32,

        0x08 pFile: Ptr,

        0x0C bInLoadedFileMap: bool,

        0x0D bFileUsed: bool,
    }




    pub struct QueuedChildren: 0x14 {

        0x10 iNumChildrenFinished: u32,
    }



    pub struct QueuedFile: 0x28 {

        0x18 eContext: u32,

        0x20 pChildren: Ptr,
    }




    pub struct QueuedTexture: 0x38 {

        0x18 eContext: u32,

        0x20 pChildren: Ptr,

        0x28 pFileName: u32,

        0x2C pFileEntry: Ptr,

        0x30 spTexture: Ptr,






        0x34 cFlags: u8,
    }



    pub struct QueuedModel: 0x48 {

        0x18 eContext: u32,

        0x20 pChildren: Ptr,

        0x30 spModel: Ptr,

        0x34 pTESModel: Ptr,

        0x38 eLODFadeMult: u32,


        0x3C cFlags: u8,

        0x40 mfOverriddenVisualDistance: f32,
    }
}
layout! {


    pub struct BSStream: 0x5cc {


        0x5C4 pObjectRefMap: Ptr,

        0x5C8 spNodeReferences: Ptr,
    }


    pub struct IOTask: 0x18 {


        0x10 Key: u64,
    }


    pub struct NiUpdateData: 0xc {

        0x00 fTime: f32,

        0x04 bUpdateControllers: u8,

        0x05 bParallelUpdate: u8,

        0x06 bFoundParticles: u8,

        0x07 bFoundMorphController: u8,

        0x08 bSceneGraphChange: u8,
    }


    pub struct TreeBillboardData: 0x1c {

        0x00 pTree: Ptr,

        0x04 iCellChunk: u32,

        0x08 iCellKey: u32,

        0x0C pInstancedNode: Ptr,

        0x10 iArraySize: u32,

        0x14 pLocArray: Ptr,

        0x18 pColorArray: Ptr,
    }



    pub struct QueuedTreeBillboard: 0x40 {

        0x18 eContext: u32,

        0x38 pBillboardData: Ptr,
    }



    pub struct QueuedTreeModel: 0x50 {

        0x18 eContext: u32,

        0x48 pRef: Ptr,

        0x4C pTree: Ptr,
    }
}
layout! {


    pub struct QueuedMagicItem: 0x30 {

        0x18 eContext: u32,

        0x28 pMagicItem: Ptr,

        0x2C pEffectSetting: Ptr,
    }



    pub struct QueuedKF: 0x38 {

        0x18 eContext: u32,

        0x28 pFileName: u32,

        0x2C pFileEntry: Ptr,

        0x30 spKFModel: Ptr,


        0x34 cFlags: u8,
    }



    pub struct QueuedAnimIdle: 0x40 {

        0x30 spKFModel: Ptr,

        0x34 cFlags: u8,

        0x38 pQueuedForRef: Ptr,

        0x3C spAnimIdle: Ptr,
    }



    pub struct QueuedReplacementKF: 0x40 {

        0x30 spKFModel: Ptr,

        0x34 cFlags: u8,

        0x38 pAnim: Ptr,

        0x3C pOwner: Ptr,
    }



    pub struct QueuedReplacementKFList: 0x38 {

        0x18 eContext: u32,

        0x28 pAnim: Ptr,


        0x2C iPostProcessingChildCount: u32,


        0x30 iPostProcessedChildCount: u32,
    }
}
layout! {


    pub struct QueuedHead: 0x38 {

        0x18 eContext: u32,

        0x28 pNPC: Ptr,

        0x2C spBipedNode: Ptr,

        0x30 spSkinnedNode: Ptr,
    }





    pub struct QueuedHelmet: 0x128 {

        0x18 eContext: u32,

        0x28 pBipedAnim: Ptr,

        0x11C pRef: Ptr,


        0x120 cFlags: u8,
    }



    pub struct AttachDistant3DTask: 0x20 {

        0x18 pRef: Ptr,

        0x1C spNode: Ptr,
    }



    pub struct QueuedReference: 0x40 {

        0x18 eContext: u32,

        0x28 pRef: Ptr,

        0x2C spQueuedModel: Ptr,

        0x30 spModel: Ptr,

        0x34 spCloned3D: Ptr,


        0x38 spAttachDistant3DTask: Ptr,
    }
}
layout! {


    pub struct QueuedFileLoad: 0x38 {

        0x18 eContext: u32,

        0x28 pFileName: u32,

        0x2C pFileEntry: Ptr,

        0x30 spLoadedFile: Ptr,

        0x34 eFileIndex: u32,
    }



    pub struct QueuedFaceGenFile: 0x40 {

        0x30 spLoadedFile: Ptr,

        0x34 eFileIndex: u32,

        0x38 spFaceGenModel: Ptr,


        0x3C spModelMeshData: Ptr,
    }



    pub struct BackgroundCloneThread: 0x3c {

        0x30 bExit: u8,

        0x34 iRunningCount: i32,


        0x38 pCloneReferencesQueue: Ptr,
    }


    pub struct ModelLoader: 0x30 {


        0x00 pModelMap: Ptr,


        0x04 pKFModelMap: Ptr,

        0x08 pQueuedReferencesMap: Ptr,

        0x0C pReferencesToQueueMap: Ptr,

        0x10 pQueuedAnimIdleMap: Ptr,

        0x14 pQueuedReplacementKFListMap: Ptr,

        0x18 pQueuedHelmetMap: Ptr,

        0x1C pAttachDistant3DTaskQueue: Ptr,

        0x20 pQueuedTextureMap: Ptr,

        0x24 pLoadedFileMap: Ptr,

        0x28 pBackgroundCloneThread: Ptr,

        0x2C bHasDelayedFree: u8,
    }
}
layout! {


    pub struct QueuedCharacter: 0x48 {

        0x18 eContext: u32,

        0x28 pRef: Ptr,

        0x40 spQueuedHead: Ptr,

        0x44 spQueuedHelmet: Ptr,
    }
}
const ADDON_NODE_TYPE: u32 = 0x0120_2de8;
const ADD_ROOT_IDLE_ARRAY: u32 = 0x0060_0170;
const ANIMATION_TYPE: u32 = 0x0118_584c;
const ANIM_IDLE_MAP_CONSTRUCT: u32 = 0x0044_ba10;
const BACKGROUND_CLONE_SOURCE_LINE: u32 = 0x7ea;
const BACKSLASH: u32 = 0x5c;
const BIPED_ANIM_ATTACH_HELMET: u32 = 0x004a_eb20;
const BIPED_ANIM_CLONE_HELMET: u32 = 0x004a_e910;
const BIPED_ANIM_LOAD_FACE_GEN_MODEL: u32 = 0x004a_e790;
const BIP_PATTERN: u32 = 0x0101_666c;
const CELL_COUNT_SETTING: u32 = 0x011c_63cc;
const CHILD_IDLE_DIRECTORY: u32 = 0x0101_6f58;
const CREATE_TEXTURE_FROM_FILE: u32 = 0x00a5_fe30;
const DATA_HANDLER: u32 = 0x011d_df38;
const DATA_HANDLER_GET_ADDON_NODE: u32 = 0x0046_17e0;
const DATA_MESHES_DIRECTORY: u32 = 0x0101_70c4;
const DATA_PREFIX: u32 = 0x0101_6fb4;
const DEATH_FILE: u32 = 0x0101_6f74;
const ENVIRONMENT_MAP_SUFFIX: u32 = 0x0101_6838;
const FACE_COORD_CONSTRUCT: u32 = 0x0044_9610;
const FACE_COORD_DESTRUCT: u32 = 0x0044_9680;
const FADE_RANGE_SCALE_SETTING: u32 = 0x011c_3bb8;
const FEMALE_IDLE_DIRECTORY: u32 = 0x0101_6f38;
const FILE_ENTRY_OFFSET: u32 = 0x0043_c3b0;
const FILE_LOAD_ERROR_FORMAT: u32 = 0x0101_6df4;
const FILE_LOAD_RUN_SOURCE_LINE: u32 = 0x976;
const FILE_MAP_OWNER: u32 = 0x011c_3b3c;
const FIND_FILE_ENTRY: u32 = 0x00af_6540;
const FIND_KF_MODEL: u32 = 0x0044_83e0;
const FIND_WORD: u32 = 0x0101_68ec;
const GET_BIPED_TES_MODEL: u32 = 0x0048_1150;
const GET_ROOT_FILENAME_LIST: u32 = 0x0060_0700;
const GUN_WOBBLE_FLAG: u32 = 0x0118_5520;
const HALF: u32 = 0x0101_1588;
const HELMET_CHECK_FINISHED_SOURCE_LINE: u32 = 0x690;
const HELMET_CLONED_NODES_OFFSET: u32 = 0xcc;
const HELMET_CONTEXT: u32 = 0x32;
const HELMET_FACE_GEN_MODELS_OFFSET: u32 = 0x7c;
const HELMET_FRAME_COPY_POINTER: u32 = 8;
const HELMET_FRAME_FACE_COORDS: u32 = 0x10;
const HELMET_FRAME_PRODUCT: u32 = 0xb4;
const HELMET_FRAME_ROTATION: u32 = 0x90;
const HELMET_FRAME_SIZE: u32 = 0xd8;
const HELMET_FRAME_SPARE_POINTER: u32 = 4;
const HELMET_MAP_CONSTRUCT: u32 = 0x0044_be80;
const HELMET_MODELS_OFFSET: u32 = 0x2c;
const HELMET_ROTATION_ANGLE: u32 = 0x0101_6b78;
const HELMET_SLOT_COUNT: u32 = 0x14;
const HOLSTER_FORMAT: u32 = 0x0101_6f90;
const HOLSTER_INDEX_TABLE: u32 = 0x0118_a838;
const HOLSTER_PREFIX_TABLE: u32 = 0x0119_77a4;
const HURT_DIRECTORY: u32 = 0x0101_70f8;
const IDLE_ANIMS_WORD: u32 = 0x0101_70ec;
const IDLE_MANAGER: u32 = 0x011c_b6a0;
const JOB_MODEL_LOADER_SOURCE: u32 = 0x0101_6840;
const JOB_TASK_QUEUE: u32 = 0x0120_2d98;
const JOB_TES_GLOBAL: u32 = 0x011d_ea10;
const KF_CONTEXT: u32 = 0x33;
const KF_FILES_LEFT_FORMAT: u32 = 0x0101_6e70;
const KF_LIST_SOURCE_LINE: u32 = 0x108e;
const KF_MODEL_MAP_CONSTRUCT: u32 = 0x0044_96a0;
const KF_RUN_SOURCE_LINE: u32 = 0x529;
const KF_WILDCARD: u32 = 0x0101_7124;
const LIST_HEAD_OF_OBJECT: u32 = 0x0071_7e50;
const LIST_SIZE: u32 = 8;
const LOADED_AREA_MARGIN: u32 = 0x0101_6968;
const LOADED_FILE_MAP_CONSTRUCT: u32 = 0x0044_97c0;
const UPDATE_LOADER_CALLBACK: u32 = 0x0044_6e30;
const CHECK_LOADER_CALLBACK: u32 = 0x0044_6e40;
const REFRESH_LOADER_CALLBACK: u32 = 0x0044_6ea0;
const CLONE_COUNT_CALLBACK: u32 = 0x0044_6f00;
const CLONE_THREAD_PAIR_CALLBACK: u32 = 0x0044_6f10;
const CLONE_THREAD_ALTERNATE_PAIR_CALLBACK: u32 = 0x0044_6f90;
const LOADING_FILE_NAME: u32 = 0x011f_94c0;
const LOAD_ANIM_GROUP: u32 = 0x005f_3a20;
const LOAD_FILE_ZERO_REFERENCE_MESSAGE: u32 = 0x0101_704c;
const LOAD_KF_ZERO_REFERENCE_MESSAGE: u32 = 0x0101_7088;
const LOAD_WORD: u32 = 0x0101_68f4;
const LOCOMOTION_DIRECTORY: u32 = 0x0101_7114;
const LOCOMOTION_HURT_KF_WILDCARD: u32 = 0x0101_70d4;
const LOCOMOTION_KF_WILDCARD: u32 = 0x0101_7100;
const LOG_MESSAGE: u32 = 0x005b_5e40;
const MAIN_LOOP_FLAG_OBJECT: u32 = 0x011d_df38;
const MALE_IDLE_DIRECTORY: u32 = 0x0101_6f1c;
const MAP_ITERATOR_SIZE: u32 = 0x114;
const MARKER_ERROR_NIF: u32 = 0x0101_667c;
const MESHES_PREFIX: u32 = 0x0101_6fac;
const MODEL_ERROR_MESSAGE: u32 = 0x0101_68c4;
const MODEL_FILES_LEFT_FORMAT: u32 = 0x0101_6ea0;
const MODEL_FINISH_SOURCE_LINE: u32 = 0x3e5;
const MODEL_LOADER: u32 = 0x011c_3b3c;
const MODEL_LOADER_ADD_MODEL: u32 = 0x0044_7010;
const MODEL_LOADER_FIND_LOADED_FILE: u32 = 0x0044_83a0;
const MODEL_LOADER_SOURCE: u32 = 0x0101_6840;
const MODEL_MAP_CONSTRUCT: u32 = 0x0044_92c0;
const MODEL_MAP_NEXT_ENTRY: u32 = 0x0044_c640;
const MODEL_RUN_SOURCE_LINE: u32 = 0x3b8;
const MTIDLE_FILE: u32 = 0x0101_6fa0;
const NO_FILE_FOR_TEXTURE_ENTRY_MESSAGE: u32 = 0x0101_67e8;
const NO_FILE_FOR_TEXTURE_NAME_MESSAGE: u32 = 0x0101_67b8;
const OUTPUT_MODEL_MAP_CONTENTS: u32 = 0x0044_3270;
const PLAYER_CHARACTER: u32 = 0x011d_ea3c;
const POWER_ARMOR_HOLSTER_FORMAT: u32 = 0x0101_6f80;
const QUEUED_CACHED_RUN_SLOT: u32 = 0x28;
const QUEUED_KF_SIZE: u32 = 0x38;
const QUEUED_REPLACEMENT_KF_LIST_SIZE: u32 = 0x38;
const QUEUED_REPLACEMENT_KF_SIZE: u32 = 0x40;
const QUEUED_RUN_SLOT: u32 = 0x20;
const QUEUE_ME_SOURCE_LINE: u32 = 0x72a;
const QUEUE_MODELS_SOURCE_LINE: u32 = 0x752;
const REEXPORT_MESSAGE: u32 = 0x0101_65c8;
const REEXPORT_WITH_FILE_MESSAGE: u32 = 0x0101_6618;
const REFERENCE_MAP_CONSTRUCT: u32 = 0x0044_b750;
const REPLACEMENT_CONTEXT: u32 = 0x33;
const REPLACEMENT_KF_LIST_MAP_CONSTRUCT: u32 = 0x0044_bbe0;
const REPLACEMENT_SOURCE_LINE: u32 = 0xe9f;
const REPORT_PATH_SIZE: u32 = 0x104;
const ROOT_LIST_COUNT: u32 = 0xc;
const RT_DYNAMIC_CAST: u32 = 0x00ec_43fb;
const RUN_SOURCE_LINE: u32 = 0x2b7;
const SETTING_VALUE_POINTER: u32 = 0x0040_3e20;
const SKELETON_WORD: u32 = 0x0101_3458;
const SMALL_RADIUS: u32 = 0x0101_6978;
const SOURCE_TYPE: u32 = 0x0118_31e8;
const SPECIAL_ANIMS_DIRECTORY: u32 = 0x0101_6f0c;
const SPECIAL_REFERENCE: u32 = 0x011d_ea3c;

const TASKS_DATA_HANDLER: u32 = 0x011c_3f2c;
const TASKS_LOADER: u32 = 0x011c_3b3c;
const TASKS_MODEL_LOADER_SOURCE: u32 = 0x0101_6840;
const TASKS_PATH_BUFFER_SIZE: u32 = 0x104;
const TASKS_SPRINTF: u32 = 0x00ec_623a;
const TASK_NEEDS_POST_PROCESS_SLOT: u32 = 0x38;
const TASK_QUEUE: u32 = 0x0120_2d98;
const TEXTURE_FORMAT_PREFERENCES: u32 = 0x011a_9598;
const TEXTURE_MAP_CONSTRUCT: u32 = 0x0044_c760;
const TREE_QUEUE_MODELS_SOURCE_LINE: u32 = 0x847;
const RTTI_ANIM_GROUP_SEQUENCE: u32 = 0x011c_7d74;
const RTTI_CONTROLLER_MANAGER: u32 = 0x011f_36ac;
const VECTOR_CONSTRUCT: u32 = 0x00ec_782f;
const VISUAL_DISTANCE_SCALE_SETTING: u32 = 0x011c_3be4;
const ZERO: u32 = 0x0101_2060;

struct FaceGenQueue {
    this: Ptr,
    first: Ptr,
    second: Ptr,
    key: u32,
    parent: u32,
}
fn allocate_task_block(e: &mut Engine) -> u32 {
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, crate::word_as(QUEUED_REPLACEMENT_KF_SIZE))
    )
    .addr()
}

pub(crate) fn anim_group_pointer(model: Ptr<KFModel>) -> Ptr {
    model.byte_add(KFModel::spAnimGroup.off)
}

fn build_kf_file_list_from_disk(e: &mut Engine, this: Ptr, path: u32, locomotion: bool) -> u32 {
    e.with_stack(TASKS_PATH_BUFFER_SIZE, |e, pattern| {
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x0040_6d30,
            crate::crt::game_wrappers::strcpy_s(
                e,
                crate::word_as(pattern),
                crate::word_as(TASKS_PATH_BUFFER_SIZE),
                crate::word_as(DATA_MESHES_DIRECTORY)
            )
        );
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x0040_6d50,
            crate::crt::game_wrappers::strcat_s(
                e,
                crate::word_as(pattern),
                crate::word_as(TASKS_PATH_BUFFER_SIZE),
                crate::word_as(path)
            )
        );
        let separator = engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0040_ab30,
            crate::dispatch::forward::magicitem_forward_crt_strrchr(
                e,
                crate::word_as(pattern),
                crate::word_as(BACKSLASH)
            )
        )
        .addr();
        if separator == 0 {
            return 0;
        }
        let room = TASKS_PATH_BUFFER_SIZE - (separator - pattern.addr());
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x0040_6d30,
            crate::crt::game_wrappers::strcpy_s(
                e,
                crate::word_as(separator),
                crate::word_as(room),
                crate::word_as(KF_WILDCARD)
            )
        );
        let mut list = engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0044_7300,
            crate::dispatch::forward::model_loader_build_file_list(
                e,
                crate::word_as(this),
                pattern.addr(),
                crate::word_as(path),
                0u32
            )
        );
        if locomotion
            && engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0044_a670,
                crate::forms::debug_string::text_length(e, crate::word_as(path))
            ) != 0
        {
            e.with_stack(TASKS_PATH_BUFFER_SIZE, |e, directory| {
                engine_core::typed_call!(
                    crate::crt::FAMILY,
                    0x0040_6d30,
                    crate::crt::game_wrappers::strcpy_s(
                        e,
                        crate::word_as(directory),
                        crate::word_as(TASKS_PATH_BUFFER_SIZE),
                        crate::word_as(path)
                    )
                );
                let name_end = engine_core::typed_call!(
                    crate::dispatch::FAMILY,
                    0x0040_ab30,
                    crate::dispatch::forward::magicitem_forward_crt_strrchr(
                        e,
                        crate::word_as(directory),
                        crate::word_as(BACKSLASH)
                    )
                )
                .addr();
                if name_end == 0 {
                    return;
                }
                e.mem.set_u8(name_end, 0);
                let name_room = TASKS_PATH_BUFFER_SIZE - (name_end - directory.addr());
                engine_core::typed_call!(
                    crate::crt::FAMILY,
                    0x0040_6d50,
                    crate::crt::game_wrappers::strcat_s(
                        e,
                        crate::word_as(name_end),
                        crate::word_as(name_room),
                        crate::word_as(LOCOMOTION_DIRECTORY)
                    )
                );
                engine_core::typed_call!(
                    crate::crt::FAMILY,
                    0x0040_6d30,
                    crate::crt::game_wrappers::strcpy_s(
                        e,
                        crate::word_as(separator),
                        crate::word_as(room),
                        crate::word_as(LOCOMOTION_KF_WILDCARD)
                    )
                );
                if list == 0 {
                    list = engine_core::typed_call!(
                        crate::dispatch::FAMILY,
                        0x0044_7300,
                        crate::dispatch::forward::model_loader_build_file_list(
                            e,
                            crate::word_as(this),
                            pattern.addr(),
                            directory.addr(),
                            0u32
                        )
                    );
                } else {
                    engine_core::typed_call!(
                        crate::dispatch::FAMILY,
                        0x0044_7300,
                        crate::dispatch::forward::model_loader_build_file_list(
                            e,
                            crate::word_as(this),
                            pattern.addr(),
                            directory.addr(),
                            crate::word_as(list)
                        )
                    );
                }
                engine_core::typed_call!(
                    crate::crt::FAMILY,
                    0x0040_6d50,
                    crate::crt::game_wrappers::strcat_s(
                        e,
                        crate::word_as(name_end),
                        crate::word_as(name_room),
                        crate::word_as(HURT_DIRECTORY)
                    )
                );
                engine_core::typed_call!(
                    crate::crt::FAMILY,
                    0x0040_6d50,
                    crate::crt::game_wrappers::strcat_s(
                        e,
                        crate::word_as(name_end),
                        crate::word_as(name_room),
                        crate::word_as(IDLE_ANIMS_WORD)
                    )
                );
                engine_core::typed_call!(
                    crate::crt::FAMILY,
                    0x0040_6d30,
                    crate::crt::game_wrappers::strcpy_s(
                        e,
                        crate::word_as(separator),
                        crate::word_as(room),
                        crate::word_as(LOCOMOTION_HURT_KF_WILDCARD)
                    )
                );
                let hurt = engine_core::typed_call!(
                    crate::dispatch::FAMILY,
                    0x0044_7300,
                    crate::dispatch::forward::model_loader_build_file_list(
                        e,
                        crate::word_as(this),
                        pattern.addr(),
                        directory.addr(),
                        0u32
                    )
                );
                if hurt != 0 {
                    let manager = e.global::<u32>(IDLE_MANAGER);
                    engine_core::typed_call!(
                        crate::forms::FAMILY,
                        0x0060_0170,
                        crate::forms::idle_manager::add_root_idle_array(
                            e,
                            crate::word_as(manager),
                            crate::word_as(directory),
                            crate::word_as(hurt),
                            crate::word_as(1u32)
                        )
                    );
                    while !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, hurt)) {
                        let item = node_item(e, hurt);
                        engine_core::typed_call!(
                            crate::draw_f::FAMILY,
                            0x0040_1030,
                            crate::draw_f::memory::operator_delete(e, crate::word_as(item))
                        );
                        engine_core::typed_call!(
                            crate::sky::FAMILY,
                            0x0063_f7b0,
                            crate::sky::runs::pop_first_node(e, crate::word_as(hurt))
                        );
                    }
                    engine_core::typed_call!(
                        crate::scene::FAMILY,
                        0x0047_02f0,
                        crate::scene::containers::list_delete(e, crate::word_as(hurt), 1u32)
                    );
                }
            });
        }
        let manager = e.global::<u32>(IDLE_MANAGER);
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0060_0170,
            crate::forms::idle_manager::add_root_idle_array(
                e,
                crate::word_as(manager),
                crate::word_as(path),
                crate::word_as(list),
                crate::word_as(0u32)
            )
        );
        list
    })
}

fn call_task_slot(e: &mut Engine, holder: Ptr, slot: u32) {
    let task = ni_pointer_value(e, holder);
    e.vcall(task, slot, &args![]);
}

fn construct_object(e: &mut Engine, size: u32, build: impl FnOnce(&mut Engine, u32) -> u32) -> u32 {
    let block = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, crate::word_as(size))
    )
    .addr();
    if block == 0 {
        0
    } else {
        build(e, block)
    }
}

fn delete_object(e: &mut Engine, job_object: Ptr) {
    if !job_object.is_null() {
        e.vcall(job_object.addr(), 0, &args![1u32]);
    }
}

fn face_gen_cache_lookup(e: &mut Engine, name_object: Ptr, first: Ptr, second: Ptr) -> bool {
    if engine_core::typed_call!(
        crate::facegen::FAMILY,
        0x0065_2110,
        crate::facegen::manager::get_model_cache(e)
    ) == 0
    {
        return false;
    }
    let file = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, name_object));
    let cache = engine_core::typed_call!(
        crate::facegen::FAMILY,
        0x0065_2110,
        crate::facegen::manager::get_model_cache(e)
    );
    engine_core::typed_call!(
        crate::facegen::FAMILY,
        0x0065_02f0,
        crate::facegen::unplaced_a_009::model_map_lookup(
            e,
            crate::word_as(cache),
            crate::word_as(file),
            crate::word_as(first),
            crate::word_as(second)
        )
    )
}

pub(crate) fn fade_range(e: &mut Engine, this: Ptr<QueuedModel>, fade_node: Ptr) {
    if crate::native::float_precision() || crate::native::directed_rounding() {
        fade_range_at_precision::<crate::native::Main24>(e, this, fade_node);
    } else {
        fade_range_at_precision::<f64>(e, this, fade_node);
    }
}

fn fade_range_at_precision<R: crate::native::Real>(
    e: &mut Engine,
    this: Ptr<QueuedModel>,
    fade_node: Ptr,
) {
    e.with_stack(NiUpdateData::SIZE, |e, update| {
        engine_core::typed_call!(crate::game_update::FAMILY, 0x0043_d410, crate::game_update::frame::update_data_new(e, crate::word_as(update), 0.0f32, 0u8, 0u8); words update, 0.0f32, 0u32, 0u32);
        engine_core::typed_call!(crate::scene::FAMILY, 0x00a5_9c60, crate::scene::walk::update(e, crate::word_as(fade_node), crate::word_as(update)));
    });
    let bound = Ptr::<()>::new(
        typed_call!(engine_core::typed::leaf::FAMILY,0x0043_d450,engine_core::typed::leaf::world_bound(e,fade_node); inline),
    );
    let mut radius = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::scripts::FAMILY,
        0x0084_d030,
        crate::scripts::run::float_at_c(e, crate::word_as(bound))
    ))
    .f32();
    if (radius as f64) < e.global::<f64>(SMALL_RADIUS) {
        let model = ni_pointer_get(e, model_pointer(this));
        let object = typed_call!(crate::dispatch::FAMILY,0x0043_b230,crate::dispatch::scene::first_controller(e,model.cast()); inline);
        let depth = e.with_stack(12, |e, out| {
            let vector = engine_core::typed_call!(
                crate::refr_3d::FAMILY,
                0x0056_fc30,
                crate::refr_3d::collision::tes_object_refr_get_bound_max(
                    e,
                    crate::word_as(out),
                    crate::word_as(object)
                )
            )
            .addr();
            e.mem.f32(vector + 8)
        });
        radius =
            f32::from_bits((R::load(depth.to_bits()) * R::narrow(e.global::<f64>(HALF))).store());
    }

    let cells_setting = Ptr::<()>::new(
        typed_call!(crate::multibound::FAMILY,0x0043_d4d0,crate::multibound::getters::setting_value(e,Ptr::new(CELL_COUNT_SETTING)); inline),
    );
    let cells = e.mem.u32(cells_setting.addr());
    let world_size = R::narrow((cells << 12) as f64);
    let limit = f32::from_bits(
        (world_size * R::narrow(e.global::<f64>(HALF))
            - (R::load(radius.to_bits()) + R::narrow(e.global::<f64>(LOADED_AREA_MARGIN))))
        .store(),
    );
    let scale = e
        .call(SETTING_VALUE_POINTER, &args![VISUAL_DISTANCE_SCALE_SETTING])
        .u32();
    let scaled = f32::from_bits((R::load(radius.to_bits()) * R::load(e.mem.u32(scale))).store());

    let mut range = if radius != 0.0 && scaled < limit {
        scaled
    } else {
        limit
    };
    let overridden = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0079_2760,
        crate::interface::control::lovetestermenu_run(e, crate::word_as(this))
    ))
    .f32();
    if overridden as f64 != e.global::<f64>(ZERO) {
        range = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0079_2760,
            crate::interface::control::lovetestermenu_run(e, crate::word_as(this))
        ))
        .f32();
    }
    let scale = e
        .call(SETTING_VALUE_POINTER, &args![FADE_RANGE_SCALE_SETTING])
        .u32();
    let far = f32::from_bits((R::load(range.to_bits()) * R::load(e.mem.u32(scale))).store());
    engine_core::typed_call!(
        crate::culling::FAMILY,
        0x00b4_dfd0,
        crate::culling::fade::set_range(e, crate::word_as(fade_node), far, range)
    );
    let lod_fade_mult = e.get(this, QueuedModel::eLODFadeMult);
    engine_core::typed_call!(
        crate::culling::FAMILY,
        0x00b4_dec0,
        crate::culling::fade::set_lod_type(e, crate::word_as(fade_node), lod_fade_mult)
    );
}

pub(crate) fn helmet_clone_has_marked_child(e: &mut Engine, clone_slot: Ptr) -> bool {
    let mut child_index = 0u32;
    loop {
        let clone = ni_pointer_get(e, clone_slot);
        if child_index
            >= typed_call!(crate::dispatch::FAMILY,0x0043_b480,crate::dispatch::scene::child_count(e,clone.cast()); inline)
                as u32
        {
            return false;
        }
        let clone = ni_pointer_get(e, clone_slot);
        let child = typed_call!(crate::dispatch::FAMILY,0x0043_b4a0,crate::dispatch::scene::child(e,clone.cast(),child_index); inline);
        if !child.is_null()
            && e.vcall(child.addr(), 0x18, &args![]).u32() != 0
            && !e
                .call(0x0043_fad0, &engine_core::args![child])
                .ptr::<()>()
                .is_null()
        {
            return true;
        }
        child_index += 1;
    }
}

pub(crate) fn helmet_clone_slot(e: &mut Engine, this: Ptr<QueuedHelmet>, frame: Ptr, index: u32) {
    let model_slot = helmet_slot(this, HELMET_MODELS_OFFSET, index);
    let face_slot = helmet_slot(this, HELMET_FACE_GEN_MODELS_OFFSET, index);
    let clone_slot = helmet_slot(this, HELMET_CLONED_NODES_OFFSET, index);
    if ni_pointer_get(e, model_slot).is_null() {
        return;
    }
    if loaded_model(e, model_slot).is_null() {
        return;
    }
    let model = loaded_model(e, model_slot);
    if typed_call!(crate::dispatch::FAMILY,0x0043_b230,crate::dispatch::scene::first_controller(e,model.cast()); inline).is_null() {
        return;
    }
    let model = loaded_model(e, model_slot);
    let node_3d = typed_call!(crate::dispatch::FAMILY,0x0043_b230,crate::dispatch::scene::first_controller(e,model.cast()); inline);
    let face_model = ni_pointer_get(e, face_slot);
    let biped = e.get(this, QueuedHelmet::pBipedAnim);
    let clone = e
        .call(
            BIPED_ANIM_CLONE_HELMET,
            &args![biped, face_model, node_3d, index],
        )
        .u32();
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(e, crate::word_as(clone_slot), crate::word_as(clone))
    );
    if ni_pointer_get(e, clone_slot).is_null() {
        return;
    }
    if helmet_clone_has_marked_child(e, clone_slot) {
        return;
    }
    let face_model = if ni_pointer_get(e, face_slot).is_null() {
        let biped = e.get(this, QueuedHelmet::pBipedAnim);
        engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_e790,
            crate::cell_refs::reference_streams::biped_anim_load_face_gen_model(
                e,
                crate::word_as(biped),
                crate::word_as(index)
            )
        ))
        .ptr()
    } else {
        ni_pointer_get(e, face_slot)
    };
    if face_model.is_null() {
        return;
    }
    let mut child_index = 0u32;
    loop {
        let clone = ni_pointer_get(e, clone_slot);
        if child_index
            >= typed_call!(crate::dispatch::FAMILY,0x0043_b480,crate::dispatch::scene::child_count(e,clone.cast()); inline)
                as u32
        {
            return;
        }
        let clone = ni_pointer_get(e, clone_slot);
        let child = typed_call!(crate::dispatch::FAMILY,0x0043_b4a0,crate::dispatch::scene::child(e,clone.cast(),child_index); inline);
        child_index += 1;
        if child.is_null()
            || engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0054_95f0,
                crate::cell_refs::methods::tesobjectcell_address_of_offset_2(
                    e,
                    crate::word_as(child)
                )
            )
            .addr()
                == 0
        {
            continue;
        }
        let npc = match helmet_npc(e, this) {
            Some(npc) => npc,
            None => continue,
        };
        helmet_orient_child(e, frame, child, npc, face_model);
    }
}

pub(crate) fn helmet_npc(e: &mut Engine, this: Ptr<QueuedHelmet>) -> Option<Ptr> {
    let biped = e.get(this, QueuedHelmet::pBipedAnim);
    if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_f010,
        crate::cell_refs::fields::modelloader_read_u32_at_2b0(e, crate::word_as(biped))
    ))
    .ptr::<()>()
    .is_null()
    {
        return None;
    }
    let biped = e.get(this, QueuedHelmet::pBipedAnim);
    let reference: Ptr = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_f010,
        crate::cell_refs::fields::modelloader_read_u32_at_2b0(e, crate::word_as(biped))
    ))
    .ptr();
    if typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, reference)) == 0 {
        return None;
    }
    let biped = e.get(this, QueuedHelmet::pBipedAnim);
    let reference: Ptr = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_f010,
        crate::cell_refs::fields::modelloader_read_u32_at_2b0(e, crate::word_as(biped))
    ))
    .ptr();
    let base_form = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, reference));
    if engine_core::typed_call!(crate::dispatch::FAMILY, 0x0040_1170, crate::dispatch::form_words::byte_at_4(e, crate::word_as(base_form)); registers base_form).u32() != 0x2a {
        return None;
    }
    let biped = e.get(this, QueuedHelmet::pBipedAnim);
    let reference: Ptr = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_f010,
        crate::cell_refs::fields::modelloader_read_u32_at_2b0(e, crate::word_as(biped))
    ))
    .ptr();
    Some(
        typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, reference))
            .into_ret()
            .ptr(),
    )
}

pub(crate) fn helmet_orient_child(
    e: &mut Engine,
    frame: Ptr,
    child: Ptr,
    npc: Ptr,
    face_model: Ptr,
) {
    let face_coords = frame.byte_add(HELMET_FRAME_FACE_COORDS);
    let copy_pointer = frame.byte_add(HELMET_FRAME_COPY_POINTER);
    let spare_pointer = frame.byte_add(HELMET_FRAME_SPARE_POINTER);
    e.call(
        VECTOR_CONSTRUCT,
        &args![
            face_coords,
            0x20u32,
            4u32,
            FACE_COORD_CONSTRUCT,
            FACE_COORD_DESTRUCT
        ],
    );
    engine_core::typed_call!(
        crate::animation::FAMILY,
        0x0063_3c90,
        crate::animation::queued::pointer_init(
            e,
            crate::word_as(copy_pointer),
            engine_core::Ptr::new(0)
        )
    );
    let part = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0054_95f0,
        crate::cell_refs::methods::tesobjectcell_address_of_offset_2(e, crate::word_as(child))
    )
    .addr();
    engine_core::typed_call!(crate::nimain::FAMILY, 0x00a5_d510, crate::nimain::object::create_deep_copy(e, crate::word_as(part), crate::word_as(spare_pointer)); registers part, spare_pointer);
    let deep_copy = ni_pointer_get(e, spare_pointer);
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(
            e,
            crate::word_as(copy_pointer),
            crate::word_as(deep_copy)
        )
    );
    let deep_copy = ni_pointer_get(e, copy_pointer);
    e.vcall(child.addr(), 0xe4, &args![deep_copy]);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0060_3ad0,
        crate::forms::methods::tesnpc_get_face_coord(
            e,
            crate::word_as(npc),
            crate::word_as(face_coords)
        )
    );
    if engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_faf0,
        crate::cell_refs::methods::modelloader_query_setting_byte_pointer(e)
    ) == 0
        || engine_core::typed_call!(crate::facegen::FAMILY, 0x0065_a970, crate::facegen::head::apply_coordinates(e, crate::word_as(face_model), crate::word_as(face_coords), crate::word_as(child), 0u8); words face_model, face_coords, child, 0u32)
    {
        let rotation = frame.byte_add(HELMET_FRAME_ROTATION);
        let product = frame.byte_add(HELMET_FRAME_PRODUCT);
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, rotation));
        let angle = e.global::<f32>(HELMET_ROTATION_ANGLE);
        typed_call!(crate::cell_refs::FAMILY, 0x0043_f850, crate::cell_refs::model_requests::ni_matrix3_make_y_rotation(e, rotation, angle); inline);
        let local_rotate: Ptr = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x006a_9540,
            crate::pathing::search::at_34(e, crate::word_as(child))
        ))
        .ptr();
        let result = typed_call!(crate::dispatch::FAMILY,0x0043_f8d0,crate::dispatch::math::multiply(e,local_rotate.cast(),product.cast(),rotation.cast()); inline).cast::<()>();
        {
            let parameters = args![child, result];
            e.inline_helper().call(0x0043_fa80, &parameters);
        };
    }
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0045_cec0,
        crate::dispatch::refs::release_held(e, crate::word_as(copy_pointer))
    );
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_5fce,
        crate::crt::runtime::eh_vector_destructor_iterator(
            e,
            crate::word_as(face_coords),
            0x20u32,
            crate::word_as(4u32),
            crate::word_as(FACE_COORD_DESTRUCT)
        )
    );
}

pub(crate) fn helmet_slot(this: Ptr<QueuedHelmet>, offset: u32, index: u32) -> Ptr {
    this.byte_add(offset + 4 * index)
}

fn helmet_slot_has_no_item(
    _e: &mut Engine,
    _this: Ptr<QueuedHelmet>,
    _biped: Ptr,
    _face_model: Ptr,
    _clone: Ptr,
    _index: u32,
) -> bool {
    false
}

fn in_context<R>(
    e: &mut Engine,
    context: u32,
    line: u32,
    body: impl FnOnce(&mut Engine) -> R,
) -> R {
    e.with_stack(4, |e, guard| {
        engine_core::typed_call!(crate::scene::FAMILY, 0x0040_4eb0, crate::scene::helpers::scope_enter(e, crate::word_as(guard), crate::word_as(context), 1u8, crate::word_as(JOB_MODEL_LOADER_SOURCE), crate::word_as(line)); words guard, context, 1u32, JOB_MODEL_LOADER_SOURCE, line);
        let result = body(e);
        engine_core::typed_call!(crate::scene::FAMILY, 0x0040_4ee0, crate::scene::helpers::scope_leave(e, crate::word_as(guard)));
        result
    })
}

fn is_skeleton_name(e: &mut Engine, separator: u32) -> bool {
    engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_7ec0,
        crate::crt::string::strnicmp(
            e,
            crate::word_as(separator + 1),
            crate::word_as(SKELETON_WORD),
            8u32
        )
    ))
    .u32()
        == 0
}

pub(crate) fn kf_file_name(e: &mut Engine, this: Ptr<QueuedKF>) -> u32 {
    queued_file_name(e, this.cast())
}

pub(crate) fn kf_model_pointer(this: Ptr<QueuedKF>) -> Ptr {
    this.byte_add(QueuedKF::spKFModel.off)
}

pub(crate) fn loaded_model(e: &mut Engine, model_slot: Ptr) -> Ptr {
    let queued = ni_pointer_get(e, model_slot);
    engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x004a_8a90,
        crate::dispatch::scene::next_controller(e, crate::word_as(queued))
    ))
    .ptr()
}

fn map_add(e: &mut Engine, map: Ptr, key: u32, value: Ptr, flag: u32) -> bool {
    e.vcall(map.addr(), 0x10, &args![key, value, flag]).bool()
}

fn map_find(e: &mut Engine, map: Ptr, key: u32, out: Ptr) -> bool {
    e.vcall(map.addr(), 0x8, &args![key, out]).bool()
}

fn map_next(e: &mut Engine, map: Ptr, iterator: Ptr) -> Option<(u32, u32)> {
    e.with_stack(8, |e, out| {
        let value_slot = out.addr() + 4;
        e.mem.set_u32(out.addr(), 0);
        e.mem.set_u32(value_slot, 0);
        let found = e
            .call(
                MODEL_MAP_NEXT_ENTRY,
                &args![map, iterator, out, value_slot, 1u32],
            )
            .bool();
        found.then(|| (e.mem.u32(out.addr()), e.mem.u32(value_slot)))
    })
}

pub(crate) fn model_file_name(e: &mut Engine, this: Ptr<QueuedModel>) -> u32 {
    typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, this))
}

pub(crate) fn model_pointer(model: Ptr<QueuedModel>) -> Ptr {
    model.byte_add(QueuedModel::spModel.off)
}

pub(super) fn new_list(e: &mut Engine) -> u32 {
    let block = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, crate::word_as(LIST_SIZE))
    )
    .addr();
    if block == 0 {
        0
    } else {
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0096_a2d0,
            crate::ai::playercharacter_p4::fn_0096a2d0(e, crate::word_as(block))
        )
        .addr()
    }
}

fn new_loader_member(e: &mut Engine, size: u32, constructor: u32, arguments: &[u32]) -> Ptr {
    let block = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, crate::word_as(size))
    )
    .addr();
    if block == 0 {
        return Ptr::NULL;
    }
    let mut words = vec![block];
    words.extend_from_slice(arguments);
    e.call(constructor, &words).ptr()
}

pub(crate) fn new_ni_node(e: &mut Engine) -> u32 {
    let block = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, 0xacu32)
    );
    if block == 0 {
        0
    } else {
        engine_core::typed_call!(
            crate::scene::FAMILY,
            0x00a5_ecb0,
            crate::scene::node::node_new(e, crate::word_as(block), 0u32)
        )
        .addr()
    }
}

pub(crate) fn ni_pointer_get(e: &mut Engine, pointer: Ptr) -> Ptr {
    typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, pointer))
        .into_ret()
        .ptr()
}

pub(crate) fn ni_pointer_value(e: &mut Engine, slot: Ptr) -> u32 {
    typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, slot))
}

pub(super) fn node_item(e: &mut Engine, node: u32) -> u32 {
    let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
    e.mem.u32(slot)
}

pub(crate) fn object_3d_pointer(model: Ptr<Model>) -> Ptr {
    model.byte_add(Model::spObject3D.off)
}

fn queue_and_delete_list(e: &mut Engine, this: Ptr, list: u32, key: u32, parent: Ptr) {
    typed_call!(crate::cell_refs::FAMILY, 0x0044_6500, crate::cell_refs::model_requests::drain_file_list(e, this, Ptr::new(list), key, parent, 0); inline);
    if list != 0 {
        engine_core::typed_call!(
            crate::scene::FAMILY,
            0x0047_02f0,
            crate::scene::containers::list_delete(e, crate::word_as(list), 1u32)
        );
    }
}

pub(crate) fn queue_associated_item(e: &mut Engine, task: Ptr, setting: u32) {
    let item = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x005f_5f80,
        crate::forms::fields::read_u32_at_60_2(e, crate::word_as(setting))
    );
    if item == 0 {
        return;
    }
    if engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0040_3e60,
        crate::dispatch::forward::effectitem_forward(e, crate::word_as(setting), 0x10000u32)
    ) {
        if engine_core::typed_call!(crate::dispatch::FAMILY, 0x0040_1170, crate::dispatch::form_words::byte_at_4(e, crate::word_as(item)); registers item).u32() == 0x28
            && engine_core::typed_call!(crate::forms::FAMILY, 0x0048_cee0, crate::forms::component_parts::string_part_length(e, crate::word_as(item + 0x3c))) != 0
        {
            let lod_mult = engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0045_c6b0, crate::cell_refs::tes_p2::fn_0045c6b0(e, crate::word_as(item)));
            queue_model(e, item + 0x3c, task, lod_mult);
        }
    } else if engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0040_3e60,
        crate::dispatch::forward::effectitem_forward(e, crate::word_as(setting), 0x20000u32)
    ) {
        if engine_core::typed_call!(crate::dispatch::FAMILY, 0x0040_1170, crate::dispatch::form_words::byte_at_4(e, crate::word_as(item)); registers item).u32() == 0x18 {
            for index in 0..2u32 {
                let lod_mult = engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0045_c6b0, crate::cell_refs::tes_p2::fn_0045c6b0(e, crate::word_as(item)));

                let model = e
                    .call(GET_BIPED_TES_MODEL, &args![item + 0x70, index])
                    .u32();
                queue_model(e, model, task, lod_mult);
            }
        }
    } else if engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0040_3e60,
        crate::dispatch::forward::effectitem_forward(e, crate::word_as(setting), 0x40000u32)
    ) {
        if engine_core::typed_call!(crate::dispatch::FAMILY, 0x0040_1170, crate::dispatch::form_words::byte_at_4(e, crate::word_as(item)); registers item).u32() == 0x2a {
            let list = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::forms::FAMILY, 0x0060_af90, crate::forms::actor_inventory::tesnpc_build_default_model_list(e, crate::word_as(item), crate::word_as(1u32), crate::word_as(1u32)); words item, 1u32, 1u32)).u32();
            let key = typed_call!(crate::cell_refs::FAMILY, 0x0043_cc60, crate::cell_refs::model_requests::task_priority_byte(e, task.cast()); inline) as u32;
            let owner = e.global::<u32>(FILE_MAP_OWNER);
            engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0044_63b0, crate::cell_refs::model_requests::queue_models(e, crate::word_as(owner), crate::word_as(list), engine_core::Ptr::new(0), crate::word_as(key), crate::word_as(task), 0u32));
            engine_core::typed_call!(crate::scene::FAMILY, 0x0047_0470, crate::scene::containers::list_clear(e, crate::word_as(list)));
            if list != 0 {
                engine_core::typed_call!(crate::scene::FAMILY, 0x0047_02f0, crate::scene::containers::list_delete(e, crate::word_as(list), 1u32));
            }
        } else if engine_core::typed_call!(crate::dispatch::FAMILY, 0x0040_1170, crate::dispatch::form_words::byte_at_4(e, crate::word_as(item)); registers item).u32() == 0x2b {

            let animations = item + 0xdc;
            let key = typed_call!(crate::cell_refs::FAMILY, 0x0043_cc60, crate::cell_refs::model_requests::task_priority_byte(e, task.cast()); inline) as u32;
            let owner = e.global::<u32>(FILE_MAP_OWNER);
            engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0044_5a10, crate::cell_refs::model_requests::model_loader_queue_animations(e, crate::word_as(owner), crate::word_as(animations), crate::word_as(key), crate::word_as(task), engine_core::Ptr::new(0), 1u8, 1u8); words owner, animations, key, task, 0u32, 1u32, 1u32);
            let lod_mult = engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0045_c6b0, crate::cell_refs::tes_p2::fn_0045c6b0(e, crate::word_as(item)));
            queue_model(e, animations, task, lod_mult);
        }
    }
}

fn queue_egm_part(e: &mut Engine, queue: &FaceGenQueue, path: u32, index: u32) {
    e.with_stack(8, |e, name_object| {
        engine_core::typed_call!(crate::magic::FAMILY, 0x0040_37b0, crate::magic::lifecycle::calendar_get_date_string(e, crate::word_as(name_object)));
        engine_core::typed_call!(crate::facegen::FAMILY, 0x0065_3520, crate::facegen::model_files::egm_file(e, crate::word_as(name_object), crate::word_as(path), crate::word_as(index)));
        let (first, second) = (queue.first, queue.second);
        let mut found = face_gen_cache_lookup(e, name_object, first, second);
        if found {
            found = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, first)) != 0
                && typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, second)) != 0;
        }
        if found {
            let second_value = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, second));

            found = e.mem.u32(second_value + 8) != 0;
        }
        if found {
            start_face_gen_pair(e, first, second, queue.parent);
        } else {
            let name = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, name_object));
            typed_call!(crate::cell_refs::FAMILY, 0x0044_7a40, crate::cell_refs::model_requests::model_loader_queue_face_gen_file(e, queue.this, name, queue.key, queue.parent, 1); inline);
        }
        engine_core::typed_call!(crate::magic::FAMILY, 0x0040_37d0, crate::magic::lifecycle::destruct(e, crate::word_as(name_object)));
    });
}

fn queue_idle_animations(
    e: &mut Engine,
    this: Ptr,
    key: u32,
    parent: Ptr,
    actor: Ptr,
    model_path: Ptr,
) {
    e.with_stack(TASKS_PATH_BUFFER_SIZE, |e, directory| {
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x0040_6d30,
            crate::crt::game_wrappers::strcpy_s(
                e,
                crate::word_as(directory),
                crate::word_as(TASKS_PATH_BUFFER_SIZE),
                crate::word_as(model_path)
            )
        );
        let separator = engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0040_ab30,
            crate::dispatch::forward::magicitem_forward_crt_strrchr(
                e,
                crate::word_as(directory),
                crate::word_as(BACKSLASH)
            )
        )
        .addr();
        let room = TASKS_PATH_BUFFER_SIZE
            .wrapping_sub(separator.wrapping_sub(directory.addr()))
            .wrapping_sub(1);
        let name = if e.vcall(actor.addr(), 0x1a0, &args![1u32]).bool() {
            CHILD_IDLE_DIRECTORY
        } else if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0087_f4c0,
            crate::ai::actor_core_values::base_sex(e, crate::word_as(actor))
        ))
        .u32()
            == 1
        {
            FEMALE_IDLE_DIRECTORY
        } else {
            MALE_IDLE_DIRECTORY
        };
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x0040_6d30,
            crate::crt::game_wrappers::strcpy_s(
                e,
                crate::word_as(separator),
                crate::word_as(room),
                crate::word_as(name)
            )
        );
        let list = new_list(e);
        let idle_manager = e.global::<u32>(IDLE_MANAGER);
        let roots = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0060_0700,
            crate::forms::idle_manager::root_filename_list(
                e,
                crate::word_as(idle_manager),
                crate::word_as(directory),
                crate::word_as(0u32)
            )
        );
        let loader = e.global::<u32>(TASKS_LOADER);
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0044_7850,
            crate::cell_refs::reference_streams::model_loader_copy_filename_list(
                e,
                crate::word_as(loader),
                crate::word_as(roots),
                crate::word_as(list)
            )
        );
        queue_and_delete_list(e, this, list, key, parent);
    });
}

fn queue_loaded_texture(e: &mut Engine, texture: Ptr, priority: i32, parent: Ptr) -> bool {
    if parent.is_null() {
        return false;
    }
    let job_object = construct_object(e, 0x38, |e, block| {
        let texture = ni_pointer_value(e, texture);
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_bef0,
            crate::cell_refs::operations::modelloader_construct_2(
                e,
                crate::word_as(block),
                crate::word_as(texture),
                crate::word_as(priority)
            )
        )
        .addr()
    });
    with_task_pointer(e, job_object, |e, holder| {
        set_task_parent(e, holder, parent);
        call_task_slot(e, holder, 0x28);
    });
    true
}

pub(crate) fn queue_model(e: &mut Engine, model: u32, parent: Ptr, lod_mult: u32) {
    let key = typed_call!(crate::cell_refs::FAMILY, 0x0043_cc60, crate::cell_refs::model_requests::task_priority_byte(e, parent.cast()); inline)
        as u32;
    let owner = e.global::<u32>(FILE_MAP_OWNER);
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0044_3d30,
        crate::cell_refs::reference_queries::model_loader_queue_model(
            e,
            crate::word_as(owner),
            crate::word_as(model),
            crate::word_as(key),
            crate::word_as(parent),
            crate::word_as(lod_mult),
            crate::word_as(1u32),
            crate::word_as(0u32),
            crate::word_as(0u32)
        )
    ; words owner, model, key, parent, lod_mult, 1u32, 0u32, 0u32);
}

#[allow(clippy::too_many_arguments)]
fn queue_model_by_name(
    e: &mut Engine,
    this: Ptr<ModelLoader>,
    name: u32,
    out: Ptr,
    priority: u32,
    parent: Ptr,
    lod_fade_mult: u32,
    flag_first: u8,
    flag_second: u8,
    flag_third: u8,
    extra: Option<u32>,
) {
    e.with_stack(4, |e, loaded| {
        e.mem.set_u32(loaded.addr(), 0);
        let model_map = e.get(this, ModelLoader::pModelMap);
        if !map_find(e, model_map, name, loaded) {
            let job_object = construct_object(e, 0x48, |e, block| {
                engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0043_c6e0, crate::cell_refs::operations::modelloader_construct_3(e, crate::word_as(block), crate::word_as(name), crate::word_as(priority), crate::word_as(lod_fade_mult), crate::word_as(flag_first), crate::word_as(flag_second)); words block, name, priority, lod_fade_mult, flag_first, flag_second).addr()
            });
            with_task_pointer(e, job_object, |e, holder| {
                let task = ni_pointer_value(e, holder);
                engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0044_3ff0, crate::cell_refs::methods::modelloader_call_member_queued_model_set_flag_bit_20(e, crate::word_as(Ptr::<()>::new(task)), crate::word_as(flag_third)); words Ptr::<()>::new(task), flag_third);
                set_task_parent(e, holder, parent);
                let task = ni_pointer_value(e, holder);
                match extra {
                    None => {
                        e.vcall(task, 0x20, &args![]);
                    }
                    Some(extra) => {
                        e.vcall(task, 0x30, &args![extra]);
                    }
                }
                engine_core::typed_call!(crate::lockfree::FAMILY, 0x0092_c820, crate::lockfree::holder::assign(e, crate::word_as(out), crate::word_as(holder)));
            });
        } else {
            let model = e.mem.u32(loaded.addr());
            if flag_second != 0 {
                engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0092_c870, crate::cell_refs::queue::add_ref(e, crate::word_as(model)));
            }
            if parent.is_null() {
                engine_core::typed_call!(crate::cell_refs::FAMILY, 0x006f_74f0, crate::cell_refs::queue::task_pointer_assign(e, crate::word_as(out), 0u32));
            } else {
                let job_object = construct_object(e, 0x48, |e, block| {
                    engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0043_c960, crate::cell_refs::operations::modelloader_construct_4(e, crate::word_as(block), crate::word_as(model), crate::word_as(priority))).addr()
                });
                with_task_pointer(e, job_object, |e, holder| {
                    set_task_parent(e, holder, parent);
                    call_task_slot(e, holder, 0x28);
                    engine_core::typed_call!(crate::lockfree::FAMILY, 0x0092_c820, crate::lockfree::holder::assign(e, crate::word_as(out), crate::word_as(holder)));
                });
            }
        }
    });
}

fn queue_skeleton_animations(
    e: &mut Engine,
    this: Ptr,
    key: u32,
    parent: Ptr,
    actor: Ptr,
    model_path: Ptr,
) {
    e.with_stack(TASKS_PATH_BUFFER_SIZE, |e, full| {
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x0040_6d30,
            crate::crt::game_wrappers::strcpy_s(
                e,
                crate::word_as(full),
                crate::word_as(TASKS_PATH_BUFFER_SIZE),
                crate::word_as(DATA_PREFIX)
            )
        );
        if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00ec_7ec0,
            crate::crt::string::strnicmp(
                e,
                crate::word_as(model_path),
                crate::word_as(MESHES_PREFIX),
                7u32
            )
        ))
        .u32()
            != 0
        {
            engine_core::typed_call!(
                crate::crt::FAMILY,
                0x0040_6d50,
                crate::crt::game_wrappers::strcat_s(
                    e,
                    crate::word_as(full),
                    crate::word_as(TASKS_PATH_BUFFER_SIZE),
                    crate::word_as(MESHES_PREFIX)
                )
            );
        }
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x0040_6d50,
            crate::crt::game_wrappers::strcat_s(
                e,
                crate::word_as(full),
                crate::word_as(TASKS_PATH_BUFFER_SIZE),
                crate::word_as(model_path)
            )
        );
        let file_part = engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0040_ab30,
            crate::dispatch::forward::magicitem_forward_crt_strrchr(
                e,
                crate::word_as(full),
                crate::word_as(BACKSLASH)
            )
        )
        .addr();
        let room = TASKS_PATH_BUFFER_SIZE.wrapping_sub(file_part.wrapping_sub(full.addr()));
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x0040_6d30,
            crate::crt::game_wrappers::strcpy_s(
                e,
                crate::word_as(file_part),
                crate::word_as(room),
                crate::word_as(MTIDLE_FILE)
            )
        );
        let list = engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0044_7300,
            crate::dispatch::forward::model_loader_build_file_list(
                e,
                crate::word_as(this),
                full.addr(),
                model_path.addr(),
                0u32
            )
        );
        queue_and_delete_list(e, this, list, key, parent);
        let armed = e.vcall(actor.addr(), 0x100, &args![]).bool();
        if armed
            && engine_core::typed_call!(
                crate::ai::FAMILY,
                0x008a_1710,
                crate::ai::actor_update::current_weapon(e, crate::word_as(actor))
            ) != 0
        {
            let weapon = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::ai::FAMILY,
                0x008a_1710,
                crate::ai::actor_update::current_weapon(e, crate::word_as(actor))
            ))
            .ptr::<()>();
            let weapon_type = engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0044_6390,
                crate::cell_refs::methods::modelloader_get_current_weapon(
                    e,
                    crate::word_as(weapon)
                )
            );
            let index = e
                .mem
                .u32(HOLSTER_INDEX_TABLE.wrapping_add((weapon_type as u32) << 2));
            let prefix = e.mem.u32(HOLSTER_PREFIX_TABLE.wrapping_add(index << 2));
            if prefix != 0 && e.mem.i8(prefix) != 0 {
                for format in [HOLSTER_FORMAT, POWER_ARMOR_HOLSTER_FORMAT] {
                    e.call(TASKS_SPRINTF, &args![file_part, format, prefix]);
                    let list = engine_core::typed_call!(
                        crate::dispatch::FAMILY,
                        0x0044_7300,
                        crate::dispatch::forward::model_loader_build_file_list(
                            e,
                            crate::word_as(this),
                            full.addr(),
                            model_path.addr(),
                            0u32
                        )
                    );
                    queue_and_delete_list(e, this, list, key, parent);
                }
            }
        }
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x0040_6d30,
            crate::crt::game_wrappers::strcpy_s(
                e,
                crate::word_as(file_part),
                crate::word_as(room),
                crate::word_as(DEATH_FILE)
            )
        );
        let list = engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0044_7300,
            crate::dispatch::forward::model_loader_build_file_list(
                e,
                crate::word_as(this),
                full.addr(),
                model_path.addr(),
                0u32
            )
        );
        queue_and_delete_list(e, this, list, key, parent);
    });
}

fn queue_special_animations(
    e: &mut Engine,
    this: Ptr,
    key: u32,
    parent: Ptr,
    model: Ptr,
    animation: u32,
) {
    let list = new_list(e);
    let mut node = engine_core::typed_call!(
        engine_core::typed::shared::FAMILY,
        0x0071_7e50,
        engine_core::typed::shared::address_plus_4(e, crate::word_as(animation))
    );
    while node != 0 {
        let item = node_item(e, node);
        let size = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0044_a670,
            crate::forms::debug_string::text_length(e, crate::word_as(item))
        )
        .wrapping_add(1);
        let copy = engine_core::typed_call!(
            crate::crt::FAMILY,
            0x0040_1000,
            crate::crt::crt_a::operator_new(e, crate::word_as(size))
        )
        .addr();
        e.with_stack(4, |e, holder| {
            e.mem.set_u32(holder.addr(), copy);
            engine_core::typed_call!(
                crate::crt::FAMILY,
                0x0040_6d30,
                crate::crt::game_wrappers::strcpy_s(
                    e,
                    crate::word_as(copy),
                    crate::word_as(size),
                    crate::word_as(item)
                )
            );
            crate::forms::unplaced_a_005::prepend(e, list, holder);
        });
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
    }
    let model_path = e.vcall(model.addr(), 0x14, &args![]).u32();
    e.with_stack(TASKS_PATH_BUFFER_SIZE, |e, directory| {
        engine_core::typed_call!(crate::crt::FAMILY, 0x0040_6d30, crate::crt::game_wrappers::strcpy_s(e, crate::word_as(directory), crate::word_as(TASKS_PATH_BUFFER_SIZE), crate::word_as(model_path)));
        let separator = engine_core::typed_call!(crate::dispatch::FAMILY, 0x0040_ab30, crate::dispatch::forward::magicitem_forward_crt_strrchr(e, crate::word_as(directory), crate::word_as(BACKSLASH))).addr();
        if separator != 0 {
            let room = TASKS_PATH_BUFFER_SIZE.wrapping_sub(separator.wrapping_sub(directory.addr()));
            engine_core::typed_call!(crate::crt::FAMILY, 0x0040_6d30, crate::crt::game_wrappers::strcpy_s(e, crate::word_as(separator), crate::word_as(room), crate::word_as(SPECIAL_ANIMS_DIRECTORY)));
        }
        typed_call!(crate::cell_refs::FAMILY, 0x0044_6500, crate::cell_refs::model_requests::drain_file_list(e, this, Ptr::new(list), key, parent, directory.addr()); inline);
    });
    if list != 0 {
        engine_core::typed_call!(
            crate::scene::FAMILY,
            0x0047_02f0,
            crate::scene::containers::list_delete(e, crate::word_as(list), 1u32)
        );
    }
}

fn queue_texture_by_name(
    e: &mut Engine,
    this: Ptr<ModelLoader>,
    name: u32,
    priority: i32,
    parent: Ptr,
    texture: Ptr,
) -> bool {
    if ni_pointer_value(e, texture) != 0 {
        let loaded = texture_is_loaded_for_this_thread(e, this.cast(), texture);
        if !loaded {
            return queue_loaded_texture(e, texture, priority, parent);
        }
    }
    e.with_stack(REPORT_PATH_SIZE, |e, path| {
        engine_core::typed_call!(crate::archives::FAMILY, 0x00af_4200, crate::archives::paths::data_relative_path(e, crate::word_as(name), crate::word_as(path), crate::word_as(REPORT_PATH_SIZE)));
        e.with_stack(8, |e, first| {
            e.with_stack(8, |e, second| {

                typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, first));
                typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, second));
                engine_core::typed_call!(crate::archives::FAMILY, 0x00af_d270, crate::archives::finder::hash_path(e, crate::word_as(path), crate::word_as(first), crate::word_as(second)));
                let entry = e
                    .call(FIND_FILE_ENTRY, &args![1u32, first, second, path])
                    .u32();
                if entry != 0 && typed_call!(crate::cell_refs::FAMILY, 0x0044_3540, crate::cell_refs::model_requests::take_over_task(e, this, entry, priority, parent); inline) {
                    return true;
                }
                with_task_pointer(e, 0, |e, holder| {
                    if entry == 0 {
                        let job_object = construct_object(e, 0x38, |e, block| {
                            typed_call!(super::FAMILY, 0x0043_bd10, super::reference_lifecycle::modelloader_construct(e, Ptr::new(block), name, priority as u32)).addr()
                        });
                        engine_core::typed_call!(crate::cell_refs::FAMILY, 0x006f_74f0, crate::cell_refs::queue::task_pointer_assign(e, crate::word_as(holder), crate::word_as(job_object)));
                    } else {
                        let job_object = construct_object(e, 0x38, |e, block| {
                            engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0043_be60, crate::cell_refs::operations::modelloader_construct(e, crate::word_as(block), crate::word_as(entry), crate::word_as(priority))).addr()
                        });
                        engine_core::typed_call!(crate::cell_refs::FAMILY, 0x006f_74f0, crate::cell_refs::queue::task_pointer_assign(e, crate::word_as(holder), crate::word_as(job_object)));
                        let task = ni_pointer_value(e, holder);
                        engine_core::typed_call!(crate::lockfree::FAMILY,0x00c3_cee0,crate::lockfree::queued_files::set_name(e,crate::word_as(task),crate::word_as(path)));
                    }
                    set_task_parent(e, holder, parent);
                    call_task_slot(e, holder, 0x20);
                });
                true
            })
        })
    })
}

pub(crate) fn queued_file_entry(e: &mut Engine, this: Ptr<QueuedTexture>) -> u32 {
    engine_core::typed_call!(
        crate::ai_queries::FAMILY,
        0x0055_b980,
        crate::ai_queries::queries::word_at_2c(e, crate::word_as(this))
    )
}

pub(crate) fn queued_file_name(e: &mut Engine, this: Ptr<QueuedTexture>) -> u32 {
    typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, this))
}

pub(crate) fn queued_kf_run_in_context(e: &mut Engine, this: Ptr<QueuedKF>) {
    let slot = kf_model_pointer(this);
    let name = kf_file_name(e, this);
    let owner = e.global::<u32>(FILE_MAP_OWNER);
    let found = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0044_83e0,
        crate::cell_refs::model_loader_queue::fn_004483e0(
            e,
            crate::word_as(owner),
            crate::word_as(name)
        )
    );
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0044_b070,
        crate::cell_refs::operations::modelloader_initialize(
            e,
            crate::word_as(slot),
            crate::word_as(found)
        )
    );
    if !ni_pointer_get(e, slot).is_null() {
        engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0043_e480, crate::cell_refs::methods::modelloader_call_member_set_flag_bit_1_2(e, crate::word_as(this), crate::word_as(1u8)); words this, 1u8);
        return;
    }
    let file: Ptr = Ptr::new(engine_core::typed_call!(
        crate::lockfree::FAMILY,
        0x00c3_cff0,
        crate::lockfree::queued_files::open(e, crate::word_as(this), 0u32, 1u32)
    ));
    e.with_stack(BSStream::SIZE, |e, stream| {
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_cfd0,
            crate::cell_refs::methods::ni_stream_construct(e, crate::word_as(stream.cast::<()>()))
        );
        let mut loaded = false;
        if !file.is_null() {
            let name = kf_file_name(e, this);
            loaded = engine_core::typed_call!(
                crate::nimain::FAMILY,
                0x00c3_a8a0,
                crate::nimain::bs_stream::load(
                    e,
                    crate::word_as(stream),
                    crate::word_as(name),
                    crate::word_as(file)
                )
            ) != 0;
        }
        if loaded {
            let block = engine_core::typed_call!(
                crate::crt::FAMILY,
                0x0040_1000,
                crate::crt::crt_a::operator_new(e, 0x14u32)
            )
            .addr();
            let mut model = 0;
            if block != 0 {
                let name = kf_file_name(e, this);
                model = e
                    .call(
                        0x0043_b640,
                        &engine_core::args![Ptr::<()>::new(block), name, stream],
                    )
                    .u32();
            }
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0044_b070,
                crate::cell_refs::operations::modelloader_initialize(
                    e,
                    crate::word_as(slot),
                    crate::word_as(model)
                )
            );
        } else {
            let verb = if file.is_null() { FIND_WORD } else { LOAD_WORD };
            let name = kf_file_name(e, this);
            e.call(LOG_MESSAGE, &args![MODEL_ERROR_MESSAGE, verb, name]);
        }
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_d090,
            crate::cell_refs::operations::bs_stream_destructor(
                e,
                crate::word_as(stream.cast::<()>())
            )
        );
    });
}

pub(crate) fn queued_model_finish_in_context(e: &mut Engine, this: Ptr<QueuedModel>) {
    let slot = model_pointer(this);
    if !ni_pointer_get(e, slot).is_null() {
        if engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_d490,
            crate::cell_refs::lifecycle::modelloader_test_test_flag_bit_2_2(
                e,
                crate::word_as(this)
            )
        ) {
            let model = ni_pointer_get(e, slot);
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0092_c870,
                crate::cell_refs::queue::add_ref(e, crate::word_as(model))
            );
        }
        if !engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_d4b0,
            crate::cell_refs::lifecycle::modelloader_test_test_flag_bit_8(e, crate::word_as(this))
        ) {
            let model = ni_pointer_get(e, slot);
            if !typed_call!(crate::dispatch::FAMILY,0x0043_b230,crate::dispatch::scene::first_controller(e,model.cast()); inline).is_null() {
                let model = ni_pointer_get(e, slot);
                let object = typed_call!(crate::dispatch::FAMILY,0x0043_b230,crate::dispatch::scene::first_controller(e,model.cast()); inline);


                let fade_node: Ptr = e.vcall(object.addr(), 0x10, &args![]).ptr();
                if !fade_node.is_null() {
                    fade_range(e, this, fade_node);
                }
                let model = ni_pointer_get(e, slot);
                let name = model_file_name(e, this);
                let owner = e.global::<u32>(FILE_MAP_OWNER);
                let added = e
                    .call(MODEL_LOADER_ADD_MODEL, &args![owner, name, model])
                    .bool();
                if !added {
                    let name = model_file_name(e, this);
                    let owner = e.global::<u32>(FILE_MAP_OWNER);
                    engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0044_72a0, crate::cell_refs::model_requests::model_loader_find_model(e, crate::word_as(owner), crate::word_as(name), crate::word_as(slot)));
                }
            }
        }
    }
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0043_c610,
        crate::dispatch::forward::modelloader_call_slot_28(e, crate::word_as(this.cast::<()>()))
    );
}

pub(crate) fn queued_model_run_in_context(e: &mut Engine, this: Ptr<QueuedModel>) {
    let name = model_file_name(e, this);
    if engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0044_a670,
        crate::forms::debug_string::text_length(e, crate::word_as(name))
    ) == 0
    {
        return;
    }
    let slot = model_pointer(this);
    let name = model_file_name(e, this);
    let owner = e.global::<u32>(FILE_MAP_OWNER);
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0044_72a0,
        crate::cell_refs::model_requests::model_loader_find_model(
            e,
            crate::word_as(owner),
            crate::word_as(name),
            crate::word_as(slot)
        )
    );
    if !ni_pointer_get(e, slot).is_null() {
        engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0043_cf60, crate::cell_refs::operations::modelloader_invoke_set_flag_bit_8(e, crate::word_as(this), crate::word_as(1u8)); words this, 1u8);
        return;
    }

    let file: Ptr = Ptr::new(engine_core::typed_call!(
        crate::lockfree::FAMILY,
        0x00c3_cff0,
        crate::lockfree::queued_files::open(e, crate::word_as(this), 0u32, 1u32)
    ));
    e.with_stack(BSStream::SIZE, |e, stream| {
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_cfd0,
            crate::cell_refs::methods::ni_stream_construct(e, crate::word_as(stream.cast::<()>()))
        );
        let name = model_file_name(e, this);
        e.set_global(LOADING_FILE_NAME, name);
        let mut create = false;
        if !file.is_null() {
            let name = model_file_name(e, this);
            create = engine_core::typed_call!(
                crate::nimain::FAMILY,
                0x00c3_a8a0,
                crate::nimain::bs_stream::load(
                    e,
                    crate::word_as(stream),
                    crate::word_as(name),
                    crate::word_as(file)
                )
            ) != 0;
        }
        if create
            || engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0043_cf90,
                crate::cell_refs::lifecycle::modelloader_test_test_flag_bit_10(
                    e,
                    crate::word_as(this)
                )
            )
        {
            let block = engine_core::typed_call!(
                crate::crt::FAMILY,
                0x0040_1000,
                crate::crt::crt_a::operator_new(e, 0x10u32)
            )
            .addr();
            let mut model = 0;
            if block != 0 {
                let force = engine_core::typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0043_cfb0,
                    crate::cell_refs::lifecycle::modelloader_test_test_flag_bit_20(
                        e,
                        crate::word_as(this)
                    )
                );
                let prepare = engine_core::typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0043_cf40,
                    crate::cell_refs::lifecycle::modelloader_test_test_flag_bit_1(
                        e,
                        crate::word_as(this)
                    )
                );
                let name = model_file_name(e, this);
                model = e
                    .call(
                        0x0043_aaf0,
                        &engine_core::args![
                            Ptr::<()>::new(block),
                            name,
                            stream,
                            prepare as u8,
                            force as u8
                        ],
                    )
                    .ptr::<()>()
                    .addr();
            }
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0044_aed0,
                crate::cell_refs::methods::ni_pointer_model_assign(
                    e,
                    crate::word_as(slot),
                    crate::word_as(model)
                )
            );
        } else {
            let verb = if file.is_null() { FIND_WORD } else { LOAD_WORD };
            let name = model_file_name(e, this);
            e.call(LOG_MESSAGE, &args![MODEL_ERROR_MESSAGE, verb, name]);
        }
        e.set_global(LOADING_FILE_NAME, 0u32);
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_d090,
            crate::cell_refs::operations::bs_stream_destructor(
                e,
                crate::word_as(stream.cast::<()>())
            )
        );
    });
}

pub(crate) fn queued_texture_run_in_context(e: &mut Engine, this: Ptr<QueuedTexture>) {
    let slot = texture_pointer(this);
    if queued_file_entry(e, this) != 0 {
        let file_entry = queued_file_entry(e, this);
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_c4c0,
            crate::cell_refs::operations::bs_texture_palette_get_texture(
                e,
                crate::word_as(file_entry),
                crate::word_as(slot)
            )
        );
    } else if queued_file_name(e, this) != 0 {
        let name = queued_file_name(e, this);
        engine_core::typed_call!(
            crate::render::FAMILY,
            0x00a6_1b90,
            crate::render::texture_palette::get_texture_by_path(
                e,
                crate::word_as(name),
                crate::word_as(slot)
            )
        );
    }

    if !ni_pointer_get(e, slot).is_null() {
        engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0043_e480, crate::cell_refs::methods::modelloader_call_member_set_flag_bit_1_2(e, crate::word_as(this), 1u8); words this, 1u32);
        let texture = ni_pointer_get(e, slot);
        let state = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_c430,
            crate::cell_refs::methods::modelloader_query_texture_get_surface(
                e,
                crate::word_as(texture)
            )
        );
        if state == 3
            && !engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0043_c3d0,
                crate::cell_refs::lifecycle::modelloader_test_test_flag_bit_2(
                    e,
                    crate::word_as(this)
                )
            )
        {
            let texture = ni_pointer_get(e, slot);
            e.vcall(texture.addr(), 0x8c, &args![]);
        }
        return;
    }

    let file: Ptr = Ptr::new(engine_core::typed_call!(
        crate::lockfree::FAMILY,
        0x00c3_cff0,
        crate::lockfree::queued_files::open(e, crate::word_as(this), 1u32, 2u32)
    ));
    if !file.is_null() {
        let name = e.vcall(file.addr(), 0x18, &args![]).u32();
        let saved = {
            let parameters = args![];
            e.inline_helper().call(0x0043_c410, &parameters).u32()
        };
        if engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_c3d0,
            crate::cell_refs::lifecycle::modelloader_test_test_flag_bit_2(e, crate::word_as(this))
        ) {
            {
                let parameters = args![1];
                e.inline_helper().call(0x0043_c3f0, &parameters);
            };
        }
        if (engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00ec_7750,
            crate::crt::unplaced_b_g5::strstr(
                e,
                crate::word_as(name),
                crate::word_as(ENVIRONMENT_MAP_SUFFIX)
            )
        ))
        .addr()
            != 0
        {
            let setting = engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0043_c4b0,
                crate::cell_refs::fields::model_loader_renderer(e)
            );

            e.with_stack(4, |e, local| {
                let fixed_name = engine_core::typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0043_8170,
                    crate::cell_refs::methods::fixed_string_construct(
                        e,
                        crate::word_as(local),
                        crate::word_as(name)
                    )
                )
                .addr();
                let texture = engine_core::typed_call!(crate::nimain::FAMILY, 0x00a6_1040, crate::nimain::source_cube_map::create_from_file_extra(e, crate::word_as(fixed_name), crate::word_as(file), crate::word_as(setting), crate::word_as(TEXTURE_FORMAT_PREFERENCES)); registers fixed_name, file, setting, TEXTURE_FORMAT_PREFERENCES)
                    .u32();
                engine_core::typed_call!(
                    crate::scene::FAMILY,
                    0x0066_b0d0,
                    crate::scene::helpers::pointer_assign(
                        e,
                        crate::word_as(slot),
                        crate::word_as(texture)
                    )
                );
                engine_core::typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0043_81b0,
                    crate::cell_refs::operations::fixed_string_destruct(e, crate::word_as(local))
                );
            });
        } else {
            let texture = e
                .call(
                    CREATE_TEXTURE_FROM_FILE,
                    &args![file, name, TEXTURE_FORMAT_PREFERENCES, 1u32],
                )
                .u32();
            engine_core::typed_call!(
                crate::scene::FAMILY,
                0x0066_b0d0,
                crate::scene::helpers::pointer_assign(
                    e,
                    crate::word_as(slot),
                    crate::word_as(texture)
                )
            );
        }
        {
            let parameters = args![saved];
            e.inline_helper().call(0x0043_c3f0, &parameters);
        };
    } else if queued_file_entry(e, this) != 0 {
        let file_entry = queued_file_entry(e, this);
        let size = typed_call!(
            crate::havok::FAMILY,
            0x0062_a100,
            crate::havok::arrays::word_capacity(e, crate::word_as(file_entry))
        );
        let file_entry = queued_file_entry(e, this);
        let offset = e.call(FILE_ENTRY_OFFSET, &args![file_entry]).u32();
        e.call(
            LOG_MESSAGE,
            &args![NO_FILE_FOR_TEXTURE_ENTRY_MESSAGE, offset, size],
        );
    } else if queued_file_name(e, this) != 0 {
        let name = queued_file_name(e, this);
        e.call(LOG_MESSAGE, &args![NO_FILE_FOR_TEXTURE_NAME_MESSAGE, name]);
    }
}

pub(crate) fn sequence_pointer(model: Ptr<KFModel>) -> Ptr {
    model.byte_add(KFModel::spSequence.off)
}

fn set_task_parent(e: &mut Engine, holder: Ptr, parent: Ptr) {
    let task = ni_pointer_value(e, holder);
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0044_3aa0,
        crate::cell_refs::operations::modelloader_call_member_task_pointer_assign(
            e,
            crate::word_as(Ptr::<()>::new(task)),
            crate::word_as(parent)
        )
    );
}

fn start_face_gen_pair(e: &mut Engine, first: Ptr, second: Ptr, parent: u32) {
    if parent == 0 {
        return;
    }
    let block = allocate_task_block(e);
    let task = if block != 0 {
        let second_value = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, second));
        let first_value = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, first));
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0044_2130,
            crate::cell_refs::operations::queued_file_load_construct_2(
                e,
                crate::word_as(block),
                crate::word_as(first_value),
                crate::word_as(second_value)
            )
        )
        .addr()
    } else {
        0
    };
    start_queued_task(e, task, parent, QUEUED_CACHED_RUN_SLOT);
}

fn start_queued_task(e: &mut Engine, task: u32, parent: u32, slot: u32) {
    e.with_stack(4, |e, pointer| {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0052_8cb0,
            crate::forms::fallout_shared::store_counted(
                e,
                crate::word_as(pointer),
                crate::word_as(task)
            )
        );
        let child = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, pointer));
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0044_3aa0,
            crate::cell_refs::operations::modelloader_call_member_task_pointer_assign(
                e,
                crate::word_as(child),
                crate::word_as(parent)
            )
        );
        let child = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, pointer));
        e.vcall(child, slot, &args![]);
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0044_cbf0,
            crate::cell_refs::queue::task_pointer_release(e, crate::word_as(pointer))
        );
    });
}

fn task_priority(e: &mut Engine, task: Ptr) -> u32 {
    typed_call!(crate::cell_refs::FAMILY, 0x0043_cc60, crate::cell_refs::model_requests::task_priority_byte(e, task.cast()); inline)
        as u32
}

fn texture_is_loaded_for_this_thread(e: &mut Engine, this: Ptr, texture: Ptr) -> bool {
    let task = ni_pointer_value(e, texture);
    let state = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_c430,
        crate::cell_refs::methods::modelloader_query_texture_get_surface(e, crate::word_as(task))
    );
    state == 3
        && !engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_c130,
            crate::cell_refs::reference_updates::modelloader_get_tls_queued_flag(
                e,
                crate::word_as(this)
            )
        ))
        .bool()
}

pub(crate) fn texture_pointer(texture: Ptr<QueuedTexture>) -> Ptr {
    texture.byte_add(QueuedTexture::spTexture.off)
}

fn with_prefixed_name<R>(
    e: &mut Engine,
    prefix: u32,
    item: u32,
    body: impl FnOnce(&mut Engine, u32) -> R,
) -> R {
    if prefix == 0 {
        return body(e, item);
    }
    e.with_stack(TASKS_PATH_BUFFER_SIZE, |e, buffer| {
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x0040_6d30,
            crate::crt::game_wrappers::strcpy_s(
                e,
                crate::word_as(buffer),
                crate::word_as(TASKS_PATH_BUFFER_SIZE),
                crate::word_as(prefix)
            )
        );
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x0040_6d50,
            crate::crt::game_wrappers::strcat_s(
                e,
                crate::word_as(buffer),
                crate::word_as(TASKS_PATH_BUFFER_SIZE),
                crate::word_as(item)
            )
        );
        body(e, buffer.addr())
    })
}

fn with_task_pointer<R>(e: &mut Engine, task: u32, body: impl FnOnce(&mut Engine, Ptr) -> R) -> R {
    e.with_stack(4, |e, holder| {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0052_8cb0,
            crate::forms::fallout_shared::store_counted(
                e,
                crate::word_as(holder),
                crate::word_as(task)
            )
        );
        let result = body(e, holder);
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0044_cbf0,
            crate::cell_refs::queue::task_pointer_release(e, crate::word_as(holder))
        );
        result
    })
}

// Typed from 0043ace0
pub fn model_init_model(
    e: &mut Engine,
    this: Ptr<Model>,
    name: u32,
    stream: Ptr,
    prepare: u8,
    force: u8,
) {
    e.set(this, Model::iRefCount, 0);
    e.set(this, Model::iManualRefCount, 0);
    let copy = super::components::component_copy_name(e, name);
    e.set(this, Model::pFilename, copy);

    if engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_b1e0,
        crate::cell_refs::methods::modelloader_address_of_offset(e, crate::word_as(stream))
    ) == 0
    {
        engine_core::typed_call!(
            crate::nimain::FAMILY,
            0x00c3_b370,
            crate::nimain::bs_stream::free_objects(e, crate::word_as(stream))
        );

        if !e
            .vcall(stream.addr(), 0x60, &args![MARKER_ERROR_NIF, 0u32])
            .bool()
        {
            e.set(this, Model::pFilename, 0);
            return;
        }
    }

    let object_3d = object_3d_pointer(this);
    let first: Ptr = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_b200,
        crate::cell_refs::components::modelloader_get_offset(e, crate::word_as(stream), 0u32)
    ))
    .ptr();
    let mut taken = false;

    if !first.is_null() && e.vcall(first.addr(), 0xc, &args![]).u32() != 0 {
        let name_slot: Ptr = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0041_3f40,
            crate::extra_data::records::plane_center(e, crate::word_as(first))
        ))
        .ptr();
        let node_name = engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0043_b1b0,
            crate::dispatch::forward::modelloader_forward(e, crate::word_as(name_slot))
        );
        if node_name != 0
            && typed_call!(
                crate::dispatch::FAMILY,
                0x00af_3bd0,
                crate::dispatch::runtime_objects::query_name_buffer(
                    e,
                    Ptr::new(node_name),
                    Ptr::new(BIP_PATTERN)
                )
            ) != 0
        {
            let wrapper = new_ni_node(e);
            engine_core::typed_call!(
                crate::scene::FAMILY,
                0x0066_b0d0,
                crate::scene::helpers::pointer_assign(
                    e,
                    crate::word_as(object_3d),
                    crate::word_as(wrapper)
                )
            );
            let root = ni_pointer_get(e, object_3d);

            e.vcall(root.addr(), 0xf8, &args![0u32, first]);
        } else {
            engine_core::typed_call!(
                crate::scene::FAMILY,
                0x0066_b0d0,
                crate::scene::helpers::pointer_assign(
                    e,
                    crate::word_as(object_3d),
                    crate::word_as(first)
                )
            );
        }
        taken = true;
    } else {
        let mut slot = 0u32;
        let mut index = 0u32;
        while index
            < engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0043_b1e0,
                crate::cell_refs::methods::modelloader_address_of_offset(e, crate::word_as(stream))
            )
        {
            let object: Ptr = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0043_b200,
                crate::cell_refs::components::modelloader_get_offset(
                    e,
                    crate::word_as(stream),
                    crate::word_as(index)
                )
            ))
            .ptr();
            if !object.is_null() {
                let takes = e.vcall(object.addr(), 0xc, &args![]).u32() != 0
                    || e.vcall(object.addr(), 0x18, &args![]).u32() != 0;
                if takes {
                    if ni_pointer_get(e, object_3d).is_null() {
                        let wrapper = new_ni_node(e);
                        engine_core::typed_call!(
                            crate::scene::FAMILY,
                            0x0066_b0d0,
                            crate::scene::helpers::pointer_assign(
                                e,
                                crate::word_as(object_3d),
                                crate::word_as(wrapper)
                            )
                        );
                    }
                    let root = ni_pointer_get(e, object_3d);
                    e.vcall(root.addr(), 0xf8, &args![slot, object]);
                    slot += 1;
                    taken = true;
                }
            }
            index += 1;
        }
    }
    if !taken {
        return;
    }

    let root = ni_pointer_get(e, object_3d);
    engine_core::typed_call!(crate::forms::FAMILY, 0x004b_5d10, crate::forms::impact_records::remove_editor_markers(e, crate::word_as(root)); registers root);

    if e.global::<u8>(GUN_WOBBLE_FLAG) != 0 {
        let root = ni_pointer_get(e, object_3d);
        let child = typed_call!(crate::dispatch::FAMILY,0x0043_b230,crate::dispatch::scene::first_controller(e,root.cast()); inline);
        let cast = engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0065_3270,
            crate::dispatch::scene::cast_if(
                e,
                crate::word_as(RTTI_CONTROLLER_MANAGER),
                crate::word_as(child)
            )
        );
        if cast != 0 {
            let target: Ptr = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0053_7bd0,
                crate::cell_refs::tesland::fn_00537bd0(e, cast)
            ))
            .ptr();
            if !target.is_null() {
                let root = ni_pointer_get(e, object_3d);
                let name_slot: Ptr = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                    crate::extra_data::FAMILY,
                    0x0041_3f40,
                    crate::extra_data::records::plane_center(e, crate::word_as(root))
                ))
                .ptr();
                if engine_core::typed_call!(
                    crate::dispatch::FAMILY,
                    0x0043_b1b0,
                    crate::dispatch::forward::modelloader_forward(e, crate::word_as(name_slot))
                ) != 0
                {
                    let root = ni_pointer_get(e, object_3d);
                    let name_slot = engine_core::typed_call!(
                        crate::extra_data::FAMILY,
                        0x0041_3f40,
                        crate::extra_data::records::plane_center(e, crate::word_as(root))
                    );
                    e.vcall(target.addr(), 0x90, &args![name_slot, 0u32]);
                }
            }
        }
    }

    let mut stripped = false;
    engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0043_b2b0, crate::cell_refs::methods::message_handler_inc_disable_warning_count(e, crate::word_as(1u8)); words 1u8);
    let property_type = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_b290,
        crate::cell_refs::fields::modelloader_return_constant_1(e)
    );
    let root = ni_pointer_get(e, object_3d);
    let property: Ptr = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x00a5_9d30,
        crate::cell_refs::scenegraph::get_property(
            e,
            crate::word_as(root),
            crate::word_as(property_type)
        )
    ))
    .ptr();
    if !property.is_null() {
        let shared: Ptr = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_b2a0,
            crate::cell_refs::operations::modelloader_read_global_shared_property_first(e)
        ))
        .ptr();
        if engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_b260,
            crate::cell_refs::methods::modelloader_get_offset(
                e,
                crate::word_as(property),
                crate::word_as(shared)
            )
        ) {
            let property_type = engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0043_b290,
                crate::cell_refs::fields::modelloader_return_constant_1(e)
            );
            let root = ni_pointer_get(e, object_3d);
            engine_core::typed_call!(crate::nimain::FAMILY, 0x00a5_b230, crate::nimain::av_object::remove_property_discard(e, crate::word_as(root), crate::word_as(property_type)); registers root, property_type);
            stripped = true;
        }
    }
    let property_type = engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0070_2440,
        crate::interface::interface_cpp::fn_00702440(e)
    );
    let root = ni_pointer_get(e, object_3d);
    let property: Ptr = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x00a5_9d30,
        crate::cell_refs::scenegraph::get_property(
            e,
            crate::word_as(root),
            crate::word_as(property_type)
        )
    ))
    .ptr();
    if !property.is_null() {
        let shared: Ptr = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_b250,
            crate::cell_refs::operations::modelloader_read_global_shared_property_second(e)
        ))
        .ptr();
        if engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_b260,
            crate::cell_refs::methods::modelloader_get_offset(
                e,
                crate::word_as(property),
                crate::word_as(shared)
            )
        ) {
            let property_type = engine_core::typed_call!(
                crate::interface::FAMILY,
                0x0070_2440,
                crate::interface::interface_cpp::fn_00702440(e)
            );
            let root = ni_pointer_get(e, object_3d);
            engine_core::typed_call!(crate::nimain::FAMILY, 0x00a5_b230, crate::nimain::av_object::remove_property_discard(e, crate::word_as(root), crate::word_as(property_type)); registers root, property_type);
            stripped = true;
        }
    }
    if stripped {
        if e.mem.i8(stream.addr() + 8) != 0 {
            e.call(
                LOG_MESSAGE,
                &args![REEXPORT_WITH_FILE_MESSAGE, stream.addr() + 8, name],
            );
        } else {
            e.call(LOG_MESSAGE, &args![REEXPORT_MESSAGE, name]);
        }
    }
    engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0043_b2b0, crate::cell_refs::methods::message_handler_inc_disable_warning_count(e, crate::word_as(0u8)); words 0u8);

    if prepare == 0 {
        return;
    }
    let mut has_morpher = 0u32;
    if force != 0 {
        has_morpher = 1;
    } else {
        let root = ni_pointer_get(e, object_3d);
        if engine_core::typed_call!(crate::forms::FAMILY, 0x004b_5bf0, crate::forms::impact_records::has_morpher_controller(e, crate::word_as(root)); registers root).bool() {
            has_morpher = 1;
        }
    }
    let root = ni_pointer_get(e, object_3d);
    engine_core::typed_call!(crate::shader::FAMILY, 0x00b5_7e30, crate::shader::manager::prepare_object(e, crate::word_as(root), crate::word_as(force as u32), crate::word_as(has_morpher)); words root, force as u32, has_morpher);
}

// Typed from 0043b7e0
pub fn finish_keyframe_model(e: &mut Engine, this: Ptr<KFModel>, name: u32) {
    let sequence_slot = sequence_pointer(this);
    if ni_pointer_get(e, sequence_slot).is_null() {
        return;
    }
    let sequence = ni_pointer_get(e, sequence_slot);
    let name_slot: Ptr = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0041_3f40,
        crate::extra_data::records::plane_center(e, crate::word_as(sequence))
    ))
    .ptr();
    let sequence_name = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0043_b1b0,
        crate::dispatch::forward::modelloader_forward(e, crate::word_as(name_slot))
    );
    if sequence_name != 0 {
        let underscore: Ptr = e
            .call(0x0043_b9d0, &engine_core::args![sequence_name, 0x5fi32])
            .ptr();
        if !underscore.is_null() {
            let prefix_length = underscore.addr().wrapping_sub(sequence_name);

            e.with_stack(0x10c, |e, buffer| {
                engine_core::typed_call!(
                    crate::crt::FAMILY,
                    0x0040_1460,
                    crate::crt::mem::memcpy_wrapper(
                        e,
                        crate::word_as(buffer),
                        crate::word_as(sequence_name),
                        crate::word_as(prefix_length)
                    )
                );
                e.mem.set_u8(buffer.addr().wrapping_add(prefix_length), 0);
                e.with_stack(4, |e, temporary| {
                    let prefix: Ptr<NiFixedString> =
                        engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                            crate::cell_refs::FAMILY,
                            0x0043_8170,
                            crate::cell_refs::methods::fixed_string_construct(
                                e,
                                crate::word_as(temporary),
                                crate::word_as(buffer)
                            )
                        ))
                        .ptr();
                    let sequence = ni_pointer_get(e, sequence_slot);
                    engine_core::typed_call!(
                        crate::cell_refs::FAMILY,
                        0x0043_b9f0,
                        crate::cell_refs::operations::ni_fixed_string_query_offset(
                            e,
                            crate::word_as(sequence),
                            crate::word_as(prefix)
                        )
                    );
                    engine_core::typed_call!(
                        crate::cell_refs::FAMILY,
                        0x0043_81b0,
                        crate::cell_refs::operations::fixed_string_destruct(
                            e,
                            crate::word_as(temporary)
                        )
                    );
                });
            });
        }
    }

    let sequence = ni_pointer_get(e, sequence_slot);
    let group: Ptr = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x005f_3a20,
        crate::cell_refs::anim_group::fn_005f3a20(
            e,
            crate::word_as(sequence),
            crate::word_as(name)
        )
    ))
    .ptr();
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(
            e,
            crate::word_as(anim_group_pointer(this)),
            crate::word_as(group)
        )
    );
    let sequence = ni_pointer_get(e, sequence_slot);
    if typed_call!(crate::draw_f::FAMILY,0x0043_b300,crate::draw_f::helpers::is_kind_of(e,RTTI_ANIM_GROUP_SEQUENCE,sequence); inline)
    {
        let group = ni_pointer_get(e, anim_group_pointer(this));

        let sequence: Ptr = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::ai_queries::FAMILY,
            0x007f_a950,
            crate::ai_queries::queries::held_package(e, crate::word_as(this))
        ))
        .ptr();
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0043_baa0,
            crate::dispatch::forward::ni_pointer_forward_to_member_ni_pointer_assign(
                e,
                crate::word_as(sequence),
                crate::word_as(group)
            )
        );
    }

    e.with_stack(4, |e, temporary| {
        let full_name: Ptr<NiFixedString> =
            engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0043_8170,
                crate::cell_refs::methods::fixed_string_construct(
                    e,
                    crate::word_as(temporary),
                    crate::word_as(name)
                )
            ))
            .ptr();
        let sequence = ni_pointer_get(e, sequence_slot);
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_b9f0,
            crate::cell_refs::operations::ni_fixed_string_query_offset(
                e,
                crate::word_as(sequence),
                crate::word_as(full_name)
            )
        );
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_81b0,
            crate::cell_refs::operations::fixed_string_destruct(e, crate::word_as(temporary))
        );
    });
}

// Typed from 0043c150
pub fn queued_texture_run(e: &mut Engine, this: Ptr<QueuedTexture>) {
    let context = e.get(this, QueuedTexture::eContext);

    e.with_stack(4, |e, guard| {
        engine_core::typed_call!(crate::scene::FAMILY, 0x0040_4eb0, crate::scene::helpers::scope_enter(e, crate::word_as(guard), crate::word_as(context), 1u8, crate::word_as(MODEL_LOADER_SOURCE), crate::word_as(RUN_SOURCE_LINE)); words guard, context, 1u32, MODEL_LOADER_SOURCE, RUN_SOURCE_LINE);
        queued_texture_run_in_context(e, this);
        engine_core::typed_call!(crate::scene::FAMILY, 0x0040_4ee0, crate::scene::helpers::scope_leave(e, crate::word_as(guard)));
    });
}

// Typed from 0043c530
pub fn palette_bucket(_e: &mut Engine, key: u32) -> u32 {
    (key >> 4) % 0x3e9
}

// Typed from 0043cb50
pub fn queued_model_queue_me_ov2(e: &mut Engine, this: Ptr<QueuedModel>, block: u32) {
    if block != 0 {
        let count = engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0093_73f0,
            crate::ai::movement::byte_at_0(e, crate::word_as(block))
        ) as u32;
        if count != 0 {
            let textures = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, block));
            for index in 0..count {
                let texture = e.mem.u32(textures + index * 4);
                if texture != 0 {
                    let key = typed_call!(crate::cell_refs::FAMILY, 0x0043_cc60, crate::cell_refs::model_requests::task_priority_byte(e, this.cast()); inline);
                    let owner = e.global::<u32>(FILE_MAP_OWNER);
                    engine_core::typed_call!(
                        crate::cell_refs::FAMILY,
                        0x0044_3af0,
                        crate::cell_refs::model_requests::model_loader_queue_texture_ov2(
                            e,
                            crate::word_as(owner),
                            crate::word_as(texture),
                            crate::word_as(key as u32),
                            crate::word_as(this)
                        )
                    );
                }
            }
        }
    }
    let tes_model = e.get(this, QueuedModel::pTESModel);
    if !tes_model.is_null() {
        let list = e.vcall(tes_model.addr(), 0x1c, &args![]).u32();
        if list != 0 {
            let mut node = engine_core::typed_call!(
                crate::scripts::FAMILY,
                0x0050_0940,
                crate::scripts::run::plus_18(e, crate::word_as(list))
            );
            while node != 0 {
                let item_slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
                let texture_set = e.mem.u32(item_slot);
                if texture_set != 0 && e.mem.u32(texture_set) != 0 {
                    let key = typed_call!(crate::cell_refs::FAMILY, 0x0043_cc60, crate::cell_refs::model_requests::task_priority_byte(e, this.cast()); inline);
                    let target = e.mem.u32(texture_set);
                    engine_core::typed_call!(
                        crate::forms::FAMILY,
                        0x0059_30e0,
                        crate::forms::actor_forms::bgs_texture_set_queue_texture_set(
                            e,
                            crate::word_as(target),
                            crate::word_as(key as u32),
                            crate::word_as(this),
                            crate::word_as(0u32)
                        )
                    );
                }
                node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
            }
        }
    }
    engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0043_ccc0, crate::cell_refs::operations::modelloader_invoke_set_flag_bit_4_2(e, crate::word_as(this), crate::word_as(1u8)); words this, 1u8);
    e.vcall(this.addr(), 0x28, &args![]);
}

// Typed from 0043cc60
pub fn task_priority_byte(e: &mut Engine, this: Ptr<IOTask>) -> u8 {
    typed_call!(crate::cell_refs::FAMILY, 0x0043_cc80, crate::cell_refs::model_requests::task_key(e, this); inline)
        .to_le_bytes()[0]
}

// Typed from 0043cc80
pub fn task_key(e: &mut Engine, this: Ptr<IOTask>) -> u64 {
    typed_call!(crate::cell_refs::FAMILY, 0x0043_cca0, crate::cell_refs::model_requests::shifted_task_key(e, this.byte_add(IOTask::Key.off)); inline)
}

// Typed from 0043cca0
pub fn shifted_task_key(e: &mut Engine, value: Ptr) -> u64 {
    ((e.mem.u64(value.addr()) as i64) >> 16) as u64
}

// Typed from 0043ccf0
pub fn queued_model_run(e: &mut Engine, this: Ptr<QueuedModel>) {
    let context = e.get(this, QueuedModel::eContext);

    e.with_stack(4, |e, guard| {
        engine_core::typed_call!(crate::scene::FAMILY, 0x0040_4eb0, crate::scene::helpers::scope_enter(e, crate::word_as(guard), crate::word_as(context), 1u8, crate::word_as(MODEL_LOADER_SOURCE), crate::word_as(MODEL_RUN_SOURCE_LINE)); words guard, context, 1u32, MODEL_LOADER_SOURCE, MODEL_RUN_SOURCE_LINE);
        queued_model_run_in_context(e, this);
        engine_core::typed_call!(crate::scene::FAMILY, 0x0040_4ee0, crate::scene::helpers::scope_leave(e, crate::word_as(guard)));
    });
}

// Typed from 0043d180
pub fn queued_model_finish(e: &mut Engine, this: Ptr<QueuedModel>) {
    let context = e.get(this, QueuedModel::eContext);

    e.with_stack(4, |e, guard| {
        engine_core::typed_call!(crate::scene::FAMILY, 0x0040_4eb0, crate::scene::helpers::scope_enter(e, crate::word_as(guard), crate::word_as(context), 1u8, crate::word_as(MODEL_LOADER_SOURCE), crate::word_as(MODEL_FINISH_SOURCE_LINE)); words guard, context, 1u32, MODEL_LOADER_SOURCE, MODEL_FINISH_SOURCE_LINE);
        queued_model_finish_in_context(e, this);
        engine_core::typed_call!(crate::scene::FAMILY, 0x0040_4ee0, crate::scene::helpers::scope_leave(e, crate::word_as(guard)));
    });
}

// Typed from 0043d6b0
pub fn queue_post_process(e: &mut Engine, this: Ptr, task: Ptr<IOTask>) {
    e.with_stack(4, |e, holder| {
        engine_core::typed_call!(crate::forms::FAMILY, 0x0052_8cb0, crate::forms::fallout_shared::store_counted(e, crate::word_as(holder), crate::word_as(task)));
        let priority = typed_call!(crate::cell_refs::FAMILY, 0x0043_cc80, crate::cell_refs::model_requests::task_key(e, task); inline).to_le_bytes()[0];

        let queues = e.mem.u32(this.addr() + 0x64);
        engine_core::typed_call!(crate::lockfree::FAMILY, 0x0044_9210, crate::lockfree::queue::push_at(e, crate::word_as(queues), priority as u32, crate::word_as(holder)));
        engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0044_cbf0, crate::cell_refs::queue::task_pointer_release(e, crate::word_as(holder)));
    });
}

// Typed from 0043d750
pub fn queued_tree_billboard_create_billboard(e: &mut Engine, this: Ptr<QueuedTreeBillboard>) {
    let data: Ptr<TreeBillboardData> = e.get(this, QueuedTreeBillboard::pBillboardData).cast();
    let tree = e.get(data, TreeBillboardData::pTree);
    let node = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0051_cba0,
        crate::forms::distant_trees::build_distant_tree(e, tree, 1u8)
    );
    if node == 0 {
        return;
    }

    e.with_stack(12, |e, record| {
        engine_core::typed_call!(
            crate::shader::FAMILY,
            0x00b5_7e70,
            crate::shader::distant::init_list(e, record)
        );
        let tree = e.get(data, TreeBillboardData::pTree);
        let count = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, tree));
        e.mem.set_u32(record.addr() + 8, count);
        e.mem.set_u32(record.addr() + 4, node);
        e.mem.set_u32(record.addr(), 0);
        let size = e.get(data, TreeBillboardData::iArraySize) & 0xffff;
        let chunk = e.get(data, TreeBillboardData::iCellChunk);
        let key = e.get(data, TreeBillboardData::iCellKey);
        let instanced = e.get(data, TreeBillboardData::pInstancedNode);
        let locations = e.get(data, TreeBillboardData::pLocArray);
        let colors = e.get(data, TreeBillboardData::pColorArray);
        engine_core::typed_call!(
            crate::shader::FAMILY,
            0x00b5_9ae0,
            crate::shader::projection::append(
                e,
                crate::word_as(chunk),
                crate::word_as(key),
                crate::word_as(instanced),
                crate::word_as(record),
                crate::word_as(locations),
                crate::word_as(colors),
                crate::word_as(size)
            )
        );
        let node = e.mem.u32(record.addr() + 4);
        if node != 0 {
            e.vcall(node, 0, &args![1u32]);
        }
    });
}

// Typed from 0043db70
pub fn io_task_generate_key(e: &mut Engine, this: Ptr<IOTask>) {
    let first = e
        .call(0x0043_dc10, &engine_core::args![this.cast::<()>()])
        .u32()
        & 0xffff;
    let priority = typed_call!(crate::cell_refs::FAMILY, 0x0043_cc80, crate::cell_refs::model_requests::task_key(e, this); inline)
        .to_le_bytes()[0];
    let second = e
        .call(0x0043_dc30, &engine_core::args![this.cast::<()>()])
        .u32();
    typed_call!(crate::cell_refs::FAMILY, 0x0043_dbb0, crate::cell_refs::model_requests::pack_task_key(e, this, 3, second, priority, first as u16); inline);
}

// Typed from 0043dbb0
pub fn pack_task_key(
    e: &mut Engine,
    this: Ptr<IOTask>,
    kind: i8,
    counter: u32,
    priority: u8,
    low: u16,
) {
    let key = ((kind as i64 as u64) << 56)
        | ((counter as u64) << 24)
        | ((priority as u64) << 16)
        | low as u64;
    e.set(this, IOTask::Key, key);
}

// Typed from 0043dc70
pub fn queued_magic_item_queue_me(e: &mut Engine, this: Ptr<QueuedMagicItem>) {
    let task: Ptr = this.cast();
    let mut queued_model = false;
    let effect = e.get(this, QueuedMagicItem::pEffectSetting);

    let effect_model = effect.addr().wrapping_add(0x18);
    if engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0048_cee0,
        crate::forms::component_parts::string_part_length(e, crate::word_as(effect_model))
    ) != 0
        && !engine_core::typed_call!(
            crate::magic::FAMILY,
            0x0040_8a20,
            crate::magic::effect_setting::is_effect_queued(e, crate::word_as(effect))
        )
    {
        let model = if effect.is_null() { 0 } else { effect_model };
        queue_model(e, model, task, 0);
        queued_model = true;
    }
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_8970,
        crate::magic::effect_setting::queue_effect(e, crate::word_as(effect))
    );

    let magic_item = e.get(this, QueuedMagicItem::pMagicItem);

    let mut list = if magic_item.is_null() {
        0
    } else {
        magic_item.addr() + 0xc
    };
    if !typed_call!(
        leaf::FAMILY,
        0x0082_56d0,
        leaf::both_words_zero(e, list.wrapping_add(4))
    ) {
        while list != 0 {
            let node = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, list + 4));
            let item = e.mem.u32(node);
            let setting = engine_core::typed_call!(
                crate::scene::FAMILY,
                0x0082_5c00,
                crate::scene::frame::word_at_14(e, crate::word_as(item))
            );
            if engine_core::typed_call!(
                crate::magic::FAMILY,
                0x0040_64b0,
                crate::magic::effect_item_list::archetype_flagged(e, crate::word_as(setting))
            ) && (!queued_model
                || !engine_core::typed_call!(
                    crate::magic::FAMILY,
                    0x0040_88a0,
                    crate::magic::effect_setting::is_associated_item_queued(
                        e,
                        crate::word_as(setting)
                    )
                ))
            {
                queue_associated_item(e, task, setting);
                if !engine_core::typed_call!(
                    crate::magic::FAMILY,
                    0x0040_8880,
                    crate::magic::effect_setting::is_associated_item_loaded(
                        e,
                        crate::word_as(setting)
                    )
                ) && !engine_core::typed_call!(
                    crate::magic::FAMILY,
                    0x0040_88a0,
                    crate::magic::effect_setting::is_associated_item_queued(
                        e,
                        crate::word_as(setting)
                    )
                ) && engine_core::typed_call!(
                    crate::dispatch::FAMILY,
                    0x0040_3e60,
                    crate::dispatch::forward::effectitem_forward(
                        e,
                        crate::word_as(setting),
                        0x40000u32
                    )
                ) {
                    engine_core::typed_call!(
                        crate::magic::FAMILY,
                        0x0040_ab50,
                        crate::magic::lifecycle::magicitem_initialize_globals_preloaded_count(e)
                    );
                }
                engine_core::typed_call!(
                    crate::magic::FAMILY,
                    0x0040_8790,
                    crate::magic::effect_setting::queue_associated_item(e, crate::word_as(setting))
                );
            }
            let next = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, list + 4));
            list = if next == 0 { 0 } else { next - 4 };
        }
    }
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0044_9150,
        crate::cell_refs::loader_members::task_set_state_5(e, crate::word_as(this))
    );
    e.vcall(this.addr(), 0x28, &args![]);
}

// Typed from 0043e2a0
pub fn queued_kf_run(e: &mut Engine, this: Ptr<QueuedKF>) {
    e.with_stack(4, |e, guard| {
        engine_core::typed_call!(crate::scene::FAMILY, 0x0040_4eb0, crate::scene::helpers::scope_enter(e, crate::word_as(guard), crate::word_as(KF_CONTEXT), 1u8, crate::word_as(MODEL_LOADER_SOURCE), crate::word_as(KF_RUN_SOURCE_LINE)); words guard, KF_CONTEXT, 1u32, MODEL_LOADER_SOURCE, KF_RUN_SOURCE_LINE);
        queued_kf_run_in_context(e, this);
        engine_core::typed_call!(crate::scene::FAMILY, 0x0040_4ee0, crate::scene::helpers::scope_leave(e, crate::word_as(guard)));
    });
}

// Typed from 0043f120
pub fn queued_helmet_queue_me(e: &mut Engine, this: Ptr<QueuedHelmet>) {
    for index in 0..HELMET_SLOT_COUNT {
        let biped = e.get(this, QueuedHelmet::pBipedAnim);
        if engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_e8a0,
            crate::cell_refs::components::bipedanim_test_p_part(
                e,
                crate::word_as(biped),
                crate::word_as(index)
            )
        ) {
            let biped = e.get(this, QueuedHelmet::pBipedAnim);
            let entry = typed_call!(crate::cell_refs::FAMILY, 0x0043_f220, crate::cell_refs::model_requests::biped_slot(e, biped, index); inline);

            let model_data = e.mem.u32(entry.addr() + 4);
            let loader = e.global::<u32>(FILE_MAP_OWNER);
            let key = typed_call!(crate::cell_refs::FAMILY, 0x0043_cc60, crate::cell_refs::model_requests::task_priority_byte(e, this.cast()); inline)
                as u32;
            engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0044_3dc0, crate::cell_refs::model_requests::queue_form_model(e, crate::word_as(loader), crate::word_as(model_data), crate::word_as(helmet_slot(this, HELMET_MODELS_OFFSET, index)), crate::word_as(key), crate::word_as(this), 3u32, 1u8, 1u8, 1u8, 0.0f32); words loader, model_data, helmet_slot(this, HELMET_MODELS_OFFSET, index), key, this, 3u32, 1u32, 1u32, 1u32, 0.0f32);
            let key = typed_call!(crate::cell_refs::FAMILY, 0x0043_cc60, crate::cell_refs::model_requests::task_priority_byte(e, this.cast()); inline)
                as u32;
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0044_7bf0,
                crate::cell_refs::model_requests::model_loader_queue_egm_file(
                    e,
                    crate::word_as(loader),
                    crate::word_as(model_data),
                    crate::word_as(key),
                    crate::word_as(this),
                    0xffff_ffffu32
                )
            );
        }
    }
    engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0043_f1f0, crate::cell_refs::operations::modelloader_invoke_set_flag_bit_1(e, crate::word_as(this), crate::word_as(1u8)); words this, 1u8);
    e.vcall(this.addr(), 0x28, &args![]);
}

// Typed from 0043f220
pub fn biped_slot(_e: &mut Engine, this: Ptr, index: u32) -> Ptr {
    this.byte_add(0x2c + (index << 4))
}

// Typed from 0043f240
pub fn queued_helmet_run(e: &mut Engine, this: Ptr<QueuedHelmet>) {
    for index in 0..HELMET_SLOT_COUNT {
        let biped = e.get(this, QueuedHelmet::pBipedAnim);
        if engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_e8a0,
            crate::cell_refs::components::bipedanim_test_p_part(
                e,
                crate::word_as(biped),
                crate::word_as(index)
            )
        ) && !engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0044_9130,
            crate::cell_refs::loader_members::task_state_is_6(e, crate::word_as(this))
        ) {
            let biped = e.get(this, QueuedHelmet::pBipedAnim);
            let model = e
                .call(BIPED_ANIM_LOAD_FACE_GEN_MODEL, &args![biped, index])
                .u32();
            engine_core::typed_call!(
                crate::scene::FAMILY,
                0x0066_b0d0,
                crate::scene::helpers::pointer_assign(
                    e,
                    crate::word_as(helmet_slot(this, HELMET_FACE_GEN_MODELS_OFFSET, index)),
                    crate::word_as(model)
                )
            );
        }
    }
}

// Typed from 0043f2f0
pub fn queued_helmet_check_finished(e: &mut Engine, this: Ptr<QueuedHelmet>) {
    if !engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_fab0,
        crate::cell_refs::lifecycle::modelloader_test_test_flag_bit_1_3(e, crate::word_as(this))
    ) {
        engine_core::typed_call!(
            crate::lockfree::FAMILY,
            0x00c3_c930,
            crate::lockfree::queued_files::check_finished(e, crate::word_as(this))
        );
        return;
    }
    if engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_caa0,
        crate::cell_refs::methods::modelloader_test_finished_count_getter(
            e,
            crate::word_as(this.cast::<()>())
        )
    ) && engine_core::typed_call!(
        crate::pathing::FAMILY,
        0x0069_b080,
        crate::pathing::vertex_map::map_is_empty(e, crate::word_as(this))
    ) {
        let queue = e.global::<u32>(TASK_QUEUE);
        e.vcall(queue, 0x48, &args![this]);
        return;
    }
    e.with_stack(HELMET_FRAME_SIZE, |e, frame| {
        let guard = frame;
        engine_core::typed_call!(crate::scene::FAMILY, 0x0040_4eb0, crate::scene::helpers::scope_enter(e, crate::word_as(guard), crate::word_as(HELMET_CONTEXT), 1u8, crate::word_as(MODEL_LOADER_SOURCE), crate::word_as(HELMET_CHECK_FINISHED_SOURCE_LINE)); words guard, HELMET_CONTEXT, 1u32, MODEL_LOADER_SOURCE, HELMET_CHECK_FINISHED_SOURCE_LINE);
        let spare_pointer = frame.byte_add(HELMET_FRAME_SPARE_POINTER);
        engine_core::typed_call!(crate::animation::FAMILY, 0x0063_3c90, crate::animation::queued::pointer_init(e, crate::word_as(spare_pointer), engine_core::Ptr::new(0)));
        let player = e.global::<u32>(PLAYER_CHARACTER);
        if engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0044_9110, crate::cell_refs::loader_members::task_state_at_least_4(e, crate::word_as(this)))
            && engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0043_caa0, crate::cell_refs::methods::modelloader_test_finished_count_getter(e, crate::word_as(this.cast::<()>())))
            && !engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0044_9130, crate::cell_refs::loader_members::task_state_is_6(e, crate::word_as(this)))
            && e.get(this, QueuedHelmet::pRef).addr() != player
        {
            for index in 0..HELMET_SLOT_COUNT {
                helmet_clone_slot(e, this, frame, index);
            }
        }
        engine_core::typed_call!(crate::lockfree::FAMILY,0x00c3_c930,crate::lockfree::queued_files::check_finished(e,crate::word_as(this)));
        engine_core::typed_call!(crate::dispatch::FAMILY, 0x0045_cec0, crate::dispatch::refs::release_held(e, crate::word_as(spare_pointer)));
        engine_core::typed_call!(crate::scene::FAMILY, 0x0040_4ee0, crate::scene::helpers::scope_leave(e, crate::word_as(guard)));
    });
}

// Typed from 0043f850
pub fn ni_matrix3_make_y_rotation(e: &mut Engine, this: Ptr, angle: f32) {
    let (sin, cos) = e.with_stack(8, |e, out| {
        engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0041_69a0,
            crate::extra_data::records::sincos(
                e,
                crate::word_as(angle),
                crate::word_as(out),
                crate::word_as(out.byte_add(4))
            )
        );
        (e.mem.f32(out.addr()), e.mem.f32(out.addr() + 4))
    });
    let matrix = this.addr();
    e.mem.set_f32(matrix, cos);
    e.mem.set_f32(matrix + 4, 0.0);
    e.mem.set_f32(matrix + 8, -sin);
    e.mem.set_f32(matrix + 0xc, 0.0);
    e.mem.set_f32(matrix + 0x10, 1.0);
    e.mem.set_f32(matrix + 0x14, 0.0);
    e.mem.set_f32(matrix + 0x18, sin);
    e.mem.set_f32(matrix + 0x1c, 0.0);
    e.mem.set_f32(matrix + 0x20, cos);
}

// Typed from 0043fb80
pub fn queued_helmet_attach(e: &mut Engine, this: Ptr<QueuedHelmet>) {
    for index in 0..HELMET_SLOT_COUNT {
        let clone_slot = helmet_slot(this, HELMET_CLONED_NODES_OFFSET, index);
        if !ni_pointer_get(e, clone_slot).is_null() {
            let clone = ni_pointer_get(e, clone_slot);
            let face_model =
                ni_pointer_get(e, helmet_slot(this, HELMET_FACE_GEN_MODELS_OFFSET, index));
            let biped = e.get(this, QueuedHelmet::pBipedAnim);
            if helmet_slot_has_no_item(e, this, biped, face_model, clone, index) {
                continue;
            }
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x004a_eb20,
                crate::cell_refs::biped_anim::biped_anim_attach_helmet(
                    e,
                    crate::word_as(biped),
                    crate::word_as(face_model),
                    crate::word_as(clone),
                    crate::word_as(index)
                )
            );
        }
    }
    let reference = e.get(this, QueuedHelmet::pRef);
    let loader = e.global::<u32>(FILE_MAP_OWNER);
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_fb50,
        crate::cell_refs::methods::modelloader_set_offset_3(
            e,
            crate::word_as(Ptr::<()>::new(loader)),
            crate::word_as(reference)
        )
    );
}

// Typed from 0043fed0
pub fn queued_reference_queue_me(e: &mut Engine, this: Ptr<QueuedReference>) {
    let context = e.get(this, QueuedReference::eContext);
    in_context(e, context, QUEUE_ME_SOURCE_LINE, |e| {
        let job_reference = e.get(this, QueuedReference::pRef);
        if !job_reference.is_null()
            && engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0056_4e60,
                crate::forms::fallout_shared::flag_8000_or_related(
                    e,
                    crate::word_as(job_reference)
                )
            )
            && e.vcall(job_reference.addr(), 0x1d0, &args![]).u32() == 0
        {
            e.vcall(this.addr(), 0x30, &args![]);
        }
        let job_reference = e.get(this, QueuedReference::pRef);
        if !job_reference.is_null() {
            let extra = engine_core::typed_call!(
                crate::scripts::FAMILY,
                0x005d_43c0,
                crate::scripts::fields::tesscriptfunctions_member_address_at_44(
                    e,
                    crate::word_as(job_reference)
                )
            );
            let mut node = engine_core::typed_call!(
                crate::extra_data::FAMILY,
                0x0041_f050,
                crate::extra_data::links::decal_refs(e, crate::word_as(extra))
            );
            while node != 0
                && !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node))
            {
                let item_slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
                let item = e.mem.u32(item_slot);
                node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
                if e.mem.u32(item) != 0 {
                    let holder = e.mem.u32(item);
                    let form = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, holder));
                    if engine_core::typed_call!(crate::dispatch::FAMILY, 0x0040_1170, crate::dispatch::form_words::byte_at_4(e, crate::word_as(form)); registers form).u32() == 4 {
                        let holder = e.mem.u32(item);
                        let texture_set =
                            typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, holder));
                        let priority = u32::from(typed_call!(crate::cell_refs::FAMILY, 0x0043_cc80, crate::cell_refs::model_requests::task_key(e, this.cast()); inline).to_le_bytes()[0]);
                        engine_core::typed_call!(crate::forms::FAMILY, 0x0059_30e0, crate::forms::actor_forms::bgs_texture_set_queue_texture_set(e, crate::word_as(texture_set), crate::word_as(priority), crate::word_as(this), crate::word_as(0u32)));
                    }
                }
            }
        }
        e.vcall(this.addr(), 0x2c, &args![]);
        if engine_core::typed_call!(
            crate::pathing::FAMILY,
            0x0069_b080,
            crate::pathing::vertex_map::map_is_empty(e, crate::word_as(this))
        ) {
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0044_9150,
                crate::cell_refs::loader_members::task_set_state_5(e, crate::word_as(this))
            );
        }
        e.vcall(this.addr(), 0x28, &args![]);
    });
}

// Typed from 00440050
pub fn queued_reference_queue_models(e: &mut Engine, this: Ptr<QueuedReference>) {
    let context = e.get(this, QueuedReference::eContext);
    in_context(e, context, QUEUE_MODELS_SOURCE_LINE, |e| {
        let job_reference = e.get(this, QueuedReference::pRef);
        let form = typed_call!(
            leaf::FAMILY,
            0x007a_f430,
            leaf::word_at_20(e, job_reference)
        );
        let job_tes_model = engine_core::typed_call!(
            crate::refr_3d::FAMILY,
            0x0057_1630,
            crate::refr_3d::set_3d::tes_object_refr_get_tes_model(e, crate::word_as(job_reference))
        );
        if job_tes_model == 0 {
            return;
        }
        let name = e.vcall(job_tes_model, 0x14, &args![]).u32();
        if e.mem.i8(name) == 0 {
            return;
        }
        let job_reference = e.get(this, QueuedReference::pRef);
        let priority = task_priority(e, this.cast());
        let loader = e.global::<u32>(MODEL_LOADER);
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0044_4dc0,
            crate::cell_refs::reference_queries::ni_pointer_invoke_loader_get_tes_model(
                e,
                crate::word_as(loader),
                crate::word_as(form),
                crate::word_as(this.byte_add(QueuedReference::spQueuedModel.off)),
                crate::word_as(priority),
                crate::word_as(this),
                crate::word_as(job_reference)
            )
        );
        if ni_pointer_value(e, this.byte_add(QueuedReference::spQueuedModel.off)) == 0 {
            let name = e.vcall(job_tes_model, 0x14, &args![]).u32();
            let loader = e.global::<u32>(MODEL_LOADER);
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0044_72a0,
                crate::cell_refs::model_requests::model_loader_find_model(
                    e,
                    crate::word_as(loader),
                    crate::word_as(name),
                    crate::word_as(this.byte_add(QueuedReference::spModel.off))
                )
            );
        }
        let destruction = engine_core::typed_call!(crate::forms::FAMILY, 0x0047_5400, crate::forms::impact_records::bgs_destructible_object_form_get_destruction_form(e, crate::word_as(form)); registers form).u32();
        if destruction != 0 {
            let priority = task_priority(e, this.cast());
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0047_7640,
                crate::forms::component_queries::bgs_destructible_object_form_queue_files(
                    e,
                    crate::word_as(destruction),
                    crate::word_as(form),
                    crate::word_as(priority),
                    crate::word_as(this)
                )
            );
        }
    });
}

// Typed from 00440190
pub fn queued_reference_use_distant_3d(e: &mut Engine, this: Ptr<QueuedReference>) {
    let job_reference = e.get(this, QueuedReference::pRef);
    let form = typed_call!(
        leaf::FAMILY,
        0x007a_f430,
        leaf::word_at_20(e, job_reference)
    );
    e.with_stack(0x108, |e, name| {
        engine_core::typed_call!(crate::forms::FAMILY, 0x0048_9190, crate::forms::components::tes_model_get_distant_model_name_ov2(e, crate::word_as(name), crate::word_as(form)));

        e.with_stack(4, |e, model| {
            engine_core::typed_call!(crate::animation::FAMILY, 0x0063_3c90, crate::animation::queued::pointer_init(e, crate::word_as(model), engine_core::Ptr::new(0)));
            let loader = e.global::<u32>(MODEL_LOADER);
            engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0044_72a0, crate::cell_refs::model_requests::model_loader_find_model(e, crate::word_as(loader), crate::word_as(name), crate::word_as(model)));
            let mut fade_node = 0;
            let found = ni_pointer_value(e, model);
            if found != 0 {
                let root = typed_call!(crate::dispatch::FAMILY,0x0043_b230,crate::dispatch::scene::first_controller(e,Ptr::new(found)); inline);
                if !root.is_null() {
                    let clone = engine_core::typed_call!(crate::nimain::FAMILY, 0x00a5_d680, crate::nimain::object::clone_default(e, crate::word_as(root)); registers root).u32();
                    if clone != 0 {
                        fade_node = e.vcall(clone, 0xc, &args![]).u32();
                        if fade_node == 0 {


                            e.with_stack(4, |e, temporary| {
                                engine_core::typed_call!(crate::animation::FAMILY, 0x0063_3c90, crate::animation::queued::pointer_init(e, crate::word_as(temporary), crate::word_as(clone)));
                                engine_core::typed_call!(crate::dispatch::FAMILY, 0x0045_cec0, crate::dispatch::refs::release_held(e, crate::word_as(temporary)));
                            });
                        } else if e.vcall(fade_node, 0x10, &args![]).u32() != 0 {
                            engine_core::typed_call!(crate::culling::FAMILY,0x00b4_dec0,crate::culling::fade::set_lod_type(e,crate::word_as(fade_node),6u32));
                        }
                    }
                }
            }
            if fade_node != 0 {
                e.vcall(this.addr(), 0x34, &args![fade_node]);
            }
            engine_core::typed_call!(crate::magic::FAMILY, 0x0040_c110, crate::magic::operations::invoke_2(e, crate::word_as(model)));
        });
    });
}

// Typed from 004405d0
pub fn set_task_priority(e: &mut Engine, this: Ptr<IOTask>, priority: u8) {
    let key = e.get(this, IOTask::Key);
    let cleared = key & 0xffff_ffff_ff00_ffff;
    e.set(
        this,
        IOTask::Key,
        cleared.wrapping_add((priority as u64) << 16),
    );
}

// Typed from 00440780
pub fn queued_reference_check_finished(e: &mut Engine, this: Ptr<QueuedReference>) {
    if !(engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0044_9110,
        crate::cell_refs::loader_members::task_state_at_least_4(e, crate::word_as(this))
    ) && engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_caa0,
        crate::cell_refs::methods::modelloader_test_finished_count_getter(
            e,
            crate::word_as(this.cast::<()>())
        )
    ) && !engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0044_9130,
        crate::cell_refs::loader_members::task_state_is_6(e, crate::word_as(this))
    )) {
        return;
    }
    let queued_slot = this.byte_add(QueuedReference::spQueuedModel.off);
    let model_slot = this.byte_add(QueuedReference::spModel.off);
    if ni_pointer_value(e, queued_slot) != 0 && ni_pointer_value(e, model_slot) == 0 {
        let queued = ni_pointer_value(e, queued_slot);
        let model = engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x004a_8a90,
            crate::dispatch::scene::next_controller(e, crate::word_as(queued))
        );
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0044_aed0,
            crate::cell_refs::methods::ni_pointer_model_assign(
                e,
                crate::word_as(model_slot),
                crate::word_as(model)
            )
        );
    }
    let mut attach = false;
    let job_reference = e.get(this, QueuedReference::pRef);
    if ni_pointer_value(e, model_slot) != 0
        && job_reference.addr() != e.global::<u32>(SPECIAL_REFERENCE)
    {
        let cell = engine_core::typed_call!(
            crate::ai_queries::FAMILY,
            0x008d_6f30,
            crate::ai_queries::queries::word_at_40(e, crate::word_as(job_reference))
        );
        let tes = e.global::<u32>(JOB_TES_GLOBAL);
        if engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0045_11e0, crate::cell_refs::attach::is_cell_loaded(e, crate::word_as(tes), crate::word_as(cell), 0u8); words tes, cell, 0u32)
            && engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0045_1e40, crate::cell_refs::methods::tes_test_form_get_type(e, crate::word_as(tes), crate::word_as(job_reference)))
            && typed_call!(crate::dispatch::FAMILY,0x0043_fcd0,crate::dispatch::scene::reference_3d(e,job_reference); inline).is_null()
        {
            attach = true;
        }
    }
    if e.vcall(job_reference.addr(), 0x224, &args![]).bool()
        || e.vcall(job_reference.addr(), 0x220, &args![]).bool()
    {
        attach = false;
    }
    if attach {
        let loader = e.global::<u32>(MODEL_LOADER);
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0044_08d0,
            crate::cell_refs::lifecycle::modelloader_invoke_background_clone_queue_add(
                e,
                crate::word_as(Ptr::<()>::new(loader)),
                crate::word_as(this.cast::<()>())
            )
        );
    } else {
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_d690,
            crate::cell_refs::operations::iomanager_add_post_process_task(
                e,
                crate::word_as(this.cast::<()>())
            )
        );
    }
}

// Typed from 00440a90
pub fn queued_reference_background_clone(e: &mut Engine, this: Ptr<QueuedReference>) -> bool {
    let context = e.get(this, QueuedReference::eContext);
    in_context(e, context, BACKGROUND_CLONE_SOURCE_LINE, |e| {
        let job_reference = e.get(this, QueuedReference::pRef);
        let cell = engine_core::typed_call!(
            crate::ai_queries::FAMILY,
            0x008d_6f30,
            crate::ai_queries::queries::word_at_40(e, crate::word_as(job_reference))
        );
        let tes = e.global::<u32>(JOB_TES_GLOBAL);
        if !engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0045_11e0, crate::cell_refs::attach::is_cell_loaded(e, crate::word_as(tes), crate::word_as(cell), 0u8); words tes, cell, 0u32)
        {
            return false;
        }
        let tes = e.global::<u32>(JOB_TES_GLOBAL);
        if engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0045_1e40, crate::cell_refs::methods::tes_test_form_get_type(e, crate::word_as(tes), crate::word_as(job_reference)))
            && typed_call!(crate::dispatch::FAMILY,0x0043_fcd0,crate::dispatch::scene::reference_3d(e,job_reference); inline).is_null()
        {
            let clone = e.vcall(job_reference.addr(), 0x1c8, &args![1u32]).u32();
            let cloned_slot = this.byte_add(QueuedReference::spCloned3D.off);
            engine_core::typed_call!(crate::scene::FAMILY, 0x0066_b0d0, crate::scene::helpers::pointer_assign(e, crate::word_as(cloned_slot), crate::word_as(clone)));
            if ni_pointer_value(e, cloned_slot) != 0 {
                let cloned = ni_pointer_value(e, cloned_slot);
                engine_core::typed_call!(crate::dispatch::FAMILY, 0x0040_1970, crate::dispatch::refs::release(e, crate::word_as(cloned)));
            }
        }
        true
    })
}

// Typed from 00440ed0
pub fn queued_tree_queue_models(e: &mut Engine, this: Ptr<QueuedReference>) {
    let context = e.get(this, QueuedReference::eContext);
    in_context(e, context, TREE_QUEUE_MODELS_SOURCE_LINE, |e| {
        let job_reference = e.get(this, QueuedReference::pRef);
        let form = typed_call!(
            leaf::FAMILY,
            0x007a_f430,
            leaf::word_at_20(e, job_reference)
        );
        let mut lod_mult = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0045_c6b0,
            crate::cell_refs::tes_p2::fn_0045c6b0(e, crate::word_as(form))
        );
        let job_reference = e.get(this, QueuedReference::pRef);
        if !job_reference.is_null()
            && engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0056_4e60,
                crate::forms::fallout_shared::flag_8000_or_related(
                    e,
                    crate::word_as(job_reference)
                )
            )
        {
            lod_mult = 6;
        }
        let job_reference = e.get(this, QueuedReference::pRef);
        if !job_reference.is_null()
            && engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0056_4f00,
                crate::forms::fallout_shared::extra_flag_2(e, crate::word_as(job_reference))
            )
        {
            lod_mult = 0xa;
        }
        let priority = task_priority(e, this.cast());
        let job_reference = e.get(this, QueuedReference::pRef);
        let loader = e.global::<u32>(MODEL_LOADER);
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0044_4540,
            crate::cell_refs::reference_queries::modelloader_invoke_frame_bytes_2(
                e,
                crate::word_as(loader),
                crate::word_as(job_reference),
                crate::word_as(form),
                crate::word_as(priority),
                crate::word_as(this),
                crate::word_as(lod_mult)
            )
        );
    });
}

// Typed from 00441130
pub fn bs_shader_property_set_flag(e: &mut Engine, this: Ptr, bit: u32, set: u8) {
    let word = this.addr().wrapping_add(0x20).wrapping_add((bit >> 5) * 4);
    let mask = 1u32 << (bit % 32);
    let flags = e.mem.u32(word);
    if set != 0 {
        if flags & mask == 0 {
            e.mem.set_u32(this.addr() + 0x38, 0);
        }
        let flags = e.mem.u32(word);
        e.mem.set_u32(word, flags | mask);
    } else {
        if flags & mask != 0 {
            e.mem.set_u32(this.addr() + 0x38, 0);
        }
        let flags = e.mem.u32(word);
        e.mem.set_u32(word, !mask & flags);
    }
}

// Typed from 00441e40
pub fn queued_file_load_run(e: &mut Engine, this: Ptr<QueuedFileLoad>) {
    let context = e.get(this, QueuedFileLoad::eContext);
    in_context(e, context, FILE_LOAD_RUN_SOURCE_LINE, |e| {
        let file_slot = this.byte_add(QueuedFileLoad::spLoadedFile.off);
        let name = typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, this));
        let loader = e.global::<u32>(MODEL_LOADER);
        let found = e
            .call(MODEL_LOADER_FIND_LOADED_FILE, &args![loader, name])
            .u32();
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0044_b220,
            crate::cell_refs::operations::modelloader_initialize_2(
                e,
                crate::word_as(file_slot),
                crate::word_as(found)
            )
        );
        if ni_pointer_value(e, file_slot) != 0 {
            return;
        }
        let kind = e.get(this, QueuedFileLoad::eFileIndex);
        let index = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0044_9050,
            crate::cell_refs::loader_members::kind_index(e, crate::word_as(kind))
        );
        let file = engine_core::typed_call!(
            crate::lockfree::FAMILY,
            0x00c3_cff0,
            crate::lockfree::queued_files::open(
                e,
                crate::word_as(this),
                crate::word_as(index),
                0xffffu32
            )
        );
        if file != 0 {
            let block = engine_core::typed_call!(
                crate::crt::FAMILY,
                0x00aa_13e0,
                crate::crt::ni_file::allocate(e, 0x10u32)
            );
            let loaded = if block != 0 {
                let name = typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, this));
                typed_call!(
                    super::FAMILY,
                    0x0043_baf0,
                    super::reference_lifecycle::modelloader_initialize_2(
                        e,
                        Ptr::new(block),
                        name,
                        Ptr::new(file)
                    )
                )
                .addr()
            } else {
                0
            };
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0044_b220,
                crate::cell_refs::operations::modelloader_initialize_2(
                    e,
                    crate::word_as(file_slot),
                    crate::word_as(loaded)
                )
            );
        } else {
            let name = typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, this));
            e.call(LOG_MESSAGE, &args![FILE_LOAD_ERROR_FORMAT, name]);
        }
    });
}

// Typed from 00442350
pub fn background_clone_thread_thread_update(e: &mut Engine, this: Ptr<BackgroundCloneThread>) {
    let running = this.addr() + BackgroundCloneThread::iRunningCount.off;
    while e.get(this, BackgroundCloneThread::bExit) != 1 {
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0044_24c0,
            crate::cell_refs::queue::wait_first(e, crate::word_as(this))
        );
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0040_b460,
            crate::dispatch::refs::increment(e, crate::word_as(running))
        );
        e.with_stack(4, |e, slot| {
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0052_8cb0,
                crate::forms::fallout_shared::store_counted(e, crate::word_as(slot), 0u32)
            );
            let queue = e.get(this, BackgroundCloneThread::pCloneReferencesQueue);
            engine_core::typed_call!(
                crate::lockfree::FAMILY,
                0x0044_9280,
                crate::lockfree::queue::pop(e, crate::word_as(queue), crate::word_as(slot))
            );
            if ni_pointer_value(e, slot) == 0 {
                engine_core::typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0044_2510,
                    crate::cell_refs::queue::wait_second(e, crate::word_as(this))
                );
                engine_core::typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0044_2530,
                    crate::cell_refs::queue::release_second(e, crate::word_as(this))
                );
            } else {
                while ni_pointer_value(e, slot) != 0 {
                    engine_core::typed_call!(
                        crate::cell_refs::FAMILY,
                        0x0044_2510,
                        crate::cell_refs::queue::wait_second(e, crate::word_as(this))
                    );
                    typed_call!(leaf::FAMILY, 0x0040_fbe0, leaf::nothing(e));
                    let task = ni_pointer_value(e, slot);
                    let state = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, task));
                    if !engine_core::typed_call!(
                        crate::cell_refs::FAMILY,
                        0x0044_9130,
                        crate::cell_refs::loader_members::task_state_is_6(e, crate::word_as(task))
                    ) && engine_core::typed_call!(
                        crate::cell_refs::FAMILY,
                        0x0044_9190,
                        crate::cell_refs::loader_members::task_change_state(
                            e,
                            crate::word_as(task),
                            crate::word_as(state),
                            3u32
                        )
                    ) {
                        if e.vcall(task, TASK_NEEDS_POST_PROCESS_SLOT, &args![]).bool() {
                            engine_core::typed_call!(
                                crate::cell_refs::FAMILY,
                                0x0043_d690,
                                crate::cell_refs::operations::iomanager_add_post_process_task(
                                    e,
                                    crate::word_as(task)
                                )
                            );
                        }
                        engine_core::typed_call!(
                            crate::cell_refs::FAMILY,
                            0x0044_9190,
                            crate::cell_refs::loader_members::task_change_state(
                                e,
                                crate::word_as(task),
                                3u32,
                                5u32
                            )
                        );
                    }
                    let queue = e.get(this, BackgroundCloneThread::pCloneReferencesQueue);
                    engine_core::typed_call!(
                        crate::lockfree::FAMILY,
                        0x0044_9280,
                        crate::lockfree::queue::pop(e, crate::word_as(queue), crate::word_as(slot))
                    );
                    typed_call!(leaf::FAMILY, 0x0040_fbe0, leaf::nothing(e));
                    engine_core::typed_call!(
                        crate::cell_refs::FAMILY,
                        0x0044_2530,
                        crate::cell_refs::queue::release_second(e, crate::word_as(this))
                    );
                }
            }
            engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x0040_19a0,
                crate::dispatch::refs::decrement(e, crate::word_as(running))
            );
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0044_cbf0,
                crate::cell_refs::queue::task_pointer_release(e, crate::word_as(slot))
            );
        });
    }
}

// Typed from 00442650
pub fn model_loader_model_loader(e: &mut Engine, this: Ptr<ModelLoader>) -> Ptr<ModelLoader> {
    let map = new_loader_member(e, 0x40, MODEL_MAP_CONSTRUCT, &[10, 0x3f1, 0xc]);
    e.set(this, ModelLoader::pModelMap, map);
    let map = new_loader_member(e, 0x40, KF_MODEL_MAP_CONSTRUCT, &[10, 0x3f1, 0xc]);
    e.set(this, ModelLoader::pKFModelMap, map);
    let map = new_loader_member(e, 0x40, REFERENCE_MAP_CONSTRUCT, &[10, 0x13af, 0xc]);
    e.set(this, ModelLoader::pQueuedReferencesMap, map);
    let map = new_loader_member(e, 0x40, REFERENCE_MAP_CONSTRUCT, &[10, 0x13af, 0xc]);
    e.set(this, ModelLoader::pReferencesToQueueMap, map);
    let map = new_loader_member(e, 0x40, ANIM_IDLE_MAP_CONSTRUCT, &[10, 0xfb, 0xc]);
    e.set(this, ModelLoader::pQueuedAnimIdleMap, map);
    let map = new_loader_member(e, 0x40, REPLACEMENT_KF_LIST_MAP_CONSTRUCT, &[10, 0xfb, 0xc]);
    e.set(this, ModelLoader::pQueuedReplacementKFListMap, map);
    let map = new_loader_member(e, 0x40, HELMET_MAP_CONSTRUCT, &[10, 0xfb, 0xc]);
    e.set(this, ModelLoader::pQueuedHelmetMap, map);
    let block = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, 0x40)
    );
    let queue = if block.is_null() {
        Ptr::NULL
    } else {
        engine_core::typed_call!(
            crate::lockfree::FAMILY,
            0x0044_b500,
            crate::lockfree::queue::attachment_queue(e, block, 10, 8)
        )
    };
    e.set(this, ModelLoader::pAttachDistant3DTaskQueue, queue);
    let map = new_loader_member(e, 0x40, TEXTURE_MAP_CONSTRUCT, &[10, 0x3f1, 0xc]);
    e.set(this, ModelLoader::pQueuedTextureMap, map);
    let map = new_loader_member(e, 0x40, LOADED_FILE_MAP_CONSTRUCT, &[10, 0x3f1, 0xc]);
    e.set(this, ModelLoader::pLoadedFileMap, map);
    let block = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, 0x3cu32)
    )
    .addr();
    let thread = if block != 0 {
        engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0044_21d0,
            crate::cell_refs::methods::background_clone_thread_background_clone_thread(
                e,
                crate::word_as(Ptr::<()>::new(block)),
                10u32
            )
        ))
        .ptr::<()>()
    } else {
        Ptr::NULL
    };
    e.set(this, ModelLoader::pBackgroundCloneThread, thread);
    typed_call!(
        crate::dispatch::FAMILY,
        0x00c4_2f50,
        crate::dispatch::callbacks::resume_worker(e, thread.cast())
    );
    e.set(this, ModelLoader::bHasDelayedFree, 0);
    if e.global::<u32>(JOB_TASK_QUEUE) != 0 {
        let manager = e.global::<u32>(JOB_TASK_QUEUE);
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0057_bd60,
            crate::cell_refs::fields::tesobjectrefr_write_u32_at_70(
                e,
                crate::word_as(manager),
                crate::word_as(UPDATE_LOADER_CALLBACK)
            )
        );
        let manager = e.global::<u32>(JOB_TASK_QUEUE);
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x004f_ebb0,
            crate::forms::fields::bgstalkingactivator_write_u32_at_74(
                e,
                crate::word_as(manager),
                crate::word_as(CHECK_LOADER_CALLBACK)
            )
        );
        let manager = e.global::<u32>(JOB_TASK_QUEUE);
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0044_2a80,
            crate::cell_refs::fields::modelloader_write_u32_at_78(
                e,
                crate::word_as(Ptr::<()>::new(manager)),
                crate::word_as(REFRESH_LOADER_CALLBACK)
            )
        );
        let manager = e.global::<u32>(JOB_TASK_QUEUE);
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x004f_bf00,
            crate::forms::fields::bgsmovablestatic_write_u32_at_6c(
                e,
                crate::word_as(manager),
                crate::word_as(CLONE_COUNT_CALLBACK)
            )
        );
        let manager = e.global::<u32>(JOB_TASK_QUEUE);
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x004f_ebd0,
            crate::forms::fields::bgstalkingactivator_write_u32_at_7c(
                e,
                crate::word_as(manager),
                crate::word_as(CLONE_THREAD_PAIR_CALLBACK)
            )
        );
        let manager = e.global::<u32>(JOB_TASK_QUEUE);
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x008a_c890,
            crate::ai::actor_life_state::set_word_80(
                e,
                crate::word_as(manager),
                crate::word_as(CLONE_THREAD_ALTERNATE_PAIR_CALLBACK)
            )
        );
    }
    this
}

// Typed from 00442aa0
pub fn model_loader_destructor(e: &mut Engine, this: Ptr<ModelLoader>) {
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0044_3270,
        crate::cell_refs::model_loader_tasks::model_loader_output_model_map_contents(
            e,
            crate::word_as(this),
            crate::word_as(0u32),
            crate::word_as(0u32)
        )
    );
    let model_map = e.get(this, ModelLoader::pModelMap);
    if e.vcall(model_map.addr(), 0x44, &args![]).u32() != 0 {
        let mut left = 0u32;
        e.with_stack(MAP_ITERATOR_SIZE, |e, iterator| {
            engine_core::typed_call!(
                crate::lockfree::FAMILY,
                0x0044_98e0,
                crate::lockfree::string_map::model_iterator_new(e, crate::word_as(iterator))
            );
            while !engine_core::typed_call!(
                crate::lockfree::FAMILY,
                0x006e_bde0,
                crate::lockfree::map::iterator_at_end(e, crate::word_as(iterator))
            ) {
                let model_map = e.get(this, ModelLoader::pModelMap);
                if let Some((_, model)) = map_next(e, model_map, iterator) {
                    if engine_core::typed_call!(
                        crate::cell_refs::FAMILY,
                        0x0044_3190,
                        crate::cell_refs::methods::modelloader_address_of_i_ref_count(
                            e,
                            crate::word_as(Ptr::<()>::new(model))
                        )
                    ) > 0
                    {
                        left += 1;
                    }
                    if model != 0 {
                        engine_core::typed_call!(
                            crate::cell_refs::FAMILY,
                            0x0044_31f0,
                            crate::cell_refs::destroy::modelloader_scalar_deleting_destructor_10(
                                e,
                                crate::word_as(model),
                                1u32
                            )
                        );
                    }
                }
            }
            if left != 0 {
                e.call(LOG_MESSAGE, &args![MODEL_FILES_LEFT_FORMAT, left]);
            }
            engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x0044_31d0,
                crate::dispatch::forward::modelloader_forward_model_iterator_base_destruct(
                    e,
                    crate::word_as(iterator)
                )
            );
        });
    }
    e.with_stack(MAP_ITERATOR_SIZE, |e, iterator| {
        engine_core::typed_call!(crate::lockfree::FAMILY, 0x0044_9960, crate::lockfree::string_map::kf_iterator_new(e, crate::word_as(iterator)));
        while !engine_core::typed_call!(crate::lockfree::FAMILY, 0x006e_bde0, crate::lockfree::map::iterator_at_end(e, crate::word_as(iterator))) {
            let kf_map = e.get(this, ModelLoader::pKFModelMap);
            let Some((key, model)) = map_next(e, kf_map, iterator) else {
                continue;
            };
            if model == 0 {
                continue;
            }
            let animation = engine_core::typed_call!(crate::scene::FAMILY, 0x0055_85e0, crate::scene::frame::held_at_8(e, crate::word_as(model)));
            let remove = animation == 0 || {
                let animation = engine_core::typed_call!(crate::scene::FAMILY, 0x0055_85e0, crate::scene::frame::held_at_8(e, crate::word_as(model)));
                engine_core::typed_call!(crate::animation::FAMILY, 0x005f_26c0, crate::animation::anim_group::kind_5c_to_65(e, crate::word_as(animation)))
            };
            if remove {
                let kf_map = e.get(this, ModelLoader::pKFModelMap);
                e.vcall(kf_map.addr(), 0x14, &args![key]);
                engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0044_3240, crate::cell_refs::destroy::modelloader_scalar_deleting_destructor_11(e, crate::word_as(model), 1u32));
            }
        }
        let kf_map = e.get(this, ModelLoader::pKFModelMap);
        if e.vcall(kf_map.addr(), 0x44, &args![]).u32() != 0 {
            let mut left = 0u32;
            e.with_stack(MAP_ITERATOR_SIZE, |e, second| {
                engine_core::typed_call!(crate::lockfree::FAMILY, 0x0044_9960, crate::lockfree::string_map::kf_iterator_new(e, crate::word_as(second)));
                while !engine_core::typed_call!(crate::lockfree::FAMILY, 0x006e_bde0, crate::lockfree::map::iterator_at_end(e, crate::word_as(second))) {
                    let kf_map = e.get(this, ModelLoader::pKFModelMap);
                    if let Some((_, model)) = map_next(e, kf_map, second) {
                        if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0044_31b0, crate::cell_refs::methods::modelloader_address_of_i_ref_count_2(e, crate::word_as(model)))).u32() as i32 > 0 {
                            left += 1;
                        }
                        if model != 0 {
                            engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0044_3240, crate::cell_refs::destroy::modelloader_scalar_deleting_destructor_11(e, crate::word_as(model), 1u32));
                        }
                    }
                }
                if left != 0 {
                    e.call(LOG_MESSAGE, &args![KF_FILES_LEFT_FORMAT, left]);
                }
                engine_core::typed_call!(crate::dispatch::FAMILY, 0x0044_3220, crate::dispatch::forward::modelloader_forward_kf_iterator_base_destruct(e, crate::word_as(second)));
            });
        }
        for member in [
            ModelLoader::pModelMap,
            ModelLoader::pKFModelMap,
            ModelLoader::pAttachDistant3DTaskQueue,
            ModelLoader::pQueuedHelmetMap,
            ModelLoader::pQueuedReplacementKFListMap,
            ModelLoader::pQueuedAnimIdleMap,
            ModelLoader::pQueuedReferencesMap,
            ModelLoader::pReferencesToQueueMap,
            ModelLoader::pBackgroundCloneThread,
            ModelLoader::pQueuedTextureMap,
            ModelLoader::pLoadedFileMap,
        ] {
            let job_object = e.get(this, member);
            delete_object(e, job_object);
        }
        engine_core::typed_call!(crate::dispatch::FAMILY, 0x0044_3220, crate::dispatch::forward::modelloader_forward_kf_iterator_base_destruct(e, crate::word_as(iterator)));
    });
}

// Typed from 00443540
pub fn take_over_task(
    e: &mut Engine,
    this: Ptr<ModelLoader>,
    entry: u32,
    priority: i32,
    parent: Ptr,
) -> bool {
    let queued = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0044_8f80,
        crate::cell_refs::loader_members::texture_map_find(
            e,
            crate::word_as(this),
            crate::word_as(entry)
        )
    );
    with_task_pointer(e, queued, |e, holder| {
        if ni_pointer_value(e, holder) == 0 {
            return false;
        }
        let task = ni_pointer_value(e, holder);
        let state = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, task))
            .into_ret()
            .i32();
        if state >= 3 {
            return false;
        }
        let task = ni_pointer_value(e, holder);
        if !engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0044_9190,
            crate::cell_refs::loader_members::task_change_state(
                e,
                crate::word_as(task),
                crate::word_as(state),
                2u32
            )
        ) {
            return false;
        }
        let task = ni_pointer_value(e, holder);
        if engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_c3d0,
            crate::cell_refs::lifecycle::modelloader_test_test_flag_bit_2(e, crate::word_as(task))
        ) && !engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_c130,
            crate::cell_refs::reference_updates::modelloader_get_tls_queued_flag(
                e,
                crate::word_as(this)
            )
        ))
        .bool()
        {
            let task = ni_pointer_value(e, holder);
            engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0043_c0d0, crate::cell_refs::operations::modelloader_invoke_set_flag_bit_2(e, crate::word_as(task), 0u8); words task, 0u32);
        }
        if !parent.is_null() {
            let task = ni_pointer_value(e, holder);
            engine_core::typed_call!(
                crate::lockfree::FAMILY,
                0x00c3_c7e0,
                crate::lockfree::queued_files::add_parent(
                    e,
                    crate::word_as(task),
                    crate::word_as(parent)
                )
            );
        }
        let task = ni_pointer_value(e, holder);
        if !engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0044_9190,
            crate::cell_refs::loader_members::task_change_state(
                e,
                crate::word_as(task),
                2u32,
                crate::word_as(state)
            )
        ) {
            return false;
        }
        let task = ni_pointer_value(e, holder);
        let current = task_priority(e, Ptr::new(task)) as i32;
        if current > priority {
            let task = ni_pointer_value(e, holder);
            e.vcall(task, 0x1c, &args![priority]);
        } else {
            let manager = e.global::<u32>(JOB_TASK_QUEUE);
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0044_adb0,
                crate::cell_refs::queue::wake_workers(e, Ptr::new(manager))
            );
        }
        true
    })
}

// Typed from 004436c0
pub fn model_loader_queue_texture(
    e: &mut Engine,
    this: Ptr<ModelLoader>,
    name: u32,
    priority: i32,
    parent: Ptr,
) -> bool {
    e.with_stack(4, |e, texture| {
        engine_core::typed_call!(
            crate::animation::FAMILY,
            0x0063_3c90,
            crate::animation::queued::pointer_init(
                e,
                crate::word_as(texture),
                engine_core::Ptr::new(0)
            )
        );
        engine_core::typed_call!(
            crate::render::FAMILY,
            0x00a6_1b90,
            crate::render::texture_palette::get_texture_by_path(
                e,
                crate::word_as(name),
                crate::word_as(texture)
            )
        );
        let result = queue_texture_by_name(e, this, name, priority, parent, texture);
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0045_cec0,
            crate::dispatch::refs::release_held(e, crate::word_as(texture))
        );
        result
    })
}

// Typed from 00443af0
pub fn model_loader_queue_texture_ov2(
    e: &mut Engine,
    this: Ptr<ModelLoader>,
    entry: u32,
    priority: i32,
    parent: Ptr,
) -> bool {
    e.with_stack(4, |e, texture| {
        engine_core::typed_call!(crate::animation::FAMILY, 0x0063_3c90, crate::animation::queued::pointer_init(e, crate::word_as(texture), engine_core::Ptr::new(0)));
        engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0043_c4c0, crate::cell_refs::operations::bs_texture_palette_get_texture(e, crate::word_as(entry), crate::word_as(texture)));
        let result = (|| {
            if ni_pointer_value(e, texture) != 0 {
                let loaded = texture_is_loaded_for_this_thread(e, this.cast(), texture);
                if !loaded {
                    return queue_loaded_texture(e, texture, priority, parent);
                }
            }
            if typed_call!(crate::cell_refs::FAMILY, 0x0044_3540, crate::cell_refs::model_requests::take_over_task(e, this, entry, priority, parent); inline) {
                return true;
            }
            let job_object = construct_object(e, 0x38, |e, block| {
                engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0043_be60, crate::cell_refs::operations::modelloader_construct(e, crate::word_as(block), crate::word_as(entry), crate::word_as(priority))).addr()
            });
            with_task_pointer(e, job_object, |e, holder| {
                set_task_parent(e, holder, parent);
                call_task_slot(e, holder, 0x20);
            });
            true
        })();
        engine_core::typed_call!(crate::dispatch::FAMILY, 0x0045_cec0, crate::dispatch::refs::release_held(e, crate::word_as(texture)));
        result
    })
}

// Typed from 00443dc0
#[allow(clippy::too_many_arguments)]
pub fn queue_form_model(
    e: &mut Engine,
    this: Ptr<ModelLoader>,
    job_tes_model: Ptr,
    out: Ptr,
    priority: u32,
    parent: Ptr,
    lod_fade_mult: u32,
    flag_first: u8,
    flag_second: u8,
    flag_third: u8,
    visual_distance: f32,
) {
    e.with_stack(4, |e, loaded| {
        e.mem.set_u32(loaded.addr(), 0);
        let name = e.vcall(job_tes_model.addr(), 0x14, &args![]).u32();
        let model_map = e.get(this, ModelLoader::pModelMap);
        if !map_find(e, model_map, name, loaded) {
            let job_object = construct_object(e, 0x48, |e, block| {
                engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0043_c890, crate::cell_refs::operations::tes_model_construct(e, crate::word_as(block), crate::word_as(job_tes_model), crate::word_as(priority), crate::word_as(lod_fade_mult), crate::word_as(flag_first), crate::word_as(flag_second)); words block, job_tes_model, priority, lod_fade_mult, flag_first, flag_second).addr()
            });
            with_task_pointer(e, job_object, |e, holder| {
                let task = ni_pointer_value(e, holder);
                engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0044_4020, crate::cell_refs::methods::modelloader_set_mf_overridden_visual_distance(e, crate::word_as(Ptr::<()>::new(task)), crate::word_as(visual_distance)));
                set_task_parent(e, holder, parent);
                let task = ni_pointer_value(e, holder);
                engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0044_3ff0, crate::cell_refs::methods::modelloader_call_member_queued_model_set_flag_bit_20(e, crate::word_as(Ptr::<()>::new(task)), crate::word_as(flag_third)); words Ptr::<()>::new(task), flag_third);
                call_task_slot(e, holder, 0x20);
                engine_core::typed_call!(crate::lockfree::FAMILY, 0x0092_c820, crate::lockfree::holder::assign(e, crate::word_as(out), crate::word_as(holder)));
            });
        } else {
            let model = e.mem.u32(loaded.addr());
            if flag_second != 0 {
                engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0092_c870, crate::cell_refs::queue::add_ref(e, crate::word_as(model)));
            }
            if parent.is_null() {
                engine_core::typed_call!(crate::cell_refs::FAMILY, 0x006f_74f0, crate::cell_refs::queue::task_pointer_assign(e, crate::word_as(out), 0u32));
            } else {
                let job_object = construct_object(e, 0x48, |e, block| {
                    engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0043_c960, crate::cell_refs::operations::modelloader_construct_4(e, crate::word_as(block), crate::word_as(model), crate::word_as(priority))).addr()
                });
                with_task_pointer(e, job_object, |e, holder| {
                    let task = ni_pointer_value(e, holder);
                    engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0044_4020, crate::cell_refs::methods::modelloader_set_mf_overridden_visual_distance(e, crate::word_as(Ptr::<()>::new(task)), crate::word_as(visual_distance)));
                    set_task_parent(e, holder, parent);
                    call_task_slot(e, holder, 0x28);
                    engine_core::typed_call!(crate::lockfree::FAMILY, 0x0092_c820, crate::lockfree::holder::assign(e, crate::word_as(out), crate::word_as(holder)));
                });
            }
        }
    });
}

// Typed from 004440d0
#[allow(clippy::too_many_arguments)]
pub fn queue_named_model(
    e: &mut Engine,
    this: Ptr<ModelLoader>,
    name: u32,
    out: Ptr,
    priority: u32,
    parent: Ptr,
    lod_fade_mult: u32,
    flag_first: u8,
    flag_second: u8,
    flag_third: u8,
) {
    queue_model_by_name(
        e,
        this,
        name,
        out,
        priority,
        parent,
        lod_fade_mult,
        flag_first,
        flag_second,
        flag_third,
        None,
    );
}

// Typed from 00444350
#[allow(clippy::too_many_arguments)]
pub fn queue_model_with_context(
    e: &mut Engine,
    this: Ptr<ModelLoader>,
    name: u32,
    extra: u32,
    out: Ptr,
    priority: u32,
    parent: Ptr,
    lod_fade_mult: u32,
    flag_first: u8,
    flag_second: u8,
    flag_third: u8,
) {
    queue_model_by_name(
        e,
        this,
        name,
        out,
        priority,
        parent,
        lod_fade_mult,
        flag_first,
        flag_second,
        flag_third,
        Some(extra),
    );
}

// Typed from 004445c0
#[allow(clippy::too_many_arguments)]
pub fn queue_tree_model(
    e: &mut Engine,
    _this: Ptr<ModelLoader>,
    job_reference: Ptr,
    form: Ptr,
    out: Ptr,
    priority: u32,
    parent: Ptr,
    lod_mult: u32,
) {
    let job_object = construct_object(e, 0x50, |e, block| {
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_d850,
            crate::cell_refs::operations::tes_model_construct_2(
                e,
                crate::word_as(block),
                crate::word_as(job_reference),
                crate::word_as(form),
                crate::word_as(priority),
                crate::word_as(lod_mult)
            )
        )
        .addr()
    });
    with_task_pointer(e, job_object, |e, holder| {
        set_task_parent(e, holder, parent);
        call_task_slot(e, holder, 0x20);
        engine_core::typed_call!(
            crate::lockfree::FAMILY,
            0x0092_c820,
            crate::lockfree::holder::assign(e, crate::word_as(out), crate::word_as(holder))
        );
    });
}

// Typed from 004446a0
pub fn queue_keyframe(
    e: &mut Engine,
    this: Ptr<ModelLoader>,
    name: u32,
    priority: u32,
    parent: Ptr,
) -> bool {
    e.with_stack(4, |e, loaded| {
        e.mem.set_u32(loaded.addr(), 0);
        let kf_map = e.get(this, ModelLoader::pKFModelMap);
        if !map_find(e, kf_map, name, loaded) {
            let job_object = construct_object(e, 0x38, |e, block| {
                engine_core::typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0043_e0f0,
                    crate::cell_refs::operations::queued_kf_queued_kf(
                        e,
                        crate::word_as(block),
                        crate::word_as(name),
                        crate::word_as(priority)
                    )
                )
                .addr()
            });
            with_task_pointer(e, job_object, |e, holder| {
                set_task_parent(e, holder, parent);
                call_task_slot(e, holder, 0x20);
            });
            true
        } else if parent.is_null() {
            false
        } else {
            let model = e.mem.u32(loaded.addr());
            let job_object = construct_object(e, 0x38, |e, block| {
                engine_core::typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0043_e210,
                    crate::cell_refs::operations::queued_file_entry_construct(
                        e,
                        crate::word_as(block),
                        crate::word_as(model),
                        crate::word_as(priority)
                    )
                )
                .addr()
            });
            with_task_pointer(e, job_object, |e, holder| {
                set_task_parent(e, holder, parent);
                call_task_slot(e, holder, 0x28);
            });
            true
        }
    })
}

// Typed from 00444f10
pub fn queue_paired_task(
    e: &mut Engine,
    _this: Ptr<ModelLoader>,
    first: u32,
    second: u32,
    third: u32,
) {
    if first == 0 || second == 0 {
        return;
    }
    let job_object = construct_object(e, 0x30, |e, block| {
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_db30,
            crate::cell_refs::lifecycle::modelloader_construct(
                e,
                crate::word_as(block),
                crate::word_as(first),
                crate::word_as(second),
                crate::word_as(third)
            )
        )
        .addr()
    });
    with_task_pointer(e, job_object, |e, holder| {
        call_task_slot(e, holder, 0x20);
    });
}

// Typed from 00444fe0
pub fn queue_child_task(
    e: &mut Engine,
    _this: Ptr<ModelLoader>,
    first: u32,
    out: Ptr,
    third: u32,
    parent: Ptr,
) {
    let job_object = construct_object(e, 0x38, |e, block| {
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_eaf0,
            crate::cell_refs::methods::queued_file_construct(
                e,
                crate::word_as(block),
                crate::word_as(first),
                crate::word_as(third)
            )
        )
        .addr()
    });
    with_task_pointer(e, job_object, |e, holder| {
        set_task_parent(e, holder, parent);
        call_task_slot(e, holder, 0x20);
        engine_core::typed_call!(
            crate::lockfree::FAMILY,
            0x0092_c820,
            crate::lockfree::holder::assign(e, crate::word_as(out), crate::word_as(holder))
        );
    });
}

// Typed from 004450c0
pub fn queue_helmet(
    e: &mut Engine,
    this: Ptr<ModelLoader>,
    job_reference: Ptr,
    out: Ptr,
    third: u32,
    parent: Ptr,
    fifth: u32,
) {
    with_task_pointer(e, 0, |e, holder| {
        let helmet_map = e.get(this, ModelLoader::pQueuedHelmetMap);
        let key = engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_f010,
            crate::cell_refs::fields::modelloader_read_u32_at_2b0(e, crate::word_as(job_reference))
        )
        .addr();
        if !map_find(e, helmet_map, key, holder) {
            let job_object = construct_object(e, 0x128, |e, block| {
                typed_call!(
                    super::FAMILY,
                    0x0043_ef10,
                    super::reference_lifecycle::queued_file_construct(
                        e,
                        Ptr::new(block),
                        job_reference,
                        third,
                        fifth
                    )
                )
                .addr()
            });
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x006f_74f0,
                crate::cell_refs::queue::task_pointer_assign(
                    e,
                    crate::word_as(holder),
                    crate::word_as(job_object)
                )
            );
            let key = engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0043_f010,
                crate::cell_refs::fields::modelloader_read_u32_at_2b0(
                    e,
                    crate::word_as(job_reference)
                )
            )
            .addr();
            let helmet_map = e.get(this, ModelLoader::pQueuedHelmetMap);
            if !map_add(e, helmet_map, key, holder, 0) {
                engine_core::typed_call!(
                    crate::cell_refs::FAMILY,
                    0x006f_74f0,
                    crate::cell_refs::queue::task_pointer_assign(e, crate::word_as(holder), 0u32)
                );
            } else {
                set_task_parent(e, holder, parent);
                call_task_slot(e, holder, 0x20);
            }
        }
        engine_core::typed_call!(
            crate::lockfree::FAMILY,
            0x0092_c820,
            crate::lockfree::holder::assign(e, crate::word_as(out), crate::word_as(holder))
        );
    });
}

// Typed from 00445200
pub fn queue_idle_animation(
    e: &mut Engine,
    this: Ptr<ModelLoader>,
    first: u32,
    second: u32,
    third: u32,
    fourth: u32,
) -> u32 {
    let job_object = construct_object(e, 0x40, |e, block| {
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_e580,
            crate::cell_refs::operations::queued_kf_construct(
                e,
                crate::word_as(block),
                crate::word_as(first),
                crate::word_as(third),
                crate::word_as(second),
                crate::word_as(fourth)
            )
        )
        .addr()
    });
    with_task_pointer(e, job_object, |e, holder| {
        let idle_map = e.get(this, ModelLoader::pQueuedAnimIdleMap);
        if map_add(e, idle_map, second, holder, 0) {
            call_task_slot(e, holder, 0x20);
        } else {
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x006f_74f0,
                crate::cell_refs::queue::task_pointer_assign(e, crate::word_as(holder), 0u32)
            );
        }
    });
    0
}

// Typed from 00445370
pub fn release_keyframe(e: &mut Engine, this: Ptr<ModelLoader>, name: u32, remove: u8) {
    e.with_stack(4, |e, loaded| {
        e.mem.set_u32(loaded.addr(), 0);
        let kf_map = e.get(this, ModelLoader::pKFModelMap);
        if !map_find(e, kf_map, name, loaded) {
            return;
        }
        let model = e.mem.u32(loaded.addr());
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_bac0,
            crate::cell_refs::methods::modelloader_call_member_interlocked_decrement_2(
                e,
                crate::word_as(model)
            )
        );
        let mut remove = remove;
        let handler = e.global::<u32>(DATA_HANDLER);
        if handler != 0
            && engine_core::typed_call!(
                crate::extra_data::FAMILY,
                0x0042_ce10,
                crate::extra_data::classes::flag_2_of_244(e, crate::word_as(handler))
            )
        {
            remove = 0;
            e.set(this, ModelLoader::bHasDelayedFree, 1);
        }
        if remove != 0
            && engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0044_31b0,
                crate::cell_refs::methods::modelloader_address_of_i_ref_count_2(
                    e,
                    crate::word_as(Ptr::<()>::new(model))
                )
            ) == 0
        {
            let kf_map = e.get(this, ModelLoader::pKFModelMap);
            e.vcall(kf_map.addr(), 0x14, &args![name]);
            if model != 0 {
                engine_core::typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0044_3240,
                    crate::cell_refs::destroy::modelloader_scalar_deleting_destructor_11(
                        e,
                        crate::word_as(Ptr::<()>::new(model)),
                        1u32
                    )
                );
            }
        }
    });
}

// Typed from 00445a10
#[allow(clippy::too_many_arguments)]
pub fn model_loader_queue_animations(
    e: &mut Engine,
    this: Ptr,
    model: Ptr,
    key: u32,
    parent: Ptr,
    actor: Ptr,
    first_flag: u8,
    second_flag: u8,
) {
    let model_path = e.vcall(model.addr(), 0x14, &args![]).u32();
    e.with_stack(TASKS_PATH_BUFFER_SIZE, |e, path| {
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x0040_6d30,
            crate::crt::game_wrappers::strcpy_s(
                e,
                crate::word_as(path),
                crate::word_as(TASKS_PATH_BUFFER_SIZE),
                crate::word_as(model_path)
            )
        );
        let last_separator = engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0040_ab30,
            crate::dispatch::forward::magicitem_forward_crt_strrchr(
                e,
                crate::word_as(path),
                crate::word_as(BACKSLASH)
            )
        )
        .addr();
        let skeleton_actor = !actor.is_null() && e.vcall(actor.addr(), 0x22c, &args![1u32]).bool();
        if skeleton_actor {
            if last_separator != 0 && is_skeleton_name(e, last_separator) {
                queue_skeleton_animations(e, this, key, parent, actor, path);
            }
            return;
        }
        let separator = engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0040_ab30,
            crate::dispatch::forward::magicitem_forward_crt_strrchr(
                e,
                crate::word_as(path),
                crate::word_as(BACKSLASH)
            )
        )
        .addr();
        let is_skeleton = separator != 0 && is_skeleton_name(e, separator);
        if (is_skeleton || second_flag != 0) && first_flag != 0 {
            let mut creature = 0;
            if !actor.is_null() && e.vcall(actor.addr(), 0x100, &args![]).bool() {
                creature = engine_core::typed_call!(
                    crate::ai::FAMILY,
                    0x008a_1760,
                    crate::ai::actor_p3::fn_008a1760(e, crate::word_as(actor))
                );
            }
            let list = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0044_7330,
                crate::cell_refs::model_requests::model_loader_build_kf_file_list(
                    e,
                    crate::word_as(this),
                    crate::word_as(path),
                    crate::word_as(1u32),
                    crate::word_as(1u32),
                    crate::word_as(creature)
                )
            ; words this, path, 1u32, 1u32, creature))
            .u32();
            queue_and_delete_list(e, this, list, key, parent);
        } else if e.vcall(actor.addr(), 0x218, &args![]).bool() {
            queue_idle_animations(e, this, key, parent, actor, path);
        }
        let animation = e
            .call(
                RT_DYNAMIC_CAST,
                &args![model, 0u32, SOURCE_TYPE, ANIMATION_TYPE, 0u32],
            )
            .u32();
        if animation != 0
            && engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0047_fd90,
                crate::forms::methods::tes_animation_has_kf_files(e, crate::word_as(animation))
            )
        {
            queue_special_animations(e, this, key, parent, model, animation);
        }
    });
}

// Typed from 004463b0
pub fn queue_models(
    e: &mut Engine,
    this: Ptr,
    list: Ptr,
    entries: Ptr,
    key: u32,
    parent: Ptr,
    prefix: u32,
) {
    let mut node = list.addr();
    let mut index = 0u32;
    while node != 0 {
        let item = node_item(e, node);
        if item != 0 {
            with_prefixed_name(e, prefix, item, |e, name| {
                if entries.is_null() {
                    engine_core::typed_call!(
                        crate::cell_refs::FAMILY,
                        0x0044_4040,
                        crate::cell_refs::reference_queries::model_loader_queue_model_by_name(
                            e,
                            crate::word_as(this),
                            crate::word_as(name),
                            crate::word_as(key),
                            crate::word_as(parent),
                            crate::word_as(0u32),
                            crate::word_as(1u32),
                            crate::word_as(0u32),
                            crate::word_as(0u32)
                        )
                    ; words this, name, key, parent, 0u32, 1u32, 0u32, 0u32);
                } else {
                    let entry = {
                        let parameters = args![entries, index];
                        e.inline_helper().call(0x0044_64c0, &parameters).u32()
                    };
                    engine_core::typed_call!(
                        crate::cell_refs::FAMILY,
                        0x0044_42c0,
                        crate::cell_refs::reference_queries::modelloader_invoke_frame_bytes(
                            e,
                            crate::word_as(this),
                            crate::word_as(name),
                            crate::word_as(entry),
                            crate::word_as(key),
                            crate::word_as(parent),
                            crate::word_as(0u32),
                            crate::word_as(1u32),
                            crate::word_as(0u32),
                            crate::word_as(0u32)
                        )
                    ; words this, name, entry, key, parent, 0u32, 1u32, 0u32, 0u32);
                }
            });
        }
        index += 1;
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
    }
}

// Typed from 00446500
pub fn drain_file_list(e: &mut Engine, this: Ptr, list: Ptr, key: u32, parent: Ptr, prefix: u32) {
    let mut node = list.addr();
    while node != 0 {
        let item = node_item(e, node);
        if item == 0 {
            node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
            continue;
        }
        with_prefixed_name(e, prefix, item, |e, name| {
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0044_46a0,
                crate::cell_refs::model_requests::queue_keyframe(
                    e,
                    crate::word_as(this),
                    crate::word_as(name),
                    crate::word_as(key),
                    crate::word_as(parent)
                )
            );
        });
        engine_core::typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, crate::word_as(item))
        );
        engine_core::typed_call!(
            crate::sky::FAMILY,
            0x0063_f7b0,
            crate::sky::runs::pop_first_node(e, crate::word_as(node))
        );
    }
}

// Typed from 004465f0
pub fn deliver_animation_model(
    e: &mut Engine,
    this: Ptr,
    list: Ptr,
    animation: Ptr,
    key: u32,
    parent: Ptr,
    prefix: u32,
) {
    if list.is_null() || animation.is_null() {
        return;
    }
    if node_item(e, list.addr()) == 0 {
        return;
    }
    e.with_stack(4, |e, scope| {
        engine_core::typed_call!(crate::scene::FAMILY, 0x0040_4eb0, crate::scene::helpers::scope_enter(e, crate::word_as(scope), crate::word_as(REPLACEMENT_CONTEXT), 1u8, crate::word_as(TASKS_MODEL_LOADER_SOURCE), crate::word_as(REPLACEMENT_SOURCE_LINE)); words scope, REPLACEMENT_CONTEXT, 1u32, TASKS_MODEL_LOADER_SOURCE, REPLACEMENT_SOURCE_LINE);
        e.with_stack(4, |e, queued_list| {
            engine_core::typed_call!(crate::forms::FAMILY, 0x0052_8cb0, crate::forms::fallout_shared::store_counted(e, crate::word_as(queued_list), 0u32));
            let kf_map = e.mem.u32(this.addr() + 4);
            let list_map = e.mem.u32(this.addr() + 0x14);
            let mut node = list.addr();
            while node != 0 {
                let item = node_item(e, node);
                if item == 0 {
                    node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
                    continue;
                }
                with_prefixed_name(e, prefix, item, |e, name| {
                    let (found, model) = e.with_stack(4, |e, out| {
                        let hit = e.vcall(kf_map, 8, &args![name, out]).bool();
                        (hit, e.mem.u32(out.addr()))
                    });
                    if found {
                        engine_core::typed_call!(crate::animation::FAMILY, 0x0049_0fa0, crate::animation::anim_object::queue_kf_model(e, crate::word_as(animation), crate::word_as(model)));
                        return;
                    }
                    if typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, queued_list)) == 0
                        && !e.vcall(list_map, 8, &args![animation, queued_list]).bool()
                    {
                        let block = engine_core::typed_call!(crate::crt::FAMILY, 0x0040_1000, crate::crt::crt_a::operator_new(e, crate::word_as(QUEUED_REPLACEMENT_KF_LIST_SIZE))).addr();
                        let created = if block != 0 {
                            engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0044_69c0, crate::cell_refs::lifecycle::modelloader_construct_2(e, crate::word_as(Ptr::<()>::new(block)), crate::word_as(animation), crate::word_as(key))).addr()
                        } else {
                            0
                        };
                        engine_core::typed_call!(crate::cell_refs::FAMILY, 0x006f_74f0, crate::cell_refs::queue::task_pointer_assign(e, crate::word_as(queued_list), crate::word_as(created)));
                    }
                    let block = engine_core::typed_call!(crate::crt::FAMILY, 0x0040_1000, crate::crt::crt_a::operator_new(e, crate::word_as(QUEUED_REPLACEMENT_KF_SIZE))).addr();
                    let kf = if block != 0 {
                        let owner =
                            typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, queued_list));
                        engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0043_e8b0, crate::cell_refs::operations::modelloader_construct_6(e, crate::word_as(block), crate::word_as(name), crate::word_as(key), crate::word_as(animation), crate::word_as(owner))).addr()
                    } else {
                        0
                    };
                    e.with_stack(4, |e, kf_pointer| {
                        engine_core::typed_call!(crate::forms::FAMILY, 0x0052_8cb0, crate::forms::fallout_shared::store_counted(e, crate::word_as(kf_pointer), crate::word_as(kf)));
                        let owner =
                            typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, queued_list));
                        let child =
                            typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, kf_pointer));
                        engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0044_3aa0, crate::cell_refs::operations::modelloader_call_member_task_pointer_assign(e, crate::word_as(child), crate::word_as(owner)));
                        let child =
                            typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, kf_pointer));
                        e.vcall(child, 0x20, &args![]);
                        engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0044_cbf0, crate::cell_refs::queue::task_pointer_release(e, crate::word_as(kf_pointer)));
                    });
                });
                engine_core::typed_call!(crate::draw_f::FAMILY, 0x0040_1030, crate::draw_f::memory::operator_delete(e, crate::word_as(item)));
                engine_core::typed_call!(crate::sky::FAMILY, 0x0063_f7b0, crate::sky::runs::pop_first_node(e, crate::word_as(node)));
            }
            let queued = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, queued_list));
            if queued == 0
                || engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0044_6990, crate::cell_refs::methods::modelloader_get_p_children(e, crate::word_as(Ptr::<()>::new(queued))))
                    == 0
            {
                engine_core::typed_call!(crate::cell_refs::FAMILY, 0x006f_74f0, crate::cell_refs::queue::task_pointer_assign(e, crate::word_as(queued_list), 0u32));
            } else {
                let queued =
                    typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, queued_list));
                engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0044_3aa0, crate::cell_refs::operations::modelloader_call_member_task_pointer_assign(e, crate::word_as(queued), crate::word_as(parent)));
                e.vcall(list_map, 0x10, &args![animation, queued_list, 1u32]);
                let queued =
                    typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, queued_list));
                engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0044_9150, crate::cell_refs::loader_members::task_set_state_5(e, crate::word_as(queued)));
                let queued =
                    typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, queued_list));
                e.vcall(queued, 0x28, &args![]);
            }
            engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0044_cbf0, crate::cell_refs::queue::task_pointer_release(e, crate::word_as(queued_list)));
        });
        engine_core::typed_call!(crate::scene::FAMILY, 0x0040_4ee0, crate::scene::helpers::scope_leave(e, crate::word_as(scope)));
    });
}

// Typed from 00447080
#[allow(clippy::too_many_arguments)]
pub fn model_loader_load_file(
    e: &mut Engine,
    this: Ptr,
    name: u32,
    lod_fade_mult: u32,
    first_flag: u8,
    _unused_4: u32,
    override_flag: u8,
    no_reference: u8,
) -> Ptr {
    let map = e.mem.u32(this.addr());
    let (found, mut model) = e.with_stack(4, |e, out| {
        let hit = e.vcall(map, 8, &args![name, out]).bool();
        (hit, e.mem.u32(out.addr()))
    });
    if !found {
        model = e.with_stack(<QueuedModel as Layout>::SIZE, |e, task| {
            engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0043_c6e0, crate::cell_refs::operations::modelloader_construct_3(e, crate::word_as(task), crate::word_as(name), 0u32, crate::word_as(lod_fade_mult), crate::word_as(first_flag), crate::word_as(0u8)); words task, name, 0u32, lod_fade_mult, first_flag, 0u8);
            engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0044_3ff0, crate::cell_refs::methods::modelloader_call_member_queued_model_set_flag_bit_20(e, crate::word_as(task), crate::word_as(override_flag)); words task, override_flag);
            engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0044_7190, crate::cell_refs::methods::modelloader_call_member_set_flag_bit_10(e, crate::word_as(task.cast::<()>()), crate::word_as(1u8)); words task.cast::<()>(), 1u8);
            engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0043_ccf0, crate::cell_refs::model_requests::queued_model_run(e, crate::word_as(task)));
            engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0043_d180, crate::cell_refs::model_requests::queued_model_finish(e, crate::word_as(task)));
            let loaded = typed_call!(
                leaf::FAMILY,
                0x0055_9450,
                leaf::word_at_0(e, task.byte_add(QueuedModel::spModel.off))
            );
            engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0043_c830, crate::cell_refs::operations::modelloader_destruct_3(e, crate::word_as(task)));
            loaded
        });
    } else if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0044_3190,
        crate::cell_refs::methods::modelloader_address_of_i_ref_count(e, crate::word_as(model))
    ))
    .u32()
        == 0
    {
        e.call(LOG_MESSAGE, &args![LOAD_FILE_ZERO_REFERENCE_MESSAGE, name]);
    }
    if model == 0 {
        return Ptr::NULL;
    }
    if no_reference == 0 {
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0092_c870,
            crate::cell_refs::queue::add_ref(e, crate::word_as(model))
        );
    }
    let tasks_object = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0043_b230,
        crate::dispatch::scene::first_controller(e, crate::word_as(model))
    ))
    .ptr();

    if e.jip_patches() & engine_core::extend::jip_patches::INSTALLED != 0 {
        e.site(0x0044_7155, &[tasks_object.addr()]);
    }
    tasks_object
}

// Typed from 004471c0
pub fn model_loader_load_kf(e: &mut Engine, this: Ptr, name: u32) -> Ptr {
    let map = e.mem.u32(this.addr() + 4);
    let (found, mut model) = e.with_stack(4, |e, out| {
        let hit = e.vcall(map, 8, &args![name, out]).bool();
        (hit, e.mem.u32(out.addr()))
    });
    if !found {
        model = e.with_stack(QUEUED_KF_SIZE, |e, task| {
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0043_e0f0,
                crate::cell_refs::operations::queued_kf_queued_kf(
                    e,
                    crate::word_as(task),
                    crate::word_as(name),
                    0u32
                )
            );
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0043_e2a0,
                crate::cell_refs::model_requests::queued_kf_run(e, crate::word_as(task))
            );
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0043_e4b0,
                crate::cell_refs::operations::queued_kf_finish(e, crate::word_as(task))
            );
            let loaded = typed_call!(
                leaf::FAMILY,
                0x0055_9450,
                leaf::word_at_0(e, task.byte_add(QueuedKF::spKFModel.off))
            );
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0043_e1b0,
                crate::cell_refs::operations::queued_file_entry_destruct(e, crate::word_as(task))
            );
            loaded
        });
    } else if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0044_31b0,
        crate::cell_refs::methods::modelloader_address_of_i_ref_count_2(e, crate::word_as(model))
    ))
    .u32()
        == 0
    {
        e.call(LOG_MESSAGE, &args![LOAD_KF_ZERO_REFERENCE_MESSAGE, name]);
    }
    if model != 0 {
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_be10,
            crate::cell_refs::methods::modelloader_call_member_interlocked_increment(
                e,
                crate::word_as(model)
            )
        );
    }
    Ptr::new(model)
}

// Typed from 004472a0
pub fn model_loader_find_model(e: &mut Engine, this: Ptr, name: u32, out: Ptr) -> bool {
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0044_aed0,
        crate::cell_refs::methods::ni_pointer_model_assign(
            e,
            crate::word_as(out),
            engine_core::Ptr::new(0)
        )
    );
    let map = e.mem.u32(this.addr());
    let (found, model) = e.with_stack(4, |e, slot| {
        let hit = e.vcall(map, 8, &args![name, slot]).bool();
        (hit, e.mem.u32(slot.addr()))
    });
    if found {
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0044_aed0,
            crate::cell_refs::methods::ni_pointer_model_assign(
                e,
                crate::word_as(out),
                crate::word_as(model)
            )
        );
    }
    found
}

// Typed from 00447330
pub fn model_loader_build_kf_file_list(
    e: &mut Engine,
    this: Ptr,
    path: u32,
    locomotion: u8,
    append_creature: u8,
    creature: u32,
) -> u32 {
    e.with_stack(4, |e, scope| {
        engine_core::typed_call!(crate::scene::FAMILY, 0x0040_4eb0, crate::scene::helpers::scope_enter(e, crate::word_as(scope), crate::word_as(REPLACEMENT_CONTEXT), 1u8, crate::word_as(TASKS_MODEL_LOADER_SOURCE), crate::word_as(KF_LIST_SOURCE_LINE)); words scope, REPLACEMENT_CONTEXT, 1u32, TASKS_MODEL_LOADER_SOURCE, KF_LIST_SOURCE_LINE);
        let manager = e.global::<u32>(IDLE_MANAGER);
        let known = manager != 0
            && engine_core::typed_call!(crate::forms::FAMILY, 0x0060_0700, crate::forms::idle_manager::root_filename_list(e, crate::word_as(manager), crate::word_as(path), crate::word_as(0u32)))
                != 0;
        let result = if known {
            let mut list = 0;
            if creature == ROOT_LIST_COUNT {
                for index in 0..ROOT_LIST_COUNT {
                    let source = engine_core::typed_call!(crate::forms::FAMILY, 0x0060_0700, crate::forms::idle_manager::root_filename_list(e, crate::word_as(manager), crate::word_as(path), crate::word_as(index)));
                    if list == 0 {
                        list = {let parameters=args![this, source, 0]; e.inline_helper().call(0x0044_7850,&parameters).u32()};
                    } else {
                        {let parameters=args![this, source, list]; e.inline_helper().call(0x0044_7850,&parameters).u32()};
                    }
                }
            } else if creature != 0 && append_creature != 0 {
                let source = engine_core::typed_call!(crate::forms::FAMILY, 0x0060_0700, crate::forms::idle_manager::root_filename_list(e, crate::word_as(manager), crate::word_as(path), crate::word_as(0u32)));
                list = {let parameters=args![this, source, 0]; e.inline_helper().call(0x0044_7850,&parameters).u32()};
                let source = engine_core::typed_call!(crate::forms::FAMILY, 0x0060_0700, crate::forms::idle_manager::root_filename_list(e, crate::word_as(manager), crate::word_as(path), crate::word_as(creature)));
                {let parameters=args![this, source, list]; e.inline_helper().call(0x0044_7850,&parameters).u32()};
            } else {
                let source = engine_core::typed_call!(crate::forms::FAMILY, 0x0060_0700, crate::forms::idle_manager::root_filename_list(e, crate::word_as(manager), crate::word_as(path), crate::word_as(creature)));
                list = {let parameters=args![this, source, 0]; e.inline_helper().call(0x0044_7850,&parameters).u32()};
            }
            list
        } else {
            build_kf_file_list_from_disk(e, this, path, locomotion != 0)
        };
        engine_core::typed_call!(crate::scene::FAMILY, 0x0040_4ee0, crate::scene::helpers::scope_leave(e, crate::word_as(scope)));
        result
    })
}

// Typed from 00447980
pub fn begin_queued_file(e: &mut Engine, _this: Ptr, first: u32, second: u32) {
    let block = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, crate::word_as(QUEUED_REPLACEMENT_KF_SIZE))
    )
    .addr();
    let task = if block != 0 {
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_d540,
            crate::cell_refs::operations::modelloader_construct_5(
                e,
                crate::word_as(block),
                crate::word_as(first),
                4u32,
                crate::word_as(second)
            )
        )
        .addr()
    } else {
        0
    };
    e.with_stack(4, |e, pointer| {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0052_8cb0,
            crate::forms::fallout_shared::store_counted(
                e,
                crate::word_as(pointer),
                crate::word_as(task)
            )
        );
        let queued = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, pointer));
        e.vcall(queued, QUEUED_RUN_SLOT, &args![]);
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0044_cbf0,
            crate::cell_refs::queue::task_pointer_release(e, crate::word_as(pointer))
        );
    });
}

// Typed from 00447a40
pub fn model_loader_queue_face_gen_file(
    e: &mut Engine,
    this: Ptr,
    name: u32,
    key: u32,
    parent: u32,
    flag: u32,
) {
    e.with_stack(4, |e, loaded| {
        let found = {
            let parameters = args![this, name];
            e.inline_helper().call(0x0044_83a0, &parameters).u32()
        };
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0044_b0c0,
            crate::cell_refs::operations::modelloader_construct_15(
                e,
                crate::word_as(loaded),
                crate::word_as(found)
            )
        );
        if typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, loaded)) == 0 {
            let block = allocate_task_block(e);
            let task = if block != 0 {
                engine_core::typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0044_1f80,
                    crate::cell_refs::operations::modelloader_construct_13(
                        e,
                        crate::word_as(block),
                        crate::word_as(name),
                        crate::word_as(key),
                        crate::word_as(flag)
                    )
                )
                .addr()
            } else {
                0
            };
            start_queued_task(e, task, parent, QUEUED_RUN_SLOT);
        } else if parent != 0 {
            let block = allocate_task_block(e);
            let task = if block != 0 {
                let file = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, loaded));
                engine_core::typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0044_20b0,
                    crate::cell_refs::operations::queued_file_load_construct(
                        e,
                        crate::word_as(block),
                        crate::word_as(file),
                        crate::word_as(key)
                    )
                )
                .addr()
            } else {
                0
            };
            start_queued_task(e, task, parent, QUEUED_CACHED_RUN_SLOT);
        }
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0044_b160,
            crate::cell_refs::operations::modelloader_destruct_9(e, crate::word_as(loaded))
        );
    });
}

// Typed from 00447bf0
pub fn model_loader_queue_egm_file(
    e: &mut Engine,
    this: Ptr,
    model: Ptr,
    key: u32,
    parent: u32,
    kind: u32,
) {
    e.with_stack(4, |e, first| {
        engine_core::typed_call!(
            crate::animation::FAMILY,
            0x0063_3c90,
            crate::animation::queued::pointer_init(
                e,
                crate::word_as(first),
                engine_core::Ptr::new(0)
            )
        );
        e.with_stack(4, |e, second| {
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0044_b270,
                crate::cell_refs::operations::modelloader_construct_16(
                    e,
                    crate::word_as(second),
                    engine_core::Ptr::new(0)
                )
            );
            let queue = FaceGenQueue {
                this,
                first,
                second,
                key,
                parent,
            };
            e.with_stack(TASKS_PATH_BUFFER_SIZE, |e, path| {
                engine_core::typed_call!(
                    crate::crt::FAMILY,
                    0x0040_6d30,
                    crate::crt::game_wrappers::strcpy_s(
                        e,
                        crate::word_as(path),
                        crate::word_as(TASKS_PATH_BUFFER_SIZE),
                        crate::word_as(MESHES_PREFIX)
                    )
                );
                let model_path = e.vcall(model.addr(), 0x14, &args![]).u32();
                engine_core::typed_call!(
                    crate::crt::FAMILY,
                    0x0040_6d50,
                    crate::crt::game_wrappers::strcat_s(
                        e,
                        crate::word_as(path),
                        crate::word_as(TASKS_PATH_BUFFER_SIZE),
                        crate::word_as(model_path)
                    )
                );
                if kind == 9 {
                    for index in 0..2u32 {
                        queue_egm_part(e, &queue, path.addr(), index);
                    }
                } else {
                    queue_egm_part(e, &queue, path.addr(), u32::MAX);
                }
            });
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0044_b2c0,
                crate::cell_refs::operations::modelloader_destruct_10(e, crate::word_as(second))
            );
        });
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0045_cec0,
            crate::dispatch::refs::release_held(e, crate::word_as(first))
        );
    });
}

// Typed from 00448080
pub fn model_loader_queue_tri_file(
    e: &mut Engine,
    this: Ptr,
    model: Ptr,
    key: u32,
    parent: u32,
    _unused_4: u32,
) {
    e.with_stack(4, |e, first| {
        engine_core::typed_call!(crate::animation::FAMILY, 0x0063_3c90, crate::animation::queued::pointer_init(e, crate::word_as(first), engine_core::Ptr::new(0)));
        e.with_stack(4, |e, second| {
            engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0044_b270, crate::cell_refs::operations::modelloader_construct_16(e, crate::word_as(second), engine_core::Ptr::new(0)));
            e.with_stack(TASKS_PATH_BUFFER_SIZE, |e, path| {
                engine_core::typed_call!(crate::crt::FAMILY, 0x0040_6d30, crate::crt::game_wrappers::strcpy_s(e, crate::word_as(path), crate::word_as(TASKS_PATH_BUFFER_SIZE), crate::word_as(MESHES_PREFIX)));
                let model_path = e.vcall(model.addr(), 0x14, &args![]).u32();
                engine_core::typed_call!(crate::crt::FAMILY, 0x0040_6d50, crate::crt::game_wrappers::strcat_s(e, crate::word_as(path), crate::word_as(TASKS_PATH_BUFFER_SIZE), crate::word_as(model_path)));
                e.with_stack(8, |e, egm_name| {
                    engine_core::typed_call!(crate::magic::FAMILY, 0x0040_37b0, crate::magic::lifecycle::calendar_get_date_string(e, crate::word_as(egm_name)));
                    engine_core::typed_call!(crate::facegen::FAMILY, 0x0065_3520, crate::facegen::model_files::egm_file(e, crate::word_as(egm_name), crate::word_as(path), crate::word_as(u32::MAX)));
                    let mut found = face_gen_cache_lookup(e, egm_name, first, second);
                    if found {
                        found = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, first))
                            != 0
                            && typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, second))
                                != 0;
                    }
                    if found {
                        start_face_gen_pair(e, first, second, parent);
                    } else {
                        e.with_stack(8, |e, tri_name| {
                            engine_core::typed_call!(crate::magic::FAMILY, 0x0040_37b0, crate::magic::lifecycle::calendar_get_date_string(e, crate::word_as(tri_name)));
                            engine_core::typed_call!(crate::facegen::FAMILY, 0x0065_36d0, crate::facegen::model_files::tri_file(e, crate::word_as(tri_name), crate::word_as(path), crate::word_as(u32::MAX)));
                            let name = typed_call!(
                                leaf::FAMILY,
                                0x0055_9450,
                                leaf::word_at_0(e, tri_name)
                            );
                            typed_call!(crate::cell_refs::FAMILY, 0x0044_7a40, crate::cell_refs::model_requests::model_loader_queue_face_gen_file(e, this, name, key, parent, 1); inline);
                            engine_core::typed_call!(crate::magic::FAMILY, 0x0040_37d0, crate::magic::lifecycle::destruct(e, crate::word_as(tri_name)));
                        });
                    }
                    engine_core::typed_call!(crate::magic::FAMILY, 0x0040_37d0, crate::magic::lifecycle::destruct(e, crate::word_as(egm_name)));
                });
            });
            engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0044_b2c0, crate::cell_refs::operations::modelloader_destruct_10(e, crate::word_as(second)));
        });
        engine_core::typed_call!(crate::dispatch::FAMILY, 0x0045_cec0, crate::dispatch::refs::release_held(e, crate::word_as(first)));
    });
}

// Typed from 00448620
pub fn remove_unused_models(e: &mut Engine, this: Ptr, force: u8) {
    let main_loop = e.global::<u32>(MAIN_LOOP_FLAG_OBJECT);
    if force == 0
        && main_loop != 0
        && engine_core::typed_call!(
            crate::extra_data::FAMILY,
            0x0042_ce10,
            crate::extra_data::classes::flag_2_of_244(e, crate::word_as(main_loop))
        )
    {
        e.mem.set_u8(this.addr() + 0x2c, 1);
        return;
    }
    let models = e.mem.u32(this.addr());
    if models != 0 {
        e.with_stack(0x114, |e, iterator| {
            engine_core::typed_call!(
                crate::lockfree::FAMILY,
                0x0044_98e0,
                crate::lockfree::string_map::model_iterator_new(e, crate::word_as(iterator))
            );
            while !engine_core::typed_call!(
                crate::lockfree::FAMILY,
                0x006e_bde0,
                crate::lockfree::map::iterator_at_end(e, crate::word_as(iterator))
            ) {
                let (key, model) = e.with_stack(8, |e, out| {
                    let found = e
                        .call(
                            MODEL_MAP_NEXT_ENTRY,
                            &args![models, iterator, out, out.addr() + 4, 1u32],
                        )
                        .bool();
                    (
                        e.mem.u32(out.addr()),
                        if found { e.mem.u32(out.addr() + 4) } else { 0 },
                    )
                });
                if model != 0
                    && engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                        crate::cell_refs::FAMILY,
                        0x0044_3190,
                        crate::cell_refs::methods::modelloader_address_of_i_ref_count(
                            e,
                            crate::word_as(model)
                        )
                    ))
                    .u32()
                        == 0
                {
                    e.vcall(models, 0x14, &args![key]);
                    engine_core::typed_call!(
                        crate::cell_refs::FAMILY,
                        0x0044_31f0,
                        crate::cell_refs::destroy::modelloader_scalar_deleting_destructor_10(
                            e,
                            crate::word_as(model),
                            1u32
                        )
                    );
                }
            }
            engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x0044_31d0,
                crate::dispatch::forward::modelloader_forward_model_iterator_base_destruct(
                    e,
                    crate::word_as(iterator)
                )
            );
        });
    }
    let kf_models = e.mem.u32(this.addr() + 4);
    if kf_models != 0 {
        e.with_stack(0x114, |e, iterator| {
            engine_core::typed_call!(
                crate::lockfree::FAMILY,
                0x0044_9960,
                crate::lockfree::string_map::kf_iterator_new(e, crate::word_as(iterator))
            );
            while !engine_core::typed_call!(
                crate::lockfree::FAMILY,
                0x006e_bde0,
                crate::lockfree::map::iterator_at_end(e, crate::word_as(iterator))
            ) {
                let (key, model) = e.with_stack(8, |e, out| {
                    let found = e
                        .call(
                            MODEL_MAP_NEXT_ENTRY,
                            &args![kf_models, iterator, out, out.addr() + 4, 1u32],
                        )
                        .bool();
                    (
                        e.mem.u32(out.addr()),
                        if found { e.mem.u32(out.addr() + 4) } else { 0 },
                    )
                });
                if model != 0
                    && engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                        crate::cell_refs::FAMILY,
                        0x0044_31b0,
                        crate::cell_refs::methods::modelloader_address_of_i_ref_count_2(
                            e,
                            crate::word_as(model)
                        )
                    ))
                    .u32()
                        == 0
                {
                    let mut remove = true;
                    if engine_core::typed_call!(
                        crate::scene::FAMILY,
                        0x0055_85e0,
                        crate::scene::frame::held_at_8(e, crate::word_as(model))
                    ) != 0
                    {
                        let owner = engine_core::typed_call!(
                            crate::scene::FAMILY,
                            0x0055_85e0,
                            crate::scene::frame::held_at_8(e, crate::word_as(model))
                        );
                        if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                            crate::animation::FAMILY,
                            0x005f_2420,
                            crate::animation::anim_group::kind(e, crate::word_as(owner))
                        ))
                        .i32()
                            >= 0x5c
                        {
                            let owner = engine_core::typed_call!(
                                crate::scene::FAMILY,
                                0x0055_85e0,
                                crate::scene::frame::held_at_8(e, crate::word_as(model))
                            );
                            if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                                crate::animation::FAMILY,
                                0x005f_2420,
                                crate::animation::anim_group::kind(e, crate::word_as(owner))
                            ))
                            .i32()
                                < 0x66
                            {
                                remove = false;
                            }
                        }
                    }
                    if remove {
                        e.vcall(kf_models, 0x14, &args![key]);
                        engine_core::typed_call!(
                            crate::cell_refs::FAMILY,
                            0x0044_3240,
                            crate::cell_refs::destroy::modelloader_scalar_deleting_destructor_11(
                                e,
                                crate::word_as(model),
                                1u32
                            )
                        );
                    }
                }
            }
            engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x0044_3220,
                crate::dispatch::forward::modelloader_forward_kf_iterator_base_destruct(
                    e,
                    crate::word_as(iterator)
                )
            );
        });
    }
    e.mem.set_u8(this.addr() + 0x2c, 0);
}

// Typed from 00448a90
pub fn model_loader_load_addons(e: &mut Engine, this: Ptr, node: u32) {
    if node == 0 {
        return;
    }
    if engine_core::typed_call!(
        crate::draw_f::FAMILY,
        0x0043_b300,
        crate::draw_f::helpers::is_kind_of(
            e,
            crate::word_as(ADDON_NODE_TYPE),
            crate::word_as(node)
        )
    ) {
        let index = engine_core::typed_call!(
            crate::ai::FAMILY,
            0x009e_e040,
            crate::ai::operations::dialogue_package_get_actor_started_conversation(
                e,
                crate::word_as(node)
            )
        )
        .addr();
        let handler = e.global::<u32>(TASKS_DATA_HANDLER);
        let addon = e
            .call(DATA_HANDLER_GET_ADDON_NODE, &args![handler, index])
            .u32();
        if addon != 0
            && !engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0044_8bf0,
                crate::cell_refs::loader_members::addon_flag_0(e, crate::word_as(addon))
            )
        {
            let models = e.mem.u32(this.addr());
            e.with_stack(4, |e, found| {
                let name = e.vcall(addon + 0x30, 0x14, &args![]).u32();
                if !e.vcall(models, 8, &args![name, found]).bool() {
                    let name = e.vcall(addon + 0x30, 0x14, &args![]).u32();
                    let loaded = engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0044_7080, crate::cell_refs::model_requests::model_loader_load_file(e, crate::word_as(this), crate::word_as(name), 0u32, 1u8, 0u32, 0u8, 0u8); words this, name, 0u32, 1u32, 0u32, 0u32, 0u32);
                    if !loaded.is_null() {
                        let name = e.vcall(addon + 0x30, 0x14, &args![]).u32();
                        if e.vcall(models, 8, &args![name, found]).bool() {
                            let model = e.mem.u32(found.addr());
                            engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0043_acb0, crate::cell_refs::methods::modelloader_call_member_interlocked_decrement(e, crate::word_as(model)));
                        }
                    }
                }
            });
        }
    }

    let mut index = 0;
    while index < engine_core::typed_call!(crate::dispatch::FAMILY, 0x0043_b480, crate::dispatch::scene::child_count(e, crate::word_as(node)); registers node).u32() {
        let child = engine_core::typed_call!(crate::dispatch::FAMILY, 0x0043_b4a0, crate::dispatch::scene::child(e, crate::word_as(node), crate::word_as(index))).addr();
        if child != 0 {
            let sub = e.vcall(child, 0xc, &args![]).u32();
            if sub != 0 {
                typed_call!(crate::cell_refs::FAMILY, 0x0044_8a90, crate::cell_refs::model_requests::model_loader_load_addons(e, this, sub); inline);
            }
        }
        index += 1;
    }
}

pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0043_ace0, model_init_model(Ptr<Model>, u32, Ptr, u8, u8)),
        entry!(0x0043_b7e0, finish_keyframe_model(Ptr<KFModel>, u32)),
        entry!(0x0043_c150, queued_texture_run(Ptr<QueuedTexture>)),
        entry!(0x0043_c530, palette_bucket(u32) -> u32),
        entry!(
            0x0043_cb50,
            queued_model_queue_me_ov2(Ptr<QueuedModel>, u32)
        ),
        entry!(0x0043_cc60, task_priority_byte(Ptr<IOTask>) -> u8),
        entry!(0x0043_cc80, task_key(Ptr<IOTask>) -> u64),
        entry!(0x0043_cca0, shifted_task_key(Ptr) -> u64),
        entry!(0x0043_ccf0, queued_model_run(Ptr<QueuedModel>)),
        entry!(0x0043_d180, queued_model_finish(Ptr<QueuedModel>)),
        entry!(0x0043_d6b0, queue_post_process(Ptr, Ptr<IOTask>)),
        entry!(
            0x0043_d750,
            queued_tree_billboard_create_billboard(Ptr<QueuedTreeBillboard>)
        ),
        entry!(0x0043_db70, io_task_generate_key(Ptr<IOTask>)),
        entry!(0x0043_dbb0, pack_task_key(Ptr<IOTask>, i8, u32, u8, u16)),
        entry!(
            0x0043_dc70,
            queued_magic_item_queue_me(Ptr<QueuedMagicItem>)
        ),
        entry!(0x0043_e2a0, queued_kf_run(Ptr<QueuedKF>)),
        entry!(0x0043_f120, queued_helmet_queue_me(Ptr<QueuedHelmet>)),
        entry!(0x0043_f220, biped_slot(Ptr, u32) -> Ptr),
        entry!(0x0043_f240, queued_helmet_run(Ptr<QueuedHelmet>)),
        entry!(0x0043_f2f0, queued_helmet_check_finished(Ptr<QueuedHelmet>)),
        entry!(0x0043_f850, ni_matrix3_make_y_rotation(Ptr, f32)),
        entry!(0x0043_fb80, queued_helmet_attach(Ptr<QueuedHelmet>)),
        entry!(0x0043_fed0, queued_reference_queue_me(Ptr<QueuedReference>)),
        entry!(
            0x0044_0050,
            queued_reference_queue_models(Ptr<QueuedReference>)
        ),
        entry!(
            0x0044_0190,
            queued_reference_use_distant_3d(Ptr<QueuedReference>)
        ),
        entry!(0x0044_05d0, set_task_priority(Ptr<IOTask>, u8)),
        entry!(
            0x0044_0780,
            queued_reference_check_finished(Ptr<QueuedReference>)
        ),
        entry!(
            0x0044_0a90,
            queued_reference_background_clone(Ptr<QueuedReference>) -> bool
        ),
        entry!(0x0044_0ed0, queued_tree_queue_models(Ptr<QueuedReference>)),
        entry!(0x0044_1130, bs_shader_property_set_flag(Ptr, u32, u8)),
        entry!(0x0044_1e40, queued_file_load_run(Ptr<QueuedFileLoad>)),
        entry!(
            0x0044_2350,
            background_clone_thread_thread_update(Ptr<BackgroundCloneThread>)
        ),
        entry!(
            0x0044_2650,
            model_loader_model_loader(Ptr<ModelLoader>) -> Ptr<ModelLoader>
        ),
        entry!(0x0044_2aa0, model_loader_destructor(Ptr<ModelLoader>)),
        entry!(
            0x0044_3540,
            take_over_task(Ptr<ModelLoader>, u32, i32, Ptr) -> bool
        ),
        entry!(
            0x0044_36c0,
            model_loader_queue_texture(Ptr<ModelLoader>, u32, i32, Ptr) -> bool
        ),
        entry!(
            0x0044_3af0,
            model_loader_queue_texture_ov2(Ptr<ModelLoader>, u32, i32, Ptr) -> bool
        ),
        entry!(
            0x0044_3dc0,
            queue_form_model(Ptr<ModelLoader>, Ptr, Ptr, u32, Ptr, u32, u8, u8, u8, f32)
        ),
        entry!(
            0x0044_40d0,
            queue_named_model(Ptr<ModelLoader>, u32, Ptr, u32, Ptr, u32, u8, u8, u8)
        ),
        entry!(
            0x0044_4350,
            queue_model_with_context(Ptr<ModelLoader>, u32, u32, Ptr, u32, Ptr, u32, u8, u8, u8)
        ),
        entry!(
            0x0044_45c0,
            queue_tree_model(Ptr<ModelLoader>, Ptr, Ptr, Ptr, u32, Ptr, u32)
        ),
        entry!(
            0x0044_46a0,
            queue_keyframe(Ptr<ModelLoader>, u32, u32, Ptr) -> bool
        ),
        entry!(
            0x0044_4f10,
            queue_paired_task(Ptr<ModelLoader>, u32, u32, u32)
        ),
        entry!(
            0x0044_4fe0,
            queue_child_task(Ptr<ModelLoader>, u32, Ptr, u32, Ptr)
        ),
        entry!(
            0x0044_50c0,
            queue_helmet(Ptr<ModelLoader>, Ptr, Ptr, u32, Ptr, u32)
        ),
        entry!(
            0x0044_5200,
            queue_idle_animation(Ptr<ModelLoader>, u32, u32, u32, u32) -> u32
        ),
        entry!(0x0044_5370, release_keyframe(Ptr<ModelLoader>, u32, u8)),
        entry!(
            0x0044_5a10,
            model_loader_queue_animations(Ptr, Ptr, u32, Ptr, Ptr, u8, u8)
        ),
        entry!(0x0044_63b0, queue_models(Ptr, Ptr, Ptr, u32, Ptr, u32)),
        entry!(0x0044_6500, drain_file_list(Ptr, Ptr, u32, Ptr, u32)),
        entry!(
            0x0044_65f0,
            deliver_animation_model(Ptr, Ptr, Ptr, u32, Ptr, u32)
        ),
        entry!(0x0044_7080, model_loader_load_file(Ptr, u32, u32, u8, u32, u8, u8) -> Ptr),
        entry!(0x0044_71c0, model_loader_load_kf(Ptr, u32) -> Ptr),
        entry!(0x0044_72a0, model_loader_find_model(Ptr, u32, Ptr) -> bool),
        entry!(0x0044_7330, model_loader_build_kf_file_list(Ptr, u32, u8, u8, u32) -> u32),
        entry!(0x0044_7980, begin_queued_file(Ptr, u32, u32)),
        entry!(
            0x0044_7a40,
            model_loader_queue_face_gen_file(Ptr, u32, u32, u32, u32)
        ),
        entry!(
            0x0044_7bf0,
            model_loader_queue_egm_file(Ptr, Ptr, u32, u32, u32)
        ),
        entry!(
            0x0044_8080,
            model_loader_queue_tri_file(Ptr, Ptr, u32, u32, u32)
        ),
        entry!(0x0044_8620, remove_unused_models(Ptr, u8)),
        entry!(0x0044_8a90, model_loader_load_addons(Ptr, u32)),
    ]
}
