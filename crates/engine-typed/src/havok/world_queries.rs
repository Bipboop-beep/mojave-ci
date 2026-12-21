//! World update queues, collision queries and character proxy motion.

use super::agents::profile_record;
use super::blend_controller::leave_scope;
use super::components::component_memory_router as memory_router;
use super::convex_transform_shape::{copy_bytes, mulps_lane};
use super::height_field_bv_tree::sse;
use crate::native::to_float;
use engine_core::prelude::*;
use engine_core::x87::rsqrt_estimate;
use engine_core::x87::x87_step;
layout! {

    pub struct BhkWorld: 0xa0 {

        0x0c pInfo: Ptr,

        0x10 pDebugger: Ptr,

        0x14 bAdded: bool,

        0x15 bEnabled: bool,

        0x16 bDebugDisplay: bool,

        0x18 iBatchAdd: u32,

        0x1c iBatchRemove: u32,

        0x2c pEntityBatch: Ptr,

        0x30 iEntityBatchCount: u32,

        0x34 pPhantomBatch: Ptr,

        0x38 iPhantomBatchCount: u32,

        0x3c pActionBatch: Ptr,

        0x40 iActionBatchCount: u32,

        0x44 pConstraintInstanceBatch: Ptr,

        0x48 iConstraintInstanceBatchCount: u32,

        0x4c pEntityRemoveBatch: Ptr,

        0x50 iEntityRemoveBatchCount: u32,

        0x60 origin: [f32; 4],

        0x70 entityListeners: Ptr,

        0x74 entityListenerCount: i32,

        0x7c debugColorData: Ptr,

        0x80 debugColorCount: u32,

        0x88 fOriginalTau: f32,

        0x8c fOriginalDamping: f32,
    }

    pub struct HkQuaternion: 0x10 {
        0x00 x: f32,
        0x04 y: f32,
        0x08 z: f32,
        0x0c w: f32,
    }

    pub struct BhkPickData: 0xb0 {
        0x80 rootCollidable: Ptr,
    }
}
layout! {

    pub struct HkpCharacterProxy: 0xC0 {

        0x00 vftable: u32,

        0x06 m_referenceCount: i16,

        0x08 entityListenerVftable: u32,

        0x0C phantomListenerVftable: u32,

        0x10 m_velocity: Inline<()>,

        0x20 m_oldDisplacement: Inline<()>,

        0x30 m_shapePhantom: Ptr,

        0x34 m_dynamicFriction: f32,

        0x38 m_staticFriction: f32,

        0x40 m_up: Inline<()>,

        0x50 m_extraUpStaticFriction: f32,

        0x54 m_extraDownStaticFriction: f32,

        0x58 m_keepDistance: f32,

        0x5C m_keepContactTolerance: f32,

        0x60 m_contactAngleSensitivity: f32,

        0x64 m_userPlanes: i32,

        0x68 m_maxCharacterSpeedForSolver: f32,

        0x6C m_characterStrength: f32,

        0x70 m_characterMass: f32,

        0x74 m_manifold: Ptr,

        0x78 m_manifoldSize: i32,

        0x7C m_manifoldCapacityAndFlags: u32,

        0x80 m_listeners: Ptr,

        0x84 m_listenersSize: i32,

        0x88 m_listenersCapacityAndFlags: u32,

        0x8C m_bodies: Ptr,

        0x90 m_bodiesSize: i32,

        0x94 m_bodiesCapacityAndFlags: u32,

        0x98 m_phantoms: Ptr,

        0x9C m_phantomsSize: i32,

        0xA0 m_phantomsCapacityAndFlags: u32,

        0xA4 m_maxSlopeCosine: f32,

        0xA8 m_penetrationRecoverySpeed: f32,

        0xAC m_maxCastIterations: i32,

        0xB0 m_refreshManifoldInCheckSupport: bool,
    }
}
layout! {pub struct BhkNiCollisionObject: 0x14 {

    0x08 m_pkSceneObject: Ptr,

    0x0c m_uFlags: u16,

    0x10 spWorldObject: Ptr,
}}
const ABS_MASK: u32 = 0x0101_7d10;
const ADD_REFERENCE: u32 = 0x00c9_0510;
const ALLOCATOR_VTABLE: u32 = 0x010c_3af8;
const ALL_CD_POINT_COLLECTOR_VTABLE: u32 = 0x0104_da28;
const BASE_ENTITY_LISTENER_VTABLE: u32 = 0x0102_f13c;
const BASE_PHANTOM_LISTENER_VTABLE: u32 = 0x0104_e3d0;
const BHK_STREAM_LOADERS: [(u32, u32); 54] = [
    (0x010c_40a0, 0x00c9_fe30), // "bhkBoxShape"
    (0x0109_bf34, 0x00cc_f890), // "bhkConvexListShape"
    (0x010c_408c, 0x00cc_f5d0), // "bhkConvexSweepShape"
    (0x010c_4074, 0x00cc_ea70), // "bhkConvexTransformShape"
    (0x010c_405c, 0x00cc_dd00), // "bhkConvexVerticesShape"
    (0x010c_4048, 0x00cc_d250), // "bhkCylinderShape"
    (0x010c_402c, 0x00cc_b9a0), // "bhkExtendedMeshShapeData"
    (0x010c_4014, 0x00cc_bd70), // "bhkExtendedMeshShape"
    (0x010c_4000, 0x00cb_7920), // "bhkMultiSphereShape"
    (0x010c_3ff0, 0x00ca_6670), // "bhkpMeshShape"
    (0x010c_3fdc, 0x00ca_6670), // "bhkNiTriStripsShape"
    (0x010c_3fc0, 0x00ca_53b0), // "bhkPackedNiTriStripsShape"
    (0x010c_3fa8, 0x00ca_34c0), // "hkPackedNiTriStripsData"
    (0x010c_3f98, 0x00cc_b200), // "bhkPlaneShape"
    (0x010c_3f88, 0x00ca_06d0), // "bhkSphereShape"
    (0x010c_3f74, 0x00cc_aa80), // "bhkTriangleShape"
    (0x010c_3f60, 0x00cc_9e60), // "bhkMoppBvTreeShape"
    (0x010c_3f4c, 0x00c8_c090), // "bhkTransformShape"
    (0x010c_3f3c, 0x00ca_ae30), // "bhkCapsuleShape"
    (0x010c_3f2c, 0x00c8_ae60), // "bhkListShape"
    (0x010c_3f10, 0x00cc_9700), // "bhkBallAndSocketConstraint"
    (0x010c_3ef0, 0x00cc_8dc0), // "bhkBallSocketConstraintChain"
    (0x010c_3edc, 0x00cb_dae0), // "bhkHingeConstraint"
    (0x010c_3ec0, 0x00cc_8520), // "bhkHingeLimitsConstraint"
    (0x010c_3eac, 0x00cc_7e70), // "bhkFixedConstraint"
    (0x010c_3e90, 0x00ca_a1c0), // "bhkLimitedHingeConstraint"
    (0x010c_3e78, 0x00cc_7500), // "bhkPrismaticConstraint"
    (0x010c_3e60, 0x00cc_67a0), // "bhkRagdollConstraint"
    (0x010c_3e44, 0x00cc_60b0), // "bhkRagdollLimitsConstraint"
    (0x010c_3e28, 0x00cc_5930), // "bhkStiffSpringConstraint"
    (0x010c_3e14, 0x00cc_5130), // "bhkWheelConstraint"
    (0x010c_3dfc, 0x00cc_4900), // "bhkBreakableConstraint"
    (0x010c_3de4, 0x00ca_99f0), // "bhkMalleableConstraint"
    (0x010c_3dcc, 0x00cc_42a0), // "bhkAngularDashpotAction"
    (0x010c_3db8, 0x00cc_3b30), // "bhkDashpotAction"
    (0x010c_3da8, 0x00cb_c5e0), // "bhkLiquidAction"
    (0x010c_3d90, 0x00c8_6de0), // "bhkMouseSpringAction"
    (0x010c_3d80, 0x00cc_33a0), // "bhkMotorAction"
    (0x010c_3d64, 0x00cb_84f0), // "bhkOrientHingedBodyAction"
    (0x010c_3d54, 0x00cc_2bc0), // "bhkSpringAction"
    (0x010c_3d44, 0x00c9_f5a0), // "bhkAabbPhantom"
    (0x010c_3a38, 0x00c6_5830), // "bhkCollisionObject"
    (0x010c_3d30, 0x00c8_7fc0), // "bhkPCollisionObject"
    (0x010c_3d18, 0x00cb_7640), // "bhkSPCollisionObject"
    (0x010c_3d00, 0x00c8_1730), // "bhkBlendCollisionObject"
    (0x010c_3cec, 0x00c9_b020), // "bhkBlendController"
    (0x010c_3cdc, 0x00c8_ed70), // "bhkRigidBody"
    (0x010c_3ccc, 0x00cb_39d0), // "bhkRigidBodyT"
    (0x010c_3cb4, 0x00c9_ef30), // "bhkSimpleShapePhantom"
    (0x010c_3c9c, 0x00cc_2410), // "bhkCachingShapePhantom"
    (0x010c_3c8c, 0x00cc_1ef0), // "bhkExtraData"
    (0x010c_3c78, 0x00cb_b0c0), // "bhkRagdollTemplate"
    (0x010c_3c60, 0x00cb_a2d0), // "bhkRagdollTemplateData"
    (0x010c_3c50, 0x00cc_1290), // "bhkPoseArray"
];
const CAPACITY_MASK: u32 = 0x3fff_ffff;
const CD_POINT_COLLECTOR_VTABLE: u32 = 0x0104_da3c;
const COLOUR_CALLBACK: u32 = 0x0126_7b64;
const COLOUR_HOOK_FLAG: u32 = 0x0126_80fc;
const DOUBLE_FOUR_TENTHS: u32 = 0x0102_90c0;
const DOUBLE_NEAR_ONE: u32 = 0x0106_d508;
const DOUBLE_NINE_TENTHS: u32 = 0x0106_b9e8;
const DOUBLE_TEN: u32 = 0x0102_0758;
const DOUBLE_TENTH: u32 = 0x0101_ffa0;
const DOUBLE_ZERO: u32 = 0x0101_2060;
const ENTITY_LISTENER_VTABLE: u32 = 0x010c_8488;
const FAR_DISTANCE: u32 = 0x0104_da48;
const FLOAT_HALF: u32 = 0x0101_6248;
const FLOAT_ONE: u32 = 0x0101_2068;
const FLOAT_PI: u32 = 0x0102_b3c8;
const FLOAT_THREE: u32 = 0x0101_7718;
const FLOAT_ZERO: u32 = 0x0101_1d78;
const GET_ALLOCATED_SIZE: u32 = 0x00d0_6f80;
const GLOBAL_ABSOLUTE_MASK: u32 = 0x0101_7d10;
const GLOBAL_ACQUIRE_FLAG: u32 = 0x0126_7b2c;
const GLOBAL_ADD_ENTITY_CHECK: u32 = 0x011b_0c44;
const GLOBAL_COLLISION_FILTER: u32 = 0x0126_77a8;
const GLOBAL_ENTITY_FLUSH_LIMIT: u32 = 0x011a_fe80;
const GLOBAL_ENTITY_REMOVE_PARTIAL_LIMIT: u32 = 0x011a_fe7c;
const GLOBAL_ISLAND_SPLIT_FLAG: u32 = 0x0126_7b44;
const GLOBAL_MEMORY_SYSTEM: u32 = 0x0126_77d4;
const GLOBAL_MULTITHREADED_SYSTEM: u32 = 0x0126_77d0;
const GLOBAL_PARTIAL_FLUSH_DONE: u32 = 0x0126_77a2;
const GLOBAL_PICK_COUNT_OVERRIDE: u32 = 0x0126_77a3;
const GLOBAL_PICK_LIMIT_ALTERNATE: u32 = 0x011a_fe78;
const GLOBAL_PICK_LIMIT_NORMAL: u32 = 0x011a_fe74;
const GLOBAL_PICK_LIMIT_SELECTOR: u32 = 0x0126_77cc;
const GLOBAL_SCHEDULED_DEBUGGER: u32 = 0x0126_77cd;
const GLOBAL_STEP_DELTA: u32 = 0x0126_77ac;
const GLOBAL_STEP_FACTOR: u32 = 0x011a_c3a0;
const GLOBAL_STEP_LENGTH: u32 = 0x011a_fe68;
const GLOBAL_STEP_SCALE: u32 = 0x0126_7b38;
const GLOBAL_STEP_TIME: u32 = 0x011a_fe64;
const GLOBAL_TOLERANCE: u32 = 0x0101_7d00;
const GLOBAL_UPDATING: u32 = 0x0126_77a0;
const GLOBAL_WORLD_COUNT: u32 = 0x0126_77a4;
const GLOBAL_WORLD_FLOAT: u32 = 0x0126_77c4;
const GLOBAL_WORLD_INTEGER: u32 = 0x0126_77c8;
const GLOBAL_ZERO_VECTOR: u32 = 0x0126_7e30;
const HALF: u32 = 0x0126_7e44;
const HAVOK_ADD_REFERENCE: u32 = 0x00c9_0510;
const HAVOK_RELEASE: u32 = 0x00c9_05b0;
const HEAP_ALLOC: u32 = 0x00aa_3e40;
const HEAP_FREE: u32 = 0x00aa_4060;
const HEAP_SINGLETON: u32 = 0x011f_6238;
const IMPORT_ENTER_CRITICAL_SECTION: u32 = 0x00fd_f05c;
const IMPORT_INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
const IMPORT_INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
const IMPORT_LEAVE_CRITICAL_SECTION: u32 = 0x00fd_f100;
const INLINE_EIGHT: u32 = 0x8000_0008;
const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
const LABEL_CHECK_SUPPORT: u32 = 0x010c_8520;
const LABEL_END: u32 = 0x010c_41f8;
const MINIMUM_LENGTH: u32 = 0x0101_7d00;
const NAME_LISTENERS: u32 = 0x010c_8444;
const NAME_MANIFOLD: u32 = 0x010c_8460;
const NAME_OVERLAPS: u32 = 0x010c_8450;
const NEGATIVE_EPSILON: u32 = 0x010c_8440;
const NI_TO_HAVOK: u32 = 0x0056_df80;
const NO_STORAGE: u32 = 0x8000_0000;
const ONES_VECTOR: u32 = 0x010e_c7f0;
const ONE_HUNDREDTH: u32 = 0x0101_3ea4;
const PHANTOM_LISTENER_VTABLE: u32 = 0x010c_8470;
const POOL_ALLOCATE: u32 = 0x00aa_3e40;
const POOL_FREE: u32 = 0x00aa_4060;
const POOL_OBJECT: u32 = 0x011f_6238;
const PROFILE_BEGIN_PICK_OBJECT: u32 = 0x010c_41fc;
const PROFILE_END: u32 = 0x010c_41f8;
const PROXY_PROPERTY_KEY: u32 = 0x1300;
const PROXY_VTABLE: u32 = 0x010c_84a4;
const RAY_CAST: u32 = 0x00ca_b3c0;
const RAY_COLLECTOR_VTABLE: u32 = 0x010c_3bd4;
const REFERENCED_OBJECT_VTABLE: u32 = 0x0102_e388;
const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
const ROOT_CD_POINT_SIZE: u32 = 0x70;
const ROUTER_NAME: u32 = 0x010c_53c4;
const SAME_POINT_DISTANCE: u32 = 0x0101_e2bc;
const SCOPE_WORD: u32 = 0x2b4;
const SLOT_GET_HK_WORLD: u32 = 0x94;
const SOLVER_TIME_STEP: u32 = 0x010c_42e8;
const STEP_CARRY: u32 = 0x0126_77b0;
const STEP_CARRY_SETTING: u32 = 0x0126_7b34;
const STEP_COUNT: u32 = 0x0126_77b4;
const STEP_DELTA: u32 = 0x011a_fe64;
const STEP_FIXED: u32 = 0x0126_7b38;
const STEP_FIXED_SCALE: u32 = 0x011a_c3a0;
const STEP_FORCE: u32 = 0x0126_7b4c;
const STEP_FRAME_DELTA: u32 = 0x011a_fe68;
const STEP_HALF: u32 = 0x0101_1588;
const STEP_MAX_DELTA: u32 = 0x010c_3c28;
const STEP_MODE: u32 = 0x0126_77b8;
const STEP_SIZE: u32 = 0x0126_77ac;
const STEP_SKIP_THRESHOLD: u32 = 0x010c_3c24;
const STEP_SMOOTHED: u32 = 0x011a_fe6c;
const STEP_SMOOTH_RATE: u32 = 0x011a_fe70;
const STEP_TWO_TO_32: u32 = 0x0109_9378;
const SUPPORT_LIMIT: u32 = 0x010c_851c;
const SURFACE_RECORD_SIZE: u32 = 0x30;
const THREAD_SECTION: u32 = 0x0126_7e48;
const TOLERANCE: u32 = 0x0101_7d00;
const TREE_DOUBLE: u32 = 0x0101_2070;
const TREE_FLOAT: u32 = 0x0101_8180;
const TYPE_CONSTRAINT: u32 = 0x0126_818c;
const TYPE_ENTITY_HOLDER: u32 = 0x0126_81c0;
const TYPE_HOLDER: u32 = 0x0120_43f8;
const TYPE_RAY_SHAPE: u32 = 0x0126_832c;
const TYPE_SCALED_HOLDER: u32 = 0x0126_7e64;
const TYPE_TRANSFORMED: u32 = 0x0126_83c8;
const VTABLE_ARRAY: u32 = 0x010c_53b4;
const VTABLE_CINFO: u32 = 0x0108_ffb4;
const VTABLE_STIFF_SPRING_CINFO: u32 = 0x010c_5398;
const WORLD_DESTRUCTOR_VTABLE: u32 = 0x010c_40b4;
const ZERO_VECTOR: u32 = 0x0126_7e30;

fn add4(a: [f32; 4], b: [f32; 4]) -> [f32; 4] {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2], a[3] + b[3]]
}

fn append_viewer_string(e: &mut Engine, strings: Ptr, slot: Ptr) {
    let count = e.mem.u16(strings.addr() + 0xa) as u32;
    let capacity = e.mem.u16(strings.addr() + 8) as u32;
    if count >= capacity {
        let grow = e.mem.u16(strings.addr() + 0xe) as u32 + count;
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0096_ad30,
            crate::ai::run_0096ad00::fn_0096ad30(e, crate::word_as(strings), crate::word_as(grow))
        );
    }
    engine_core::typed_call!(
        crate::process::FAMILY,
        0x0096_ae90,
        crate::process::array::set_element(
            e,
            crate::word_as(strings),
            crate::word_as(count),
            crate::word_as(slot)
        )
    );
}

fn body_of(e: &mut Engine, constraint: u32, slot: u32) -> u32 {
    let object = e.vcall(constraint, slot, &args![]).u32();
    if object != 0 {
        e.mem.u32(object + 0xc)
    } else {
        0
    }
}

fn cast_ray_with_filter(e: &mut Engine, world: u32, pick: Ptr, filter: u32, output: u32) {
    e.with_stack(0x4c, |e, caster| {
        e.mem.set_u32(caster.addr(), RAY_COLLECTOR_VTABLE);
        e.mem.set_u32(caster.addr() + 0x40, 0);
        e.mem.set_u32(caster.addr() + 0x44, 0);
        let first = e.mem.u32(world + 0x58);
        let second = e.mem.u32(world + 0x7c);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cb_f860,
            crate::havok::casts::caster_cast_ray(
                e,
                crate::word_as(caster),
                crate::word_as(first),
                crate::word_as(pick),
                crate::word_as(second),
                crate::word_as(filter),
                crate::word_as(output)
            )
        );
    });
}

fn child_at(e: &Engine, children: u32, index: u32) -> u32 {
    let array = e.mem.u32(children + 0xa0);
    e.mem.u32(array + index * 4)
}

fn child_count(e: &Engine, children: u32) -> u32 {
    u32::from(e.mem.u16(children + 0xa6))
}

fn clear_entity_removal_flag(e: &mut Engine, entity: u32) {
    let target = entity_owner_target(e, entity);
    if target != 0 {
        let owner = e.mem.u32(target + 0xc);
        if owner != 0 {
            let flags = e.mem.u32(owner + 0x10);
            e.mem.set_u32(owner + 0x10, flags & !0x20);
        }
    }
}

fn clear_pointers(e: &mut Engine, array: u32, count: u32) {
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_61c0,
        crate::crt::mem::memset(
            e,
            crate::word_as(array),
            0u32,
            crate::word_as(count.wrapping_mul(4))
        )
    );
}

pub(super) fn collidable_owner(e: &Engine, collidable: u32, kind: u8) -> u32 {
    if e.mem.u8(collidable + 0x18) == kind {
        collidable.wrapping_add(e.mem.i8(collidable + 0x10) as i32 as u32)
    } else {
        0
    }
}

fn constraint_data(e: &Engine, constraint: u32) -> u32 {
    let havok = e.mem.u32(constraint + 8);
    if havok != 0 {
        return e.mem.u32(havok + 0xc);
    }
    let other = e.mem.u32(constraint + 0xc);
    if other != 0 {
        e.mem.u32(other)
    } else {
        0
    }
}

fn constraint_step(e: &mut Engine, cell: u32, item: u32) {
    let mut rtti = e.vcall(item, 8, &args![]).u32();
    let mut is_constraint = false;
    while rtti != 0 {
        if rtti == TYPE_CONSTRAINT {
            is_constraint = true;
            break;
        }
        rtti = e.mem.u32(rtti + 4);
    }
    if !is_constraint {
        return;
    }
    let data = constraint_data(e, item);
    let kind = e.vcall(data, 0x20, &args![]).u32();
    match kind.wrapping_sub(2) {
        0 | 5 | 11 => {
            let havok = e.mem.u32(item + 8);
            if e.mem.u32(havok + 8) == 0 {
                let id = first_body_id(e, item);
                e.vcall(item, 0x9c, &args![id]);
            }
            let havok = e.mem.u32(item + 8);
            if e.mem.u32(havok + 8) != 0 {
                let inner = e.mem.u32(havok + 8);
                engine_core::typed_call!(
                    crate::havok::FAMILY,
                    0x00ce_0020,
                    crate::havok::contacts::response_modifier_enable_constraint(
                        e,
                        crate::word_as(havok),
                        crate::word_as(inner)
                    )
                );
            }
        }
        6 => {
            let first = e.vcall(item, 0xcc, &args![]).u32();
            if first != 0 {
                let object = e.mem.u32(first + 0xc);
                if object != 0 {
                    let id_holder = e.vcall(object, 0x94, &args![]).u32();
                    let id = if id_holder != 0 {
                        e.mem.u32(id_holder + 0x350)
                    } else {
                        0
                    };
                    engine_core::typed_call!(
                        crate::forms::FAMILY,
                        0x0053_80d0,
                        crate::forms::unplaced_a_005::creature_notes_misc::vcall_slot_a0_or_zero(
                            e,
                            crate::word_as(id),
                            crate::word_as(item)
                        )
                    );
                }
            }
            e.call(IMPORT_INTERLOCKED_INCREMENT, &args![item + 4]);
            e.with_stack(4, |e, slot| {
                e.mem.set_u32(slot.addr(), item);
                typed_call!(
                    crate::havok::FAMILY,
                    0x00c8_0570,
                    crate::havok::world_queries::remove_list_entry(e, Ptr::new(cell), slot)
                );
            });
            if e.call(IMPORT_INTERLOCKED_DECREMENT, &args![item + 4]).u32() == 0 {
                e.vcall(item, 4, &args![]);
            }
        }
        _ => {}
    }
}

fn construct_collector(e: &mut Engine, base: u32, inline: u32) {
    e.mem.set_u32(base, ALL_CD_POINT_COLLECTOR_VTABLE);
    copy_quiet(e, base + 4, FAR_DISTANCE);
    e.mem.set_u32(base + 0x10, inline);
    e.mem.set_u32(base + 0x14, 0);
    e.mem.set_u32(base + 0x18, INLINE_EIGHT);
}

pub(super) fn copy_points(e: &mut Engine, dst: u32, src: u32, bytes: u32) {
    let mut done = 0;
    while done < bytes {
        let chunk = e.mem.u64(src.wrapping_add(done));
        e.mem.set_u64(dst.wrapping_add(done), chunk);
        done += 8;
    }
}

pub(super) fn copy_quiet(e: &mut Engine, dst: u32, src: u32) {
    let bits = x87_quiet_bits(e.mem.u32(src));
    e.mem.set_u32(dst, bits);
}

fn destruct_collector(e: &mut Engine, base: u32, reset: bool) {
    e.mem.set_u32(base, ALL_CD_POINT_COLLECTOR_VTABLE);
    let router = memory_router(e);
    let allocator = e.mem.u32(router + 0x10);
    let capacity = e.mem.u32(base + 0x18);
    e.mem.set_u32(base + 0x14, 0);
    if capacity & NO_STORAGE == 0 {
        let data = e.mem.u32(base + 0x10);
        let bytes = (capacity & CAPACITY_MASK).wrapping_mul(ROOT_CD_POINT_SIZE);
        e.vcall(allocator, 0x10, &args![data, bytes]);
    }
    if reset {
        e.mem.set_u32(base + 0x10, 0);
        e.mem.set_u32(base + 0x18, NO_STORAGE);
        e.mem.set_u32(base, CD_POINT_COLLECTOR_VTABLE);
    }
}

pub(super) fn dot3(a: [f32; 4], b: [f32; 4]) -> f32 {
    let product = |i: usize| a[i] * b[i];
    product(2) + (product(1) + product(0))
}

pub(in crate::havok) fn enter_scope(e: &mut Engine) -> (u32, u32) {
    let tls = e.tls();
    let saved = e.mem.u32(tls + SCOPE_WORD);
    e.mem.set_u32(tls + SCOPE_WORD, 0x10);
    (tls, saved)
}

fn entity_add_flag(e: &mut Engine, owner: u32, object: Ptr) -> u32 {
    if e.global::<u8>(GLOBAL_ADD_ENTITY_CHECK) == 0 {
        return 1;
    }
    let kind = e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), object.addr());
        let record = engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0043_b4f0,
            crate::dispatch::scene::loaded_3d(e, crate::word_as(owner), crate::word_as(slot))
        )
        .addr();
        e.mem.u8(record) & 0x7f
    });
    if kind == 8 {
        return 1;
    }
    let tolerance = e.global::<f32>(GLOBAL_TOLERANCE);
    let position = engine_core::typed_call!(
        crate::collision::FAMILY,
        0x0056_0d80,
        crate::collision::body::linear_velocity(e, crate::word_as(owner))
    )
    .addr();
    if !near_zero_vector(e, position, tolerance) {
        return 1;
    }
    let rotation = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0056_0e10,
        crate::dispatch::scene::body_vector(e, crate::word_as(owner))
    )
    .addr();
    if near_zero_vector(e, rotation, tolerance) {
        0
    } else {
        1
    }
}

fn entity_owner_target(e: &mut Engine, entity: u32) -> u32 {
    if e.mem.u8(entity + 0x28) != 1 {
        return 0;
    }
    let base = entity.wrapping_add(0x10);
    base.wrapping_add_signed(e.mem.i8(base + 0x10) as i32)
}

fn fcom_below_or_equal(st0: f64, src: f64) -> bool {
    st0.partial_cmp(&src) != Some(std::cmp::Ordering::Greater)
}

fn fild_unsigned(e: &Engine, count: u32) -> f64 {
    let value = f64::from(count as i32);
    if (count as i32) < 0 {
        x87_add(value, x87_m32(e.global::<u32>(STEP_TWO_TO_32)))
    } else {
        value
    }
}

fn fill_support_planes(e: &mut Engine, this: Ptr<HkpCharacterProxy>, proxy_array: u32) {
    let me = this.addr();
    let manifold_size = e.get(this, HkpCharacterProxy::m_manifoldSize);
    let user_planes = e.get(this, HkpCharacterProxy::m_userPlanes);
    let plane_capacity = manifold_size.wrapping_add(user_planes).wrapping_add(10);
    e.mem.set_u32(proxy_array, 0);
    e.mem.set_u32(proxy_array + 4, 0);
    e.mem.set_u32(proxy_array + 8, NO_STORAGE);
    let slab = stack_allocate(e, (plane_capacity as u32).wrapping_shl(6));
    let manifold_size = e.get(this, HkpCharacterProxy::m_manifoldSize);
    e.mem.set_u32(proxy_array, slab);
    e.mem.set_u32(proxy_array + 0xc, slab);
    e.mem
        .set_u32(proxy_array + 8, (plane_capacity as u32) | NO_STORAGE);
    e.mem.set_i32(proxy_array + 4, manifold_size);
    if manifold_size > 0 {
        let mut plane_offset = 0u32;
        let mut hit_offset = 0u32;
        let mut index = 0i32;
        loop {
            let planes = e.mem.u32(proxy_array);
            let hit = e.mem.u32(me + 0x74).wrapping_add(hit_offset);
            e.vcall(
                me,
                0x10,
                &args![hit, planes.wrapping_add(plane_offset), 0.0f32],
            );
            let slope = x87_quiet(e.mem.f32(me + 0xa4));
            typed_call!(
                crate::havok::FAMILY,
                0x00ca_dca0,
                crate::havok::world_queries::copy_contact_plane(
                    e,
                    Ptr::new(proxy_array),
                    index as u32,
                    slope,
                    Ptr::new(me + 0x40)
                )
            );
            plane_offset = plane_offset.wrapping_add(0x40);
            hit_offset = hit_offset.wrapping_add(ROOT_CD_POINT_SIZE);
            index += 1;
            if index >= e.mem.i32(me + 0x78) {
                break;
            }
        }
    }
    let size = e.mem.i32(proxy_array + 4);
    let free = ((e.mem.u32(proxy_array + 8) & CAPACITY_MASK) as i32).wrapping_sub(size);
    let user_planes = e.get(this, HkpCharacterProxy::m_userPlanes);
    if free < user_planes {
        let needed = size.wrapping_add(user_planes);
        let router = memory_router(e);
        let allocator = e.mem.u32(router + 0x10);
        let capacity = (e.mem.u32(proxy_array + 8) & CAPACITY_MASK) as i32;
        if capacity < needed {
            let doubled = capacity.wrapping_add(capacity);
            let count = if needed < doubled { doubled } else { needed };
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00c9_08c0,
                crate::havok::world::reserve(
                    e,
                    crate::word_as(allocator),
                    crate::word_as(proxy_array),
                    crate::word_as(count),
                    crate::word_as(0x40u32)
                )
            );
        }
    }
}

fn find_pointer(e: &Engine, proxy_array: u32, value: u32) -> i32 {
    let size = e.mem.i32(proxy_array + 4);
    let data = e.mem.u32(proxy_array);
    (0..size)
        .find(|i| e.mem.u32(data.wrapping_add(4 * *i as u32)) == value)
        .unwrap_or(-1)
}

fn first_body_id(e: &mut Engine, constraint: u32) -> u32 {
    let first = e.vcall(constraint, 0xcc, &args![]).u32();
    let object = if first != 0 {
        e.mem.u32(first + 0xc)
    } else {
        0
    };
    let id_holder = e.vcall(object, 0x94, &args![]).u32();
    if id_holder != 0 {
        e.mem.u32(id_holder + 0x350)
    } else {
        0
    }
}

fn fistp_chop_low(value: f64) -> u32 {
    let [b0, b1, b2, b3, ..] = engine_core::x87::fistp_chop64(value).to_le_bytes();
    u32::from_le_bytes([b0, b1, b2, b3])
}

fn flush_entity_batch_partially(e: &mut Engine, this: Ptr<BhkWorld>) {
    if e.get(this, BhkWorld::iEntityBatchCount) >= 3000 {
        e.set(this, BhkWorld::iEntityBatchCount, 3000);
    }
    let count = e.get(this, BhkWorld::iEntityBatchCount);
    let limit = e.global::<u32>(GLOBAL_ENTITY_FLUSH_LIMIT);
    let take = count.min(limit);
    let remaining = count - take;
    let entities = e.get(this, BhkWorld::pEntityBatch).addr() + remaining * 4;
    typed_call!(
        crate::havok::FAMILY,
        0x00c6_74d0,
        crate::havok::world_queries::flush_entity_additions(
            e,
            this.cast(),
            Ptr::new(entities),
            take
        )
    );
    e.set(this, BhkWorld::iEntityBatchCount, remaining);
    e.set_global(GLOBAL_PARTIAL_FLUSH_DONE, 1u8);
}

fn flush_full_removal_batches(e: &mut Engine, this: Ptr<BhkWorld>) {
    engine_core::typed_call!(crate::havok::FAMILY, 0x00c6_8a00, crate::havok::operations::bhkworld_invoke_in_order(e, crate::word_as(this), crate::word_as(1u8)); words this, 1u8);
}

fn flush_pending_batches(e: &mut Engine, this: Ptr<BhkWorld>) {
    typed_call!(
        crate::havok::FAMILY,
        0x00c6_76e0,
        crate::havok::world_queries::flush_phantom_additions(e, this)
    );
    typed_call!(
        crate::havok::FAMILY,
        0x00c6_aac0,
        crate::havok::world_queries::flush_action_additions(e, this)
    );
    typed_call!(
        crate::havok::FAMILY,
        0x00c6_7850,
        crate::havok::world_queries::flush_constraint_additions(e, this)
    );
}

fn forget_owner(e: &mut Engine, proxy: u32, kind: u8, who: u32, list: u32) {
    let mut index = e.mem.i32(proxy + 0x78).wrapping_sub(1);
    while index >= 0 {
        let data = e.mem.u32(proxy + 0x74);
        let entry = data.wrapping_add((index as u32).wrapping_mul(ROOT_CD_POINT_SIZE));
        let collidable = e.mem.u32(entry + 0x48);
        let owner = collidable_owner(e, collidable, kind);
        if owner == who {
            let size = e.mem.i32(proxy + 0x78).wrapping_sub(1);
            e.mem.set_i32(proxy + 0x78, size);
            if size != index {
                let last = e
                    .mem
                    .u32(proxy + 0x74)
                    .wrapping_add((size as u32).wrapping_mul(ROOT_CD_POINT_SIZE));
                copy_points(e, entry, last, ROOT_CD_POINT_SIZE);
            }
        }
        index -= 1;
    }
    let found = find_pointer(e, proxy + list, who);
    remove_pointer_at(e, proxy + list, found);
}

fn free_array_buffer(e: &mut Engine, allocator: u32, data: u32, capacity_word: u32, bytes: u32) {
    if capacity_word & 0x8000_0000 == 0 {
        e.vcall(allocator, 0x10, &args![data, bytes]);
    }
}

fn free_hk_array(e: &mut Engine, proxy_array: u32, element_size: u32) {
    let router = memory_router(e);
    let allocator = e.mem.u32(router + 0x10);
    let capacity = e.mem.u32(proxy_array + 8);
    e.mem.set_u32(proxy_array + 4, 0);
    if capacity & NO_STORAGE == 0 {
        let data = e.mem.u32(proxy_array);
        let bytes = (capacity & CAPACITY_MASK).wrapping_mul(element_size);
        e.vcall(allocator, 0x10, &args![data, bytes]);
    }
    e.mem.set_u32(proxy_array, 0);
    e.mem.set_u32(proxy_array + 8, NO_STORAGE);
}

pub(in crate::havok) fn hk_world(e: &mut Engine, this: Ptr) -> u32 {
    e.vcall(this.addr(), SLOT_GET_HK_WORLD, &[]).u32()
}

fn lanes_within_tolerance(e: &Engine, a: [f32; 4], b: [f32; 4]) -> bool {
    let tolerance: f32 = e.global(TOLERANCE);
    let diff = sub4(a, b);
    (0..3).all(|i| {
        let magnitude =
            f32::from_bits(diff[i].to_bits() & e.mem.u32(ABS_MASK + 4 * u32::try_from(i).unwrap()));
        magnitude <= tolerance
    })
}

fn load4(e: &Engine, addr: u32) -> [f32; 4] {
    [0, 4, 8, 12].map(|o| e.mem.f32(addr.wrapping_add(o)))
}

fn make_vector_array(e: &mut Engine, this: Ptr<HkpCharacterProxy>, proxy_array: u32, planes: u32) {
    let user_planes = e.get(this, HkpCharacterProxy::m_userPlanes);
    e.mem.set_u32(proxy_array, 0);
    e.mem.set_u32(proxy_array + 4, 0);
    e.mem.set_u32(proxy_array + 8, NO_STORAGE);
    let count = user_planes.wrapping_add(e.mem.i32(planes + 4));
    let slab = stack_allocate(e, (count as u32).wrapping_shl(4));
    e.mem.set_u32(proxy_array + 8, (count as u32) | NO_STORAGE);
    e.mem.set_u32(proxy_array, slab);
    e.mem.set_u32(proxy_array + 0xc, slab);
}

fn mul4(a: [f32; 4], b: [f32; 4]) -> [f32; 4] {
    [a[0] * b[0], a[1] * b[1], a[2] * b[2], a[3] * b[3]]
}

fn near_zero_vector(e: &mut Engine, vector: u32, tolerance: f32) -> bool {
    (0..3u32).all(|lane| {
        let value = e.mem.f32(vector + lane * 4);
        let zero = e.mem.f32(GLOBAL_ZERO_VECTOR + lane * 4);
        let mask = e.mem.u32(GLOBAL_ABSOLUTE_MASK + lane * 4);
        f32::from_bits((value - zero).to_bits() & mask) <= tolerance
    })
}

fn normalized(e: &Engine, v: [f32; 4]) -> [f32; 4] {
    let scale = normalizing_scale(e, dot3(v, v));
    v.map(|lane| scale * lane)
}

pub(super) fn normalizing_scale(e: &Engine, sum: f32) -> f32 {
    let zero: f32 = e.global(FLOAT_ZERO);
    let three: f32 = e.global(FLOAT_THREE);
    let half: f32 = e.global(FLOAT_HALF);
    let estimate = rsqrt_estimate(sum);
    let value = (half * estimate) * (three - (sum * estimate) * estimate);
    if sum == zero {
        0.0
    } else {
        value
    }
}

fn owner_of_kind(e: &mut Engine, object: u32, kind: u8) -> Option<u32> {
    if e.mem.u8(object + 0x28) != kind {
        return None;
    }
    let base = object.wrapping_add(0x10);
    let target = base.wrapping_add_signed(e.mem.i8(base + 0x10) as i32);
    if target == 0 {
        return None;
    }
    let owner = e.mem.u32(target + 0xc);
    (owner != 0).then_some(owner)
}

fn push_word(e: &mut Engine, array: u32, value: u32) {
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let count = e.mem.u32(array + 4);
    if count == e.mem.u32(array + 8) & 0x3fff_ffff {
        let allocator = e.mem.u32(router + 0x10);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c9_0940,
            crate::havok::world::reserve_more(
                e,
                crate::word_as(allocator),
                crate::word_as(array),
                crate::word_as(4u32)
            )
        );
    }
    let count = e.mem.u32(array + 4);
    let data = e.mem.u32(array);
    e.mem
        .set_u32(data.wrapping_add(count.wrapping_mul(4)), value);
    e.mem.set_u32(array + 4, count.wrapping_add(1));
}

#[allow(clippy::too_many_arguments)]
fn ray_test(
    e: &mut Engine,
    node: u32,
    ray: u32,
    best: u32,
    flag: u32,
    holder: u32,
    wrapper: u32,
    frame: u32,
) {
    let body = e.mem.u32(wrapper + 8);
    let filter = if body != 0 && body.wrapping_add(0x10) != 0 {
        e.mem.u32(body.wrapping_add(0x10) + 0x1c)
    } else {
        0
    };
    let kind = filter & 0x7f;
    if kind != 8 && kind != 0x1d {
        return;
    }
    let layer = (filter >> 8) & 0x1f;
    if layer == 1 {
        if flag.to_le_bytes()[0] != 0 {
            return;
        }
    } else if layer.wrapping_sub(2) > 0xe {
        return;
    }
    let query = engine_core::typed_call!(
        crate::scene::FAMILY,
        0x004a_e6a0,
        crate::scene::containers::proxy_list_count(e, crate::word_as(wrapper))
    );
    if query == 0 {
        return;
    }
    let shape = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0065_3270,
        crate::dispatch::scene::cast_if(e, crate::word_as(TYPE_RAY_SHAPE), crate::word_as(query))
    );
    if shape == 0 {
        return;
    }
    e.vcall(wrapper, 0xf4, &args![frame + 0x20]);
    if engine_core::typed_call!(
        crate::draw_f::FAMILY,
        0x0043_b300,
        crate::draw_f::helpers::is_kind_of(
            e,
            crate::word_as(TYPE_SCALED_HOLDER),
            crate::word_as(holder)
        )
    ) {
        let scaled = (engine_core::typed_call!(
            crate::ai::FAMILY,
            0x008c_ffa0,
            crate::ai::run_008cfbc0::object_byte(e, crate::word_as(wrapper))
        ) != 0);
        let scale = e.mem.u32(holder + 0x18);
        if !scaled || scale == 1.0f32.to_bits() {
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0056_df80,
                crate::cell_refs::refr_updates::ni2hk(
                    e,
                    crate::word_as(frame + 0x20),
                    crate::word_as(node + 0x68)
                )
            );
            if engine_core::typed_call!(
                crate::draw_f::FAMILY,
                0x0043_b300,
                crate::draw_f::helpers::is_kind_of(
                    e,
                    crate::word_as(TYPE_TRANSFORMED),
                    crate::word_as(wrapper)
                )
            ) {
                copy_bytes(e, frame + 0x80, frame + 0x20, 0x40);
                engine_core::typed_call!(
                    crate::havok::FAMILY,
                    0x00cb_2d90,
                    crate::havok::maths::rotation_from_quaternion(
                        e,
                        crate::word_as(frame + 0xc0),
                        crate::word_as(wrapper + 0x20)
                    )
                );
                copy_bytes(e, frame + 0xf0, wrapper + 0x30, 0x10);
                engine_core::typed_call!(
                    crate::havok::FAMILY,
                    0x00cb_2240,
                    crate::havok::maths::set_mul(
                        e,
                        crate::word_as(frame + 0x20),
                        crate::word_as(frame + 0x80),
                        crate::word_as(frame + 0xc0)
                    )
                );
            }
        }
    } else {
        e.vcall(wrapper, 0xf4, &args![frame + 0x20]);
    }
    if !e
        .call(RAY_CAST, &args![shape, ray, frame + 0x20, frame + 0x60])
        .bool()
    {
        return;
    }
    if e.mem.u32(best) != 0 {
        let current = f32::from_bits(x87_quiet_bits(e.mem.u32(best + 0x2c)));
        let new = f32::from_bits(x87_quiet_bits(e.mem.u32(frame + 0x7c)));

        if new.partial_cmp(&current) != Some(std::cmp::Ordering::Less) {
            return;
        }
    }
    e.mem.set_u32(best, wrapper);
    copy_bytes(e, best + 0x10, frame + 0x60, 0x10);
    copy_bytes(e, best + 0x20, frame + 0x70, 0x10);
}

fn release_array(e: &mut Engine, me: u32) {
    let data = e.mem.u32(me + 4);
    e.mem.set_u32(me, VTABLE_ARRAY);
    if data != 0 {
        e.vcall(me, 8, &args![data]);
        e.mem.set_u32(me + 4, 0);
        e.mem.set_u32(me + 0xc, 0);
        e.mem.set_u32(me + 8, 0);
    }
}

fn release_array_with_slab(e: &mut Engine, proxy_array: u32, element_shift: u32) {
    let slab = e.mem.u32(proxy_array + 0xc);
    release_stack_array(e, proxy_array, slab, element_shift);
}

fn release_stack_array(e: &mut Engine, proxy_array: u32, slab_start: u32, element_shift: u32) {
    if e.mem.u32(proxy_array) == slab_start {
        e.mem.set_u32(proxy_array + 4, 0);
    }
    let router = memory_router(e);
    e.mem.set_u32(router, slab_start);
    let router = memory_router(e);
    let allocator = e.mem.u32(router + 0x10);
    let capacity = e.mem.u32(proxy_array + 8);
    e.mem.set_u32(proxy_array + 4, 0);
    if capacity & NO_STORAGE == 0 {
        let data = e.mem.u32(proxy_array);
        let bytes = (capacity & CAPACITY_MASK) << element_shift;
        e.vcall(allocator, 0x10, &args![data, bytes]);
    }
    e.mem.set_u32(proxy_array, 0);
    e.mem.set_u32(proxy_array + 8, NO_STORAGE);
}

fn remove_pointer_at(e: &mut Engine, proxy_array: u32, index: i32) {
    let size = e.mem.i32(proxy_array + 4).wrapping_sub(1);
    e.mem.set_i32(proxy_array + 4, size);
    if size != index {
        let data = e.mem.u32(proxy_array);
        let last = e.mem.u32(data.wrapping_add((size as u32).wrapping_mul(4)));
        e.mem
            .set_u32(data.wrapping_add((index as u32).wrapping_mul(4)), last);
    }
}

fn replace_one(e: &mut Engine, cell: u32, item: u32, frame: u32) {
    let constraint = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0065_3290,
        crate::dispatch::scene::cast(e, crate::word_as(item), crate::word_as(TYPE_CONSTRAINT))
    )
    .addr();
    if constraint == 0 {
        return;
    }
    let data = constraint_data(e, constraint);
    let kind = e.vcall(data, 0x20, &args![]).u32();
    let (first, second) = match kind {
        2 | 7 => {
            copy_bytes(e, frame + 0x44, data + 0x50, 0x10);
            copy_bytes(e, frame + 0x54, data + 0x90, 0x10);
            (body_of(e, constraint, 0xcc), body_of(e, constraint, 0xd0))
        }
        13 => {
            let wrapped = engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00cd_f6c0,
                crate::havok::fields::hkp_malleable_constraint_data_get_wrapped_constraint_data(
                    e,
                    crate::word_as(data)
                )
            )
            .addr();
            let mut kept = 0;
            let mut second = 0;
            if e.vcall(wrapped, 0x20, &args![]).u32() == 7 {
                copy_bytes(e, frame + 0x44, wrapped + 0x50, 0x10);
                copy_bytes(e, frame + 0x54, wrapped + 0x90, 0x10);
                kept = body_of(e, constraint, 0xcc);
                second = body_of(e, constraint, 0xd0);
            }
            if e.vcall(wrapped, 0x20, &args![]).u32() == 2 {
                copy_bytes(e, frame + 0x44, wrapped + 0x50, 0x10);
                copy_bytes(e, frame + 0x54, wrapped + 0x90, 0x10);
                (body_of(e, constraint, 0xcc), body_of(e, constraint, 0xd0))
            } else {
                (kept, second)
            }
        }
        _ => return,
    };
    if first == 0 || second == 0 {
        return;
    }
    let cinfo = frame + 0x24;
    e.mem.set_u32(cinfo + 4, 0);
    e.mem.set_u32(cinfo + 8, 1);
    e.mem.set_u32(cinfo + 0xc, 0);
    e.mem.set_u32(cinfo + 0x10, 0);
    e.mem.set_u32(cinfo, VTABLE_STIFF_SPRING_CINFO);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cc_5ae0,
        crate::havok::world_shapes::hk_stiff_spring_constraint_cinfo_create_data(
            e,
            crate::word_as(cinfo)
        )
    );
    let spring = e.mem.u32(cinfo + 4);
    let body_a = e.mem.u32(first + 8);
    let body_b = e.mem.u32(second + 8);
    e.mem.set_u32(cinfo + 0xc, body_a);
    e.mem.set_u32(cinfo + 0x10, body_b);
    if spring != 0 {
        copy_bytes(e, spring + 0x20, frame + 0x44, 0x10);
        let spring = e.mem.u32(cinfo + 4);
        copy_bytes(e, spring + 0x30, frame + 0x54, 0x10);
    }
    e.vcall(first, 0xf4, &args![frame + 0x84]);
    e.vcall(second, 0xf4, &args![frame + 0xc4]);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c7_f640,
        crate::havok::maths::set_transformed_pos(
            e,
            crate::word_as(frame + 0x64),
            crate::word_as(frame + 0x84),
            crate::word_as(frame + 0x44)
        )
    );
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c7_f640,
        crate::havok::maths::set_transformed_pos(
            e,
            crate::word_as(frame + 0x74),
            crate::word_as(frame + 0xc4),
            crate::word_as(frame + 0x54)
        )
    );
    let mut difference = [0u32; 4];
    for (lane, slot) in difference.iter_mut().enumerate() {
        let lane = u32::try_from(lane).unwrap();
        let a = e.mem.u32(frame + 0x64 + lane * 4);
        let b = e.mem.u32(frame + 0x74 + lane * 4);
        *slot = sse(a, b, |x, y| x - y);
        e.mem.set_u32(frame + 0x64 + lane * 4, *slot);
    }
    let squares = difference.map(|lane| mulps_lane(lane, lane));
    let pair = sse(squares[1], squares[0], |x, y| x + y);
    let sum = sse(squares[2], pair, |x, y| x + y);
    let length = sqrtss(sum);
    e.mem.set_u32(frame + 0x38, length);
    let mut rest = x87_quiet_bits(length);

    if f32::from_bits(length) == 0.0 {
        rest = x87_quiet_bits(e.mem.u32(MINIMUM_LENGTH));
    }
    e.mem.set_u32(frame + 0x18, rest);
    let spring = e.mem.u32(cinfo + 4);
    if spring != 0 {
        let stored = x87_quiet_bits(e.mem.u32(frame + 0x18));
        e.mem.set_u32(spring + 0x44, stored);
    }
    let block = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, 0x10u32)
    );
    let created = if block != 0 {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c7_f9e0,
            crate::havok::methods::bhkutilfunctions_construct(
                e,
                crate::word_as(Ptr::<()>::new(block)),
                crate::word_as(cinfo)
            )
        )
    } else {
        0
    };
    let holder = e.vcall(first, 0x94, &args![]).u32();
    let id = if holder != 0 {
        e.mem.u32(holder + 0x350)
    } else {
        0
    };
    let havok = e.mem.u32(constraint + 8);
    if e.mem.u32(havok + 8) != 0 {
        let inner = e.mem.u32(havok + 8);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cd_ff60,
            crate::havok::contacts::response_modifier_disable_constraint(
                e,
                crate::word_as(havok),
                crate::word_as(inner)
            )
        );
    }
    e.mem.set_u32(frame + 0x18, created);
    let next = e.mem.u32(cell + 4);
    if next == 0 {
        if created != 0 {
            e.call(IMPORT_INTERLOCKED_INCREMENT, &args![created + 4]);
        }
        typed_call!(
            crate::havok::FAMILY,
            0x00c8_0aa0,
            crate::havok::world_queries::bs_simple_list_ni_pointer_bhk_serializable_add_tail(
                e,
                Ptr::new(cell),
                Ptr::new(frame + 0x18)
            )
        );
    } else {
        if created != 0 {
            e.call(IMPORT_INTERLOCKED_INCREMENT, &args![created + 4]);
        }
        let next = e.mem.u32(cell + 4);
        typed_call!(
            crate::havok::FAMILY,
            0x00c8_0a30,
            crate::havok::world_queries::bs_simple_list_ni_pointer_bhk_serializable_add_head(
                e,
                Ptr::new(next),
                Ptr::new(frame + 0x18)
            )
        );
    }
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0045_cec0,
        crate::dispatch::refs::release_held(e, crate::word_as(frame + 0x18))
    );
    if created != 0 {
        e.vcall(created, 0x9c, &args![id]);
    }
    e.mem.set_u32(cinfo, VTABLE_CINFO);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_9ac0,
        crate::havok::bhk_constraint::hk_constraint_cinfo_set_data(
            e,
            crate::word_as(cinfo),
            engine_core::Ptr::new(0)
        )
    );
}

fn reserve_array(e: &mut Engine, proxy_array: u32, needed: i32, element_size: u32) {
    let router = memory_router(e);
    let allocator = e.mem.u32(router + 0x10);
    let capacity = (e.mem.u32(proxy_array + 8) & CAPACITY_MASK) as i32;
    if capacity < needed {
        let doubled = capacity.wrapping_add(capacity);
        let count = if needed < doubled { doubled } else { needed };
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c9_08c0,
            crate::havok::world::reserve(
                e,
                crate::word_as(allocator),
                crate::word_as(proxy_array),
                crate::word_as(count),
                crate::word_as(element_size)
            )
        );
    }
}

fn reserve_more_if_full(e: &mut Engine, proxy_array: u32, element_size: u32) {
    let router = memory_router(e);
    let capacity = e.mem.u32(proxy_array + 8) & CAPACITY_MASK;
    if e.mem.u32(proxy_array + 4) == capacity {
        let allocator = e.mem.u32(router + 0x10);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c9_0940,
            crate::havok::world::reserve_more(
                e,
                crate::word_as(allocator),
                crate::word_as(proxy_array),
                crate::word_as(element_size)
            )
        );
    }
}

fn scaled(v: [f32; 4], scale: f32) -> [f32; 4] {
    v.map(|lane| lane * scale)
}

fn shuffle_120(v: [f32; 4]) -> [f32; 4] {
    [v[1], v[2], v[0], v[3]]
}

fn shuffle_201(v: [f32; 4]) -> [f32; 4] {
    [v[2], v[0], v[1], v[3]]
}

fn sqrtss(bits: u32) -> u32 {
    let value = f32::from_bits(bits);
    if value.is_nan() {
        bits | 0x0040_0000
    } else if value < 0.0 {
        0xffc0_0000
    } else {
        value.sqrt().to_bits()
    }
}

pub(super) fn stack_allocate(e: &mut Engine, bytes: u32) -> u32 {
    let router = memory_router(e);
    let top = e.mem.u32(router);
    e.mem.set_u32(
        router,
        top.wrapping_add(bytes.wrapping_add(0x7f) & 0xffff_ff80),
    );
    top
}

fn store4(e: &mut Engine, addr: u32, v: [f32; 4]) {
    for (i, lane) in v.iter().enumerate() {
        e.mem
            .set_f32(addr.wrapping_add(4 * u32::try_from(i).unwrap()), *lane);
    }
}

fn sub4(a: [f32; 4], b: [f32; 4]) -> [f32; 4] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2], a[3] - b[3]]
}

fn support_check_body(
    e: &mut Engine,
    this: Ptr<HkpCharacterProxy>,
    v: u32,
    s: u32,
    collector: Ptr,
    f: u32,
) {
    let me = this.addr();
    profile_record(e, LABEL_CHECK_SUPPORT);
    if e.mem.u8(me + 0xb0) != 0 {
        typed_call!(
            crate::havok::FAMILY,
            0x00ca_e7f0,
            crate::havok::world_queries::refresh_manifold(e, this, collector)
        );
    }
    fill_support_planes(e, this, f + 0x20);
    make_vector_array(e, this, f + 0x40, f + 0x20);
    make_vector_array(e, this, f + 0x30, f + 0x20);
    copy_quiet(e, f + 0x90, SOLVER_TIME_STEP);
    copy_quiet(e, f + 0x94, SOLVER_TIME_STEP);
    let plane_data = e.mem.u32(f + 0x20);
    let plane_count = e.mem.u32(f + 0x24);
    store4(e, f + 0xa0, [0.0; 4]);
    store4(e, f + 0x50, [0.0; 4]);
    e.mem.set_u32(f + 0x9c, plane_count);
    let direction = load4(e, v);
    store4(e, f + 0x60, direction);
    let up = load4(e, me + 0x40);
    store4(e, f + 0x80, up);
    e.mem.set_u32(f + 0x98, plane_data);
    let maximum_speed = e.mem.f32(me + 0x68);
    store4(e, f + 0x70, [maximum_speed; 4]);
    let flags_data = e.mem.u32(f + 0x40);
    e.mem.set_u32(f + 0xd4, flags_data);
    {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00ca_d440,
            crate::havok::proxy_integration::hkpcharacterproxy_request::notify_listeners_at_slot_4(
                e,
                this,
                Ptr::<()>::new(me + 0x74),
                Ptr::<()>::new(f + 0x50)
            )
        );
    };
    let count = e.mem.i32(f + 0x9c);
    reserve_array(e, f + 0x30, count, 0x10);
    e.mem.set_i32(f + 0x34, count);
    reserve_array(e, f + 0x40, count, 0x10);
    e.mem.set_i32(f + 0x44, count);
    reserve_array(e, f + 0x20, count, 0x40);
    e.mem.set_i32(f + 0x24, count);
    if e.mem.i32(f + 0x9c) > 0 {
        let zero = load4(e, f + 0xa0);
        let planes = e.mem.u32(f + 0x20);
        let saved = e.mem.u32(f + 0x30);
        for i in 0..e.mem.u32(f + 0x9c) {
            let plane_vector = load4(e, planes.wrapping_add(i * 0x40 + 0x10));
            store4(e, saved.wrapping_add(i * 0x10), plane_vector);
            store4(e, planes.wrapping_add(i * 0x40 + 0x10), zero);
        }
    }
    engine_core::typed_call!(crate::havok::FAMILY, 0x00d2_4360, crate::havok::pair_sorting_helpers::support_92_entries_are_sorted_by_key_then_by_length_group::the_search_state_sits_at_0x30_of_the_aligned_frame(e,crate::word_as(f + 0x50),crate::word_as(f + 0xb0)));
    let zero = load4(e, f + 0xa0);
    let mut solved = load4(e, f + 0xc0);
    store4(e, s + 0x20, zero);
    store4(e, s + 0x10, zero);
    let direction = load4(e, v);
    if lanes_within_tolerance(e, solved, direction) {
        e.mem.set_u32(s, 0);
    } else {
        let tolerance: f32 = e.global(TOLERANCE);
        let length_squared = dot3(solved, solved);
        if tolerance > length_squared {
            e.mem.set_u32(s, 2);
        } else {
            let scale = normalizing_scale(e, length_squared);
            solved = scaled(solved, scale);
            store4(e, f + 0xc0, solved);
            let along = dot3(direction, solved);
            let slope_cosine = e.mem.f32(me + 0xa4) as f64;
            let rest = (x87_step(1.0f64) - x87_step(along as f64) * along as f64).single();
            let status = if (rest as f64) < (x87_step(slope_cosine) * slope_cosine).value() {
                1
            } else {
                2
            };
            e.mem.set_u32(s, status);
        }
        let count = e.mem.i32(f + 0x9c);
        if count <= 0 {
            e.mem.set_u32(s, 0);
        } else {
            let limit: f32 = e.global(SUPPORT_LIMIT);
            let planes = e.mem.u32(f + 0x20);
            let saved = e.mem.u32(f + 0x30);
            let flags = e.mem.u32(f + 0x40);
            let mut contributing = 0i32;
            for i in 0..count as u32 {
                if e.mem.u8(flags.wrapping_add(i * 0x10)) == 0 {
                    continue;
                }
                let plane = load4(e, planes.wrapping_add(i * 0x40));
                let along = dot3(load4(e, v), plane);
                if limit > along {
                    let sum = add4(load4(e, s + 0x10), plane);
                    store4(e, s + 0x10, sum);
                    contributing += 1;
                    let sum = add4(load4(e, saved.wrapping_add(i * 0x10)), load4(e, s + 0x20));
                    store4(e, s + 0x20, sum);
                }
            }
            if contributing <= 0 {
                e.mem.set_u32(s, 0);
            } else {
                let inverse = to_float(1.0f64 / contributing as f64);
                let normal = normalized(e, load4(e, s + 0x10));
                store4(e, s + 0x10, normal);
                let averaged = scaled(load4(e, s + 0x20), inverse);
                store4(e, s + 0x20, averaged);
            }
        }
    }
    e.mem.set_f32(s + 0x30, 0.0);
    profile_record(e, LABEL_END);
    release_array_with_slab(e, f + 0x30, 4);
    release_array_with_slab(e, f + 0x40, 4);
    release_array_with_slab(e, f + 0x20, 6);
}

fn support_variant_body(e: &mut Engine, this: Ptr<HkpCharacterProxy>, v: u32, s: u32, f: u32) {
    let me = this.addr();
    profile_record(e, LABEL_CHECK_SUPPORT);
    fill_support_planes(e, this, f + 0x1c);
    make_vector_array(e, this, f + 0x2c, f + 0x1c);
    let vector_count = e
        .get(this, HkpCharacterProxy::m_userPlanes)
        .wrapping_add(e.mem.i32(f + 0x20));
    reserve_array(e, f + 0x2c, vector_count, 0x10);
    let flags_data = e.mem.u32(f + 0x2c);
    e.mem.set_i32(f + 0x30, vector_count);
    copy_quiet(e, f + 0x80, SOLVER_TIME_STEP);
    copy_quiet(e, f + 0x84, SOLVER_TIME_STEP);
    store4(e, f + 0xc0, [0.0; 4]);
    store4(e, f + 0x40, [0.0; 4]);
    let planes_data = e.mem.u32(f + 0x1c);
    let manifold_size = e.mem.u32(me + 0x78);
    e.mem.set_u32(f + 0x88, planes_data);
    let combined = add4(load4(e, me + 0x10), load4(e, v));
    store4(e, f + 0x50, combined);
    e.mem.set_u32(f + 0x8c, manifold_size);
    let up = load4(e, me + 0x40);
    store4(e, f + 0x70, up);
    let maximum_speed = e.mem.f32(me + 0x68);
    store4(e, f + 0x60, [maximum_speed; 4]);
    e.mem.set_u32(f + 0xb4, flags_data);
    {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00ca_d440,
            crate::havok::proxy_integration::hkpcharacterproxy_request::notify_listeners_at_slot_4(
                e,
                this,
                Ptr::<()>::new(me + 0x74),
                Ptr::<()>::new(f + 0x40)
            )
        );
    };
    engine_core::typed_call!(crate::havok::FAMILY, 0x00d2_4360, crate::havok::pair_sorting_helpers::support_92_entries_are_sorted_by_key_then_by_length_group::the_search_state_sits_at_0x30_of_the_aligned_frame(e,crate::word_as(f + 0x40),crate::word_as(f + 0x90)));
    let relative = sub4(load4(e, f + 0xa0), load4(e, me + 0x10));
    let direction = load4(e, v);
    let along = dot3(direction, relative);
    store4(e, f + 0xa0, relative);
    let near_one: f64 = e.global(DOUBLE_NEAR_ONE);
    e.mem.set_u8(s, ((along as f64) < near_one) as u8);
    let negated = -along;
    let hundredth: f32 = e.global(ONE_HUNDREDTH);
    let residual = add4(scaled(direction, negated), relative);
    let residual_squared = dot3(residual, residual);
    e.mem.set_u8(s + 1, (hundredth < residual_squared) as u8);
    store4(e, s + 0x20, [0.0; 4]);
    store4(e, s + 0x10, [0.0; 4]);
    let count = e.mem.i32(f + 0x8c);
    if count <= 0 {
        e.mem.set_u8(s, 0);
    } else {
        let limit: f32 = e.global(SUPPORT_LIMIT);
        let planes = e.mem.u32(f + 0x1c);
        let flags = e.mem.u32(f + 0x2c);
        let mut contributing = 0i32;
        for i in 0..count as u32 {
            if e.mem.u8(flags.wrapping_add(i * 0x10)) == 0 {
                continue;
            }
            let plane = load4(e, planes.wrapping_add(i * 0x40));
            let along = dot3(plane, load4(e, v));
            if limit > along {
                let sum = add4(plane, load4(e, s + 0x10));
                store4(e, s + 0x10, sum);
                let second = add4(
                    load4(e, planes.wrapping_add(i * 0x40 + 0x10)),
                    load4(e, s + 0x20),
                );
                store4(e, s + 0x20, second);
                contributing += 1;
            }
        }
        if contributing <= 0 {
            e.mem.set_u8(s, 0);
        } else {
            let inverse = to_float(1.0f64 / contributing as f64);
            let normal = normalized(e, load4(e, s + 0x10));
            store4(e, s + 0x10, normal);
            let averaged = scaled(load4(e, s + 0x20), inverse);
            store4(e, s + 0x20, averaged);
        }
    }
    profile_record(e, LABEL_END);
    release_array_with_slab(e, f + 0x2c, 4);
    release_array_with_slab(e, f + 0x1c, 6);
}

#[allow(clippy::too_many_arguments)]
fn surface_interaction_step(
    e: &mut Engine,
    this: Ptr<HkpCharacterProxy>,
    step: u32,
    velocity: u32,
    frame: u32,
    offset: u32,
    has_out: bool,
    cursor: &mut u32,
) {
    let me = this.addr();
    let manifold = e.mem.u32(me + 0x74);
    let entry = manifold.wrapping_add(offset);
    let collidable = e.mem.u32(entry + 0x48);
    let owner = collidable.wrapping_add(e.mem.i8(collidable + 0x10) as i32 as u32);
    let property_count = e.mem.i32(owner + 0x7c);
    let properties = e.mem.u32(owner + 0x78);
    let found = (0..property_count)
        .find(|i| e.mem.u32(properties.wrapping_add(16 * *i as u32)) == PROXY_PROPERTY_KEY);
    if let Some(index) = found {
        let value_low = e.mem.u32(properties.wrapping_add(16 * index as u32 + 8));
        let mut listener_index = e.mem.i32(me + 0x84).wrapping_sub(1);
        while listener_index >= 0 {
            let listeners = e.mem.u32(me + 0x80);
            let listener = e.mem.u32(listeners.wrapping_add(4 * listener_index as u32));
            if listener != 0 {
                let point = e.mem.u32(me + 0x74).wrapping_add(offset);
                e.vcall(listener, 0x10, &args![this, value_low, point]);
            }
            listener_index -= 1;
        }
    }
    let entry = e.mem.u32(me + 0x74).wrapping_add(offset);
    let collidable = e.mem.u32(entry + 0x48);
    if e.mem.u8(collidable + 0x18) != 1 {
        return;
    }
    let owner = collidable.wrapping_add(e.mem.i8(collidable + 0x10) as i32 as u32);
    if owner == 0 {
        return;
    }
    let motion_type = e.mem.u8(owner + 0xe8);
    if motion_type == 5 || motion_type == 4 {
        return;
    }
    let mut position = load4(e, entry);
    position[3] = x87_quiet(e.mem.f32(entry + 0x1c));
    store4(e, frame + 0x40, position);
    let normal = load4(e, entry + 0x10);
    store4(e, frame + 0x50, normal);
    e.mem.set_u32(frame + 0x70, owner);
    let motion = owner + 0xe0;
    e.mem.set_u32(frame + 0x30, motion);
    let arm = sub4(position, load4(e, owner + 0x140));
    let spin = load4(e, owner + 0x1c0);
    let cross = sub4(
        mul4(shuffle_201(arm), shuffle_120(spin)),
        mul4(shuffle_120(arm), shuffle_201(spin)),
    );
    let relative = sub4(add4(cross, load4(e, owner + 0x1b0)), load4(e, me + 0x10));
    let closing = dot3(relative, normal);
    e.mem.set_f32(frame + 0x68, closing);
    let nine_tenths: f64 = e.global(DOUBLE_NINE_TENTHS);
    let mut push = (-x87_step(closing as f64) * nine_tenths).single();
    let distance = position[3];
    if distance < 0.0 {
        let step_value = e.mem.f32(step + 0xc);
        let four_tenths: f64 = e.global(DOUBLE_FOUR_TENTHS);
        push =
            ((x87_step(distance as f64) * step_value as f64) * four_tenths + push as f64).single();
    }
    let mut impulse = [0.0f32; 4];
    store4(e, frame + 0x90, position);
    if push < 0.0 {
        e.vcall(motion, 0x28, &args![frame + 0xc0]);
        let arm = sub4(load4(e, frame + 0x40), load4(e, owner + 0x140));
        let moment = sub4(
            mul4(shuffle_201(normal), shuffle_120(arm)),
            mul4(shuffle_120(normal), shuffle_201(arm)),
        );
        store4(e, frame + 0xa0, moment);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c7_f750,
            crate::havok::maths::set_mul3(
                e,
                crate::word_as(frame + 0xb0),
                crate::word_as(frame + 0xc0),
                crate::word_as(frame + 0xa0)
            )
        );
        let along = dot3(load4(e, frame + 0xb0), load4(e, frame + 0xa0));
        let inverse_mass = e.mem.f32(owner + 0x1ac);
        let denominator = to_float(along as f64 + inverse_mass as f64);
        let mut strength = to_float(push as f64 / denominator as f64);
        let strength_limit = to_float(-(e.mem.f32(me + 0x6c) as f64) * e.mem.f32(step + 8) as f64);
        if strength_limit > strength {
            strength = strength_limit;
        }
        impulse = scaled(normal, strength);
    }
    let step_scaled = x87_quiet(e.mem.f32(step + 8));
    let velocity_vector = load4(e, velocity);
    let product = mul4(mul4([step_scaled; 4], velocity_vector), normal);
    let mut along_velocity = product[2] + (product[1] + product[0]);
    if closing < 0.0 {
        along_velocity = to_float(along_velocity as f64 - closing as f64);
    }
    let negative_epsilon: f32 = e.global(NEGATIVE_EPSILON);
    if along_velocity < negative_epsilon {
        along_velocity = to_float(along_velocity as f64 * e.mem.f32(me + 0x70) as f64);
        impulse = add4(scaled(normal, along_velocity), impulse);
    }
    store4(e, frame + 0x80, impulse);
    let mut listener_index = e.mem.i32(me + 0x84).wrapping_sub(1);
    while listener_index >= 0 {
        let listeners = e.mem.u32(me + 0x80);
        let listener = e.mem.u32(listeners.wrapping_add(4 * listener_index as u32));
        if listener != 0 {
            e.vcall(listener, 0x14, &args![this, frame + 0x40, frame + 0x80]);
        }
        listener_index -= 1;
    }
    let impulse = load4(e, frame + 0x80);
    if has_out {
        let record = *cursor;
        e.mem.set_u32(record + 0x20, owner);
        copy_bytes(e, record + 0x10, frame + 0x90, 16);
        store4(e, record, impulse);
        *cursor = record.wrapping_add(SURFACE_RECORD_SIZE);
    } else {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c9_c1d0,
            crate::havok::bodies::activate(e, crate::word_as(owner))
        );
        e.vcall(motion, 0x50, &args![frame + 0x80, frame + 0x90]);
    }
}

fn wrapper_of(e: &mut Engine, node: u32) -> u32 {
    let tracker = e.mem.u32(node + 0x1c);
    if tracker == 0 {
        return 0;
    }
    let holder = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0065_3290,
        crate::dispatch::scene::cast(e, crate::word_as(tracker), crate::word_as(TYPE_HOLDER))
    )
    .addr();
    if holder == 0 {
        return 0;
    }
    e.mem.u32(holder + 0x10)
}

// Typed from 00c66170
pub fn bhk_memory_allocator_block_alloc(e: &mut Engine, _this: Ptr, size: u32) -> Ptr {
    let raw = e
        .call(HEAP_ALLOC, &args![HEAP_SINGLETON, size.wrapping_add(0x10)])
        .u32();
    let padding = 0x10 - (raw & 0xf);
    let aligned = raw.wrapping_add(padding);
    e.mem.set_u8(aligned - 1, padding.to_le_bytes()[0]);
    Ptr::new(aligned)
}

// Typed from 00c66760
pub fn bhk_world_accumulate_step(e: &mut Engine, delta: u32, single_step: u8, forced: u8) {
    let d = x87_load32(delta);
    e.set_global(STEP_FRAME_DELTA, x87_store32(d));
    let force_step = forced != 0 || e.global::<u8>(STEP_FORCE) != 0;
    let carry = x87_load32(e.global::<u32>(STEP_CARRY));
    e.set_global(STEP_DELTA, x87_store32(x87_add(carry, d)));
    let max_delta = x87_load32(e.global::<u32>(STEP_MAX_DELTA));
    let summed = x87_load32(e.global::<u32>(STEP_DELTA));
    let accumulated = if fcom_below_or_equal(summed, max_delta) {
        if summed > 0.0 || summed.is_nan() {
            summed
        } else {
            e.set_global(STEP_COUNT, 0u32);
            e.set_global(STEP_SIZE, x87_store32(0.0));
            return;
        }
    } else {
        e.set_global(STEP_DELTA, x87_store32(max_delta));
        x87_load32(e.global::<u32>(STEP_DELTA))
    };
    let max_steps: u32 = if single_step == 0 { 3 } else { 1 };

    match e.global::<u32>(STEP_MODE) {
        0 => {
            let fixed = x87_load32(e.global::<u32>(STEP_FIXED));
            let size = x87_mul(fixed, x87_m32(e.global::<u32>(STEP_FIXED_SCALE)));
            e.set_global(STEP_SIZE, x87_store32(size));
            let size = x87_load32(e.global::<u32>(STEP_SIZE));
            let quotient = x87_div(accumulated, size);
            let mut count = fistp_chop_low(quotient);
            e.set_global(STEP_COUNT, count);
            if count > max_steps {
                count = max_steps;
                e.set_global(STEP_COUNT, count);
            }
            if count != 0 {
                let product = x87_mul(size, fild_unsigned(e, count));
                let carried = x87_sub(accumulated, product);
                e.set_global(STEP_CARRY, x87_store32(carried));
                let used = x87_sub(accumulated, x87_m32(e.global::<u32>(STEP_CARRY)));
                e.set_global(STEP_DELTA, x87_store32(used));
                let setting = engine_core::typed_call!(
                    crate::game_update::FAMILY,
                    0x0040_3e20,
                    crate::game_update::readers::setting_float(
                        e,
                        crate::word_as(STEP_CARRY_SETTING)
                    )
                );
                let value = x87_store32(x87_load32(e.mem.u32(setting)));
                let carried = x87_store32(x87_load32(e.global::<u32>(STEP_CARRY)));
                let scaled = engine_core::typed_call!(crate::draw_f::FAMILY, 0x0040_ebd0, crate::draw_f::helpers::float_min(e, crate::word_as(carried), crate::word_as(value)); registers carried, value).f64();
                e.set_global(STEP_CARRY, x87_store32(scaled));
                return;
            }
            if !force_step {
                let half = x87_mul(size, e.global::<f64>(STEP_HALF));
                if !fcom_below_or_equal(half, accumulated) {
                    e.set_global(STEP_CARRY, x87_store32(accumulated));
                    e.set_global(STEP_DELTA, x87_store32(0.0));
                    e.set_global(STEP_SIZE, x87_store32(0.0));
                    return;
                }
            }

            e.set_global(STEP_SIZE, x87_store32(accumulated));
            e.set_global(STEP_COUNT, 1u32);
            e.set_global(STEP_CARRY, x87_store32(0.0));
        }
        2 => {
            e.set_global(STEP_COUNT, 1u32);
            e.set_global(STEP_SIZE, x87_store32(d));
        }
        10 => {
            let smoothed = x87_load32(e.global::<u32>(STEP_SMOOTHED));
            let difference = x87_sub(accumulated, smoothed);
            let rate = x87_load32(e.global::<u32>(STEP_SMOOTH_RATE));
            let moved = x87_add(x87_mul(difference, rate), smoothed);
            e.set_global(STEP_SMOOTHED, x87_store32(moved));
            let moved = x87_load32(e.global::<u32>(STEP_SMOOTHED));
            e.set_global(STEP_SIZE, x87_store32(moved));
            e.set_global(STEP_COUNT, 1u32);
            e.set_global(STEP_CARRY, x87_store32(0.0));
        }
        _ => {
            if !force_step {
                let threshold = x87_load32(e.global::<u32>(STEP_SKIP_THRESHOLD));
                if !fcom_below_or_equal(threshold, accumulated) {
                    e.set_global(STEP_COUNT, 0u32);
                    e.set_global(STEP_CARRY, x87_store32(accumulated));
                    e.set_global(STEP_DELTA, x87_store32(0.0));
                    e.set_global(STEP_SIZE, x87_store32(0.0));
                    return;
                }
            }
            e.set_global(STEP_CARRY, x87_store32(0.0));
            let quotient = x87_div(accumulated, x87_m32(e.global::<u32>(STEP_FIXED)));
            let mut count = fistp_chop_low(quotient);
            e.set_global(STEP_COUNT, count);
            if count > max_steps {
                count = max_steps;
                e.set_global(STEP_COUNT, count);
            }
            if count == 0 {
                e.set_global(STEP_COUNT, 1u32);
                e.set_global(STEP_SIZE, x87_store32(accumulated));
                return;
            }
            let size = x87_div(accumulated, fild_unsigned(e, count));
            e.set_global(STEP_SIZE, x87_store32(size));
        }
    }
}

// Typed from 00c66a00
pub fn bhk_world_scale_solver_info(e: &mut Engine, this: Ptr) {
    const MODE: u32 = 0x0126_77b8;
    const STEP_SIZE: u32 = 0x0126_77ac;
    const FREQUENCY: u32 = 0x0126_7b38;
    const MINIMUM: u32 = 0x0126_7b14;
    const MAXIMUM: u32 = 0x0126_7b20;
    const ORIGINAL_TAU: u32 = 0x011a_fe60;
    const TAU: u32 = 0x0126_7b50;
    let world = if this.is_null() {
        0
    } else {
        e.vcall(this.addr(), 0x94, &[]).u32()
    };
    if e.global::<u32>(MODE) != 2 {
        let ratio_bits = x87_store32(x87_div(
            x87_load32(e.global::<u32>(STEP_SIZE)),
            x87_m32(e.global::<u32>(FREQUENCY)),
        ));
        let ratio = x87_load32(ratio_bits);

        let fourfold = x87_load32(x87_store32(x87_mul(ratio, e.global::<f64>(0x0101_db80))));
        let wanted = if fourfold < e.global::<f64>(0x0101_1590) {
            x87_load32(e.global::<u32>(0x0101_62c0))
        } else {
            fourfold
        };
        let wanted = x87_load32(x87_store32(wanted));
        let step_count = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00ec_62c0,
            crate::crt::math::ftol2_sse(e, wanted)
        ))
        .i32();
        e.mem.set_i32(world + 0x2f4, step_count);
        e.mem.set_u32(
            world + 0x300,
            x87_store32(x87_div(1.0, f64::from(step_count))),
        );
        let original_tau = x87_store32(x87_load32(e.global::<u32>(ORIGINAL_TAU)));
        e.set_global(TAU, original_tau);

        let g = x87_load32(e.global::<u32>(TAU));
        let k = e.global::<f64>(0x0102_90b8);
        let blended = x87_add(x87_mul(x87_sub(1.0, g), k), x87_mul(x87_mul(ratio, g), k));
        let tau_bits = x87_store32(blended);
        e.mem.set_u32(world + 0x1e4, tau_bits);

        let tau = x87_load32(tau_bits);
        let damping_bits = e.mem.u32(world + 0x1e8);
        e.mem.set_u32(
            world + 0x230,
            x87_store32(x87_div(x87_load32(damping_bits), tau)),
        );
        e.mem.set_u32(
            world + 0x234,
            x87_store32(x87_div(tau, x87_m32(damping_bits))),
        );
        return;
    }

    const FRAME: u32 = 0x011a_fe68;
    let frame_bits = e.global::<u32>(FRAME);

    let ratio_bits = x87_store32(x87_div(
        x87_load32(frame_bits),
        x87_m32(e.global::<u32>(MINIMUM)),
    ));
    let rounded = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_9e10,
        crate::crt::arith::ceil(e, x87_load32(ratio_bits))
    );
    let mut scale_bits = x87_store32(rounded);
    let mut t_bits = x87_store32(x87_load32(e.global::<u32>(MINIMUM)));

    let maximum = x87_load32(e.global::<u32>(MAXIMUM));
    if maximum > x87_load32(scale_bits) {
        scale_bits = x87_store32(maximum);
        t_bits = x87_store32(x87_div(x87_m32(frame_bits), maximum));
    }

    let scale = x87_load32(scale_bits);

    let tau_bits = x87_store32(x87_load32(e.mem.u32(world + 0x1e4)));
    e.mem.set_u32(this.addr() + 0x88, tau_bits);
    let product = x87_mul(x87_load32(t_bits), scale);
    let ratio = x87_div(x87_load32(frame_bits), product);
    let tau_new = x87_add(x87_load32(tau_bits), x87_sub(ratio, 1.0));
    let tau_new_bits = x87_store32(tau_new);

    let damping_bits = x87_store32(x87_load32(e.mem.u32(world + 0x1e8)));
    e.mem.set_u32(this.addr() + 0x8c, damping_bits);
    let ratio = x87_div(x87_load32(frame_bits), product);
    let damping_new = x87_add(x87_sub(ratio, 1.0), x87_load32(damping_bits));
    let damping_new_bits = x87_store32(damping_new);
    e.mem.set_u32(world + 0x1e4, x87_quiet_bits(tau_new_bits));
    e.mem
        .set_u32(world + 0x1e8, x87_quiet_bits(damping_new_bits));
    let step_count = engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_fef0, crate::havok::matrix_and_memory_ops::hkmathtypes_computation::hk_math_hk_float_to_int(e,crate::word_as(x87_store32(scale))); registers x87_store32(scale)).i32();
    e.mem.set_i32(world + 0x2f4, step_count);
    e.mem.set_u32(
        world + 0x300,
        x87_store32(x87_div(1.0, f64::from(step_count))),
    );
}

// Typed from 00c66c00
pub fn bhk_world_shift_broad_phase(e: &mut Engine, this: Ptr<BhkWorld>, requested: Ptr) {
    let target = e.mem.bytes(requested.addr(), 16);
    let origin = e.mem.bytes(this.addr() + 0x60, 16);
    let mut delta = [0.0f32; 4];
    for i in 0..4 {
        let a = f32::from_le_bytes(target[i * 4..i * 4 + 4].try_into().unwrap());
        let b = f32::from_le_bytes(origin[i * 4..i * 4 + 4].try_into().unwrap());
        delta[i] = a - b;
    }
    e.with_stack(32, |e, vectors| {
        let delta_bytes: Vec<u8> = delta.into_iter().flat_map(f32::to_le_bytes).collect();
        e.mem.write(vectors.addr(), &delta_bytes);
        let output = vectors.addr() + 16;
        let world = e.vcall(this.addr(), 0x94, &[]).u32();
        e.vcall(this.addr(), 0x94, &[]);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c9_6a20,
            crate::havok::hkpworld_l::shift_broad_phase(
                e,
                crate::word_as(world),
                crate::word_as(vectors.addr()),
                crate::word_as(output),
                crate::word_as(0u32)
            )
        );
        let shifted = e.mem.bytes(output, 16);
        e.vcall(this.addr(), 0x94, &[]);
        let origin = e.mem.bytes(this.addr() + 0x60, 16);
        let mut new_origin = [0u8; 16];
        for i in 0..4 {
            let prior = f32::from_le_bytes(origin[i * 4..i * 4 + 4].try_into().unwrap());
            let moved = f32::from_le_bytes(shifted[i * 4..i * 4 + 4].try_into().unwrap());
            new_origin[i * 4..i * 4 + 4].copy_from_slice(&(prior + moved).to_le_bytes());
        }
        e.mem.write(this.addr() + 0x60, &new_origin);
    });
}

// Typed from 00c66e20
pub fn bhk_world_set_solver_value(e: &mut Engine, this: Ptr<BhkWorld>, value: f32) {
    if e.mem.u32(this.addr() + 8) == 0 || value == 0.0 {
        return;
    }
    let mut i = 0;
    while i < e.get(this, BhkWorld::entityListenerCount) {
        let items = e.get(this, BhkWorld::entityListeners).addr();
        let listener = e.mem.u32(items + i as u32 * 4);
        if listener != 0 {
            e.vcall(listener, 0x18, &args![x87_quiet(value)]);
        }
        i += 1;
    }
}

// Typed from 00c66f10
pub fn bhk_world_assign_collision_group(e: &mut Engine, collidable: Ptr, filter: Ptr) -> bool {
    let world = e.mem.u32(collidable.addr() + 8);
    let filter_info = if world == 0 || world == 0xffff_fff0 {
        0
    } else {
        e.mem.u32(world + 0x2c)
    };
    let encoded_group = filter_info >> 16;
    let existing = e.mem.u32(filter.addr() + 0x10);

    if existing != 0 {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c8_5ce0,
            crate::havok::world_object::set_filter_group(
                e,
                crate::word_as(collidable),
                crate::word_as(existing)
            )
        );
        return true;
    }
    let group = if encoded_group != 0 {
        encoded_group
    } else {
        let index = filter_info & 0x7f;
        let configured = e.mem.u32(0x0126_7e70 + index * 4);
        if configured != 0 {
            configured
        } else {
            let next = e.global::<u32>(0x011b_0808).wrapping_add(1) & 0xffff;
            let next = if next == 0 { 10 } else { next };
            e.set_global(0x011b_0808, next);
            next
        }
    };
    e.mem.set_u32(filter.addr() + 0x10, group);
    if encoded_group == 0 {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c8_5ce0,
            crate::havok::world_object::set_filter_group(
                e,
                crate::word_as(collidable),
                crate::word_as(group)
            )
        );
    }

    encoded_group == 0
}

// Typed from 00c66fd0
pub fn bhk_pick_data_get_hk_rigid_body(e: &mut Engine, this: Ptr<BhkPickData>) -> Ptr {
    let collidable = e.get(this, BhkPickData::rootCollidable);
    if collidable.is_null() || e.mem.u8(collidable.addr() + 0x18) != 1 {
        return Ptr::NULL;
    }
    Ptr::new(
        collidable
            .addr()
            .wrapping_add_signed(e.mem.i8(collidable.addr() + 0x10) as i32),
    )
}

// Typed from 00c66ff0
pub fn bhk_collision_agent_update(e: &mut Engine, agent: Ptr, filter: Ptr) {
    let collidable = e.mem.u32(agent.addr() + 0x10);
    if collidable != 0 {
        let property = e.vcall(agent.addr(), 0x3c, &[]).u32();
        if property != 0 {
            let flags = e.mem.u32(filter.addr() + 0x14);
            let current = e.mem.u16(property + 0xc);
            e.mem.set_u16(
                property + 0xc,
                if flags == 0 {
                    current | 0x100
                } else {
                    current & 0xfeff
                },
            );
        }
        let flags = e.mem.u16(agent.addr() + 0xc);
        if e.mem.u8(filter.addr() + 0xc) & 1 != 0 {
            e.mem.set_u16(agent.addr() + 0xc, flags | 0x0c);
        } else {
            e.mem.set_u16(agent.addr() + 0xc, flags & 0xfffb);
        }
        if e.global::<u8>(0x011a_fe58) != 0 {
            typed_call!(
                crate::havok::FAMILY,
                0x00c6_6f10,
                crate::havok::world_queries::bhk_world_assign_collision_group(
                    e,
                    Ptr::new(collidable),
                    filter
                )
            );
        }
        let filter_world = e.vcall(e.mem.u32(filter.addr()), 0x94, &[]).u32();
        let object_world = e.vcall(collidable, 0x94, &[]).u32();
        if object_world != filter_world {
            let current = e.mem.u16(agent.addr() + 0xc);
            if e.mem.u32(filter.addr() + 0x18) == 0 {
                e.mem.set_u16(agent.addr() + 0xc, current & 0xffbf);
            } else {
                e.mem.set_u16(agent.addr() + 0xc, current | 0x40);
            }
            e.vcall(collidable, 0x9c, &args![e.mem.u32(filter.addr())]);
        }
        e.with_stack(12, |e, contacts| {
            e.mem.set_f32(contacts.addr(), 0.0);
            e.mem.write(contacts.addr() + 4, &[0; 5]);
            let data_owner = e.mem.u32(agent.addr() + 8);
            e.vcall(data_owner, 0xb8, &args![contacts.addr()]);
        });
        let filter_object = e.mem.u32(filter.addr());
        if e.mem.u8(filter_object + 0x16) != 0 {
            e.vcall(agent.addr(), 0xc0, &args![1u32]);
        }
    }
    let filter_flags = e.mem.u32(filter.addr() + 0xc);
    e.mem.set_u32(filter.addr() + 0xc, filter_flags & !1);
    let count = e.mem.u32(filter.addr() + 0x14);
    e.mem.set_u32(filter.addr() + 0x14, count.wrapping_add(1));
}

// Typed from 00c671f0
pub fn release_held_object(
    e: &mut Engine,
    collision_object: Ptr<BhkNiCollisionObject>,
    _unused_1: u32,
) {
    let scene_object = e.get(collision_object, BhkNiCollisionObject::m_pkSceneObject);
    if scene_object.is_null() {
        return;
    }
    let me = scene_object.addr();
    let held = e.mem.u32(me.wrapping_add(0x1c));
    if held != 0 {
        if e.call(0x00fd_f1c4, &args![held.wrapping_add(4)]).u32() == 0 {
            e.vcall(held, 4, &args![]);
        }
        e.mem.set_u32(me.wrapping_add(0x1c), 0);
    }
    let again = e.mem.u32(me.wrapping_add(0x1c));
    if again != 0 && e.mem.u32(again.wrapping_add(8)) != me {
        e.vcall(again, 0x8c, &args![me]);
    }
}

// Typed from 00c67320
pub fn bhk_collision_agent_update_shape_transform(e: &mut Engine, agent: Ptr, transform: Ptr) {
    let material = e.vcall(agent.addr(), 0x3c, &[]).u32();
    let shape_owner = e.mem.u32(agent.addr() + 0x10);
    if shape_owner == 0 {
        return;
    }
    let shape = e.vcall(shape_owner, 0x40, &[]).u32();
    if shape == 0 {
        return;
    }
    let vector = e.mem.u32(transform.addr() + 0xc);
    if vector == 0 {
        return;
    }
    let mut offset = [0.0f32; 4];
    for (i, value) in offset.iter_mut().enumerate() {
        *value = e.mem.f32(vector + u32::try_from(i).unwrap() * 4);
    }
    if material != 0 {
        let scale = e.mem.f32(material + 0x18);
        if scale < 1.0 {
            if scale == 0.0 {
                return;
            }
            let multiplier = e.mem.f32(material + 0x1c);
            for component in &mut offset {
                *component *= to_float(multiplier as f64);
            }
            let zero_vector = [
                e.global::<f32>(0x0126_7e30),
                e.global::<f32>(0x0126_7e34),
                e.global::<f32>(0x0126_7e38),
                e.global::<f32>(0x0126_7e3c),
            ];
            let epsilon = e.global::<f32>(0x0101_7d00);
            if (0..3).all(|i| (offset[i] - zero_vector[i]).abs() <= epsilon) {
                return;
            }
        }
    }
    e.with_stack(32, |e, vectors| {
        e.vcall(shape, 0xd4, &args![vectors.addr() + 16]);
        let mut result = [0u8; 16];
        for i in 0..4 {
            let base = e
                .mem
                .f32(vectors.addr() + 16 + u32::try_from(i).unwrap() * 4);
            result[i * 4..i * 4 + 4].copy_from_slice(&(base + offset[i]).to_le_bytes());
        }
        e.mem.write(vectors.addr() + 16, &result);
        e.vcall(shape, 0xdc, &args![vectors.addr() + 16]);
    });
}

// Typed from 00c67430
pub fn save_snapshot(e: &mut Engine, this: Ptr, name: u32) -> bool {
    e.with_stack(0x10, |e, stream| {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cc_04d0,
            crate::havok::methods::hk_ostream_construct_2(
                e,
                crate::word_as(stream),
                crate::word_as(name)
            )
        );
        let stream_field = e.mem.u32(stream.addr() + 8);
        let world = hk_world(e, this);
        e.with_stack(4, |e, result| {
            e.mem.set_u32(result.addr(), name);

            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00cc_0d60,
                crate::havok::entity_simulation::hkp_havok_snapshot_save(
                    e,
                    crate::word_as(result),
                    crate::word_as(world),
                    crate::word_as(stream_field),
                    crate::word_as(0u32),
                    crate::word_as(0u32),
                    crate::word_as(0u32)
                )
            );
            let saved = e.mem.u8(result.addr()) != 0;
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00cc_00e0,
                crate::havok::methods::hk_ostream_destruct(e, crate::word_as(stream))
            );
            saved
        })
    })
}

// Typed from 00c674d0
pub fn flush_entity_additions(e: &mut Engine, this: Ptr, entities: Ptr, count: u32) {
    let scope = enter_scope(e);
    let world = hk_world(e, this);
    if world == 0 {
        leave_scope(e, scope);
        return;
    }

    let _timed = engine_core::hitch::Timed::main(engine_core::hitch::Count::HavokBodiesAddNs);
    if !engine_core::real_threads::on_other_game_thread() {
        engine_core::hitch::add(
            engine_core::hitch::Count::HavokBodiesAdded,
            u64::from(count),
        );
    }
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c9_4bd0,
        crate::havok::hkpworld_l::add_entity_batch(
            e,
            crate::word_as(world),
            crate::word_as(entities),
            crate::word_as(count),
            crate::word_as(0u32)
        )
    );
    let mut island_split = false;
    let tolerance = if count != 0 {
        e.global::<f32>(GLOBAL_TOLERANCE)
    } else {
        0.0
    };
    for index in 0..count {
        let entity = e.mem.u32(entities.addr() + index * 4);
        let target = entity_owner_target(e, entity);
        let mut owner = 0;
        if target != 0 {
            owner = e.mem.u32(target + 0xc);
            if owner != 0 {
                let flags = e.mem.u32(owner + 0x10);
                e.mem.set_u32(owner + 0x10, flags & !0x10);
            }
        }
        if owner == 0 {
            e.with_stack(4, |e, out| {
                engine_core::typed_call!(
                    crate::havok::FAMILY,
                    0x00c9_1620,
                    crate::havok::hkpworld_i::remove_entity(
                        e,
                        crate::word_as(world),
                        crate::word_as(out),
                        crate::word_as(entity)
                    )
                );
            });
        }
        if !island_split {
            let entity = e.mem.u32(entities.addr() + index * 4);
            let island = e.mem.u32(entity + 0xcc);
            if island != 0 && e.mem.u16(island + 0x20) != 0xffff {
                if e.global::<u8>(GLOBAL_ISLAND_SPLIT_FLAG) != 0 {
                    let first = e.mem.u32(island + 0x48);
                    let second = e.mem.u32(island + 0x4c);
                    engine_core::typed_call!(
                        crate::havok::FAMILY,
                        0x00c9_2a80,
                        crate::havok::hkpworld_e::simulation_time_record(
                            e,
                            crate::word_as(world),
                            crate::word_as(first),
                            crate::word_as(second)
                        )
                    );
                }
                engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_6e70, crate::havok::world_simulation::split_island_groups(e, crate::word_as(world), crate::word_as(island)); registers world, island);
                island_split = true;
            }
        }
        let owner_object = if owner != 0 { e.mem.u32(owner + 8) } else { 0 };
        let first_vector = if owner_object != 0 {
            owner_object + 0x1b0
        } else {
            GLOBAL_ZERO_VECTOR
        };
        let mut activate = !near_zero_vector(e, first_vector, tolerance);
        if !activate {
            let second_vector = if owner_object != 0 {
                owner_object + 0x1c0
            } else {
                GLOBAL_ZERO_VECTOR
            };
            activate = !near_zero_vector(e, second_vector, tolerance);
        }
        if activate && owner_object != 0 {
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00c9_c1d0,
                crate::havok::bodies::activate(e, crate::word_as(owner_object))
            );
        }
        let entity = e.mem.u32(entities.addr() + index * 4);
        e.call(HAVOK_RELEASE, &args![entity]);
    }
    clear_pointers(e, entities.addr(), count);
    leave_scope(e, scope);
}

// Typed from 00c676e0
pub fn flush_phantom_additions(e: &mut Engine, this: Ptr<BhkWorld>) {
    let scope = enter_scope(e);
    let count = e.get(this, BhkWorld::iPhantomBatchCount);
    if count != 0 {
        if count >= 200 {
            e.set(this, BhkWorld::iPhantomBatchCount, 200);
        }
        let world = hk_world(e, this.cast());
        if world != 0 {
            let array = e.get(this, BhkWorld::pPhantomBatch).addr();
            let count = e.get(this, BhkWorld::iPhantomBatchCount);
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00c9_54e0,
                crate::havok::hkpworld_j::add_phantom_batch(
                    e,
                    crate::word_as(world),
                    crate::word_as(array),
                    crate::word_as(count)
                )
            );
            let mut index = 0;
            while index < e.get(this, BhkWorld::iPhantomBatchCount) {
                let array = e.get(this, BhkWorld::pPhantomBatch).addr();
                let phantom = e.mem.u32(array + index * 4);
                let body = if phantom != 0 {
                    e.mem.u32(phantom + 0xc)
                } else {
                    0
                };
                if body != 0 {
                    let flags = e.mem.u8(body + 0x14);
                    e.mem.set_u8(body + 0x14, flags & 0xef);
                } else {
                    engine_core::typed_call!(
                        crate::havok::FAMILY,
                        0x00c9_2c70,
                        crate::havok::hkpworld_h::remove_phantom(
                            e,
                            crate::word_as(world),
                            crate::word_as(phantom)
                        )
                    );
                }
                let array = e.get(this, BhkWorld::pPhantomBatch).addr();
                let phantom = e.mem.u32(array + index * 4);
                let property = e.with_stack(8, |e, slot| {
                    let found = engine_core::typed_call!(
                        crate::havok::FAMILY,
                        0x00c8_5ef0,
                        crate::havok::bodies::world_object_property(
                            e,
                            crate::word_as(slot),
                            crate::word_as(phantom),
                            0x0126_7b70u32
                        )
                    );
                    e.mem.u32(found.addr())
                });
                if property != 0 {
                    e.with_stack(12, |e, request| {
                        e.mem.write(request.addr(), &[0; 12]);
                        e.vcall(property, 0x90, &args![request]);
                    });
                }
                let array = e.get(this, BhkWorld::pPhantomBatch).addr();
                let phantom = e.mem.u32(array + index * 4);
                e.call(HAVOK_RELEASE, &args![phantom]);
                index += 1;
            }
            let array = e.get(this, BhkWorld::pPhantomBatch).addr();
            let count = e.get(this, BhkWorld::iPhantomBatchCount);
            clear_pointers(e, array, count);
            e.set(this, BhkWorld::iPhantomBatchCount, 0);
        }
    }
    leave_scope(e, scope);
}

// Typed from 00c67850
pub fn flush_constraint_additions(e: &mut Engine, this: Ptr<BhkWorld>) {
    let scope = enter_scope(e);
    let count = e.get(this, BhkWorld::iConstraintInstanceBatchCount);
    if count != 0 && e.get(this, BhkWorld::iEntityBatchCount) == 0 {
        if count >= 200 {
            e.set(this, BhkWorld::iConstraintInstanceBatchCount, 200);
        }
        let world = hk_world(e, this.cast());
        if world != 0 {
            let mut index = 0;
            while index < e.get(this, BhkWorld::iConstraintInstanceBatchCount) {
                let array = e.get(this, BhkWorld::pConstraintInstanceBatch).addr();
                let constraint = e.mem.u32(array + index * 4);
                if constraint != 0 && e.mem.u32(constraint + 8) == 0 {
                    let first = e.mem.u32(constraint + 0x14);
                    let second = e.mem.u32(constraint + 0x18);
                    if (first == 0 || e.mem.u32(first + 0xcc) != 0)
                        && (second == 0 || e.mem.u32(second + 0xcc) != 0)
                    {
                        engine_core::typed_call!(
                            crate::havok::FAMILY,
                            0x00c9_7d30,
                            crate::havok::hkpworld_h::add_constraint(
                                e,
                                crate::word_as(world),
                                crate::word_as(constraint)
                            )
                        );
                    }
                }
                let array = e.get(this, BhkWorld::pConstraintInstanceBatch).addr();
                let constraint = e.mem.u32(array + index * 4);
                if constraint != 0 {
                    e.call(HAVOK_RELEASE, &args![constraint]);
                }
                index += 1;
            }
            let array = e.get(this, BhkWorld::pConstraintInstanceBatch).addr();
            let count = e.get(this, BhkWorld::iConstraintInstanceBatchCount);
            clear_pointers(e, array, count);
            e.set(this, BhkWorld::iConstraintInstanceBatchCount, 0);
        }
    }
    leave_scope(e, scope);
}

// Typed from 00c679a0
pub fn flush_entity_removals(e: &mut Engine, this: Ptr<BhkWorld>) {
    let scope = enter_scope(e);
    let count = e.get(this, BhkWorld::iEntityRemoveBatchCount);
    if count != 0 {
        if count >= 3000 {
            e.set(this, BhkWorld::iEntityRemoveBatchCount, 3000);
        }
        let world = hk_world(e, this.cast());
        if world != 0 {
            let array = e.get(this, BhkWorld::pEntityRemoveBatch).addr();
            let count = e.get(this, BhkWorld::iEntityRemoveBatchCount);
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00c9_51b0,
                crate::havok::hkpworld_k::remove_entity_batch(
                    e,
                    crate::word_as(world),
                    crate::word_as(array),
                    crate::word_as(count)
                )
            );
            let mut index = 0;
            while index < e.get(this, BhkWorld::iEntityRemoveBatchCount) {
                let array = e.get(this, BhkWorld::pEntityRemoveBatch).addr();
                let entity = e.mem.u32(array + index * 4);
                clear_entity_removal_flag(e, entity);
                let array = e.get(this, BhkWorld::pEntityRemoveBatch).addr();
                let entity = e.mem.u32(array + index * 4);
                e.call(HAVOK_RELEASE, &args![entity]);
                index += 1;
            }
            let array = e.get(this, BhkWorld::pEntityRemoveBatch).addr();
            let count = e.get(this, BhkWorld::iEntityRemoveBatchCount);
            clear_pointers(e, array, count);
            e.set(this, BhkWorld::iEntityRemoveBatchCount, 0);
        }
    }
    leave_scope(e, scope);
}

// Typed from 00c67aa0
pub fn bhk_world_remove_batched_entities_partial(e: &mut Engine, this: Ptr<BhkWorld>) {
    let scope = enter_scope(e);
    let count = e.get(this, BhkWorld::iEntityRemoveBatchCount);
    if count != 0 {
        if count >= 3000 {
            e.set(this, BhkWorld::iEntityRemoveBatchCount, 3000);
        }
        let count = e.get(this, BhkWorld::iEntityRemoveBatchCount);
        let taken = e
            .global::<u32>(GLOBAL_ENTITY_REMOVE_PARTIAL_LIMIT)
            .min(count);
        let first = count - taken;
        let world = hk_world(e, this.cast());
        if world != 0 {
            let array = e.get(this, BhkWorld::pEntityRemoveBatch).addr();
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00c9_51b0,
                crate::havok::hkpworld_k::remove_entity_batch(
                    e,
                    crate::word_as(world),
                    crate::word_as(array + first * 4),
                    crate::word_as(taken)
                )
            );
            let mut index = first;
            while index < e.get(this, BhkWorld::iEntityRemoveBatchCount) {
                let array = e.get(this, BhkWorld::pEntityRemoveBatch).addr();
                let entity = e.mem.u32(array + index * 4);
                clear_entity_removal_flag(e, entity);
                let array = e.get(this, BhkWorld::pEntityRemoveBatch).addr();
                let entity = e.mem.u32(array + index * 4);
                e.call(HAVOK_RELEASE, &args![entity]);
                let array = e.get(this, BhkWorld::pEntityRemoveBatch).addr();
                e.mem.set_u32(array + index * 4, 0);
                index += 1;
            }
            e.set(this, BhkWorld::iEntityRemoveBatchCount, first);
        }
    }
    leave_scope(e, scope);
}

// Typed from 00c67bc0
pub fn flush_phantom_removals(e: &mut Engine, this: Ptr<BhkWorld>) {
    let scope = enter_scope(e);
    let count = e.get(this, BhkWorld::iPhantomBatchCount);
    if count != 0 {
        if count >= 200 {
            e.set(this, BhkWorld::iPhantomBatchCount, 200);
        }
        let world = hk_world(e, this.cast());
        if world != 0 {
            let array = e.get(this, BhkWorld::pPhantomBatch).addr();
            let count = e.get(this, BhkWorld::iPhantomBatchCount);
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00c9_5800,
                crate::havok::hkpworld_l::remove_phantom_batch(
                    e,
                    crate::word_as(world),
                    crate::word_as(array),
                    crate::word_as(count)
                )
            );
            let mut index = 0;
            while index < e.get(this, BhkWorld::iPhantomBatchCount) {
                let array = e.get(this, BhkWorld::pPhantomBatch).addr();
                let phantom = e.mem.u32(array + index * 4);
                if phantom != 0 {
                    let body = e.mem.u32(phantom + 0xc);
                    if body != 0 {
                        let flags = e.mem.u8(body + 0x14);
                        e.mem.set_u8(body + 0x14, flags & 0xdf);
                    }
                }
                let array = e.get(this, BhkWorld::pPhantomBatch).addr();
                let phantom = e.mem.u32(array + index * 4);
                e.call(HAVOK_RELEASE, &args![phantom]);
                index += 1;
            }
            let array = e.get(this, BhkWorld::pPhantomBatch).addr();
            let count = e.get(this, BhkWorld::iPhantomBatchCount);
            clear_pointers(e, array, count);
            e.set(this, BhkWorld::iPhantomBatchCount, 0);
        }
    }
    leave_scope(e, scope);
}

// Typed from 00c67cd0
pub fn flush_action_removals(e: &mut Engine, this: Ptr<BhkWorld>) {
    let scope = enter_scope(e);
    let count = e.get(this, BhkWorld::iActionBatchCount);
    if count != 0 {
        if count >= 100 {
            e.set(this, BhkWorld::iActionBatchCount, 100);
        }
        let world = hk_world(e, this.cast());
        if world != 0 {
            let mut index = 0;
            while index < e.get(this, BhkWorld::iActionBatchCount) {
                let array = e.get(this, BhkWorld::pActionBatch).addr();
                let action = e.mem.u32(array + index * 4);
                if action != 0 && e.mem.u32(action + 8) != 0 {
                    engine_core::typed_call!(
                        crate::havok::FAMILY,
                        0x00c9_7f50,
                        crate::havok::hkpworld_c::remove_action(
                            e,
                            crate::word_as(world),
                            crate::word_as(action)
                        )
                    );
                }
                let array = e.get(this, BhkWorld::pActionBatch).addr();
                let action = e.mem.u32(array + index * 4);
                if action != 0 {
                    e.call(HAVOK_RELEASE, &args![action]);
                }
                index += 1;
            }
            let array = e.get(this, BhkWorld::pActionBatch).addr();
            let count = e.get(this, BhkWorld::iActionBatchCount);
            clear_pointers(e, array, count);
            e.set(this, BhkWorld::iActionBatchCount, 0);
        }
    }
    leave_scope(e, scope);
}

// Typed from 00c67df0
pub fn flush_constraint_removals(e: &mut Engine, this: Ptr<BhkWorld>) {
    let scope = enter_scope(e);
    let count = e.get(this, BhkWorld::iConstraintInstanceBatchCount);
    if count != 0 {
        if count >= 200 {
            e.set(this, BhkWorld::iConstraintInstanceBatchCount, 200);
        }
        let world = hk_world(e, this.cast());
        if world != 0 {
            let mut index = 0;
            while index < e.get(this, BhkWorld::iConstraintInstanceBatchCount) {
                let array = e.get(this, BhkWorld::pConstraintInstanceBatch).addr();
                let constraint = e.mem.u32(array + index * 4);
                if constraint != 0 && e.mem.u32(constraint + 8) != 0 {
                    e.with_stack(4, |e, out| {
                        engine_core::typed_call!(
                            crate::havok::FAMILY,
                            0x00c9_7e80,
                            crate::havok::hkpworld_g::remove_constraint(
                                e,
                                crate::word_as(world),
                                crate::word_as(out),
                                crate::word_as(constraint)
                            )
                        );
                    });
                }
                let array = e.get(this, BhkWorld::pConstraintInstanceBatch).addr();
                let constraint = e.mem.u32(array + index * 4);
                if constraint != 0 {
                    e.call(HAVOK_RELEASE, &args![constraint]);
                }
                index += 1;
            }
            let array = e.get(this, BhkWorld::pConstraintInstanceBatch).addr();
            let count = e.get(this, BhkWorld::iConstraintInstanceBatchCount);
            clear_pointers(e, array, count);
            e.set(this, BhkWorld::iConstraintInstanceBatchCount, 0);
        }
    }
    leave_scope(e, scope);
}

// Typed from 00c67f20
pub fn clear_world_list(e: &mut Engine, this: Ptr) {
    if e.mem.u32(this.addr() + 4) != 0 {
        loop {
            let node = e.mem.u32(this.addr() + 4);
            let next = e.mem.u32(node + 4);
            e.mem.set_u32(node + 4, 0);
            let node = e.mem.u32(this.addr() + 4);
            if node != 0 {
                engine_core::typed_call!(
                    crate::havok::FAMILY,
                    0x00c6_8ae0,
                    crate::havok::operations::bhkworld_destruct(
                        e,
                        crate::word_as(Ptr::<()>::new(node))
                    )
                );
                e.call(HEAP_FREE, &args![HEAP_SINGLETON, node]);
            }
            e.mem.set_u32(this.addr() + 4, next);
            if next == 0 {
                break;
            }
        }
    }
    let head = e.mem.u32(this.addr());
    if head != 0 {
        let count = e.call(INTERLOCKED_DECREMENT, &args![head + 4]).i32();
        if count == 0 {
            e.vcall(head, 4, &[]);
        }
        e.mem.set_u32(this.addr(), 0);
    }
}

// Typed from 00c681c0
pub fn initialize_world_info(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    engine_core::typed_call!(crate::havok::FAMILY, 0x00c9_0b80, crate::havok::runtime_helpers::support_90_constructor_writes_every_default_and_nothing_else_sdk::constructor_writes_every_default_and_nothing_else(e,crate::word_as(this)));
    let unit = e.mem.u32(0x0101_1d78);
    let second = e.mem.u32(0x011a_fed4);
    e.mem.set_u32(base, 0x010c_3c44);
    e.mem.set_u8(base + 0x29, 0);
    let scalar = e.mem.u32(0x0101_e2bc);
    e.mem.set_u32(base + 0x54, scalar);
    let scalar = e.mem.u32(0x0104_da48);
    e.mem.set_u32(base + 0x24, scalar);
    for (lane, word) in [unit, second, unit, unit].into_iter().enumerate() {
        e.mem
            .set_u32(base + 0x10 + u32::try_from(lane).unwrap() * 4, word);
    }
    let flag = e.mem.u8(0x011a_fe5c);
    e.mem.set_u8(base + 0xd1, flag);
    e.mem.set_u8(base + 0xa7, 0);
    e.mem.set_u8(base + 0x28, 3);
    let scalar = e.mem.u32(0x0126_7b38);
    e.mem.set_u32(base + 0x68, scalar);
    this
}

// Typed from 00c68230
pub fn bhk_world_init_system(e: &mut Engine) {
    const ALLOCATOR_INITIALIZED: u32 = 0x0126_7b58;
    const ALLOCATOR_STORAGE: u32 = 0x0126_7b54;
    const MEMORY_SYSTEM_STORAGE: u32 = 0x0120_4410;
    const BUFFER: u32 = 0x0120_77a0;
    let scope = enter_scope(e);
    if e.global::<u8>(0x0126_8414) == 0 {
        if e.global::<u32>(ALLOCATOR_INITIALIZED) & 1 == 0 {
            let flags = e.global::<u32>(ALLOCATOR_INITIALIZED);
            e.set_global(ALLOCATOR_INITIALIZED, flags | 1);
            e.set_global(ALLOCATOR_STORAGE, ALLOCATOR_VTABLE);
            engine_core::typed_call!(
                crate::crt::FAMILY,
                0x00ec_658f,
                crate::crt::runtime::atexit(e, engine_core::Ptr::new(0x00fd_dd40))
            );
        }
        e.with_stack(8, |e, frame| {
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00cb_bfa0,
                crate::havok::lifecycle::hk_memory_system_frame_info_frame_info(
                    e,
                    crate::word_as(frame)
                )
            );
            e.mem.set_u32(frame.addr(), 0);
            let system = engine_core::typed_call!(crate::havok::FAMILY, 0x00cd_0a60, crate::havok::geometry_and_allocators::hkfreelistmemorysystem_object::hk_free_list_memory_system_hk_free_list_memory_system(e,crate::word_as(MEMORY_SYSTEM_STORAGE)); registers MEMORY_SYSTEM_STORAGE).u32();
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00cd_06c0,
                crate::havok::lifecycle::hkfreelistmemorysystem_initialize_field_4(
                    e,
                    crate::word_as(system),
                    crate::word_as(ALLOCATOR_STORAGE)
                )
            );
            e.set_global(GLOBAL_MEMORY_SYSTEM, system);
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00cb_bfb0,
                crate::havok::fields::hkmemorysystem_write_memory_system_instance(
                    e,
                    crate::word_as(system)
                )
            );
            let system = e.global::<u32>(GLOBAL_MEMORY_SYSTEM);
            let router = e.vcall(system, 4, &args![frame, 1u32]).u32();
            let middle = e.mem.u32(router + 0x10);
            e.mem.set_u32(router + 0xc, middle);
            e.mem.set_u32(router + 0x18, middle);
            e.mem.set_u32(router + 4, BUFFER);
            e.mem.set_u32(router, BUFFER);
            e.mem.set_u32(router + 8, BUFFER + 0x60000);
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00cb_bb10,
                crate::havok::inertia_vectors::hkbasesystem_install_table_and_call(
                    e,
                    crate::word_as(router),
                    crate::word_as(0x0084_cbd0u32),
                    crate::word_as(0u32)
                )
            );
        });
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c8_28f0,
            crate::havok::collision_filter::bhk_collision_filter_init_flags(e)
        );
        let memory = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c8_5750,
            crate::havok::agents::memory_router(e)
        );
        let allocator = e.mem.u32(memory + 0x10);
        let filter = e.vcall(allocator, 4, &args![0x30u32]).u32();
        e.mem.set_u16(filter + 4, 0x30);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cb_fba0,
            crate::havok::lifecycle::construct_2(e, crate::word_as(filter))
        );
        e.mem.set_u32(filter, 0x010c_3c18);
        e.mem.set_u32(filter + 8, 0x010c_3c0c);
        e.mem.set_u32(filter + 0xc, 0x010c_3bf8);
        e.mem.set_u32(filter + 0x10, 0x010c_3bec);
        e.mem.set_u32(filter + 0x14, 0x010c_3be0);
        e.set_global(GLOBAL_COLLISION_FILTER, filter);
        for (name, creator) in BHK_STREAM_LOADERS {
            typed_call!(
                crate::nimain::FAMILY,
                0x00a6_4900,
                crate::nimain::stream::register_loader(e, name, creator)
            );
        }
        if e.global::<u32>(GLOBAL_MULTITHREADED_SYSTEM) == 0 {
            let memory = e.call(HEAP_ALLOC, &args![HEAP_SINGLETON, 0x1cu32]).u32();
            let system = if memory != 0 {
                engine_core::typed_call!(
                    crate::havok::FAMILY,
                    0x00cb_f400,
                    crate::havok::lifecycle::bhk_multithreaded_system_bhk_multithreaded_system(
                        e,
                        crate::word_as(memory)
                    )
                )
                .addr()
            } else {
                0
            };
            e.set_global(GLOBAL_MULTITHREADED_SYSTEM, system);
        }
    }
    leave_scope(e, scope);
}

// Typed from 00c688b0
pub fn bhk_world_update_debug_color(e: &mut Engine, this: Ptr<BhkWorld>) {
    if !e.get(this, BhkWorld::pDebugger).is_null() {
        let mut remaining = e.get(this, BhkWorld::debugColorCount);
        if remaining != 0 {
            loop {
                remaining -= 1;
                let array = e.get(this, BhkWorld::debugColorData).addr();
                let first = e.mem.u32(array + remaining * 8);
                let second = e.mem.u32(array + remaining * 8 + 4);
                let target = e.global::<u32>(0x0126_81e0);
                engine_core::typed_call!(
                    crate::havok::FAMILY,
                    0x00c9_84a0,
                    crate::havok::display_streams::hk_debug_display_set_geometry_color(
                        e,
                        crate::word_as(target),
                        crate::word_as(second),
                        crate::word_as(first),
                        crate::word_as(0u32)
                    )
                );
                if remaining == 0 {
                    break;
                }
            }
        }
    }
    e.set(this, BhkWorld::debugColorCount, 0);
}

// Typed from 00c68b50
pub fn push_world_list(e: &mut Engine, this: Ptr, item: Ptr) {
    if e.mem.u32(item.addr()) == 0 {
        return;
    }
    if e.mem.u32(this.addr()) == 0 {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c6_63d0,
            crate::havok::bodies::ref_assign(e, crate::word_as(this), crate::word_as(item))
        );
        return;
    }
    let node = e.call(HEAP_ALLOC, &args![HEAP_SINGLETON, 8u32]).u32();
    if node != 0 {
        let head = e.mem.u32(this.addr());
        e.mem.set_u32(node, head);
        if head != 0 {
            e.call(INTERLOCKED_INCREMENT, &args![head + 4]);
        }
        e.mem.set_u32(node + 4, 0);
    }
    let second = e.mem.u32(this.addr() + 4);
    e.mem.set_u32(node + 4, second);
    e.mem.set_u32(this.addr() + 4, node);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c6_63d0,
        crate::havok::bodies::ref_assign(e, crate::word_as(this), crate::word_as(item))
    );
}

// Typed from 00c68bf0
pub fn bhk_world_remove(e: &mut Engine, this: Ptr<BhkWorld>, object: Ptr) -> bool {
    let world = hk_world(e, this.cast());
    if world == 0 || object.is_null() {
        return false;
    }
    let body = e.mem.u32(object.addr() + 0xc);
    if e.get(this, BhkWorld::iBatchRemove) != 0 {
        if body == 0 {
            return true;
        }
        let flags = e.mem.u32(body + 0x10);
        if flags & 0x30 != 0 {
            return true;
        }
        e.mem.set_u32(body + 0x10, flags | 0x20);
        if e.get(this, BhkWorld::iEntityRemoveBatchCount) >= 0xbb8 {
            flush_full_removal_batches(e, this);
        }
        e.call(HAVOK_ADD_REFERENCE, &args![object]);
        let count = e.get(this, BhkWorld::iEntityRemoveBatchCount);
        let array = e.get(this, BhkWorld::pEntityRemoveBatch).addr();
        e.mem.set_u32(array + count * 4, object.addr());
        e.set(
            this,
            BhkWorld::iEntityRemoveBatchCount,
            count.wrapping_add(1),
        );
        return true;
    }
    if body == 0 || e.mem.u8(body + 0x10) & 0x30 != 0 {
        return true;
    }
    e.with_stack(4, |e, out| {
        e.mem.set_u32(out.addr(), object.addr());
        let result = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c9_1620,
            crate::havok::hkpworld_i::remove_entity(
                e,
                crate::word_as(world),
                crate::word_as(out),
                crate::word_as(object)
            )
        )
        .addr();
        e.mem.u8(result) != 0
    })
}

// Typed from 00c68cb0
pub fn bhk_world_remove_ov2(e: &mut Engine, this: Ptr<BhkWorld>, object: Ptr) -> bool {
    let world = hk_world(e, this.cast());
    if world == 0 || object.is_null() {
        return false;
    }
    let body = e.mem.u32(object.addr() + 0xc);
    if e.get(this, BhkWorld::iBatchRemove) != 0 {
        if body == 0 {
            return true;
        }
        let flags = e.mem.u8(body + 0x14);
        if flags & 0x30 != 0 {
            return true;
        }
        e.mem.set_u8(body + 0x14, flags | 0x20);
        if e.get(this, BhkWorld::iPhantomBatchCount) >= 0xc8 {
            flush_full_removal_batches(e, this);
        }
        e.call(HAVOK_ADD_REFERENCE, &args![object]);
        let count = e.get(this, BhkWorld::iPhantomBatchCount);
        let array = e.get(this, BhkWorld::pPhantomBatch).addr();
        e.mem.set_u32(array + count * 4, object.addr());
        e.set(this, BhkWorld::iPhantomBatchCount, count.wrapping_add(1));
        return true;
    }
    if body != 0 && e.mem.u8(body + 0x14) & 0x30 == 0 {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c9_2c70,
            crate::havok::hkpworld_h::remove_phantom(
                e,
                crate::word_as(world),
                crate::word_as(object)
            )
        );
    }
    true
}

// Typed from 00c68d50
pub fn bhk_world_remove_ov3(e: &mut Engine, this: Ptr<BhkWorld>, object: Ptr) -> bool {
    let world = hk_world(e, this.cast());
    if world == 0 || object.is_null() {
        return false;
    }
    if e.get(this, BhkWorld::iBatchRemove) != 0 {
        if e.get(this, BhkWorld::iConstraintInstanceBatchCount) >= 0xc8 {
            flush_full_removal_batches(e, this);
        }
        e.call(HAVOK_ADD_REFERENCE, &args![object]);
        let count = e.get(this, BhkWorld::iConstraintInstanceBatchCount);
        let array = e.get(this, BhkWorld::pConstraintInstanceBatch).addr();
        e.mem.set_u32(array + count * 4, object.addr());
        e.set(
            this,
            BhkWorld::iConstraintInstanceBatchCount,
            count.wrapping_add(1),
        );
    } else {
        e.with_stack(4, |e, out| {
            e.mem.set_u32(out.addr(), object.addr());
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00c9_7e80,
                crate::havok::hkpworld_g::remove_constraint(
                    e,
                    crate::word_as(world),
                    crate::word_as(out),
                    crate::word_as(object)
                )
            );
        });
    }
    true
}

// Typed from 00c68f50
pub fn bs_simple_list_ni_pointer_bhk_action_remove(e: &mut Engine, this: Ptr, item: Ptr) {
    let target = e.mem.u32(item.addr());
    if target == 0 {
        return;
    }
    let second = e.mem.u32(this.addr() + 4);
    if second == 0 && e.mem.u32(this.addr()) == 0 {
        return;
    }
    let mut previous = this.addr();
    let mut node = this.addr();
    loop {
        if e.mem.u32(node) == target {
            if node == this.addr() {
                if second != 0 {
                    let after = e.mem.u32(second + 4);
                    e.mem.set_u32(this.addr() + 4, after);
                    engine_core::typed_call!(
                        crate::havok::FAMILY,
                        0x00c6_63d0,
                        crate::havok::bodies::ref_assign(
                            e,
                            crate::word_as(this),
                            crate::word_as(second)
                        )
                    );
                    e.mem.set_u32(second + 4, 0);
                    engine_core::typed_call!(
                        crate::havok::FAMILY,
                        0x00c6_8ae0,
                        crate::havok::operations::bhkworld_destruct(
                            e,
                            crate::word_as(Ptr::<()>::new(second))
                        )
                    );
                    e.call(HEAP_FREE, &args![HEAP_SINGLETON, second]);
                } else {
                    let head = e.mem.u32(this.addr());
                    if head != 0 {
                        let count = e.call(INTERLOCKED_DECREMENT, &args![head + 4]).i32();
                        if count == 0 {
                            e.vcall(head, 4, &[]);
                        }
                        e.mem.set_u32(this.addr(), 0);
                    }
                }
            } else {
                let after = e.mem.u32(node + 4);
                e.mem.set_u32(previous + 4, after);
                e.mem.set_u32(node + 4, 0);
                engine_core::typed_call!(
                    crate::havok::FAMILY,
                    0x00c6_8ae0,
                    crate::havok::operations::bhkworld_destruct(
                        e,
                        crate::word_as(Ptr::<()>::new(node))
                    )
                );
                e.call(HEAP_FREE, &args![HEAP_SINGLETON, node]);
            }
            return;
        }
        previous = node;
        node = e.mem.u32(node + 4);
        if node == 0 {
            return;
        }
    }
}

// Typed from 00c69010
pub fn create_world(e: &mut Engine, this: Ptr<BhkWorld>, cinfo: Ptr) -> Ptr<BhkWorld> {
    let base = this.addr();
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_7c30,
        crate::havok::lifecycle::construct(e, crate::word_as(this))
    );
    e.set(this, BhkWorld::pInfo, Ptr::NULL);
    e.mem.set_u32(base, 0x010c_40b4);
    e.set(this, BhkWorld::pDebugger, Ptr::NULL);
    e.set(this, BhkWorld::bAdded, false);
    e.set(this, BhkWorld::bEnabled, false);
    e.set(this, BhkWorld::bDebugDisplay, false);
    for offset in [0x18, 0x1c, 0x20, 0x24, 0x28, 0x30, 0x38, 0x40, 0x48, 0x50] {
        e.mem.set_u32(base + offset, 0);
    }
    let zero_vector = e.mem.bytes(GLOBAL_ZERO_VECTOR, 16);
    e.mem.write(base + 0x60, &zero_vector);
    e.mem.set_u32(base + 0x70, 0);
    e.mem.set_u32(base + 0x74, 0);
    e.mem.set_u32(base + 0x78, 0x8000_0000);
    e.mem.set_u32(base + 0x7c, 0);
    e.mem.set_u32(base + 0x80, 0);
    e.mem.set_u32(base + 0x84, 0x8000_0000);
    e.mem.set_u32(base + 0x90, 0);
    e.mem.set_u32(base + 0x94, 0);
    let scope = enter_scope(e);
    let worlds = e.global::<u32>(GLOBAL_WORLD_COUNT);
    e.set_global(GLOBAL_WORLD_COUNT, worlds.wrapping_add(1));
    for (field, size) in [
        (0x2cu32, 12000u32),
        (0x34, 800),
        (0x3c, 400),
        (0x44, 800),
        (0x4c, 12000),
    ] {
        let block = e.call(HEAP_ALLOC, &args![HEAP_SINGLETON, size]).u32();
        e.mem.set_u32(base + field, block);
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00ec_61c0,
            crate::crt::mem::memset(e, crate::word_as(block), 0u32, crate::word_as(size))
        );
    }
    let tau_ratio = e.global::<f32>(0x0126_7b38);
    e.set_global(0x0126_7b38, if tau_ratio < 1.0 { tau_ratio } else { 1.0 });
    typed_call!(
        crate::havok::FAMILY,
        0x00c6_7f20,
        crate::havok::world_queries::clear_world_list(e, Ptr::new(base + 0x90))
    );
    let cinfo_base: Ptr = if cinfo.is_null() {
        Ptr::NULL
    } else {
        Ptr::new(cinfo.addr() + 0xf0)
    };
    {
        let parameters = args![this, cinfo_base];
        e.inline_helper().call(0x00c6_6c90, &parameters);
    };
    let world = hk_world(e, this.cast());
    let tau = e.mem.f32(world + 0x1e4);
    e.set(this, BhkWorld::fOriginalTau, tau);
    let world = hk_world(e, this.cast());
    let damping = e.mem.f32(world + 0x1e8);
    e.set(this, BhkWorld::fOriginalDamping, damping);
    leave_scope(e, scope);
    this
}

// Typed from 00c69240
pub fn bhk_world_get_viewer_strings(e: &mut Engine, this: Ptr<BhkWorld>, strings: Ptr) {
    const COUNTERS: [(u32, u32); 8] = [
        (0x010c_41e4, 0x0126_77a4),
        (0x010c_41dc, 0x0126_8154),
        (0x010c_41d0, 0x0126_8188),
        (0x010c_41c4, 0x0126_81fc),
        (0x010c_41b8, 0x0126_81bc),
        (0x010c_41b0, 0x0126_80f8),
        (0x010c_41a4, 0x0126_8238),
        (0x010c_4190, 0x0126_8654),
    ];
    let scope = enter_scope(e);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_78c0,
        crate::havok::world_shapes::bhk_serializable_get_viewer_strings(
            e,
            crate::word_as(this),
            crate::word_as(strings)
        )
    );
    e.with_stack(4, |e, slot| {
        let name = e.mem.u32(0x0126_7824);
        let text = engine_core::typed_call!(crate::nimain::FAMILY, 0x00a7_d330, crate::nimain::viewer_strings::class_name(e, crate::word_as(name)); registers name).u32();
        e.mem.set_u32(slot.addr(), text);
        append_viewer_string(e, strings, slot);

        let enabled = e.mem.u8(this.addr() + BhkWorld::bEnabled.off);
        e.mem.set_u8(slot.addr(), enabled);
        let word = e.mem.u32(slot.addr());
        let text = engine_core::typed_call!(crate::nimain::FAMILY, 0x00a7_d370, crate::nimain::viewer_strings::bool_value(e, crate::word_as(0x0109_c7d8u32), crate::word_as(word)); registers 0x0109_c7d8u32, word).u32();
        e.mem.set_u32(slot.addr(), text);
        append_viewer_string(e, strings, slot);

        let attached = !e.get(this, BhkWorld::pDebugger).is_null();
        e.mem.set_u8(slot.addr(), attached as u8);
        let word = e.mem.u32(slot.addr());
        let text = engine_core::typed_call!(crate::nimain::FAMILY, 0x00a7_d370, crate::nimain::viewer_strings::bool_value(e, crate::word_as(0x010c_41ecu32), crate::word_as(word)); registers 0x010c_41ecu32, word).u32();
        e.mem.set_u32(slot.addr(), text);
        append_viewer_string(e, strings, slot);

        for (label, counter) in COUNTERS {
            let value = e.mem.u32(counter);
            let text = engine_core::typed_call!(crate::nimain::FAMILY, 0x00a7_d510, crate::nimain::viewer_strings::u32_value(e, crate::word_as(label), crate::word_as(value)); registers label, value).u32();
            e.mem.set_u32(slot.addr(), text);
            append_viewer_string(e, strings, slot);
        }
    });
    leave_scope(e, scope);
}

// Typed from 00c69580
pub fn remove_action(e: &mut Engine, this: Ptr<BhkWorld>, action: Ptr) -> bool {
    let scope = enter_scope(e);
    let world = hk_world(e, this.cast());
    if world == 0 || action.is_null() {
        leave_scope(e, scope);
        return false;
    }
    let reference = e.mem.u32(action.addr() + 0x10);
    if reference != 0 {
        e.with_stack(4, |e, slot| {
            e.mem.set_u32(slot.addr(), reference);
            e.call(INTERLOCKED_INCREMENT, &args![reference + 4]);
            typed_call!(
                crate::havok::FAMILY,
                0x00c6_8f50,
                crate::havok::world_queries::bs_simple_list_ni_pointer_bhk_action_remove(
                    e,
                    Ptr::new(this.addr() + 0x90),
                    slot
                )
            );
            let count = e.call(INTERLOCKED_DECREMENT, &args![reference + 4]).i32();
            if count == 0 {
                e.vcall(reference, 4, &[]);
            }
        });
    }
    if e.get(this, BhkWorld::iBatchRemove) != 0 {
        if e.get(this, BhkWorld::iActionBatchCount) >= 0x64 {
            flush_full_removal_batches(e, this);
        }
        e.call(HAVOK_ADD_REFERENCE, &args![action]);
        let count = e.get(this, BhkWorld::iActionBatchCount);
        let array = e.get(this, BhkWorld::pActionBatch).addr();
        e.mem.set_u32(array + count * 4, action.addr());
        e.set(this, BhkWorld::iActionBatchCount, count.wrapping_add(1));
    } else {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c9_7f50,
            crate::havok::hkpworld_c::remove_action(
                e,
                crate::word_as(world),
                crate::word_as(action)
            )
        );
    }
    leave_scope(e, scope);
    true
}

// Typed from 00c696d0
pub fn bhk_world_pick_object(e: &mut Engine, this: Ptr<BhkWorld>, pick: Ptr) -> bool {
    let base = pick.addr();
    if e.global::<u8>(GLOBAL_PICK_COUNT_OVERRIDE) == 0 {
        let limit = if e.global::<u8>(GLOBAL_PICK_LIMIT_SELECTOR) != 0 {
            e.global::<f32>(GLOBAL_PICK_LIMIT_ALTERNATE)
        } else {
            e.global::<f32>(GLOBAL_PICK_LIMIT_NORMAL)
        };
        if limit < e.global::<f32>(GLOBAL_WORLD_FLOAT) {
            e.mem.set_u8(base + 0xac, 1);
            e.mem.set_f32(base + 0x40, 1.0);
            e.mem.set_u32(base + 0x44, u32::MAX);
            e.mem.set_u32(base + 0x50, u32::MAX);
            e.mem.set_u32(base + 0x80, 0);
            e.mem.set_u32(base + 0x70, 0);
            return false;
        }
    }
    profile_record(e, PROFILE_BEGIN_PICK_OBJECT);
    let mut hit = false;
    let world = hk_world(e, this.cast());
    if world != 0 {
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0045_8840,
            crate::cell_refs::tes_p2::bhk_pick_data_calc_to(e, crate::word_as(pick))
        );
        let result = base + 0x30;
        e.mem.set_f32(base + 0x40, 1.0);
        e.mem.set_u32(base + 0x80, 0);
        e.mem.set_u32(base + 0x44, u32::MAX);
        e.mem.set_u32(base + 0x70, 0);
        e.mem.set_u32(base + 0x50, u32::MAX);
        let output = e.mem.u32(base + 0xa8);
        let filter = e.mem.u32(base + 0xa0);
        if output != 0 {
            if filter == 0 {
                engine_core::typed_call!(
                    crate::havok::FAMILY,
                    0x00c9_1f70,
                    crate::havok::casts::world_cast_ray(
                        e,
                        crate::word_as(world),
                        crate::word_as(pick),
                        crate::word_as(output)
                    )
                );
            } else {
                cast_ray_with_filter(e, world, pick, filter, output);
            }
            if e.mem.u32(output + 0x14) != 0 {
                engine_core::typed_call!(
                    crate::havok::FAMILY,
                    0x00c8_55f0,
                    crate::havok::methods::invoke_sort_range(e, crate::word_as(output))
                );
                let best = e.mem.u32(output + 0x10);
                engine_core::typed_call!(
                    crate::ai::FAMILY,
                    0x009c_1aa0,
                    crate::ai::projectile::fn_009c1aa0(
                        e,
                        crate::word_as(result),
                        crate::word_as(best)
                    )
                );
                let value = e.mem.u32(best + 0x50);
                e.mem.set_u32(result + 0x50, value);
                hit = true;
            }
        } else {
            let input = e.mem.u32(base + 0xa4);
            if input != 0 {
                e.mem.set_f32(input + 0x20, 1.0);
                e.mem.set_u32(input + 0x60, 0);
                e.mem.set_u32(input + 0x24, u32::MAX);
                e.mem.set_u32(input + 0x50, 0);
                e.mem.set_u32(input + 0x30, u32::MAX);
                e.mem.set_f32(input + 4, 1.0);
                if filter == 0 {
                    engine_core::typed_call!(
                        crate::havok::FAMILY,
                        0x00c9_1f70,
                        crate::havok::casts::world_cast_ray(
                            e,
                            crate::word_as(world),
                            crate::word_as(pick),
                            crate::word_as(input)
                        )
                    );
                } else {
                    cast_ray_with_filter(e, world, pick, filter, input);
                }
                if e.mem.u32(input + 0x60) != 0 {
                    engine_core::typed_call!(
                        crate::ai::FAMILY,
                        0x009c_1a70,
                        crate::ai::projectile::fn_009c1a70(
                            e,
                            crate::word_as(result),
                            crate::word_as(input + 0x10)
                        )
                    );
                    hit = true;
                }
            } else {
                engine_core::typed_call!(
                    crate::havok::FAMILY,
                    0x00c9_2040,
                    crate::havok::hkpworld_i::cast_ray_ov2(
                        e,
                        crate::word_as(world),
                        crate::word_as(pick),
                        crate::word_as(result)
                    )
                );
                hit = e.mem.u32(base + 0x80) != 0;
            }
        }
    }
    profile_record(e, PROFILE_END);
    hit
}

// Typed from 00c6a640
pub fn bhk_world_set_visual_debugger(e: &mut Engine, this: Ptr<BhkWorld>, enable: u8) {
    let scope = enter_scope(e);
    let debugger = e.get(this, BhkWorld::pDebugger);
    if enable == 0 {
        if !debugger.is_null() {
            hk_world(e, this.cast());
            e.call(HAVOK_RELEASE, &args![debugger]);
            e.set(this, BhkWorld::pDebugger, Ptr::NULL);
        }
    } else if debugger.is_null() {
        e.with_stack(12, |e, contexts| {
            let base = contexts.addr();
            e.mem.set_u32(base, 0);
            e.mem.set_u32(base + 4, 0);
            e.mem.set_u32(base + 8, 0x8000_0000);
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00cd_1ed0,
                crate::havok::physics_context::hkpphysicscontext_listener::hkp_physics_context_register_all_physics_processes(e)
            );
            let router = engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00c8_5750,
                crate::havok::agents::memory_router(e)
            );
            let allocator = e.mem.u32(router + 0x10);
            let memory = e.vcall(allocator, 4, &args![0x90u32]).u32();
            e.mem.set_u16(memory + 4, 0x90);
            let context = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00cd_25d0,
                crate::havok::entity_simulation::hkpphysicscontext_construct(
                    e,
                    crate::word_as(memory)
                )
            ))
            .u32();
            let world = hk_world(e, this.cast());
            engine_core::typed_call!(crate::havok::FAMILY, 0x00cd_2530, crate::havok::physics_context::hkpphysicscontext_listener::adding_a_world_hooks_the_deletion_listener_and_tells_the_listeners(e,crate::word_as(context),crate::word_as(world)));
            let entry = if context != 0 { context + 8 } else { 0 };
            let router = engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00c8_5750,
                crate::havok::agents::memory_router(e)
            );
            let allocator = e.mem.u32(router + 0x10);
            let capacity = e.mem.u32(base + 8) & 0x3fff_ffff;
            if e.mem.u32(base + 4) == capacity {
                engine_core::typed_call!(
                    crate::havok::FAMILY,
                    0x00c9_0940,
                    crate::havok::world::reserve_more(
                        e,
                        crate::word_as(allocator),
                        crate::word_as(contexts),
                        crate::word_as(4u32)
                    )
                );
            }
            let size = e.mem.u32(base + 4);
            let data = e.mem.u32(base);
            e.mem.set_u32(data + size * 4, entry);
            e.mem.set_u32(base + 4, size + 1);
            let router = engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00c8_5750,
                crate::havok::agents::memory_router(e)
            );
            let allocator = e.mem.u32(router + 0x10);
            let memory = e.vcall(allocator, 4, &args![0x90u32]).u32();
            e.mem.set_u16(memory + 4, 0x90);
            let created = engine_core::typed_call!(crate::havok::FAMILY, 0x00cd_1780, crate::havok::scene_attributes::hkvisualdebugger_agent::hk_visual_debugger_hk_visual_debugger(e,crate::word_as(memory),crate::word_as(contexts),crate::word_as(0u32)); registers memory, contexts, 0u32)
                .u32();
            e.set(this, BhkWorld::pDebugger, Ptr::new(created));
            engine_core::typed_call!(crate::havok::FAMILY, 0x00cd_0d00, crate::havok::scene_attributes::hkvisualdebugger_agent::hk_visual_debugger_serve(e,crate::word_as(created),crate::word_as(0x61a9u32)));
            let router = engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00c8_5750,
                crate::havok::agents::memory_router(e)
            );
            let allocator = e.mem.u32(router + 0x10);
            let capacity_word = e.mem.u32(base + 8);
            let data = e.mem.u32(base);
            e.mem.set_u32(base + 4, 0);
            free_array_buffer(
                e,
                allocator,
                data,
                capacity_word,
                (capacity_word & 0x3fff_ffff) * 4,
            );
        });
    }
    leave_scope(e, scope);
}

// Typed from 00c6a870
pub fn bhk_world_deactivate_all_islands(e: &mut Engine, this: Ptr) {
    let world = hk_world(e, this);
    if world == 0 {
        return;
    }
    hk_world(e, this);
    engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_55d0, crate::havok::world_simulation::cleanup_dirty_islands(e, crate::word_as(world)); registers world);
    hk_world(e, this);
    let mut data = 0u32;
    let mut capacity_word = 0x8000_0000u32;
    hk_world(e, this);
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let count = e.mem.i32(world + 0x2c);
    if count > 0 {
        let allocator = e.mem.u32(router + 0x10);
        let (block, granted) = e.with_stack(4, |e, size| {
            e.mem.set_i32(size.addr(), count.wrapping_mul(4));
            let block = e.vcall(allocator, 0xc, &args![size]).u32();
            (block, e.mem.i32(size.addr()))
        });
        data = block;
        capacity_word = (granted.wrapping_add((granted >> 31) & 3) >> 2) as u32;
    }
    let source = e.mem.u32(world + 0x28);
    for index in 0..count.max(0) as u32 {
        let island = e.mem.u32(source + index * 4);
        e.mem.set_u32(data + index * 4, island);
    }
    hk_world(e, this);
    let tolerance = e.global::<f32>(GLOBAL_TOLERANCE);
    for index in 0..count.max(0) as u32 {
        let island = e.mem.u32(data + index * 4);
        let bodies = e.mem.i32(island + 0x4c);
        let mut moving = false;
        let mut body_index = 0;
        while body_index < bodies && !moving {
            let bodies_array = e.mem.u32(island + 0x48);
            let body = e.mem.u32(bodies_array + body_index as u32 * 4);
            if !near_zero_vector(e, body + 0x1b0, tolerance)
                || !near_zero_vector(e, body + 0x1c0, tolerance)
            {
                moving = true;
            }
            body_index += 1;
        }
        if !moving {
            hk_world(e, this);
            engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_5420, crate::havok::world_simulation::mark_island_inactive(e, crate::word_as(world), crate::word_as(island)); registers world, island);
            hk_world(e, this);
        }
    }
    hk_world(e, this);
    engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_55d0, crate::havok::world_simulation::cleanup_dirty_islands(e, crate::word_as(world)); registers world);
    hk_world(e, this);
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let allocator = e.mem.u32(router + 0x10);
    free_array_buffer(
        e,
        allocator,
        data,
        capacity_word,
        (capacity_word & 0x3fff_ffff) * 4,
    );
}

// Typed from 00c6aac0
pub fn flush_action_additions(e: &mut Engine, this: Ptr<BhkWorld>) {
    let scope = enter_scope(e);
    let count = e.get(this, BhkWorld::iActionBatchCount);
    if count == 0 {
        leave_scope(e, scope);
        return;
    }
    if count >= 100 {
        e.set(this, BhkWorld::iActionBatchCount, 100);
    }
    let world = hk_world(e, this.cast());
    if world == 0 {
        leave_scope(e, scope);
        return;
    }
    let mut index = 0;
    while index < e.get(this, BhkWorld::iActionBatchCount) {
        let array = e.get(this, BhkWorld::pActionBatch).addr();
        let action = e.mem.u32(array + index * 4);
        if action != 0 && e.mem.u32(action + 8) == 0 {
            e.with_stack(12, |e, entities| {
                let base = entities.addr();
                e.mem.set_u32(base, 0);
                e.mem.set_u32(base + 4, 0);
                e.mem.set_u32(base + 8, 0x8000_0000);
                e.vcall(action, 0x10, &args![entities]);
                let listed = e.mem.i32(base + 4);
                let data = e.mem.u32(base);
                let mut all_in_world = true;
                let mut entry = 0;
                while entry < listed && all_in_world {
                    let item = e.mem.u32(data + entry as u32 * 4);
                    all_in_world = e.mem.u32(item + 8) == world;
                    entry += 1;
                }
                if listed <= 0 || all_in_world {
                    let array = e.get(this, BhkWorld::pActionBatch).addr();
                    let action = e.mem.u32(array + index * 4);
                    engine_core::typed_call!(
                        crate::havok::FAMILY,
                        0x00c9_7370,
                        crate::havok::hkpworld_i::add_action(
                            e,
                            crate::word_as(world),
                            crate::word_as(action)
                        )
                    );
                }
                let router = engine_core::typed_call!(
                    crate::havok::FAMILY,
                    0x00c8_5750,
                    crate::havok::agents::memory_router(e)
                );
                let allocator = e.mem.u32(router + 0x10);
                let capacity_word = e.mem.u32(base + 8);
                e.mem.set_u32(base + 4, 0);
                free_array_buffer(
                    e,
                    allocator,
                    data,
                    capacity_word,
                    (capacity_word & 0x3fff_ffff) * 4,
                );
            });
        }
        let array = e.get(this, BhkWorld::pActionBatch).addr();
        let action = e.mem.u32(array + index * 4);
        if action != 0 {
            e.call(HAVOK_RELEASE, &args![action]);
        }
        index += 1;
    }
    let array = e.get(this, BhkWorld::pActionBatch).addr();
    let count = e.get(this, BhkWorld::iActionBatchCount);
    clear_pointers(e, array, count);
    e.set(this, BhkWorld::iActionBatchCount, 0);
    leave_scope(e, scope);
}

// Typed from 00c6aca0
pub fn destroy_world(e: &mut Engine, this: Ptr<BhkWorld>) {
    let base = this.addr();
    e.mem.set_u32(base, WORLD_DESTRUCTOR_VTABLE);
    let scope = enter_scope(e);
    let worlds = e.global::<u32>(GLOBAL_WORLD_COUNT);
    e.set_global(GLOBAL_WORLD_COUNT, worlds.wrapping_sub(1));
    let debugger = e.get(this, BhkWorld::pDebugger);
    if !debugger.is_null() {
        hk_world(e, this.cast());
        e.call(HAVOK_RELEASE, &args![debugger]);
        e.set(this, BhkWorld::pDebugger, Ptr::NULL);
    }
    e.mem.set_u32(scope.0 + SCOPE_WORD, 0x10);
    hk_world(e, this.cast());
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_76a0,
        crate::havok::methods::bhk_serializable_kill(e, crate::word_as(this))
    );
    for field in [0x2cu32, 0x34, 0x3c, 0x44, 0x4c] {
        let block = e.mem.u32(base + field);
        e.call(HEAP_FREE, &args![HEAP_SINGLETON, block]);
    }
    let mut index = 0;
    while (index as i32) < e.get(this, BhkWorld::entityListenerCount) {
        let listeners = e.get(this, BhkWorld::entityListeners).addr();
        let listener = e.mem.u32(listeners + index * 4);
        if listener != 0 {
            e.vcall(listener, 0, &args![1u32]);
        }
        index += 1;
    }
    e.set(this, BhkWorld::entityListenerCount, 0);
    typed_call!(
        crate::havok::FAMILY,
        0x00c6_7f20,
        crate::havok::world_queries::clear_world_list(e, Ptr::new(base + 0x90))
    );
    leave_scope(e, scope);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c6_8ae0,
        crate::havok::operations::bhkworld_destruct(e, crate::word_as(Ptr::<()>::new(base + 0x90)))
    );
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let allocator = e.mem.u32(router + 0x10);
    e.set(this, BhkWorld::debugColorCount, 0);
    let capacity_word = e.mem.u32(base + 0x84);
    let data = e.get(this, BhkWorld::debugColorData).addr();
    free_array_buffer(
        e,
        allocator,
        data,
        capacity_word,
        (capacity_word & 0x3fff_ffff) * 8,
    );
    e.set(this, BhkWorld::debugColorData, Ptr::NULL);
    e.mem.set_u32(base + 0x84, 0x8000_0000);
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let allocator = e.mem.u32(router + 0x10);
    e.mem.set_u32(base + 0x74, 0);
    let capacity_word = e.mem.u32(base + 0x78);
    let data = e.get(this, BhkWorld::entityListeners).addr();
    free_array_buffer(
        e,
        allocator,
        data,
        capacity_word,
        (capacity_word & 0x3fff_ffff) * 4,
    );
    e.set(this, BhkWorld::entityListeners, Ptr::NULL);
    e.mem.set_u32(base + 0x78, 0x8000_0000);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_77b0,
        crate::havok::world_shapes::bhk_serializable_destructor(e, crate::word_as(this))
    );
}

// Typed from 00c6ae70
pub fn bhk_world_update(e: &mut Engine, this: Ptr<BhkWorld>) -> bool {
    let _time = engine_core::hitch::span(engine_core::hitch::Count::HavokNsMain);
    e.set_global(GLOBAL_WORLD_FLOAT, 0.0f32);
    e.set_global(GLOBAL_UPDATING, 1u8);
    e.set_global(GLOBAL_WORLD_INTEGER, 0u32);
    let mut stepped = false;
    if e.get(this, BhkWorld::iEntityBatchCount) != 0 {
        if e.global::<u8>(GLOBAL_PARTIAL_FLUSH_DONE) == 0 {
            flush_entity_batch_partially(e, this);
        }
        typed_call!(
            crate::havok::FAMILY,
            0x00c6_7850,
            crate::havok::world_queries::flush_constraint_additions(e, this)
        );
        typed_call!(
            crate::havok::FAMILY,
            0x00c6_aac0,
            crate::havok::world_queries::flush_action_additions(e, this)
        );
    }
    if e.get(this, BhkWorld::bEnabled) && 0.0 < e.global::<f32>(GLOBAL_STEP_LENGTH) {
        let world = hk_world(e, this.cast());
        let multithreaded = e.mem.u32(world + 0xf0) == 3;
        if multithreaded {
            let system = e.global::<u32>(GLOBAL_MULTITHREADED_SYSTEM);
            let flag = e.global::<u8>(GLOBAL_ACQUIRE_FLAG) as u32;
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00cb_f6b0,
                crate::havok::entity_simulation::bhk_multithreaded_system_acquire_mt_resources(
                    e,
                    crate::word_as(system),
                    crate::word_as(flag)
                )
            );
        }
        let scale = e.global::<f32>(GLOBAL_STEP_SCALE) as f64;
        let factor = e.global::<f32>(GLOBAL_STEP_FACTOR) as f64;
        e.set_global(GLOBAL_STEP_DELTA, to_float(scale * factor));
        let step_time = e.global::<f32>(GLOBAL_STEP_TIME);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c6_a540,
            crate::havok::world_object_updates::bhkworld_world::bhk_world_update_actions(
                e,
                this.cast(),
                step_time
            )
        );
        typed_call!(
            crate::havok::FAMILY,
            0x00c6_6a00,
            crate::havok::world_queries::bhk_world_scale_solver_info(e, this.cast())
        );
        hk_world(e, this.cast());
        if e.mem.u32(world + 0x94) == 0 && e.mem.u8(world + 0x9c) == 0 {
            if e.mem.u32(world + 0x8c) != 0 {
                engine_core::typed_call!(
                    crate::havok::FAMILY,
                    0x00c9_1120,
                    crate::havok::hkpworld_c::flush_pending_operations(e, crate::word_as(world))
                );
            }
            if e.mem.u32(world + 0xa4) == 1 && e.mem.u32(world + 0x90) != 0 {
                engine_core::typed_call!(
                    crate::havok::FAMILY,
                    0x00c9_1140,
                    crate::havok::hkpworld_c::flush_body_operations(e, crate::word_as(world))
                );
            }
        }
        hk_world(e, this.cast());
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c9_1020,
            crate::havok::hkpworld_a::current_time(e, crate::word_as(world))
        );
        let step_time = e.global::<f32>(GLOBAL_STEP_TIME);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c9_1040,
            crate::havok::hkpworld_c::set_simulation_time(
                e,
                crate::word_as(world),
                crate::word_as(step_time)
            )
        );
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c9_1bd0,
            crate::havok::hkpworld_d::simulation_slot_18(e, crate::word_as(world))
        );
        while !engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c9_1060,
            crate::havok::hkpworld_c::simulation_test(e, crate::word_as(world))
        ))
        .bool()
        {
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00c9_1030,
                crate::havok::hkpworld_a::current_psi_time(e, crate::word_as(world))
            );
            let delta = e.global::<f32>(GLOBAL_STEP_DELTA);
            if multithreaded {
                let system = e.global::<u32>(GLOBAL_MULTITHREADED_SYSTEM);
                let first = e.mem.u32(system + 0x14);
                let second = e.mem.u32(system + 0x18);
                engine_core::typed_call!(
                    crate::havok::FAMILY,
                    0x00c9_3ae0,
                    crate::havok::hkpworld_e::step_multithreaded(
                        e,
                        crate::word_as(world),
                        crate::word_as(first),
                        crate::word_as(second),
                        crate::word_as(delta)
                    )
                );
            } else {
                engine_core::typed_call!(
                    crate::havok::FAMILY,
                    0x00c9_1b10,
                    crate::havok::hkpworld_e::step_delta_time(
                        e,
                        crate::word_as(world),
                        crate::word_as(delta)
                    )
                );
            }
        }
        let length = e.global::<f32>(GLOBAL_STEP_LENGTH);
        typed_call!(
            crate::havok::FAMILY,
            0x00c6_6e20,
            crate::havok::world_queries::bhk_world_set_solver_value(e, this, length)
        );
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c6_8de0,
            crate::havok::operations::bhk_world_update_debugger(e, crate::word_as(this))
        );
        stepped = true;
    }
    if e.get(this, BhkWorld::iEntityRemoveBatchCount) != 0 {
        typed_call!(
            crate::havok::FAMILY,
            0x00c6_7aa0,
            crate::havok::world_queries::bhk_world_remove_batched_entities_partial(e, this)
        );
    }
    if e.global::<u8>(GLOBAL_SCHEDULED_DEBUGGER) != 0 {
        typed_call!(
            crate::havok::FAMILY,
            0x00c6_a640,
            crate::havok::world_queries::bhk_world_set_visual_debugger(e, this, 1)
        );
        e.set_global(GLOBAL_SCHEDULED_DEBUGGER, 0u8);
    }
    e.set_global(GLOBAL_UPDATING, 0u8);
    stepped
}

// Typed from 00c6b0a0
pub fn bhk_world_add(e: &mut Engine, this: Ptr<BhkWorld>, object: Ptr) {
    if this.is_null() {
        return;
    }
    let world = hk_world(e, this.cast());
    if world == 0 {
        return;
    }
    let batching = e.get(this, BhkWorld::iBatchAdd) != 0;
    if e.mem.u8(object.addr() + 0x28) == 1 {
        let owner = e.mem.u32(object.addr() + 0xc);
        if owner == 0 || e.mem.u8(owner + 0x10) & 0x30 != 0 {
            return;
        }
        if !batching {
            let flag = entity_add_flag(e, owner, object);
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00c9_14d0,
                crate::havok::hkpworld_j::add_entity(
                    e,
                    crate::word_as(world),
                    crate::word_as(object),
                    crate::word_as(flag)
                )
            );
        } else {
            if e.get(this, BhkWorld::iEntityBatchCount) >= 3000 {
                flush_entity_batch_partially(e, this);
                flush_pending_batches(e, this);
            }
            let flags = e.mem.u32(owner + 0x10);
            e.mem.set_u32(owner + 0x10, flags | 0x10);
            e.call(HAVOK_ADD_REFERENCE, &args![object]);
            let count = e.get(this, BhkWorld::iEntityBatchCount);
            let array = e.get(this, BhkWorld::pEntityBatch).addr();
            e.mem.set_u32(array + count * 4, object.addr());
            e.set(this, BhkWorld::iEntityBatchCount, count.wrapping_add(1));
        }
        return;
    }
    let Some(owner) = owner_of_kind(e, object.addr(), 2) else {
        return;
    };
    if e.mem.u8(owner + 0x14) & 0x30 != 0 {
        return;
    }
    if !batching {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c9_36a0,
            crate::havok::hkpworld_f::add_phantom(e, crate::word_as(world), crate::word_as(object))
        );
        return;
    }
    if e.get(this, BhkWorld::iPhantomBatchCount) >= 200 {
        if e.get(this, BhkWorld::iEntityBatchCount) != 0
            && e.global::<u8>(GLOBAL_PARTIAL_FLUSH_DONE) == 0
        {
            flush_entity_batch_partially(e, this);
        }
        flush_pending_batches(e, this);
    }
    let flags = e.mem.u8(owner + 0x14);
    e.mem.set_u8(owner + 0x14, flags | 0x10);
    e.call(HAVOK_ADD_REFERENCE, &args![object]);
    let count = e.get(this, BhkWorld::iPhantomBatchCount);
    let array = e.get(this, BhkWorld::pPhantomBatch).addr();
    e.mem.set_u32(array + count * 4, object.addr());
    e.set(this, BhkWorld::iPhantomBatchCount, count.wrapping_add(1));
}

// Typed from 00c6b320
pub fn bhk_world_add_ov2(e: &mut Engine, this: Ptr<BhkWorld>, constraint: Ptr) {
    if this.is_null() {
        return;
    }
    let world = hk_world(e, this.cast());
    if world == 0 {
        return;
    }
    if e.get(this, BhkWorld::iBatchAdd) == 0 {
        if constraint.is_null() || e.mem.u32(constraint.addr() + 8) != 0 {
            return;
        }
        for offset in [0x14u32, 0x18] {
            let entity = e.mem.u32(constraint.addr() + offset);
            if entity != 0 && e.mem.u32(entity + 0xcc) == 0 {
                return;
            }
        }
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c9_7d30,
            crate::havok::hkpworld_h::add_constraint(
                e,
                crate::word_as(world),
                crate::word_as(constraint)
            )
        );
    } else {
        if e.get(this, BhkWorld::iConstraintInstanceBatchCount) >= 200 {
            engine_core::typed_call!(crate::havok::FAMILY, 0x00c6_8a40, crate::havok::world_object_updates::bhkworld_world::flush_of_entity_additions_clamps_and_empties_the_batch(e, this.cast()));
            flush_pending_batches(e, this);
        }
        e.call(HAVOK_ADD_REFERENCE, &args![constraint]);
        let count = e.get(this, BhkWorld::iConstraintInstanceBatchCount);
        let array = e.get(this, BhkWorld::pConstraintInstanceBatch).addr();
        e.mem.set_u32(array + count * 4, constraint.addr());
        e.set(
            this,
            BhkWorld::iConstraintInstanceBatchCount,
            count.wrapping_add(1),
        );
    }
}

// Typed from 00c6b3c0
pub fn bhk_world_add_ov3(e: &mut Engine, this: Ptr<BhkWorld>, action: Ptr) {
    let scope = enter_scope(e);
    if !this.is_null() {
        let world = hk_world(e, this.cast());
        if world != 0 {
            if e.get(this, BhkWorld::iBatchAdd) == 0 {
                engine_core::typed_call!(
                    crate::havok::FAMILY,
                    0x00c9_7370,
                    crate::havok::hkpworld_i::add_action(
                        e,
                        crate::word_as(world),
                        crate::word_as(action)
                    )
                );
            } else {
                if e.get(this, BhkWorld::iActionBatchCount) >= 100 {
                    if e.get(this, BhkWorld::iEntityBatchCount) != 0
                        && e.global::<u8>(GLOBAL_PARTIAL_FLUSH_DONE) == 0
                    {
                        flush_entity_batch_partially(e, this);
                    }
                    flush_pending_batches(e, this);
                }
                e.call(HAVOK_ADD_REFERENCE, &args![action]);
                let count = e.get(this, BhkWorld::iActionBatchCount);
                let array = e.get(this, BhkWorld::pActionBatch).addr();
                e.mem.set_u32(array + count * 4, action.addr());
                e.set(this, BhkWorld::iActionBatchCount, count.wrapping_add(1));
            }
            let inner = if action.is_null() {
                0
            } else {
                e.mem.u32(action.addr() + 0x10)
            };
            if inner != 0 {
                e.with_stack(4, |e, slot| {
                    e.mem.set_u32(slot.addr(), inner);
                    e.call(INTERLOCKED_INCREMENT, &args![inner + 4]);
                    typed_call!(
                        crate::havok::FAMILY,
                        0x00c6_8b50,
                        crate::havok::world_queries::push_world_list(
                            e,
                            Ptr::new(this.addr() + 0x90),
                            slot
                        )
                    );
                    let count = e.call(INTERLOCKED_DECREMENT, &args![inner + 4]).i32();
                    if count == 0 {
                        e.vcall(inner, 4, &[]);
                    }
                });
            }
        }
    }
    leave_scope(e, scope);
}

// Typed from 00c7fb50
pub fn visit_filter_chain(e: &mut Engine, object: Ptr) -> u32 {
    let mut current = object.addr();
    if current == 0 {
        return 0;
    }
    loop {
        let count = i32::from(e.mem.u16(current + 0xb0));
        if count == 0 {
            return current;
        }
        let mut all_eleven = true;
        let mut index = 0;
        let mut offset = 0u32;
        while all_eleven {
            let entries = e.mem.u32(current + 0xac);
            let entry = e.mem.u32(entries + offset);
            let inner = e.mem.u32(entry + 0xc);
            let kind = e.vcall(inner, 0x20, &args![]).u32();
            let total = i32::from(e.mem.u16(current + 0xb0));
            all_eleven = kind == 0xb;
            index += 1;
            offset += 0x30;
            if index >= total {
                break;
            }
        }
        if all_eleven {
            return current;
        }
        let mut index = 0;
        let mut offset = 0u32;
        let entry = loop {
            let total = i32::from(e.mem.u16(current + 0xb0));
            if index >= total {
                return current;
            }
            let entries = e.mem.u32(current + 0xac);
            let entry = e.mem.u32(entries + offset);
            let inner = e.mem.u32(entry + 0xc);
            if e.vcall(inner, 0x20, &args![]).u32() != 0xb {
                let kind = e.vcall(inner, 0x20, &args![]).u32();
                if kind != 0xc {
                    break entry;
                }
                let flag_index = u32::from(e.mem.u16(inner + 0x1c));
                let table = e.mem.u32(e.mem.u32(entry + 0x30) + 0x1c);
                if e.mem.u8(flag_index + table) == 0 {
                    break entry;
                }
            }
            index += 1;
            offset += 0x30;
        };
        let first = e.mem.u32(entry + 0x14);
        let next = if first == current {
            e.mem.u32(entry + 0x18)
        } else {
            first
        };
        current = next;
        if current == 0 {
            return 0;
        }
    }
}

// Typed from 00c7fcc0
pub fn nearest_ray_hit(e: &mut Engine, node: Ptr, ray: u32, best: Ptr, flag: u32) -> bool {
    let me = node.addr();
    if me == 0 {
        return false;
    }
    let tracker = e.mem.u32(me + 0x1c);
    if tracker != 0 {
        let holder = engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0065_3290,
            crate::dispatch::scene::cast(e, crate::word_as(tracker), crate::word_as(TYPE_HOLDER))
        )
        .addr();
        if holder != 0 {
            let wrapper = e.mem.u32(holder + 0x10);
            if wrapper != 0 {
                e.with_stack(0x100, |e, frame| {
                    ray_test(e, me, ray, best.addr(), flag, holder, wrapper, frame.addr());
                });
            }
        }
    }
    let children = e.vcall(me, 0xc, &args![]).u32();
    let mut result = false;
    if children != 0 {
        let mut index = 0;
        while index < child_count(e, children) {
            let child = child_at(e, children, index);
            result |= typed_call!(
                crate::havok::FAMILY,
                0x00c7_fcc0,
                crate::havok::world_queries::nearest_ray_hit(e, Ptr::new(child), ray, best, flag)
            );
            index += 1;
        }
    }
    result
}

// Typed from 00c7ff40
pub fn find_layer(e: &mut Engine, object: Ptr, layer: u32) -> u32 {
    let me = object.addr();
    if me == 0 {
        return 0;
    }
    if e.mem.u32(me + 0x1c) != 0 {
        let holder = engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0065_3290,
            crate::dispatch::scene::cast(
                e,
                crate::word_as(e.mem.u32(me + 0x1c)),
                crate::word_as(TYPE_HOLDER)
            )
        )
        .addr();
        if holder != 0 {
            let wrapper = e.mem.u32(holder + 0x10);
            if wrapper != 0 {
                let body = e.mem.u32(wrapper + 8);
                let filter = if body == 0 || body.wrapping_add(0x10) == 0 {
                    0
                } else {
                    e.mem.u32(body.wrapping_add(0x10) + 0x1c)
                };
                if (filter >> 8) & 0x1f == layer {
                    return wrapper;
                }
            }
        }
    }
    let children = e.vcall(me, 0xc, &args![]).u32();
    let mut found = 0;
    if children != 0 {
        let mut index = 0;
        while index < child_count(e, children) {
            let child = child_at(e, children, index);
            found = typed_call!(
                crate::havok::FAMILY,
                0x00c7_ff40,
                crate::havok::world_queries::find_layer(e, Ptr::new(child), layer)
            );
            index += 1;
            if found != 0 {
                break;
            }
        }
    }
    found
}

// Typed from 00c7ffd0
pub fn kind_payload(e: &mut Engine, object: Ptr) -> u32 {
    let mut holder = e.mem.u32(object.addr() + 0xc);
    if holder == 0 {
        holder = object.addr();
    }
    if holder == 0 {
        return 0;
    }
    let inner = e.mem.u32(holder);
    let kind = e.mem.u32(inner + 0xc);
    if kind == 8 || kind == 10 {
        let result = e.vcall(inner, 0x10, &args![]).u32();
        if result == 0 || result == 0x10 {
            return 0;
        }
        return e.mem.u32(result.wrapping_sub(8));
    }
    if inner != 0 && kind == 9 {
        return e.mem.u32(inner + 8);
    }
    0
}

// Typed from 00c80090
pub fn object_is_active(e: &mut Engine, object: Ptr) -> bool {
    let me = object.addr();
    let tracker = e.mem.u32(me + 0x1c);
    let mut found = 0;
    if tracker != 0 {
        found = e.vcall(tracker, 0x38, &args![]).u32();
    }
    if found == 0 {
        if !super::display_streams::object_is_registered(e, object.cast()) {
            return false;
        }
        let first = if e.mem.u16(me + 0xa6) == 0 {
            0
        } else {
            e.mem.u32(e.mem.u32(me + 0xa0))
        };
        let inner = e.mem.u32(first + 0x1c);
        if inner == 0 {
            return false;
        }
        found = e.vcall(inner, 0x38, &args![]).u32();
        if found == 0 {
            return false;
        }
    }
    let cast_from = e.mem.u32(found + 0x10);
    if cast_from == 0 {
        return false;
    }
    let holder = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0065_3290,
        crate::dispatch::scene::cast(
            e,
            crate::word_as(cast_from),
            crate::word_as(TYPE_ENTITY_HOLDER)
        )
    )
    .addr();
    if holder == 0 {
        return false;
    }
    let body = e.mem.u32(holder + 8);
    if body == 0 {
        return false;
    }
    e.with_stack(4, |e, out| {
        e.mem.set_u32(out.addr(), me);
        let flag = engine_core::typed_call!(crate::havok::FAMILY, 0x00c9_bff0, crate::havok::entity_lifecycle::hkpentity_sdk::hkp_entity_is_active(e,crate::word_as(body),crate::word_as(out)); registers body, out).u32();
        e.mem.u8(flag) != 0
    })
}

// Typed from 00c80130
pub fn do_thread_setup(e: &mut Engine, slot: Ptr) {
    let old = enter_scope(e);
    let me = slot.addr();
    if e.mem.u32(me) == 0 {
        e.call(IMPORT_ENTER_CRITICAL_SECTION, &args![THREAD_SECTION]);
        e.with_stack(0x20, |e, temporary| {
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00c8_5770,
                crate::havok::entity_simulation::hk_memory_router_hk_memory_router(
                    e,
                    crate::word_as(temporary)
                )
            );
        });
        let block = e.call(POOL_ALLOCATE, &args![POOL_OBJECT, 0x24u32]).u32();
        let mut router = 0;
        if block != 0 {
            router = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00c8_5770,
                crate::havok::entity_simulation::hk_memory_router_hk_memory_router(
                    e,
                    crate::word_as(block)
                )
            ))
            .u32();
        }
        let system = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cb_bfc0,
            crate::havok::fields::hk_memory_system_get_instance(e)
        );
        e.vcall(system, 0xc, &args![router, ROUTER_NAME, 1u32]);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cb_b930,
            crate::havok::lifecycle::hk_base_system_init_thread(e, crate::word_as(router))
        );
        let allocator = e.mem.u32(router + 0x10);
        e.mem.set_u32(router + 0xc, allocator);
        e.mem.set_u32(router + 0x18, allocator);
        let memory = e.vcall(allocator, 4, &args![0x5000u32]).u32();
        e.mem.set_u32(me + 4, memory);
        e.mem.set_u32(router + 4, memory);
        e.mem.set_u32(router, memory);
        e.mem.set_u32(router + 8, memory.wrapping_add(0x5000));
        e.mem.set_u32(me, router);
        e.call(IMPORT_LEAVE_CRITICAL_SECTION, &args![THREAD_SECTION]);
    }
    leave_scope(e, old);
}

// Typed from 00c802d0
pub fn bhk_util_functions_find_next_collision_object(e: &mut Engine, object: Ptr) -> u32 {
    let me = object.addr();
    let mut found = e.mem.u32(me + 0x1c);
    if found != 0 {
        return found;
    }
    let children = e.vcall(me, 0xc, &args![]).u32();
    if children == 0 {
        return found;
    }
    let mut index = 0;
    while index < child_count(e, children) && found == 0 {
        let child = child_at(e, children, index);
        if child != 0 {
            found = typed_call!(
                crate::havok::FAMILY,
                0x00c8_02d0,
                crate::havok::world_queries::bhk_util_functions_find_next_collision_object(
                    e,
                    Ptr::new(child)
                )
            );
        }
        index += 1;
    }
    found
}

// Typed from 00c80330
pub fn bhk_util_functions_set_c_o_use_vel(e: &mut Engine, flag: u32, object: Ptr) {
    let me = object.addr();
    let tracker = e.mem.u32(me + 0x1c);
    if tracker != 0 {
        let word = e.mem.u16(tracker + 0xc);
        e.mem.set_u16(
            tracker + 0xc,
            if flag.to_le_bytes()[0] != 0 {
                word | 0x20
            } else {
                word & 0xffdf
            },
        );
    }
    let children = e.vcall(me, 0xc, &args![]).u32();
    if children == 0 {
        return;
    }
    let mut index = 0;
    while index < child_count(e, children) {
        let child = child_at(e, children, index);
        if child != 0 {
            typed_call!(
                crate::havok::FAMILY,
                0x00c8_0330,
                crate::havok::world_queries::bhk_util_functions_set_c_o_use_vel(
                    e,
                    flag,
                    Ptr::new(child)
                )
            );
        }
        index += 1;
    }
}

// Typed from 00c803a0
pub fn bhk_util_functions_damp_bodies_velocity(e: &mut Engine, object: Ptr, scale: f32) {
    let me = object.addr();
    if me == 0 {
        return;
    }
    let scale_bits = scale.to_bits();
    let wrapper = wrapper_of(e, me);
    if wrapper != 0 {
        let body = e.mem.u32(wrapper + 8);
        let linear = if body != 0 { body + 0x1b0 } else { ZERO_VECTOR };
        let angular = if body != 0 { body + 0x1c0 } else { ZERO_VECTOR };
        e.with_stack(0x30, |e, frame| {
            let frame = frame.addr();
            for lane in 0..4 {
                let first = mulps_lane(scale_bits, e.mem.u32(linear + lane * 4));
                e.mem.set_u32(frame + 0x10 + lane * 4, first);
                let second = mulps_lane(scale_bits, e.mem.u32(angular + lane * 4));
                e.mem.set_u32(frame + 0x20 + lane * 4, second);
            }
            if body != 0 {
                engine_core::typed_call!(crate::crt::FAMILY, 0x00a2_9680, crate::crt::ni_alloc::empty(e); words wrapper);
                engine_core::typed_call!(crate::havok::FAMILY, 0x0056_16d0, crate::havok::keyframe::rigid_set_linear_velocity(e, crate::word_as(body), crate::word_as(frame + 0x10)));
                engine_core::typed_call!(crate::crt::FAMILY, 0x00a2_9680, crate::crt::ni_alloc::empty(e); words wrapper);
            }
            let body = e.mem.u32(wrapper + 8);
            if body != 0 {
                engine_core::typed_call!(crate::crt::FAMILY, 0x00a2_9680, crate::crt::ni_alloc::empty(e); words wrapper);
                engine_core::typed_call!(crate::havok::FAMILY, 0x0056_1800, crate::havok::keyframe::rigid_set_angular_velocity(e, crate::word_as(body), crate::word_as(frame + 0x20)));
                engine_core::typed_call!(crate::crt::FAMILY, 0x00a2_9680, crate::crt::ni_alloc::empty(e); words wrapper);
            }
        });
    }
    let children = e.vcall(me, 0xc, &args![]).u32();
    if children == 0 {
        return;
    }
    let mut index = 0;
    while index < child_count(e, children) {
        let child = child_at(e, children, index);
        let passed = f32::from_bits(x87_quiet_bits(scale_bits));
        typed_call!(
            crate::havok::FAMILY,
            0x00c8_03a0,
            crate::havok::world_queries::bhk_util_functions_damp_bodies_velocity(
                e,
                Ptr::new(child),
                passed
            )
        );
        index += 1;
    }
}

// Typed from 00c804d0
pub fn set_filter_layer(e: &mut Engine, object: Ptr, value: u32) {
    let me = object.addr();
    if me == 0 {
        return;
    }
    let tracker = e.mem.u32(me + 0x1c);
    if tracker != 0 {
        let holder = engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0065_3290,
            crate::dispatch::scene::cast(e, crate::word_as(tracker), crate::word_as(TYPE_HOLDER))
        )
        .addr();
        if holder != 0 {
            let wrapper = e.mem.u32(holder + 0x10);
            if wrapper != 0 {
                let body = e.mem.u32(wrapper + 8);
                let current = if body != 0 && body.wrapping_add(0x10) != 0 {
                    e.mem.u32(body.wrapping_add(0x10) + 0x1c)
                } else {
                    0
                };
                let word = ((current ^ value) & 0x7f) ^ current;
                engine_core::typed_call!(
                    crate::havok::FAMILY,
                    0x0062_6cb0,
                    crate::havok::melee_casters::apply_filter(
                        e,
                        crate::word_as(wrapper),
                        crate::word_as(word)
                    )
                );
            }
        }
    }
    let children = e.vcall(me, 0xc, &args![]).u32();
    if children == 0 {
        return;
    }
    let mut index = 0;
    while index < child_count(e, children) {
        let child = child_at(e, children, index);
        typed_call!(
            crate::havok::FAMILY,
            0x00c8_04d0,
            crate::havok::world_queries::set_filter_layer(e, Ptr::new(child), value)
        );
        index += 1;
    }
}

// Typed from 00c80570
pub fn remove_list_entry(e: &mut Engine, list: Ptr, slot: Ptr) {
    let me = list.addr();
    let item = e.mem.u32(slot.addr());
    if item == 0 {
        return;
    }
    let next = e.mem.u32(me + 4);
    if next == 0 && e.mem.u32(me) == 0 {
        return;
    }
    let mut node = me;
    let mut previous = me;
    while e.mem.u32(node) != item {
        previous = node;
        node = e.mem.u32(node + 4);
        if node == 0 {
            return;
        }
    }
    if node == me {
        if next != 0 {
            let after = e.mem.u32(next + 4);
            e.mem.set_u32(me + 4, after);
            engine_core::typed_call!(
                crate::ai::FAMILY,
                0x006e_5cc0,
                crate::ai::movement::ni_pointer_assign(e, crate::word_as(me), crate::word_as(next))
            );
            e.mem.set_u32(next + 4, 0);
            engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x004e_e840,
                crate::dispatch::decal_node::destroy_list(e, crate::word_as(next))
            );
            e.call(POOL_FREE, &args![POOL_OBJECT, next]);
            return;
        }
        let held = e.mem.u32(me);
        if held == 0 {
            return;
        }
        if e.call(IMPORT_INTERLOCKED_DECREMENT, &args![held + 4]).u32() == 0 {
            e.vcall(held, 4, &args![]);
        }
        e.mem.set_u32(me, 0);
        return;
    }
    let after = e.mem.u32(node + 4);
    e.mem.set_u32(previous + 4, after);
    e.mem.set_u32(node + 4, 0);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x004e_e840,
        crate::dispatch::decal_node::destroy_list(e, crate::word_as(node))
    );
    e.call(POOL_FREE, &args![POOL_OBJECT, node]);
}

// Typed from 00c80630
pub fn free_array(e: &mut Engine, this: Ptr) {
    release_array(e, this.addr());
}

// Typed from 00c80660
pub fn bs_simple_array_av_level_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> u32 {
    release_array(e, this.addr());
    if flags & 1 != 0 {
        e.call(POOL_FREE, &args![POOL_OBJECT, this]);
    }
    this.addr()
}

// Typed from 00c80700
pub fn enable_constraint(e: &mut Engine, node: Ptr) {
    let me = node.addr();
    if me == 0 {
        return;
    }
    let wrapper = wrapper_of(e, me);
    if wrapper != 0 {
        let mut cell = wrapper + 0x14;
        while cell != 0 {
            let item = e.mem.u32(cell);
            if item == 0 {
                break;
            }
            constraint_step(e, cell, item);
            cell = e.mem.u32(cell + 4);
        }
    }
    let children = e.vcall(me, 0xc, &args![]).u32();
    if children == 0 {
        return;
    }
    let mut index = 0;
    while index < child_count(e, children) {
        let child = child_at(e, children, index);
        typed_call!(
            crate::havok::FAMILY,
            0x00c8_0700,
            crate::havok::world_queries::enable_constraint(e, Ptr::new(child))
        );
        index += 1;
    }
}

// Typed from 00c80930
pub fn bhk_util_functions_gather_rigid_bodies(e: &mut Engine, node: Ptr, array: Ptr) {
    let me = node.addr();
    if me == 0 {
        return;
    }
    let wrapper = wrapper_of(e, me);
    if wrapper != 0 {
        let body = e.mem.u32(wrapper + 8);
        push_word(e, array.addr(), body);
    }
    let children = e.vcall(me, 0xc, &args![]).u32();
    if children == 0 {
        return;
    }
    let mut index = 0;
    while index < child_count(e, children) {
        let child = child_at(e, children, index);
        typed_call!(
            crate::havok::FAMILY,
            0x00c8_0930,
            crate::havok::world_queries::bhk_util_functions_gather_rigid_bodies(
                e,
                Ptr::new(child),
                array
            )
        );
        index += 1;
    }
}

// Typed from 00c80a30
pub fn bs_simple_list_ni_pointer_bhk_serializable_add_head(e: &mut Engine, list: Ptr, slot: Ptr) {
    let me = list.addr();
    if e.mem.u32(slot.addr()) == 0 {
        return;
    }
    if e.mem.u32(me) == 0 {
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x006e_5cc0,
            crate::ai::movement::ni_pointer_assign(e, crate::word_as(me), crate::word_as(slot))
        );
        return;
    }
    let block = e.call(POOL_ALLOCATE, &args![POOL_OBJECT, 8u32]).u32();
    let mut node = 0;
    if block != 0 {
        let head = e.mem.u32(me);
        e.mem.set_u32(block, head);
        if head != 0 {
            e.call(IMPORT_INTERLOCKED_INCREMENT, &args![head + 4]);
        }
        e.mem.set_u32(block + 4, 0);
        node = block;
    }
    let next = e.mem.u32(me + 4);
    e.mem.set_u32(node + 4, next);
    e.mem.set_u32(me + 4, node);
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x006e_5cc0,
        crate::ai::movement::ni_pointer_assign(e, crate::word_as(me), crate::word_as(slot))
    );
}

// Typed from 00c80aa0
pub fn bs_simple_list_ni_pointer_bhk_serializable_add_tail(e: &mut Engine, list: Ptr, slot: Ptr) {
    let me = list.addr();
    let item = e.mem.u32(slot.addr());
    if item == 0 {
        return;
    }
    let mut last = me;
    while e.mem.u32(last + 4) != 0 {
        last = e.mem.u32(last + 4);
    }
    if e.mem.u32(last) == 0 {
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x006e_5cc0,
            crate::ai::movement::ni_pointer_assign(e, crate::word_as(last), crate::word_as(slot))
        );
        return;
    }
    let block = e.call(POOL_ALLOCATE, &args![POOL_OBJECT, 8u32]).u32();
    if block == 0 {
        e.mem.set_u32(last + 4, 0);
        return;
    }
    let item = e.mem.u32(slot.addr());
    e.mem.set_u32(block, item);
    if item != 0 {
        e.call(IMPORT_INTERLOCKED_INCREMENT, &args![item + 4]);
    }
    e.mem.set_u32(block + 4, 0);
    e.mem.set_u32(last + 4, block);
}

// Typed from 00c80c00
pub fn find_holder(e: &mut Engine, node: Ptr, array: Ptr, max_depth: u32, depth: u32) -> u32 {
    let me = node.addr();
    let tracker = e.mem.u32(me + 0x1c);
    let found = if tracker != 0 {
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0065_3290,
            crate::dispatch::scene::cast(e, crate::word_as(tracker), crate::word_as(TYPE_HOLDER))
        )
        .addr()
    } else {
        0
    };
    if found == 0 {
        let children = e.vcall(me, 0xc, &args![]).u32();
        if children != 0 && depth < max_depth {
            let mut index = 0;
            while index < child_count(e, children) {
                let child = child_at(e, children, index);
                if child != 0 {
                    e.with_stack(8, |e, pair| {
                        e.mem.set_u32(pair.addr(), child);
                        e.mem.set_u32(pair.addr() + 4, depth + 1);
                        {
                            let parameters = args![array, 0, pair];
                            e.inline_helper().call(0x00c8_0b20, &parameters);
                        };
                    });
                }
                index += 1;
            }
        }
    }
    let count = e.mem.u32(array.addr() + 8);
    if count != 0 && found == 0 {
        let data = e.mem.u32(array.addr() + 4);
        let last = data.wrapping_add(count.wrapping_mul(8));
        let next_node = e.mem.u32(last.wrapping_sub(8));
        let next_depth = e.mem.u32(last.wrapping_sub(4));
        e.mem.set_u32(array.addr() + 8, count - 1);
        return typed_call!(
            crate::havok::FAMILY,
            0x00c8_0c00,
            crate::havok::world_queries::find_holder(
                e,
                Ptr::new(next_node),
                array,
                max_depth,
                next_depth
            )
        );
    }
    found
}

// Typed from 00c80ce0
pub fn bhk_util_functions_replace_constraints(e: &mut Engine, node: Ptr, mode: u32) {
    let old = enter_scope(e);
    if node.is_null() || mode != 8 {
        leave_scope(e, old);
        return;
    }
    let me = node.addr();
    let wrapper = wrapper_of(e, me);
    if wrapper != 0 {
        let mut cell = wrapper + 0x14;
        while cell != 0 {
            let item = e.mem.u32(cell);
            if item == 0 {
                break;
            }
            e.with_stack(0x150, |e, frame| {
                replace_one(e, cell, item, frame.addr());
            });
            cell = e.mem.u32(cell + 4);
        }
    }
    let children = e.vcall(me, 0xc, &args![]).u32();
    if children != 0 {
        let mut index = 0;
        while index < child_count(e, children) {
            let child = child_at(e, children, index);
            typed_call!(
                crate::havok::FAMILY,
                0x00c8_0ce0,
                crate::havok::world_queries::bhk_util_functions_replace_constraints(
                    e,
                    Ptr::new(child),
                    8
                )
            );
            index += 1;
        }
    }
    leave_scope(e, old);
}

// Typed from 00c811f0
pub fn bhk_util_functions_prepare_debug_geom(
    e: &mut Engine,
    geometry: u32,
    owner: u32,
    key: u32,
    colour: Ptr,
) {
    e.with_stack(0xc, |e, copy| {
        let source = colour.addr();
        for word in 0..3 {
            let value = e.mem.u32(source + word * 4);
            e.mem.set_u32(copy.addr() + word * 4, value);
        }
        if e.mem.u8(COLOUR_HOOK_FLAG) != 0 {
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00c8_4cd0,
                crate::havok::inertia_vectors::bhkshape_initialize_entry_table(
                    e,
                    crate::word_as(key),
                    crate::word_as(copy)
                )
            );
        }
        let block = engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00aa_13e0,
            crate::crt::ni_file::allocate(e, 0x4cu32)
        );
        let property = if block != 0 {
            engine_core::typed_call!(crate::nimain::FAMILY, 0x00a7_5650, crate::nimain::material_property::construct(e, crate::word_as(block)); registers block).u32()
        } else {
            0
        };
        for word in 0..3 {
            let value = e.mem.u32(copy.addr() + word * 4);
            e.mem.set_u32(property + 0x28 + word * 4, value);
        }
        let references = e.mem.u32(property + 0x44);
        e.mem.set_u32(property + 0x44, references.wrapping_add(1));
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_9410,
            crate::cell_refs::reference_lifecycle::ni_av_object_attach_property(
                e,
                crate::word_as(geometry),
                crate::word_as(property)
            )
        );
        let callback = e.mem.u32(COLOUR_CALLBACK);
        if callback != 0 {
            e.call(callback, &args![geometry, copy]);
        }
        e.vcall(owner, 0xdc, &args![geometry, 1u32]);
    });
}

// Typed from 00c812d0
pub fn find_holder_with_scratch(e: &mut Engine, node: Ptr, max_depth: u32) -> u32 {
    e.with_stack(0x10, |e, array| {
        let me = array.addr();
        e.mem.set_u32(me, VTABLE_ARRAY);
        e.mem.set_u32(me + 4, 0);
        e.mem.set_u32(me + 8, 0);
        e.mem.set_u32(me + 0xc, 0);
        let block = e.vcall(me, 4, &args![0x20u32]).u32();
        e.mem.set_u32(me + 4, block);
        e.mem.set_u32(me + 0xc, 0x20);
        let found = typed_call!(
            crate::havok::FAMILY,
            0x00c8_0c00,
            crate::havok::world_queries::find_holder(e, node, array, max_depth, 0)
        );
        e.mem.set_u32(me, VTABLE_ARRAY);
        let data = e.mem.u32(me + 4);
        if data != 0 {
            e.vcall(me, 8, &args![data]);
        }
        found
    })
}

// Typed from 00c81380
pub fn bhk_util_functions_create_tree(e: &mut Engine, height: f32, radius: f32) -> u32 {
    let radius_value = x87_load32(radius.to_bits());
    let double_radius = x87_add(radius_value, radius_value);
    let mut height_bits = height.to_bits();
    let height_value = x87_load32(height_bits);
    if !height_value.is_nan() && !double_radius.is_nan() && height_value <= double_radius {
        let constant = e.mem.f64(TREE_DOUBLE);
        height_bits = x87_store32(x87_add(double_radius, constant));
    }
    let half = x87_load32(e.mem.u32(HALF));
    let cap_bits = x87_store32(x87_mul(half, radius_value));
    let difference = x87_sub(x87_load32(height_bits), radius_value);
    let difference_bits = x87_store32(difference);
    let body_bits = x87_store32(x87_mul(half, x87_load32(difference_bits)));
    e.with_stack(0x150, |e, frame| {
        let q = frame.addr();
        e.mem.set_u32(q + 0x14, 0);
        e.mem.set_u32(q + 0x18, cap_bits);
        e.mem.set_u32(q + 0x24, 0);
        e.mem.set_u32(q + 0x28, 0);
        e.mem.set_u32(q + 0x2c, body_bits);
        e.mem.set_u32(q + 0x30, 0);
        e.mem.set_u32(q + 0x34, 0);
        e.mem.set_u32(q + 0x38, 0);
        e.mem.set_u32(q + 0x3c, x87_quiet_bits(cap_bits));
        e.mem.set_u32(q + 0x40, 0);
        let block = engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00aa_13e0,
            crate::crt::ni_file::allocate(e, 0x14u32)
        );
        let shape = if block != 0 {
            engine_core::typed_call!(
                crate::scene::FAMILY,
                0x0066_d6a0,
                crate::scene::tree_collision::construct_capsule(
                    e,
                    crate::word_as(block),
                    crate::word_as(q + 0x14)
                )
            )
            .addr()
        } else {
            0
        };
        if shape == 0 {
            return 0;
        }
        e.mem.set_u32(shape + 0x10, 9);
        let cinfo = q + 0x44;
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c8_f510,
            crate::havok::components::bhk_rigid_body_cinfo_construct(e, crate::word_as(cinfo))
        );
        let havok = e.mem.u32(shape + 8);
        e.mem.set_u32(q + 0xf4, 0);
        let constant = x87_quiet_bits(e.mem.u32(TREE_FLOAT));
        e.mem.set_u32(q + 0x104, constant);
        e.mem.set_u32(cinfo, 0x0004_0009);
        e.mem.set_u32(cinfo + 0x20, 0x0004_0009);
        e.mem.set_u32(cinfo + 4, havok);
        e.mem.set_u32(cinfo + 0x24, havok);
        e.mem.set_u8(q + 0x118, 5);
        let block = engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00aa_13e0,
            crate::crt::ni_file::allocate(e, 0x1cu32)
        );
        let body = if block != 0 {
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0056_d380,
                crate::cell_refs::havok_members::rigid_body_new(
                    e,
                    crate::word_as(block),
                    crate::word_as(cinfo)
                )
            )
            .addr()
        } else {
            0
        };
        let router = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c8_5750,
            crate::havok::agents::memory_router(e)
        );
        let allocator = e.mem.u32(router + 0x10);
        let capacity = e.mem.u32(cinfo + 0x14);
        e.mem.set_u32(cinfo + 0x10, 0);
        if capacity as i32 >= 0 {
            let data = e.mem.u32(cinfo + 0xc);
            e.vcall(allocator, 0x10, &args![data, (capacity & 0x3fff_ffff) << 3]);
        }
        body
    })
}

// Typed from 00cac890
pub fn reweight_hits(
    e: &mut Engine,
    _this: Ptr<HkpCharacterProxy>,
    hits: Ptr,
    count: i32,
    vector: Ptr,
) {
    let direction = load4(e, vector.addr());
    let mut remaining = count.wrapping_sub(1);
    let mut hit = hits.addr();
    while remaining >= 0 {
        let weight = x87_quiet(e.mem.f32(hit.wrapping_add(0x1c)));
        let normal = load4(e, hit.wrapping_add(0x10));
        e.mem.set_f32(hit.wrapping_add(0xc), weight);
        let dot = dot3(normal, direction);
        e.mem.set_f32(
            hit.wrapping_add(0x1c),
            to_float(weight as f64 * -(dot as f64)),
        );
        hit = hit.wrapping_add(ROOT_CD_POINT_SIZE);
        remaining -= 1;
    }
}

// Typed from 00cac9a0
pub fn copy_proxy_info(e: &mut Engine, this: Ptr<HkpCharacterProxy>, cinfo: Ptr) {
    let out = cinfo.addr();
    let me = this.addr();
    let position: Ptr = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00ca_c910,
        crate::havok::methods::hkp_character_proxy_get_position(e, crate::word_as(this))
    ))
    .ptr();
    copy_bytes(e, out, position.addr(), 16);
    copy_bytes(e, out + 0x10, me + 0x10, 16);
    let phantom = e.mem.u32(me + 0x30);
    e.mem.set_u32(out + 0x48, phantom);
    copy_quiet(e, out + 0x20, me + 0x34);
    copy_quiet(e, out + 0x24, me + 0x38);
    copy_quiet(e, out + 0x28, me + 0x5c);
    copy_bytes(e, out + 0x30, me + 0x40, 16);
    copy_quiet(e, out + 0x40, me + 0x50);
    copy_quiet(e, out + 0x44, me + 0x54);
    copy_quiet(e, out + 0x4c, me + 0x58);
    copy_quiet(e, out + 0x50, me + 0x60);
    let user_planes = e.mem.u32(me + 0x64);
    e.mem.set_u32(out + 0x54, user_planes);
    copy_quiet(e, out + 0x58, me + 0x68);
    copy_quiet(e, out + 0x5c, me + 0x6c);
    copy_quiet(e, out + 0x60, me + 0x70);
    let cosine = x87_quiet(e.get(this, HkpCharacterProxy::m_maxSlopeCosine));
    let one: f32 = e.global(FLOAT_ONE);
    let slope = if !matches!(
        cosine.abs().partial_cmp(&one),
        Some(std::cmp::Ordering::Greater | std::cmp::Ordering::Equal)
    ) {
        to_float(engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00ec_a1d0,
            crate::crt::math_a::ci_acos(e, cosine as f64)
        ))
    } else if 0.0 < cosine {
        0.0
    } else {
        e.global(FLOAT_PI)
    };
    e.mem.set_f32(out + 0x64, slope);
    copy_quiet(e, out + 0x68, me + 0xa8);
    let iterations = e.mem.u32(me + 0xac);
    e.mem.set_u32(out + 0x6c, iterations);
    let refresh = e.mem.u8(me + 0xb0);
    e.mem.set_u8(out + 0x70, refresh);
}

// Typed from 00cacaa0
pub fn hkp_character_proxy_linear_cast(
    e: &mut Engine,
    this: Ptr<HkpCharacterProxy>,
    use_world: bool,
    input: Ptr,
    cast_collector: Ptr,
    start_collector: Ptr,
) {
    let phantom = e.get(this, HkpCharacterProxy::m_shapePhantom).addr();
    let world = e.mem.u32(phantom + 8);
    let collidable = phantom + 0x10;
    if use_world {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c9_2430,
            crate::havok::hkpworld_g::linear_cast(
                e,
                crate::word_as(world),
                crate::word_as(collidable),
                crate::word_as(input),
                crate::word_as(cast_collector),
                crate::word_as(start_collector)
            )
        );
        return;
    }
    let world_input = e.mem.u32(world + 0x78);
    let old_displacement = load4(e, this.addr() + 0x20);
    let length = dot3(old_displacement, old_displacement).sqrt();
    e.with_stack(0x80, |e, frame| {
        let q = frame.addr();
        for offset in [0u32, 4, 8, 12, 16, 20] {
            let word = e.mem.u32(world_input + offset);
            e.mem.set_u32(q + offset, word);
        }
        copy_quiet(e, q + 8, input.addr() + 0x14);
        for offset in [0x20u32, 0x30, 0x40] {
            copy_bytes(e, q + offset, world_input + offset, 16);
        }
        store4(e, q + 0x50, old_displacement);
        copy_quiet(e, q + 0x60, input.addr() + 0x10);
        e.mem.set_f32(q + 0x64, x87_quiet(length));
        let tail = e.mem.u32(world_input + 0x70);
        e.mem.set_u32(q + 0x68, tail);
        let kind = e.vcall(phantom, 0x14, &args![]).u32();
        let data = e.mem.u32(phantom + 0x160);
        let mut index = e.mem.i32(phantom + 0x164).wrapping_sub(1);
        if kind == 1 {
            let table = e.mem.u32(world + 0x80);
            while index >= 0 {
                let other = e.mem.u32(data.wrapping_add(4 * index as u32));
                let first_shape = e.mem.u32(collidable);
                let second_shape = e.mem.u32(other);
                let pair = e
                    .mem
                    .u32(first_shape + 0xc)
                    .wrapping_add(13)
                    .wrapping_mul(32)
                    .wrapping_add(e.mem.u32(second_shape + 0xc));
                let cell = e.mem.u8(table.wrapping_add(pair)) as u32;
                let function = e.mem.u32(table.wrapping_add(cell * 0x14 + 0x9ac));
                e.call(
                    function,
                    &args![collidable, other, q, cast_collector, start_collector],
                );
                index -= 1;
            }
        } else {
            while index >= 0 {
                let entry = data.wrapping_add(8 * index as u32);
                let proxy_object = e.mem.u32(entry);
                let other = e.mem.u32(entry + 4);
                e.vcall(
                    proxy_object,
                    0x14,
                    &args![collidable, other, q, cast_collector, start_collector],
                );
                index -= 1;
            }
        }
    });
}

// Typed from 00cacc50
pub fn blend_proxy_result(
    e: &mut Engine,
    this: Ptr<HkpCharacterProxy>,
    displacement: Ptr,
    cast: Ptr,
    start: Ptr,
    result: Ptr,
) -> f32 {
    let a = load4(e, displacement.addr());
    let hit = e.mem.u32(cast.addr() + 0x10);
    let fraction = e.mem.f32(hit + 0xc);
    let keep_distance = e.get(this, HkpCharacterProxy::m_keepDistance);
    let length_squared = dot3(a, a);
    let along = dot3(load4(e, hit + 0x10), a);
    let length = x87_quiet(length_squared.sqrt());
    let cosine = to_float(along as f64 / length as f64);
    let travelled = to_float(keep_distance as f64 / -(cosine as f64));
    let t = (x87_step(fraction as f64) - x87_step(travelled as f64) / length as f64).single();
    let upper = if t < 1.0 { t } else { 1.0 };
    let zero: f64 = e.global(DOUBLE_ZERO);
    let blend = if (upper as f64) < zero { 0.0 } else { upper };
    let ones = load4(e, ONES_VECTOR);
    let current = load4(e, result.addr());
    let target = load4(e, start.addr());
    let keep = mul4(sub4(ones, [blend; 4]), current);
    let move_toward = scaled(target, blend);
    store4(e, result.addr(), add4(keep, move_toward));
    let weight = e.mem.f32(displacement.addr() + 0x20);
    to_float(weight as f64 * blend as f64)
}

// Typed from 00cacd60
pub fn hkp_character_proxy_extract_surface_constraint_info(
    e: &mut Engine,
    this: Ptr<HkpCharacterProxy>,
    hit: Ptr,
    info: Ptr,
    time: f32,
) {
    let me = this.addr();
    let p = hit.addr();
    let r = info.addr();
    copy_bytes(e, r, p + 0x10, 16);
    let distance = x87_quiet(e.mem.f32(r + 0xc));
    let keep_distance = e.mem.f32(me + 0x58);
    e.mem
        .set_f32(r + 0xc, to_float(distance as f64 - keep_distance as f64));
    copy_quiet(e, r + 0x20, me + 0x38);
    copy_quiet(e, r + 0x2c, me + 0x34);
    copy_quiet(e, r + 0x24, me + 0x50);
    copy_quiet(e, r + 0x28, me + 0x54);
    store4(e, r + 0x10, [0.0; 4]);
    e.mem.set_u32(r + 0x30, 0);
    let collidable = e.mem.u32(p + 0x48);
    let owner = collidable_owner(e, collidable, 1);
    if owner != 0 {
        let body_type = e.mem.u8(owner + 0xe8);
        if body_type == 5 || body_type == 4 {
            engine_core::typed_call!(crate::havok::FAMILY, 0x00ca_0c40, crate::havok::triangle_and_weapon_shapes::support_21_adds_the_cross_product_to_the_base_contact::adds_the_cross_product_to_the_base(e,crate::word_as(owner),crate::word_as(hit),crate::word_as(r + 0x10)));
        } else {
            let factor = x87_quiet(e.mem.f32(owner + 0x14c));
            let linear = scaled(
                sub4(load4(e, owner + 0x140), load4(e, owner + 0x130)),
                factor,
            );
            let angular = scaled(load4(e, owner + 0x180), factor);
            let offset = sub4(load4(e, p), load4(e, owner + 0x140));
            let cross = sub4(
                mul4(shuffle_120(angular), shuffle_201(offset)),
                mul4(shuffle_201(angular), shuffle_120(offset)),
            );
            store4(e, r + 0x10, add4(cross, linear));
        }
        let plane = load4(e, r);
        let velocity = load4(e, r + 0x10);
        let rate = x87_quiet(e.mem.f32(r + 0xc));
        let along = dot3(velocity, plane);
        e.mem.set_f32(
            r + 0xc,
            (x87_step(rate as f64) - x87_step(along as f64) * time as f64).single(),
        );
        if e.mem.u8(owner + 0xe8) == 5 {
            e.mem.set_u32(r + 0x30, 2);
        }
        if e.mem.u8(owner + 0xe8) == 4 {
            e.mem.set_u32(r + 0x30, 1);
        }
    }
    let negative_epsilon: f32 = e.global(NEGATIVE_EPSILON);
    let depth = e.mem.f32(r + 0xc);
    if negative_epsilon > depth {
        let recovery = x87_quiet(e.mem.f32(me + 0xa8));
        let speed = to_float(recovery as f64 * -(x87_quiet(depth) as f64));
        let normal = load4(e, p + 0x10);
        let velocity = load4(e, r + 0x10);
        store4(e, r + 0x10, add4(scaled(normal, speed), velocity));
        e.mem.set_f32(r + 0xc, 0.0);
    }
}

// Typed from 00cacf10
pub fn nearest_manifold_point(e: &mut Engine, this: Ptr<HkpCharacterProxy>, hit: Ptr) -> i32 {
    let mut best = -1;
    let mut nearest = x87_quiet(e.global::<f32>(SAME_POINT_DISTANCE));
    let manifold = e.get(this, HkpCharacterProxy::m_manifold).addr();
    let size = e.get(this, HkpCharacterProxy::m_manifoldSize);
    let mut index = 0;
    while index < size {
        let entry = manifold.wrapping_add(index as u32 * ROOT_CD_POINT_SIZE);
        let distance = x87_quiet(typed_call!(
            crate::havok::FAMILY,
            0x00ca_fd90,
            crate::havok::world_queries::measure_contact_separation(e, this, hit, Ptr::new(entry))
        ));
        if nearest > distance {
            nearest = distance;
            best = index;
        }
        index += 1;
    }
    best
}

// Typed from 00cacf80
pub fn hkp_character_proxy_apply_surface_interactions(
    e: &mut Engine,
    this: Ptr<HkpCharacterProxy>,
    step: Ptr,
    velocity: Ptr,
    out: Ptr,
    limit: i32,
) {
    let has_out = out.addr() != 0;
    let mut count = e.get(this, HkpCharacterProxy::m_manifoldSize);
    let mut cursor = 0u32;
    if has_out {
        if limit < count {
            count = limit;
        }
        cursor = e.mem.u32(out.addr());
    }
    e.with_stack(0x100, |e, frame| {
        let mut offset = 0u32;
        let mut remaining = count;
        while remaining > 0 {
            surface_interaction_step(
                e,
                this,
                step.addr(),
                velocity.addr(),
                frame.addr(),
                offset,
                has_out,
                &mut cursor,
            );
            offset = offset.wrapping_add(ROOT_CD_POINT_SIZE);
            remaining -= 1;
        }
    });
    if has_out {
        let written =
            (cursor.wrapping_sub(e.mem.u32(out.addr())) as i32) / SURFACE_RECORD_SIZE as i32;
        if written < limit {
            e.mem.set_u32(cursor + 0x20, 0);
        }
    }
}

// Typed from 00cad500
pub fn initialize_proxy(e: &mut Engine, this: Ptr<HkpCharacterProxy>, cinfo: Ptr) {
    let me = this.addr();
    let source = cinfo.addr();
    let new_phantom = e.mem.u32(source + 0x48);
    e.call(ADD_REFERENCE, &args![new_phantom]);
    let old_phantom = e.mem.u32(me + 0x30);
    if old_phantom != 0 {
        e.call(REMOVE_REFERENCE, &args![old_phantom]);
    }
    copy_bytes(e, me + 0x10, source + 0x10, 16);
    copy_quiet(e, me + 0x34, source + 0x20);
    copy_quiet(e, me + 0x38, source + 0x24);
    copy_quiet(e, me + 0x5c, source + 0x28);
    copy_quiet(e, me + 0x50, source + 0x40);
    copy_quiet(e, me + 0x54, source + 0x44);
    copy_quiet(e, me + 0x58, source + 0x4c);
    let phantom = e.mem.u32(source + 0x48);
    e.mem.set_u32(me + 0x30, phantom);
    copy_quiet(e, me + 0x60, source + 0x50);
    let user_planes = e.mem.u32(source + 0x54);
    e.mem.set_u32(me + 0x64, user_planes);
    copy_quiet(e, me + 0x68, source + 0x58);
    copy_quiet(e, me + 0x6c, source + 0x5c);
    copy_quiet(e, me + 0x70, source + 0x60);
    let slope = x87_quiet(e.mem.f32(source + 0x64));
    let cosine = to_float(engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_9f70,
        crate::crt::trig::ci_cos(e, slope as f64)
    ));
    e.mem.set_f32(me + 0xa4, cosine);
    copy_quiet(e, me + 0xa8, source + 0x68);
    let iterations = e.mem.u32(source + 0x6c);
    e.mem.set_u32(me + 0xac, iterations);
    let refresh = e.mem.u8(source + 0x70);
    e.mem.set_u8(me + 0xb0, refresh);
    let up = load4(e, source + 0x30);
    store4(e, me + 0x40, up);
    let up = normalized(e, up);
    store4(e, me + 0x40, up);
    let in_world = e.mem.u32(phantom + 8);
    if in_world != 0 {
        {
            let parameters = args![this, cinfo];
            e.inline_helper().call(0x00ca_c920, &parameters);
        };
    }
    store4(e, me + 0x20, [0.0; 4]);
    let mut index = 0;
    while e.mem.i32(me + 0x90) > index {
        let bodies = e.mem.u32(me + 0x8c);
        let body = e.mem.u32(bodies.wrapping_add(4 * index as u32));
        engine_core::typed_call!(crate::havok::FAMILY, 0x00c9_c670, crate::havok::entity_lifecycle::hkpentity_sdk::listener_remove_writes_before_the_data_when_absent(e,crate::word_as(body),crate::word_as(me + 8)));
        index += 1;
    }
    e.mem.set_u32(me + 0x90, 0);
    let mut index = 0;
    while e.mem.i32(me + 0x9c) > index {
        let phantoms = e.mem.u32(me + 0x98);
        let other = e.mem.u32(phantoms.wrapping_add(4 * index as u32));
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00d0_7c10,
            crate::havok::physics_context::hkpphantom_sdk::remove_listener_shifts_the_rest_down(
                e,
                crate::word_as(other),
                crate::word_as(me + 0xc)
            )
        );
        index += 1;
    }
    e.mem.set_u32(me + 0x9c, 0);
    e.mem.set_u32(me + 0x78, 0);
    let phantom = e.mem.u32(me + 0x30);
    let property_count = e.mem.i32(phantom + 0x7c);
    let properties = e.mem.u32(phantom + 0x78);
    let has_property = (0..property_count)
        .any(|i| e.mem.u32(properties.wrapping_add(16 * i as u32)) == PROXY_PROPERTY_KEY);
    if !has_property {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cd_2be0,
            crate::havok::world_utilities::hkpworldobject_sdk::hkp_world_object_add_property(
                e,
                crate::word_as(phantom),
                crate::word_as(PROXY_PROPERTY_KEY),
                crate::word_as(me),
                crate::word_as(0u32)
            )
        );
    }
}

// Typed from 00cad6f0
pub fn remove_proxy_listener(e: &mut Engine, this: Ptr<HkpCharacterProxy>, listener: Ptr) {
    let proxy_array = this.addr() + 0x80;
    let index = find_pointer(e, proxy_array, listener.addr());
    remove_pointer_at(e, proxy_array, index);
}

// Typed from 00cad740
pub fn hkp_character_proxy_entity_removed_callback(e: &mut Engine, this: Ptr, entity: Ptr) {
    let listener = if this.addr() != 8 { this.addr() } else { 0 };
    engine_core::typed_call!(crate::havok::FAMILY, 0x00c9_c670, crate::havok::entity_lifecycle::hkpentity_sdk::listener_remove_writes_before_the_data_when_absent(e,crate::word_as(entity),crate::word_as(listener)));
    let proxy = this.addr().wrapping_sub(8);
    forget_owner(e, proxy, 1, entity.addr(), 0x8c);
}

// Typed from 00cad820
pub fn hkp_character_proxy_phantom_removed_callback(e: &mut Engine, this: Ptr, phantom: Ptr) {
    let listener = if this.addr() != 0xc { this.addr() } else { 0 };
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d0_7c10,
        crate::havok::physics_context::hkpphantom_sdk::remove_listener_shifts_the_rest_down(
            e,
            crate::word_as(phantom),
            crate::word_as(listener)
        )
    );
    let proxy = this.addr().wrapping_sub(0xc);
    forget_owner(e, proxy, 2, phantom.addr(), 0x98);
}

// Typed from 00cad900
pub fn hkp_character_proxy_calc_content_statistics(
    e: &mut Engine,
    this: Ptr<HkpCharacterProxy>,
    collector: Ptr,
    _unused_1: u32,
) {
    let me = this.addr();
    let blocks = [
        (0x74u32, ROOT_CD_POINT_SIZE, NAME_MANIFOLD),
        (0x8c, 4, NAME_OVERLAPS),
        (0x98, 4, NAME_MANIFOLD),
        (0x80, 4, NAME_LISTENERS),
    ];
    for (proxy_array, element_size, name) in blocks {
        let capacity = e.mem.u32(me + proxy_array + 8);
        if capacity & NO_STORAGE != 0 && e.mem.u8(collector.addr() + 0x10) == 0 {
            continue;
        }
        let data = e.mem.u32(me + proxy_array);
        let allocated = e
            .call(
                GET_ALLOCATED_SIZE,
                &args![data, (capacity & CAPACITY_MASK).wrapping_mul(element_size)],
            )
            .u32();
        let data = e.mem.u32(me + proxy_array);
        let used = e.mem.u32(me + proxy_array + 4).wrapping_mul(element_size);
        e.vcall(
            collector.addr(),
            0x14,
            &args![3u32, name, data, used, allocated],
        );
    }
}

// Typed from 00cadb00
pub fn destroy_proxy(e: &mut Engine, this: Ptr<HkpCharacterProxy>) {
    let me = this.addr();
    e.mem.set_u32(me, PROXY_VTABLE);
    e.mem.set_u32(me + 8, ENTITY_LISTENER_VTABLE);
    e.mem.set_u32(me + 0xc, PHANTOM_LISTENER_VTABLE);
    let mut index = 0;
    while e.mem.i32(me + 0x90) > index {
        let bodies = e.mem.u32(me + 0x8c);
        let body = e.mem.u32(bodies.wrapping_add(4 * index as u32));
        engine_core::typed_call!(crate::havok::FAMILY, 0x00c9_c670, crate::havok::entity_lifecycle::hkpentity_sdk::listener_remove_writes_before_the_data_when_absent(e,crate::word_as(body),crate::word_as(me + 8)));
        index += 1;
    }
    e.mem.set_u32(me + 0x90, 0);
    let mut index = 0;
    while e.mem.i32(me + 0x9c) > index {
        let phantoms = e.mem.u32(me + 0x98);
        let other = e.mem.u32(phantoms.wrapping_add(4 * index as u32));
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00d0_7c10,
            crate::havok::physics_context::hkpphantom_sdk::remove_listener_shifts_the_rest_down(
                e,
                crate::word_as(other),
                crate::word_as(me + 0xc)
            )
        );
        index += 1;
    }
    let phantom = e.mem.u32(me + 0x30);
    e.mem.set_u32(me + 0x9c, 0);
    e.with_stack(8, |e, removed| {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cd_2a50,
            crate::havok::world_utilities::hkpworldobject_sdk::hkp_world_object_remove_property(
                e,
                crate::word_as(phantom),
                crate::word_as(removed),
                crate::word_as(PROXY_PROPERTY_KEY)
            )
        );
    });
    e.call(REMOVE_REFERENCE, &args![phantom]);
    free_hk_array(e, me + 0x98, 4);
    free_hk_array(e, me + 0x8c, 4);
    free_hk_array(e, me + 0x80, 4);
    free_hk_array(e, me + 0x74, ROOT_CD_POINT_SIZE);
    e.mem.set_u32(me + 0xc, BASE_PHANTOM_LISTENER_VTABLE);
    e.mem.set_u32(me, REFERENCED_OBJECT_VTABLE);
    e.mem.set_u32(me + 8, BASE_ENTITY_LISTENER_VTABLE);
}

// Typed from 00cadca0
pub fn copy_contact_plane(
    e: &mut Engine,
    proxy_array: Ptr,
    index: u32,
    limit: f32,
    vector: Ptr,
) -> bool {
    let proxy_array = proxy_array.addr();
    let plane_offset = index.wrapping_shl(6);
    let data = e.mem.u32(proxy_array);
    let plane = load4(e, data.wrapping_add(plane_offset));
    let direction = load4(e, vector.addr());
    let along = dot3(plane, direction);
    let hundredth: f32 = e.global(ONE_HUNDREDTH);
    if along <= hundredth || along.is_nan() {
        return false;
    }
    if limit <= along || limit.is_nan() {
        return false;
    }
    reserve_more_if_full(e, proxy_array, 0x40);
    let data = e.mem.u32(proxy_array);
    let size = e.mem.u32(proxy_array + 4);
    let target = data.wrapping_add(size.wrapping_shl(6));
    e.mem.set_u32(proxy_array + 4, size.wrapping_add(1));
    let source = data.wrapping_add(plane_offset);
    copy_bytes(e, target, source, 32);
    for offset in [0x20u32, 0x24, 0x28, 0x2c] {
        copy_quiet(e, target + offset, source + offset);
    }
    let tail = e.mem.u32(source + 0x30);
    e.mem.set_u32(target + 0x30, tail);
    let moved = add4(scaled(direction, -along), load4(e, target));
    let result = normalized(e, moved);
    store4(e, target, result);
    true
}

// Typed from 00cae7f0
pub fn refresh_manifold(e: &mut Engine, this: Ptr<HkpCharacterProxy>, collector: Ptr) {
    let me = this.addr();
    let a = collector.addr();
    e.vcall(a, 8, &args![]);
    let tolerance = e.mem.f32(me + 0x5c) as f64;
    let phantom = e.mem.u32(me + 0x30);
    let world = e.mem.u32(phantom + 8);
    let input = e.mem.u32(world + 0x78);
    e.with_stack(0x420, |e, frame| {
        let f = frame.addr();
        for offset in [0u32, 4, 8, 0xc, 0x10, 0x14] {
            let word = e.mem.u32(input + offset);
            e.mem.set_u32(f + 0x10 + offset, word);
        }
        let widened = ((x87_step(tolerance) + e.mem.f32(me + 0x58) as f64)
            + e.mem.f32(f + 0x18) as f64)
            .single();
        for offset in [0x20u32, 0x30, 0x40] {
            copy_bytes(e, f + 0x10 + offset, input + offset, 16);
        }
        e.mem.set_f32(f + 0x18, widened);
        let phantom = e.mem.u32(me + 0x30);
        e.vcall(phantom, 0x40, &args![a, f + 0x10]);
        construct_collector(e, f + 0x60, f + 0x80);
        e.vcall(me, 0xc, &args![a, f + 0x60, false]);
        destruct_collector(e, f + 0x60, false);
    });
}

// Typed from 00cae900
pub fn hkp_character_proxy_check_support_with_collector(
    e: &mut Engine,
    this: Ptr<HkpCharacterProxy>,
    velocity: Ptr,
    info: Ptr,
    collector: Ptr,
) {
    e.with_stack(0x100, |e, frame| {
        support_check_body(
            e,
            this,
            velocity.addr(),
            info.addr(),
            collector,
            frame.addr(),
        );
    });
}

// Typed from 00caefd0
pub fn check_proxy_support(e: &mut Engine, this: Ptr<HkpCharacterProxy>, velocity: Ptr, info: Ptr) {
    e.with_stack(0xe0, |e, frame| {
        support_variant_body(e, this, velocity.addr(), info.addr(), frame.addr());
    });
}

// Typed from 00cafad0
pub fn integrate_proxy(e: &mut Engine, this: Ptr<HkpCharacterProxy>, step: Ptr, velocity: Ptr) {
    e.with_stack(0x750, |e, frame| {
        let f = frame.addr();
        construct_collector(e, f + 0x3b0, f + 0x3d0);
        construct_collector(e, f + 0x10, f + 0x30);
        {
            engine_core::typed_call!(crate::havok::FAMILY, 0x00ca_de20, crate::havok::proxy_integration::hkpcharacterproxy_proxy_motion::hkp_character_proxy_integrate_implementation(e,
                this,
                step,
                velocity,
                Ptr::<()>::new(f + 0x3b0),
                Ptr::<()>::new(f + 0x10),
                Ptr::<()>::new(0),
                0
            ));
        };
        destruct_collector(e, f + 0x10, true);
        destruct_collector(e, f + 0x3b0, false);
    });
}

// Typed from 00cafbf0
pub fn integrate_and_move_proxy(
    e: &mut Engine,
    this: Ptr<HkpCharacterProxy>,
    step: Ptr,
    velocity: Ptr,
    out: Ptr,
    limit: i32,
) {
    e.with_stack(0x750, |e, frame| {
        let f = frame.addr();
        construct_collector(e, f + 0x3b0, f + 0x3d0);
        construct_collector(e, f + 0x10, f + 0x30);
        {
            engine_core::typed_call!(crate::havok::FAMILY, 0x00ca_de20, crate::havok::proxy_integration::hkpcharacterproxy_proxy_motion::hkp_character_proxy_integrate_implementation(e,
                this,
                step,
                velocity,
                Ptr::<()>::new(f + 0x3b0),
                Ptr::<()>::new(f + 0x10),
                out,
                limit
            ));
        };
        destruct_collector(e, f + 0x10, true);
        destruct_collector(e, f + 0x3b0, false);
    });
}

// Typed from 00cafd00
pub fn hkp_character_proxy_check_support(
    e: &mut Engine,
    this: Ptr<HkpCharacterProxy>,
    direction: Ptr,
    info: Ptr,
) {
    e.with_stack(0x3a0, |e, frame| {
        let f = frame.addr();
        construct_collector(e, f, f + 0x20);
        typed_call!(
            crate::havok::FAMILY,
            0x00ca_e900,
            crate::havok::world_queries::hkp_character_proxy_check_support_with_collector(
                e,
                this,
                direction,
                info,
                Ptr::new(f)
            )
        );
        destruct_collector(e, f, false);
    });
}

// Typed from 00cafd90
pub fn measure_contact_separation(
    e: &mut Engine,
    this: Ptr<HkpCharacterProxy>,
    hit: Ptr,
    other: Ptr,
) -> f32 {
    let sensitivity = e.get(this, HkpCharacterProxy::m_contactAngleSensitivity);
    let first = hit.addr();
    let second = other.addr();
    let dot = dot3(load4(e, first + 0x10), load4(e, second + 0x10));
    let flat = to_float(1.0f64 - dot as f64);
    let angle_term = (x87_step(sensitivity as f64) * sensitivity as f64 * flat as f64).single();
    let gap = to_float(e.mem.f32(first + 0x1c) as f64 - e.mem.f32(second + 0x1c) as f64);
    let gap_squared = to_float(gap as f64 * gap as f64);
    let mut velocity_first = [0.0f32; 4];
    let mut velocity_second = [0.0f32; 4];
    let first_collidable = e.mem.u32(first + 0x48);
    let first_owner = collidable_owner(e, first_collidable, 1);
    if first_owner != 0 {
        e.with_stack(0x10, |e, out| {
            engine_core::typed_call!(crate::havok::FAMILY, 0x00ca_0c40, crate::havok::triangle_and_weapon_shapes::support_21_adds_the_cross_product_to_the_base_contact::adds_the_cross_product_to_the_base(e,crate::word_as(first_owner),crate::word_as(hit),crate::word_as(out)));
            velocity_first = load4(e, out.addr());
        });
    }
    let second_collidable = e.mem.u32(second + 0x48);
    let second_owner = collidable_owner(e, second_collidable, 1);
    if second_owner != 0 {
        e.with_stack(0x10, |e, out| {
            engine_core::typed_call!(crate::havok::FAMILY, 0x00ca_0c40, crate::havok::triangle_and_weapon_shapes::support_21_adds_the_cross_product_to_the_base_contact::adds_the_cross_product_to_the_base(e,crate::word_as(second_owner),crate::word_as(other),crate::word_as(out)));
            velocity_second = load4(e, out.addr());
        });
    }
    let difference = sub4(velocity_first, velocity_second);
    let squared = dot3(difference, difference);
    let tenth: f64 = e.global(DOUBLE_TENTH);
    let ten: f64 = e.global(DOUBLE_TEN);
    ((x87_step(squared as f64) * tenth + x87_step(angle_term as f64) * ten) + gap_squared as f64)
        .single()
}

pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00c6_6170, bhk_memory_allocator_block_alloc(Ptr, u32) -> Ptr),
        entry!(0x00c6_6760, bhk_world_accumulate_step(u32, u8, u8)),
        entry!(0x00c6_6a00, bhk_world_scale_solver_info(Ptr)),
        entry!(0x00c6_6c00, bhk_world_shift_broad_phase(Ptr<BhkWorld>, Ptr)),
        entry!(0x00c6_6e20, bhk_world_set_solver_value(Ptr<BhkWorld>, f32)),
        entry!(0x00c6_6f10, bhk_world_assign_collision_group(Ptr, Ptr) -> bool),
        entry!(
            0x00c6_6fd0,
            bhk_pick_data_get_hk_rigid_body(Ptr<BhkPickData>) -> Ptr
        ),
        entry!(0x00c6_6ff0, bhk_collision_agent_update(Ptr, Ptr)),
        entry!(
            0x00c6_71f0,
            release_held_object(Ptr<BhkNiCollisionObject>, u32)
        ),
        entry!(
            0x00c6_7320,
            bhk_collision_agent_update_shape_transform(Ptr, Ptr)
        ),
        entry!(0x00c6_7430, save_snapshot(Ptr, u32) -> bool),
        entry!(0x00c6_74d0, flush_entity_additions(Ptr, Ptr, u32)),
        entry!(0x00c6_76e0, flush_phantom_additions(Ptr<BhkWorld>)),
        entry!(0x00c6_7850, flush_constraint_additions(Ptr<BhkWorld>)),
        entry!(0x00c6_79a0, flush_entity_removals(Ptr<BhkWorld>)),
        entry!(
            0x00c6_7aa0,
            bhk_world_remove_batched_entities_partial(Ptr<BhkWorld>)
        ),
        entry!(0x00c6_7bc0, flush_phantom_removals(Ptr<BhkWorld>)),
        entry!(0x00c6_7cd0, flush_action_removals(Ptr<BhkWorld>)),
        entry!(0x00c6_7df0, flush_constraint_removals(Ptr<BhkWorld>)),
        entry!(0x00c6_7f20, clear_world_list(Ptr)),
        entry!(0x00c6_81c0, initialize_world_info(Ptr) -> Ptr),
        entry!(0x00c6_8230, bhk_world_init_system()),
        entry!(0x00c6_88b0, bhk_world_update_debug_color(Ptr<BhkWorld>)),
        entry!(0x00c6_8b50, push_world_list(Ptr, Ptr)),
        entry!(0x00c6_8bf0, bhk_world_remove(Ptr<BhkWorld>, Ptr) -> bool),
        entry!(
            0x00c6_8cb0,
            bhk_world_remove_ov2(Ptr<BhkWorld>, Ptr) -> bool
        ),
        entry!(
            0x00c6_8d50,
            bhk_world_remove_ov3(Ptr<BhkWorld>, Ptr) -> bool
        ),
        entry!(
            0x00c6_8f50,
            bs_simple_list_ni_pointer_bhk_action_remove(Ptr, Ptr)
        ),
        entry!(
            0x00c6_9010,
            create_world(Ptr<BhkWorld>, Ptr) -> Ptr<BhkWorld>
        ),
        entry!(
            0x00c6_9240,
            bhk_world_get_viewer_strings(Ptr<BhkWorld>, Ptr)
        ),
        entry!(0x00c6_9580, remove_action(Ptr<BhkWorld>, Ptr) -> bool),
        entry!(
            0x00c6_96d0,
            bhk_world_pick_object(Ptr<BhkWorld>, Ptr) -> bool
        ),
        entry!(
            0x00c6_a640,
            bhk_world_set_visual_debugger(Ptr<BhkWorld>, u8)
        ),
        entry!(0x00c6_a870, bhk_world_deactivate_all_islands(Ptr)),
        entry!(0x00c6_aac0, flush_action_additions(Ptr<BhkWorld>)),
        entry!(0x00c6_aca0, destroy_world(Ptr<BhkWorld>)),
        entry!(0x00c6_ae70, bhk_world_update(Ptr<BhkWorld>) -> bool),
        entry!(0x00c6_b0a0, bhk_world_add(Ptr<BhkWorld>, Ptr)),
        entry!(0x00c6_b320, bhk_world_add_ov2(Ptr<BhkWorld>, Ptr)),
        entry!(0x00c6_b3c0, bhk_world_add_ov3(Ptr<BhkWorld>, Ptr)),
        entry!(0x00c7_fb50, visit_filter_chain(Ptr) -> u32),
        entry!(0x00c7_fcc0, nearest_ray_hit(Ptr, u32, Ptr, u32) -> bool),
        entry!(0x00c7_ff40, find_layer(Ptr, u32) -> u32),
        entry!(0x00c7_ffd0, kind_payload(Ptr) -> u32),
        entry!(0x00c8_0090, object_is_active(Ptr) -> bool),
        entry!(0x00c8_0130, do_thread_setup(Ptr)),
        entry!(0x00c8_02d0, bhk_util_functions_find_next_collision_object(Ptr) -> u32),
        entry!(0x00c8_0330, bhk_util_functions_set_c_o_use_vel(u32, Ptr)),
        entry!(
            0x00c8_03a0,
            bhk_util_functions_damp_bodies_velocity(Ptr, f32)
        ),
        entry!(0x00c8_04d0, set_filter_layer(Ptr, u32)),
        entry!(0x00c8_0570, remove_list_entry(Ptr, Ptr)),
        entry!(0x00c8_0630, free_array(Ptr)),
        entry!(0x00c8_0660, bs_simple_array_av_level_scalar_deleting_destructor(Ptr, u32) -> u32),
        entry!(0x00c8_0700, enable_constraint(Ptr)),
        entry!(
            0x00c8_0930,
            bhk_util_functions_gather_rigid_bodies(Ptr, Ptr)
        ),
        entry!(
            0x00c8_0a30,
            bs_simple_list_ni_pointer_bhk_serializable_add_head(Ptr, Ptr)
        ),
        entry!(
            0x00c8_0aa0,
            bs_simple_list_ni_pointer_bhk_serializable_add_tail(Ptr, Ptr)
        ),
        entry!(0x00c8_0c00, find_holder(Ptr, Ptr, u32, u32) -> u32),
        entry!(
            0x00c8_0ce0,
            bhk_util_functions_replace_constraints(Ptr, u32)
        ),
        entry!(
            0x00c8_11f0,
            bhk_util_functions_prepare_debug_geom(u32, u32, u32, Ptr)
        ),
        entry!(0x00c8_12d0, find_holder_with_scratch(Ptr, u32) -> u32),
        entry!(0x00c8_1380, bhk_util_functions_create_tree(f32, f32) -> u32),
        entry!(
            0x00ca_c890,
            reweight_hits(Ptr<HkpCharacterProxy>, Ptr, i32, Ptr)
        ),
        entry!(0x00ca_c9a0, copy_proxy_info(Ptr<HkpCharacterProxy>, Ptr)),
        entry!(
            0x00ca_caa0,
            hkp_character_proxy_linear_cast(Ptr<HkpCharacterProxy>, bool, Ptr, Ptr, Ptr)
        ),
        entry!(
            0x00ca_cc50,
            blend_proxy_result(Ptr<HkpCharacterProxy>, Ptr, Ptr, Ptr, Ptr) -> f32
        ),
        entry!(
            0x00ca_cd60,
            hkp_character_proxy_extract_surface_constraint_info(
                Ptr<HkpCharacterProxy>,
                Ptr,
                Ptr,
                f32,
            )
        ),
        entry!(
            0x00ca_cf10,
            nearest_manifold_point(Ptr<HkpCharacterProxy>, Ptr) -> i32
        ),
        entry!(
            0x00ca_cf80,
            hkp_character_proxy_apply_surface_interactions(
                Ptr<HkpCharacterProxy>,
                Ptr,
                Ptr,
                Ptr,
                i32,
            )
        ),
        entry!(0x00ca_d500, initialize_proxy(Ptr<HkpCharacterProxy>, Ptr)),
        entry!(
            0x00ca_d6f0,
            remove_proxy_listener(Ptr<HkpCharacterProxy>, Ptr)
        ),
        entry!(
            0x00ca_d740,
            hkp_character_proxy_entity_removed_callback(Ptr, Ptr)
        ),
        entry!(
            0x00ca_d820,
            hkp_character_proxy_phantom_removed_callback(Ptr, Ptr)
        ),
        entry!(
            0x00ca_d900,
            hkp_character_proxy_calc_content_statistics(Ptr<HkpCharacterProxy>, Ptr, u32)
        ),
        entry!(0x00ca_db00, destroy_proxy(Ptr<HkpCharacterProxy>)),
        entry!(0x00ca_dca0, copy_contact_plane(Ptr, u32, f32, Ptr) -> bool),
        entry!(0x00ca_e7f0, refresh_manifold(Ptr<HkpCharacterProxy>, Ptr)),
        entry!(
            0x00ca_e900,
            hkp_character_proxy_check_support_with_collector(Ptr<HkpCharacterProxy>, Ptr, Ptr, Ptr)
        ),
        entry!(
            0x00ca_efd0,
            check_proxy_support(Ptr<HkpCharacterProxy>, Ptr, Ptr)
        ),
        entry!(
            0x00ca_fad0,
            integrate_proxy(Ptr<HkpCharacterProxy>, Ptr, Ptr)
        ),
        entry!(
            0x00ca_fbf0,
            integrate_and_move_proxy(Ptr<HkpCharacterProxy>, Ptr, Ptr, Ptr, i32)
        ),
        entry!(
            0x00ca_fd00,
            hkp_character_proxy_check_support(Ptr<HkpCharacterProxy>, Ptr, Ptr)
        ),
        entry!(
            0x00ca_fd90,
            measure_contact_separation(Ptr<HkpCharacterProxy>, Ptr, Ptr) -> f32
        ),
    ]
}
