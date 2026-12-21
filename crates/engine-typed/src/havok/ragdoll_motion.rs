//! Ragdoll poses, powered constraints and rigid body state.
use super::world_simulation::push_word;
use super::{
    agents::copy_float as copy_quiet,
    blend_controller::copy_float,
    capsule_triangle_agent::copy_vec,
    contacts::shufps,
    height_field_bv_tree::allocator as memory_allocator,
    sdk::{add4, load4, mul4, store4, sub4, Lanes},
};
use crate::havok::world_shapes::component_swap_word as swap_word;
use crate::{native::to_float, word_as};
use engine_core::prelude::*;
use engine_core::types::BSSimpleList;
use engine_core::x87::x87_step;
layout! {

    pub struct BhkRigidBody: 0x1c {

        0x08 phkObject: Ptr,

        0x0c pInfo: Ptr,


        0x10 iFlags: u32,

        0x14 ActionConstraint: Inline<BSSimpleList>,
    }



    pub struct BhkRigidBodyCinfo: 0xe0 {

        0x00 m_collisionFilterInfo: u32,

        0x04 m_shape: Ptr,

        0xa0 m_centerOfMass: [f32; 4],

        0xb0 m_mass: f32,

        0xc4 m_restitution: f32,

        0xc8 m_maxLinearVelocity: f32,

        0xcc m_maxAngularVelocity: f32,

        0xd0 m_allowedPenetrationDepth: f32,

        0xd7 m_qualityType: i8,
    }
}
pub(super) struct PoseConstants {
    pub(super) half: Lanes,
    pub(super) ones: Lanes,
    pub(super) sign: Lanes,
    pub(super) sign_xyz: Lanes,
    pub(super) mask_xyz: Lanes,
}
const AABB_HIGH_FILL: u32 = 0x0101_7d00;
const AABB_LOW_FILL: u32 = 0x0104_ffb8;
const AABB_W_FILL: u32 = 0x0101_1d78;
const ACTION_COUNT_NAME: u32 = 0x010c_6194;
const ACTION_ITEM_NAME: u32 = 0x010c_618c;
const ACTION_RTTI: u32 = 0x0126_8158;
const ALIGNMENT_THRESHOLD: u32 = 0x0101_3ea4;
const ANGLE_LIMIT_HARD: u32 = 0x0126_7d30;
const ANGLE_LIMIT_SOFT: u32 = 0x0126_7d24;
const ANGULAR_DAMPING_NAME: u32 = 0x010c_6204;
const ANGULAR_VELOCITY_NAME: u32 = 0x010c_61c8;
const ARRAY_BASE_VTABLE: u32 = 0x0107_1aec;
const ASSERT_STATE_BYTE: u32 = 0x011a_fe59;
const BLEND_FACTOR: u32 = 0x0101_6248;
const BODY_INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
const BODY_INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
const BODY_MEMORY_MANAGER: u32 = 0x011f_6238;
const BODY_ONES_VECTOR: u32 = 0x010e_c7f0;
const BODY_SCOPE_WORD: u32 = 0x2b4;
const BONE_ARRAY_FREE_SLOT: u32 = 0x010c_4cec;
const BONE_ARRAY_VTABLE: u32 = 0x010c_4ce4;
const CENTER_OF_MASS_NAME: u32 = 0x010c_621c;
const COLLISION_OBJECT_KEY: u32 = 0x0120_43f8;
const CONSTRAINT_RTTI: u32 = 0x0126_818c;
const CONTROLLER_BASE_VTABLE: u32 = 0x010c_4b60;
const CONTROLLER_DERIVED_VTABLE: u32 = 0x010c_4ddc;
const DATA_KIND_SLOT: u32 = 0x20;
const DECAY_STEPS: u32 = 0x0126_7dcc;
const DEFAULT_MAX_LINEAR_VELOCITY: u32 = 0x0101_3974;
const DEFAULT_NAME: u32 = 0x011f_49e0;
const DEFAULT_PENETRATION_DEPTH: u32 = 0x0103_0ff4;
const DEFAULT_RESTITUTION: u32 = 0x010c_608c;
const DEGREES_TO_RADIANS: u32 = 0x0102_3128;
const DRIVE_STRENGTH: u32 = 0x011a_fe64;
const ELEMENT_DESTRUCT: u32 = 0x00c9_05b0;

const FIXED_CONSTRAINT_RTTI: u32 = 0x0126_8628;
const FIXED_CONSTRAINT_STRENGTH: u32 = 0x0101_7870;
const FOOT_HEIGHT_LIMIT: u32 = 0x0126_7dd8;
const FOOT_HEIGHT_SCALE: u32 = 0x0126_7dc0;
const FOOT_INPUT_FIRST: u32 = 0x0126_7d48;
const FOOT_INPUT_FLOATS: [(u32, u32); 4] = [
    (0x0126_7d54, 0x6c),
    (0x0126_7d60, 0x70),
    (0x0126_7d6c, 0x78),
    (0x0126_7d78, 0x74),
];
const FOOT_RECORD_SIZE: u32 = 0x78;
const FOOT_TIME_SCALE: u32 = 0x0101_7b70;
const FOOT_TIME_TOTAL: u32 = 0x0126_7c1c;
const FORMAT_TEXT: u32 = 0x0040_6d00;
const FRICTION_NAME: u32 = 0x010c_61f8;
const HAVOK_ERROR_OBJECT: u32 = 0x0126_8360;
const HAVOK_ERROR_SLOT_MESSAGE: u32 = 0xc;
const HAVOK_SOURCE_FILE: u32 = 0x010c_60dc;
const HKA_SKELETON_VTABLE: u32 = 0x010c_4dec;
const INERTIA_TENSOR_NAME: u32 = 0x010c_61b8;
const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
const ITEM_FORMAT: u32 = 0x010c_59e4;
const LIMIT_TABLE: u32 = 0x010c_7948;
const LINEAR_DAMPING_NAME: u32 = 0x010c_620c;
const LINEAR_VELOCITY_NAME: u32 = 0x010c_61d0;
const LINE_ACTIVE_COLOR: u32 = 0x011a_9c10;
const LINE_BASE_COLOR: u32 = 0x011f_426c;
const LINE_DEFAULT_WEIGHT: u32 = 0x0101_6264;
const LOGGER: u32 = 0x0126_8360;
const LOOK_AT_ANGLE_LIMIT: u32 = 0x0126_7d3c;
const LOOK_AT_REFERENCE: u32 = 0x0126_7e30;
const LOOK_IK_POSE_X: u32 = 0x0105_0c98;
const LOOK_IK_POSE_Y: u32 = 0x0105_0c48;
const MAPPED_TYPE: u32 = 0x0126_83c8;
const MASK_XYZ_LANES: u32 = 0x010c_4c10;
const MASS_NAME: u32 = 0x010c_6214;
const MATRIX_MULTIPLY: u32 = 0x0043_f8d0;
const MAX_ANGULAR_VELOCITY_NAME: u32 = 0x010c_61d8;
const MAX_LINEAR_VELOCITY_FLOOR: u32 = 0x0101_7b70;
const MAX_LINEAR_VELOCITY_NAME: u32 = 0x010c_61e4;
const MEMORY_ALLOCATE: u32 = 0x00aa_3e40;
const MEMORY_DEALLOCATE: u32 = 0x00aa_4060;
const MEMORY_MANAGER: u32 = 0x011f_6238;
const MEMORY_MANAGER_ALLOCATE: u32 = 0x00aa_3e40;
const NAME_HEAD: u32 = 0x0101_f63c;
const NAME_NON_ACCUM: u32 = 0x0106_4f70;
const NAME_R_UPPER_ARM: u32 = 0x0102_03a0;
const NEGATIVE_BLEND_BASE: u32 = 0x010c_7160;
const NEG_HALF_LANES: u32 = 0x010c_71e0;
const NI_GET_VIEWER_STRING_INT: u32 = 0x00a7_d510;
const NI_GET_VIEWER_STRING_TEXT: u32 = 0x00a7_d5e0;
const NI_POINT3_GET_VIEWER_STRING: u32 = 0x00a5_9af0;
const NI_QUATERNION_GET_VIEWER_STRING: u32 = 0x00a6_e190;
const NODE_MAP_BASE_VTABLE: u32 = 0x010c_4cf8;
const NODE_MAP_VTABLE: u32 = 0x010c_4d18;
const NULL_STRING: u32 = 0x0109_b220;
const OFFSET_DECAY: u32 = 0x0102_17d8;
const OFFSET_HIGH: u32 = 0x0101_712c;
const OFFSET_LOW: u32 = 0x0102_caf8;
const OLD_CINFO_MESSAGE: u32 = 0x010c_6118;
const ONES_VECTOR: u32 = 0x010e_c7f0;
const ONE_LANES: u32 = 0x010c_7170;
const ONE_VECTOR: u32 = 0x010e_c7f0;
const PENETRATION_DEPTH_CEILING: u32 = 0x0101_8a90;
const PENETRATION_DEPTH_FLOOR: u32 = 0x0104_da4c;
const PENETRATION_DEPTH_NAME: u32 = 0x010c_61ac;
const POSE_LOADER: u32 = 0x011b_02f0;
const POSE_TOLERANCE: u32 = 0x0101_7d00;
const POSITION_NAME: u32 = 0x010c_6220;
const PROPERTY_KEY: u32 = 0x0126_7b70;
const QUALITY_EXTENT_LIMIT: u32 = 0x0126_77bc;
const QUALITY_TYPE_NAME: u32 = 0x010c_61a0;
const QUALITY_VELOCITY_LIMIT: u32 = 0x0126_77c0;
const QUALITY_VELOCITY_SCALE: u32 = 0x011b_0c48;
const QUATERNION_ABS_MASK: u32 = 0x0101_7d10;
const QUATERNION_TOLERANCE: u32 = 0x0101_7d00;
const RAY_UP_OFFSET: u32 = 0x010c_4dd0;
const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
const RESTITUTION_CEILING: u32 = 0x0102_e958;
const RESTITUTION_NAME: u32 = 0x010c_61f0;
const RIGID_BODY_CLASS_NAME: u32 = 0x0126_81c0;
const ROOT_HALF: u32 = 0x0101_6248;
const ROOT_THREE: u32 = 0x0101_7718;
const ROTATION_NAME: u32 = 0x0104_49cc;
const SCALE_FACTOR: u32 = 0x0126_7c20;
const SCORE_LIMIT: u32 = 0x011b_02e4;
const SECOND_LOADER: u32 = 0x011b_0300;
const SELECTOR_DEFAULT: u32 = 0x0126_7da8;
const SHAPE_QUERY_CONTEXT: u32 = 0x0126_8370;
const SIGN_LANES: u32 = 0x010c_44d0;
const SIGN_XYZ_LANES: u32 = 0x010c_4c00;
const SKIPPED_TYPE: u32 = 0x0126_817c;
const SMOOTHING_SCALE: u32 = 0x0126_7db4;
const STRINGS_GROW: u32 = 0x0096_ad30;
const STRING_COPY: u32 = 0x00a5_b690;
const TARGET_CLAMP_DISTANCE: u32 = 0x011b_05a8;
const TARGET_OFFSET_NEGATIVE: u32 = 0x0102_caf8;
const TARGET_OFFSET_POSITIVE: u32 = 0x0101_712c;
const TEXT_AND_B: u32 = 0x010c_4d88;
const TEXT_BONES_A: u32 = 0x010c_4d7c;
const TEXT_CLOSE: u32 = 0x010c_4db0;
const TEXT_NOT_ALIGNED: u32 = 0x010c_4d90;
const TICK_FACTOR: u32 = 0x011a_c39c;
const TIMER_SECONDS: u32 = 0x011b_02e8;
const UNIT_QUATERNION: u32 = 0x010c_71b0;
const VECTOR_FILL: u32 = 0x0101_1d78;
const VECTOR_THIRD: u32 = 0x0101_2068;
const VSLOT_ADD: u32 = 0x9c;
const VSLOT_CREATE_CINFO: u32 = 0xb4;
const VSLOT_CREATE_CLONE: u32 = 0x48;
const VSLOT_GET_CENTER_OF_MASS_IN_WORLD: u32 = 0xf0;
const VSLOT_GET_RTTI: u32 = 0x08;
const VSLOT_GET_TRANSFORM: u32 = 0xf4;
const VSLOT_IS_NODE: u32 = 0x0c;
const VSLOT_POST_INIT: u32 = 0xbc;
const VSLOT_QUERY_CINFO_SIZE: u32 = 0xa8;
const VSLOT_REMOVE: u32 = 0xa0;
const VSLOT_SET_HK_OBJECT: u32 = 0x8c;
const VSLOT_UPDATE_COLLISION_FILTER: u32 = 0xc4;
const WARNING_FILE: u32 = 0x010c_4d38;
const WEIGHT_OFFSET: u32 = 0x010c_4dc8;
const WORLD_OBJECT_GET_PROPERTY: u32 = 0x00c8_5ef0;

fn adjust_current_target_body(
    e: &mut Engine,
    base: u32,
    point: u32,
    second_point: u32,
    offset_at: u32,
) {
    let (transform, target) = (base + 0x10, base + 0xd0);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c7_f840,
        crate::havok::strings_and_transforms::hkvector4_conversion::undoes_the_transform_of(
            e,
            crate::word_as(point),
            crate::word_as(transform),
            crate::word_as(target)
        )
    );
    let normalised = refined_normal(e, load4(e, point));
    store4(e, point, normalised);
    let along_y = dot_xyz(mul4([0.0, 1.0, 0.0, 0.0], normalised));
    let below = along_y < 0.0;
    e.mem.set_u8(base + 0x1a4, u8::from(below));
    let half = load4(e, NEG_HALF_LANES);
    let hard = e.mem.u8(base + 0xb2) != 0;
    if hard {
        let bone_transform = target_bone_transform(e, base);
        let bone_quaternion = load4(e, bone_transform + 0x10);
        let first = rotate_lanes(load4(e, base + 0x150), bone_quaternion, half, true);
        let second = rotate_lanes(first, load4(e, base + 0x20), half, true);
        let three = e.mem.f32(ROOT_THREE);
        let scaled = mul4([three; 4], second);
        let offset = target_bone_offset(e, base);
        store4(e, offset_at, offset);
        let bone_transform = target_bone_transform(e, base);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c7_f7a0,
            crate::havok::vector_geometry::rotate_scaled_vector(
                e,
                crate::word_as(offset_at),
                crate::word_as(bone_transform),
                crate::word_as(offset_at)
            )
        );
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c7_f7a0,
            crate::havok::vector_geometry::rotate_scaled_vector(
                e,
                crate::word_as(offset_at),
                crate::word_as(transform),
                crate::word_as(offset_at)
            )
        );
        let moved = add4(load4(e, offset_at), scaled);
        store4(e, target, moved);
    } else if below {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c7_f840,
            crate::havok::strings_and_transforms::hkvector4_conversion::undoes_the_transform_of(
                e,
                crate::word_as(second_point),
                crate::word_as(transform),
                crate::word_as(target)
            )
        );
        let positive = e.mem.u32(TARGET_OFFSET_POSITIVE);
        let negative = e.mem.u32(TARGET_OFFSET_NEGATIVE);

        let adjustment = if 0.0 > x87_m32(e.mem.u32(second_point)) {
            x87_quiet_bits(negative)
        } else {
            x87_quiet_bits(positive)
        };
        let offset = target_bone_offset(e, base);
        store4(e, offset_at, offset);
        let bone_transform = target_bone_transform(e, base);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c7_f7a0,
            crate::havok::vector_geometry::rotate_scaled_vector(
                e,
                crate::word_as(offset_at),
                crate::word_as(bone_transform),
                crate::word_as(offset_at)
            )
        );
        let first = x87_store32(x87_add(
            x87_load32(e.mem.u32(offset_at)),
            x87_m32(adjustment),
        ));
        e.mem.set_u32(offset_at, first);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c7_f7a0,
            crate::havok::vector_geometry::rotate_scaled_vector(
                e,
                crate::word_as(offset_at),
                crate::word_as(transform),
                crate::word_as(offset_at)
            )
        );
        let moved = load4(e, offset_at);
        store4(e, target, moved);
    }

    let offset = target_bone_offset(e, base);
    store4(e, offset_at, offset);
    let bone_transform = target_bone_transform(e, base);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c7_f7a0,
        crate::havok::vector_geometry::rotate_scaled_vector(
            e,
            crate::word_as(offset_at),
            crate::word_as(bone_transform),
            crate::word_as(offset_at)
        )
    );
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c7_f7a0,
        crate::havok::vector_geometry::rotate_scaled_vector(
            e,
            crate::word_as(offset_at),
            crate::word_as(transform),
            crate::word_as(offset_at)
        )
    );
    let anchor = load4(e, offset_at);
    let direction = sub4(load4(e, target), anchor);
    let length = dot_xyz(mul4(direction, direction)).sqrt();
    let limit = x87_m32(e.mem.u32(TARGET_CLAMP_DISTANCE));

    if limit < x87_load32(length.to_bits()) {
        let unit = refined_normal(e, direction);
        let clamp = e.mem.f32(TARGET_CLAMP_DISTANCE);
        store4(e, target, add4(mul4(unit, [clamp; 4]), anchor));
    }
}

fn allocate_from_router(e: &mut Engine, size: u32) -> u32 {
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let allocator = e.mem.u32(router + 0x10);
    e.vcall(allocator, 4, &args![size]).u32()
}

pub(in crate::havok) fn andps(a: Lanes, mask: Lanes) -> Lanes {
    [0, 1, 2, 3].map(|lane| f32::from_bits(a[lane].to_bits() & mask[lane].to_bits()))
}

fn body_enter_scope(e: &mut Engine) -> (u32, u32) {
    let word = e.tls() + BODY_SCOPE_WORD;
    let saved = e.mem.u32(word);
    e.mem.set_u32(word, 0x10);
    (word, saved)
}

fn build_look_ik_pose(e: &mut Engine, base: u32) -> u32 {
    let pose = allocate_from_router(e, 0x38);
    if pose == 0 {
        return 0;
    }
    let cell = e.mem.u32(e.mem.u32(base + 0x2a4) + 0x1c);
    let skeleton = e.mem.u32(cell);
    e.mem.set_u32(pose, skeleton);
    e.mem.set_u32(pose + 4, 0);
    e.mem.set_u32(pose + 8, 0);
    e.mem.set_u32(pose + 0xc, 0x8000_0000);
    e.mem.set_u32(pose + 0x10, 0);
    e.mem.set_u32(pose + 0x14, 0);
    e.mem.set_u32(pose + 0x18, 0x8000_0000);
    e.mem.set_u32(pose + 0x1c, 0);
    e.mem.set_u32(pose + 0x20, 0);
    e.mem.set_u32(pose + 0x24, 0x8000_0000);
    e.mem.set_u8(pose + 0x28, 0);
    e.mem.set_u8(pose + 0x29, 0);
    e.mem.set_u32(pose + 0x2c, 0);
    e.mem.set_u32(pose + 0x30, 0);
    e.mem.set_u32(pose + 0x34, 0x8000_0000);
    let count = e.mem.u32(e.mem.u32(pose) + 0x1c);
    grow_array(e, pose + 0x10, count, 0x30);
    e.mem.set_u32(pose + 0x14, count);
    grow_array(e, pose + 4, count, 0x30);
    e.mem.set_u32(pose + 8, count);
    grow_array(e, pose + 0x1c, count, 4);
    e.mem.set_u32(pose + 0x20, count);
    let rounded = e.mem.u32(e.mem.u32(pose) + 0x34).wrapping_add(3) & 0xffff_fffc;
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let allocator = e.mem.u32(router + 0x10);
    let capacity = e.mem.u32(pose + 0x34) & 0x3fff_ffff;
    if (capacity as i32) < (rounded as i32) {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c9_08c0,
            crate::havok::world::reserve(
                e,
                crate::word_as(allocator),
                crate::word_as(pose + 0x2c),
                crate::word_as(rounded),
                crate::word_as(4u32)
            )
        );
    }
    let slots = e.mem.u32(e.mem.u32(pose) + 0x34);
    grow_array(e, pose + 0x2c, slots, 4);
    let size = e.mem.u32(pose + 0x30);
    let data = e.mem.u32(pose + 0x2c);
    let missing = slots.wrapping_sub(size) as i32;
    if missing > 0 {
        for index in 0..missing as u32 {
            e.mem.set_u32(data + 4 * size + 4 * index, 0);
        }
    }
    e.mem.set_u32(pose + 0x30, slots);
    pose
}

fn build_look_ik_skeleton(e: &mut Engine, base: u32) {
    let cell = typed_call!(crate::havok::FAMILY, 0x00c7_4ea0, crate::havok::ragdoll_motion::align_storage(e, 0x30); inline);
    let cell = if cell != 0 {
        e.mem.set_u32(cell, 0);
        cell
    } else {
        0
    };
    let mappers = e.mem.u32(base + 0x2a4);
    e.mem.set_u32(mappers + 0x1c, cell);
    let skeleton = allocate_from_router(e, 0x48);
    e.mem.set_u16(skeleton + 4, 0x48);
    e.mem.set_u16(skeleton + 6, 1);
    e.mem.set_u32(skeleton, HKA_SKELETON_VTABLE);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cb_0a60,
        crate::havok::methods::hk_string_ptr_hk_string_ptr(e, crate::word_as(skeleton + 8))
    );
    for array in 0..5 {
        let at = skeleton + 0xc + 0xc * array;
        e.mem.set_u32(at, 0);
        e.mem.set_u32(at + 4, 0);
        e.mem.set_u32(at + 8, 0x8000_0000);
    }
    let mappers = e.mem.u32(base + 0x2a4);
    let cell = e.mem.u32(mappers + 0x1c);
    e.mem.set_u32(cell, skeleton);
    let skeleton = e.mem.u32(e.mem.u32(e.mem.u32(base + 0x2a4) + 0x1c));
    let bones = skeleton + 0x18;
    grow_array(e, bones, 2, 8);
    let size = e.mem.u32(bones + 4);
    let data = e.mem.u32(bones);
    let surplus = size.wrapping_sub(2) as i32;
    if surplus > 0 {
        for index in 0..surplus as u32 {
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00cb_0c00,
                crate::havok::operations::hk_string_ptr_dtor(
                    e,
                    crate::word_as(data + 0x10 + 8 * index)
                )
            );
        }
    }
    let size = e.mem.u32(bones + 4);
    let data = e.mem.u32(bones);
    let missing = 2u32.wrapping_sub(size) as i32;
    if missing > 0 {
        for index in 0..missing as u32 {
            let bone = data + 8 * size + 8 * index;
            if bone != 0 {
                engine_core::typed_call!(
                    crate::havok::FAMILY,
                    0x00cb_0a60,
                    crate::havok::methods::hk_string_ptr_hk_string_ptr(e, crate::word_as(bone))
                );
                e.mem.set_u8(bone + 4, 0);
            }
        }
    }
    e.mem.set_u32(bones + 4, 2);
    let skeleton = e.mem.u32(e.mem.u32(e.mem.u32(base + 0x2a4) + 0x1c));
    grow_array(e, skeleton + 0xc, 2, 2);
    e.mem.set_u32(skeleton + 0x10, 2);
    let skeleton = e.mem.u32(e.mem.u32(e.mem.u32(base + 0x2a4) + 0x1c));
    grow_array(e, skeleton + 0x24, 2, 0x30);
    e.mem.set_u32(skeleton + 0x28, 2);
    let skeleton = e.mem.u32(e.mem.u32(e.mem.u32(base + 0x2a4) + 0x1c));
    let parents = e.mem.u32(skeleton + 0xc);
    e.mem.set_u16(parents, 0xffff);
    let skeleton = e.mem.u32(e.mem.u32(e.mem.u32(base + 0x2a4) + 0x1c));
    let parents = e.mem.u32(skeleton + 0xc);
    e.mem.set_u16(parents + 2, 0);
    e.with_stack(0x34, |e, transform| {
        let transform = transform.addr();
        engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a8_6bf0, crate::dispatch::math::make_identity(e, crate::word_as(transform)));
        let skeleton = e.mem.u32(e.mem.u32(e.mem.u32(base + 0x2a4) + 0x1c));
        let poses = e.mem.u32(skeleton + 0x24);
        typed_call!(crate::havok::FAMILY, 0x00c7_4dd0, crate::havok::ragdoll_motion::ni2hk_ov2(e, Ptr::new(poses), Ptr::new(transform)); inline);
        copy_quiet(e, LOOK_IK_POSE_X, transform + 0x24);
        copy_quiet(e, LOOK_IK_POSE_Y, transform + 0x28);
        e.mem.set_u32(transform + 0x2c, 0);
        let skeleton = e.mem.u32(e.mem.u32(e.mem.u32(base + 0x2a4) + 0x1c));
        let poses = e.mem.u32(skeleton + 0x24);
        typed_call!(crate::havok::FAMILY, 0x00c7_4dd0, crate::havok::ragdoll_motion::ni2hk_ov2(e, Ptr::new(poses + 0x30), Ptr::new(transform)); inline);
    });
    let cell = e.mem.u32(e.mem.u32(base + 0x2a4) + 0x1c);
    copy_vec(e, base + 0x160, cell + 0x10);
    let cell = e.mem.u32(e.mem.u32(base + 0x2a4) + 0x1c);
    copy_vec(e, base + 0x150, cell + 0x20);
}

fn build_pose(e: &mut Engine, base: u32) -> u32 {
    let pose = allocate_from_router(e, 0x38);
    if pose == 0 {
        return 0;
    }
    let mappers = e.mem.u32(base + 0x2a4);
    let skeleton = e.mem.u32(mappers + 0xc);
    e.mem.set_u32(pose, skeleton);
    e.mem.set_u32(pose + 4, 0);
    e.mem.set_u32(pose + 8, 0);
    e.mem.set_u32(pose + 0xc, 0x8000_0000);
    e.mem.set_u32(pose + 0x10, 0);
    e.mem.set_u32(pose + 0x14, 0);
    e.mem.set_u32(pose + 0x18, 0x8000_0000);
    e.mem.set_u32(pose + 0x1c, 0);
    e.mem.set_u32(pose + 0x20, 0);
    e.mem.set_u32(pose + 0x24, 0x8000_0000);
    e.mem.set_u8(pose + 0x28, 0);
    e.mem.set_u8(pose + 0x29, 0);
    e.mem.set_u32(pose + 0x2c, 0);
    e.mem.set_u32(pose + 0x30, 0);
    e.mem.set_u32(pose + 0x34, 0x8000_0000);
    let skeleton = e.mem.u32(pose);
    let count = e.mem.u32(skeleton + 0x1c);
    grow_array(e, pose + 0x10, count, 0x30);
    e.mem.set_u32(pose + 0x14, count);
    grow_array(e, pose + 4, count, 0x30);
    e.mem.set_u32(pose + 8, count);
    grow_array(e, pose + 0x1c, count, 4);
    e.mem.set_u32(pose + 0x20, count);
    let skeleton = e.mem.u32(pose);
    let rounded = e.mem.u32(skeleton + 0x34).wrapping_add(3) & 0xffff_fffc;
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let allocator = e.mem.u32(router + 0x10);
    let capacity = e.mem.u32(pose + 0x34) & 0x3fff_ffff;
    if (capacity as i32) < (rounded as i32) {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c9_08c0,
            crate::havok::world::reserve(
                e,
                crate::word_as(allocator),
                crate::word_as(pose + 0x2c),
                crate::word_as(rounded),
                crate::word_as(4u32)
            )
        );
    }
    let skeleton = e.mem.u32(pose);
    let slots = e.mem.u32(skeleton + 0x34);
    grow_array(e, pose + 0x2c, slots, 4);
    let size = e.mem.u32(pose + 0x30);
    let data = e.mem.u32(pose + 0x2c);
    let missing = slots.wrapping_sub(size) as i32;
    if missing > 0 {
        for index in 0..missing as u32 {
            e.mem.set_u32(data + 4 * size + 4 * index, 0);
        }
    }
    e.mem.set_u32(pose + 0x30, slots);
    pose
}

fn build_skeleton(e: &mut Engine, base: u32, records: u32) {
    let skeleton = allocate_from_router(e, 0x48);
    e.mem.set_u16(skeleton + 4, 0x48);
    e.mem.set_u16(skeleton + 6, 1);
    e.mem.set_u32(skeleton, HKA_SKELETON_VTABLE);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cb_0a60,
        crate::havok::methods::hk_string_ptr_hk_string_ptr(e, crate::word_as(skeleton + 8))
    );
    for array in 0..5 {
        let at = skeleton + 0xc + 0xc * array;
        e.mem.set_u32(at, 0);
        e.mem.set_u32(at + 4, 0);
        e.mem.set_u32(at + 8, 0x8000_0000);
    }
    let mappers = e.mem.u32(base + 0x2a4);
    e.mem.set_u32(mappers + 0xc, skeleton);
    let mappers = e.mem.u32(base + 0x2a4);
    let skeleton = e.mem.u32(mappers + 0xc);
    let count = e.mem.u32(records + 8);
    let bones = skeleton + 0x18;
    grow_array(e, bones, count, 8);
    let size = e.mem.u32(bones + 4);
    let data = e.mem.u32(bones);
    let surplus = size.wrapping_sub(count) as i32;
    if surplus > 0 {
        for index in 0..surplus as u32 {
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00cb_0c00,
                crate::havok::operations::hk_string_ptr_dtor(
                    e,
                    crate::word_as(data + 8 * count + 8 * index)
                )
            );
        }
    }
    let size = e.mem.u32(bones + 4);
    let data = e.mem.u32(bones);
    let missing = count.wrapping_sub(size) as i32;
    if missing > 0 {
        for index in 0..missing as u32 {
            let bone = data + 8 * size + 8 * index;
            if bone != 0 {
                engine_core::typed_call!(
                    crate::havok::FAMILY,
                    0x00cb_0a60,
                    crate::havok::methods::hk_string_ptr_hk_string_ptr(e, crate::word_as(bone))
                );
                e.mem.set_u8(bone + 4, 0);
            }
        }
    }
    e.mem.set_u32(bones + 4, count);
    let mappers = e.mem.u32(base + 0x2a4);
    let skeleton = e.mem.u32(mappers + 0xc);
    grow_array(e, skeleton + 0xc, count, 2);
    e.mem.set_u32(skeleton + 0x10, count);
    let mappers = e.mem.u32(base + 0x2a4);
    let skeleton = e.mem.u32(mappers + 0xc);
    grow_array(e, skeleton + 0x24, count, 0x30);
    e.mem.set_u32(skeleton + 0x28, count);
    for index in 0..count {
        let mappers = e.mem.u32(base + 0x2a4);
        let skeleton = e.mem.u32(mappers + 0xc);
        let bone = e.mem.u32(skeleton + 0x18) + 8 * index;
        let items = e.mem.u32(records + 4);
        let record = e.mem.u32(items + 4 * index);
        let name = e.mem.u32(record);
        let text = typed_call!(
            super::FAMILY,
            0x00cb_1410,
            super::entity_simulation::hk_string_str_dup(e, name)
        );
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cb_0c10,
            crate::havok::operations::hk_string_ptr_operator_assign(
                e,
                crate::word_as(bone),
                crate::word_as(text)
            )
        );
        let mappers = e.mem.u32(base + 0x2a4);
        let skeleton = e.mem.u32(mappers + 0xc);
        let bones = e.mem.u32(skeleton + 0x18);
        e.mem.set_u8(bones + 8 * index + 4, 1);
        let mappers = e.mem.u32(base + 0x2a4);
        let skeleton = e.mem.u32(mappers + 0xc);
        let poses = e.mem.u32(skeleton + 0x24);
        let items = e.mem.u32(records + 4);
        let record = e.mem.u32(items + 4 * index);
        let pose = poses + 0x30 * index;
        copy_vec(e, record + 0x10, pose);
        copy_vec(e, record + 0x20, pose + 0x10);
        copy_vec(e, record + 0x30, pose + 0x20);
        let mappers = e.mem.u32(base + 0x2a4);
        let items = e.mem.u32(records + 4);
        let record = e.mem.u32(items + 4 * index);
        let skeleton = e.mem.u32(mappers + 0xc);
        let parents = e.mem.u32(skeleton + 0xc);
        let parent = e.mem.u16(record + 0x40);
        e.mem.set_u16(parents + 2 * index, parent);
    }
}

fn collision_name(e: &mut Engine, object: u32) -> u32 {
    if object != 0 {
        let inner = e.mem.u32(object + 8);
        e.mem.u32(inner + 8)
    } else {
        e.mem.u32(DEFAULT_NAME)
    }
}

fn compose_or_copy(
    e: &mut Engine,
    pose: u32,
    parent: u16,
    constants: &PoseConstants,
    local: u32,
    offset: u32,
) {
    if parent == 0xffff {
        let output = e.mem.u32(pose + 4).wrapping_add(offset);
        for lane_offset in [0, 0x10, 0x20] {
            copy_vec(
                e,
                local.wrapping_add(offset).wrapping_add(lane_offset),
                output.wrapping_add(lane_offset),
            );
        }
    } else {
        compose_with_parent(e, pose, parent, constants, local, offset);
    }
}

fn compose_with_parent(
    e: &mut Engine,
    pose: u32,
    parent: u16,
    constants: &PoseConstants,
    local: u32,
    offset: u32,
) {
    let flags = e.mem.u32(pose + 0x1c);
    let parent_index = i32::from(parent as i16) as u32;
    let transform = if e.mem.u8(flags.wrapping_add(parent_index.wrapping_mul(4))) & 2 == 0 {
        local.wrapping_add(parent_index.wrapping_mul(0x30))
    } else {
        engine_core::typed_call!(crate::havok::FAMILY, 0x00cd_a180, crate::havok::animation_tracks::hka_pose_calculate_bone_model_space(e, crate::word_as(pose), crate::word_as(parent_index)); registers pose, parent_index)
            .u32()
    };
    let translation = load4(e, transform);
    let rotation = load4(e, transform + 0x10);
    let parent_scale = load4(e, transform + 0x20);
    let doubled = rotate_lanes(translation, rotation, constants.half, false);
    let negated = xorps(doubled, constants.sign);
    let rotation = load4(e, transform + 0x10);
    let conjugate = xorps(rotation, constants.sign_xyz);
    let output = e.mem.u32(pose + 4) + offset;
    let inverse = reciprocal_scale(parent_scale, constants.ones, constants.mask_xyz);
    let local_translation = load4(e, local + offset);
    let result = rotate_lanes(local_translation, conjugate, constants.half, true);
    store4(e, output, add4(result, negated));
    e.with_stack(0x10, |e, quaternion| {
        let quaternion = quaternion.addr();
        store4(e, quaternion, conjugate);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c6_6320,
            crate::havok::maths::quaternion_set_mul(
                e,
                crate::word_as(output + 0x10),
                crate::word_as(quaternion),
                crate::word_as(local + offset + 0x10)
            )
        );
    });
    let local_scale = load4(e, local + offset + 0x20);
    store4(e, output + 0x20, mul4(local_scale, inverse));
}

fn do_foot_ik_foot(
    e: &mut Engine,
    base: u32,
    input: u32,
    record: u32,
    counter: u32,
    constants: &PoseConstants,
) {
    let records = e.mem.u32(base + 0x22c);
    let object = e.mem.u32(records.wrapping_add(record));
    let kept = load4(e, object + 0x30);
    let weight = x87_quiet_bits(e.mem.u32(base + 0x244));
    e.mem.set_u32(object + 0x80, weight);
    if e.mem.u8(base + 0x241) == 0 {
        let records = e.mem.u32(base + 0x22c);
        let object = e.mem.u32(records.wrapping_add(record));
        store4(e, object + 0x30, [0.0; 4]);
    }
    let records = e.mem.u32(base + 0x22c);
    let object = e.mem.u32(records.wrapping_add(record));
    let bone = i32::from(e.mem.i16(object + 0x18)) as u32;
    let pose = e.mem.u32(base + 0x88);
    let output = synced_bone_output(e, pose, bone, constants);
    let mut current = load_transform(e, output);
    let records = e.mem.u32(base + 0x22c);
    let object = e.mem.u32(records.wrapping_add(record));
    let again = i32::from(e.mem.i16(object + 0x18)) as u32;
    let pose = e.mem.u32(base + 0x88);
    let flags = e.mem.u32(pose + 0x1c);
    let source = if e.mem.u8(flags.wrapping_add(again.wrapping_mul(4))) & 2 == 0 {
        again
            .wrapping_mul(0x30)
            .wrapping_add(e.mem.u32(pose + 0x10))
    } else {
        engine_core::typed_call!(crate::havok::FAMILY, 0x00cd_a180, crate::havok::animation_tracks::hka_pose_calculate_bone_model_space(e, crate::word_as(pose), crate::word_as(again)); registers pose, again)
            .u32()
    };
    for lane_offset in [0, 0x10, 0x20] {
        copy_vec(e, source + lane_offset, input + lane_offset);
    }
    e.mem.set_u16(base + 0x23a, word_as(counter));
    e.mem.set_u16(base + 0x238, 0);
    let started = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00aa_12f0,
        crate::dispatch::unplaced_b_g2::ni_get_current_time_in_sec(e)
    );
    let result = e.with_stack(8, |e, output| {
        let output = output.addr();
        let pose = e.mem.u32(base + 0x88);
        let records = e.mem.u32(base + 0x22c);
        let solver = e.mem.u32(records.wrapping_add(record));
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cd_8d90,
            crate::havok::runtime_helpers::foot_placement::place(
                e,
                crate::word_as(solver),
                crate::word_as(input),
                crate::word_as(output),
                crate::word_as(pose)
            )
        );
        e.mem.u32(output)
    });
    let finished = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00aa_12f0,
        crate::dispatch::unplaced_b_g2::ni_get_current_time_in_sec(e)
    );
    let records = e.mem.u32(base + 0x22c);
    e.mem.set_u32(
        records.wrapping_add(record).wrapping_add(4),
        x87_quiet_bits(result),
    );
    let total = e.mem.f32(FOOT_TIME_TOTAL);
    let scale = e.mem.f64(FOOT_TIME_SCALE);
    let elapsed = ((x87_step(f64::from(finished)) - f64::from(started)) * scale).value();
    e.mem.set_f32(
        FOOT_TIME_TOTAL,
        (x87_step(elapsed) + f64::from(total)).single(),
    );
    let pose = e.mem.u32(base + 0x88);
    let output = synced_bone_output(e, pose, bone, constants);
    let mut solved = load_transform(e, output);
    if e.mem.u8(base + 0x240) != 0 {
        let records = e.mem.u32(base + 0x22c);
        let stored = records.wrapping_add(record).wrapping_add(0x90);
        if e.mem.u8(base + 0x242) != 0 {
            store_transform(e, stored, &solved);
        }
        let constraint = e.mem.u16(stored + 0x30);
        if constraint != 0xffff {
            let owner = e.mem.u32(base + 0x48);
            let table = e.mem.u32(owner + 0x20);
            let slot = e
                .mem
                .u32(table.wrapping_add((i32::from(constraint as i16) as u32).wrapping_mul(4)))
                .wrapping_sub(1);
            let entry = if (slot as i32) < 0 {
                0
            } else {
                let array = e.mem.u32(owner + 0x14);
                e.mem.u32(array.wrapping_add(slot.wrapping_mul(4)))
            };
            let mut data = e.mem.u32(entry + 0xc);
            if e.vcall(data, DATA_KIND_SLOT, &args![]).u32() == 0xd {
                data = engine_core::typed_call!(
                    crate::havok::FAMILY,
                    0x00cd_f6c0,
                    crate::havok::fields::hkp_malleable_constraint_data_get_wrapped_constraint_data(
                        e,
                        crate::word_as(data)
                    )
                )
                .addr();
            }
            if e.vcall(data, DATA_KIND_SLOT, &args![]).u32() == 2 {
                let axis = load4(e, data + ((u32::from(e.mem.u8(data + 0xc3)) + 2) << 4));
                let limited = e.with_stack(0x50, |e, frame| {
                    let frame = frame.addr();
                    store4(e, frame, solved[1]);
                    store4(e, frame + 0x10, axis);
                    engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_2ca0, crate::havok::world_utilities::hkquaternion_query::hk_quaternion_decompose_rest_axis(e,crate::word_as(frame),crate::word_as(frame + 0x10),crate::word_as(frame + 0x20),crate::word_as(frame + 0x40)));
                    let angle = x87_quiet_bits(e.mem.u32(frame + 0x40));
                    engine_core::typed_call!(
                        crate::havok::FAMILY,
                        0x00cb_2450,
                        crate::havok::world::set_axis_angle(
                            e,
                            crate::word_as(frame),
                            crate::word_as(frame + 0x10),
                            crate::word_as(angle)
                        )
                    );
                    load4(e, frame)
                });
                solved[1] = limited;
            }
        }
        let records = e.mem.u32(base + 0x22c);
        let stored = records.wrapping_add(record).wrapping_add(0x90);
        let blend = e.mem.f32(BLEND_FACTOR);
        let ones = load4(e, ONE_VECTOR);
        let splat = [blend; 4];
        let remaining = sub4(ones, splat);
        let old = load_transform(e, stored);
        let third = add4(mul4(remaining, solved[2]), mul4(old[2], splat));
        let first = add4(mul4(remaining, solved[0]), mul4(splat, old[0]));
        let products = mul4(solved[1], old[1]);
        let pairs = add4(shufps(products, products, 0x4e), products);
        let dot = add4(shufps(pairs, pairs, 0xb1), pairs)[0];
        let complement = to_float(1.0 - f64::from(x87_quiet(blend)));
        let chosen = if dot < 0.0 {
            let base_vector = load4(e, NEGATIVE_BLEND_BASE);
            x87_quiet(base_vector[0] - blend)
        } else {
            x87_quiet(blend)
        };
        let mixed = add4(mul4([complement; 4], solved[1]), mul4([chosen; 4], old[1]));
        let rotation = e.with_stack(0x10, |e, vector| {
            let vector = vector.addr();
            store4(e, vector, mixed);
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x0056_11c0,
                crate::havok::maths::normalize(e, crate::word_as(vector))
            );
            load4(e, vector)
        });
        current = [first, rotation, third];
        let records = e.mem.u32(base + 0x22c);
        store_transform(e, records.wrapping_add(record).wrapping_add(0x90), &current);
    }
    let pose = e.mem.u32(base + 0x88);
    flag_descendants(e, pose, bone, constants);
    let output = e.mem.u32(pose + 4).wrapping_add(bone.wrapping_mul(0x30));
    store_transform(e, output, &current);
    let flags = e.mem.u32(pose + 0x1c);
    e.mem.set_u32(flags.wrapping_add(bone.wrapping_mul(4)), 2);
    e.mem.set_u8(pose + 0x28, 0);
    let records = e.mem.u32(base + 0x22c);
    let object = e.mem.u32(records.wrapping_add(record));
    store4(e, object + 0x30, kept);
}

fn dot_xyz(product: Lanes) -> f32 {
    product[2] + (product[1] + product[0])
}

fn drive_rigid_bodies(e: &mut Engine, this: Ptr, list: u32, count: i32, first: u32, second: u32) {
    let base = this.addr();
    if e.mem.u8(base + 0x50) != 0 {
        let controller = e.mem.u32(base + 0x4c);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cd_b3e0,
            crate::havok::lifecycle::hka_ragdoll_rigid_body_controller_reinitialize(
                e,
                crate::word_as(controller)
            )
        );
        e.mem.set_u8(base + 0x50, 0);
    }
    let strength_bits = x87_quiet_bits(e.mem.u32(DRIVE_STRENGTH));
    let drives = 0.0 < f32::from_bits(strength_bits);
    if !drives {
        return;
    }
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let allocator = e.mem.u32(router + 0x10);
    let (scratch, flags) = if count == 0 {
        (0, 0x8000_0000)
    } else {
        let (scratch, size) = e.with_stack(4, |e, size_ptr| {
            let size = size_ptr.addr();
            e.mem.set_i32(size, count.wrapping_mul(4));
            let block = e.vcall(allocator, 0xc, &args![size]).u32();
            (block, e.mem.i32(size))
        });
        let capacity = size.wrapping_add((size >> 31) & 3) >> 2;
        (
            scratch,
            if capacity == 0 {
                0x8000_0000
            } else {
                capacity as u32
            },
        )
    };
    let controller = e.mem.u32(base + 0x4c);
    engine_core::typed_call!(crate::havok::FAMILY, 0x00cd_b7c0, crate::havok::animation_and_ragdoll::hkaragdollrigidbodycontroller_object::hka_ragdoll_rigid_body_controller_drive_to_pose(e,crate::word_as(controller),crate::word_as(strength_bits),crate::word_as(first),crate::word_as(base + 0x10),crate::word_as(scratch)));
    let mut exceeded = false;
    let mut index = 0u32;
    let bodies_object = e.mem.u32(list + 0x2c);
    if e.mem.i32(bodies_object + 0x1c) > 0 {
        loop {
            if exceeded {
                break;
            }
            let table = e.mem.u32(list + 0x20);
            let slot = e.mem.i32(table.wrapping_add(index.wrapping_mul(4)));
            if slot >= 0 {
                let bodies = e.mem.u32(list + 8);
                let body = e
                    .mem
                    .u32(bodies.wrapping_add((slot as u32).wrapping_mul(4)));
                if body != 0 {
                    let [x, y, z, _] = load4(e, body + 0x1b0);
                    let (x2, y2, z2) = (x * x, y * y, z * z);
                    let kind = u32::from(e.mem.u8(body + 0x19c));
                    let limit = x87_quiet(e.mem.f32(LIMIT_TABLE + 4 * kind));
                    let limit_squared = to_float(f64::from(limit) * f64::from(limit));
                    let sum = z2 + (y2 + x2);
                    exceeded = limit_squared < sum;
                }
            }
            index += 1;
            let bodies_object = e.mem.u32(list + 0x2c);
            if index as i32 >= e.mem.i32(bodies_object + 0x1c) {
                break;
            }
        }
    }
    if exceeded {
        engine_core::typed_call!(crate::havok::FAMILY, 0x00ce_1ad0, crate::havok::animation_and_ragdoll::hkaragdollinstance_vector::placing_the_bodies_sets_their_transform_and_stops_the_ones_that_move(e,crate::word_as(list),crate::word_as(second),crate::word_as(base + 0x10)));
        e.mem.set_u8(base + 0x50, 1);
    }
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let allocator = e.mem.u32(router + 0x10);
    if flags & 0x8000_0000 == 0 {
        e.vcall(allocator, 0x10, &args![scratch, (flags & 0x3fff_ffff) * 4]);
    }
}

fn fild_unsigned(e: &Engine, value: u32) -> f64 {
    let signed = value as i32;
    let mut result = f64::from(signed);
    if signed < 0 {
        result += f64::from(e.global::<f32>(0x0109_9378));
    }
    result
}

pub(super) fn find_object_by_name(e: &mut Engine, world: u32, name: u32) -> u32 {
    let copy = if name == 0 {
        e.mem.u32(NULL_STRING)
    } else {
        e.call(STRING_COPY, &args![name]).u32()
    };
    e.with_stack(4, |e, local| {
        let local = local.addr();
        e.mem.set_u32(local, copy);
        let found = engine_core::typed_call!(
            crate::geometry::FAMILY,
            0x00c4_b470,
            crate::geometry::utilities::lookup_handle(
                e,
                crate::word_as(world),
                crate::word_as(local),
                crate::word_as(1u32)
            );
            words world, local, 1u32
        )
        .addr();
        let held = e.mem.u32(local);
        if held != e.mem.u32(NULL_STRING) {
            e.call(INTERLOCKED_DECREMENT, &args![held.wrapping_sub(8)]);
        }
        found
    })
}

pub(super) fn first_child(e: &mut Engine, node: u32) -> u32 {
    let group = e.vcall(node, 0xc, &args![]).u32();
    if group != 0 && e.mem.u16(node + 0xa6) != 0 {
        let children = e.mem.u32(node + 0xa0);
        e.mem.u32(children)
    } else {
        0
    }
}

fn flag_descendants(e: &mut Engine, pose: u32, bone: u32, constants: &PoseConstants) {
    let skeleton = e.mem.u32(pose);
    let count = e.mem.i32(skeleton + 0x1c);
    let flags = e.mem.u32(pose + 0x1c);
    let at = flags.wrapping_add(bone.wrapping_mul(4));
    let word = e.mem.u32(at) | 4;
    e.mem.set_u32(at, word);
    let first = bone.wrapping_add(1);
    if (first as i32) < count {
        let mut current = first;
        let mut offset = first.wrapping_mul(0x30);
        loop {
            let skeleton = e.mem.u32(pose);
            let parents = e.mem.u32(skeleton + 0xc);
            let parent = e.mem.u16(parents.wrapping_add(current.wrapping_mul(2)));
            let flags = e.mem.u32(pose + 0x1c);
            let parent_index = i32::from(parent as i16) as u32;
            if parent != 0xffff
                && e.mem.u8(flags.wrapping_add(parent_index.wrapping_mul(4))) & 4 != 0
            {
                if e.mem.u8(flags.wrapping_add(current.wrapping_mul(4))) & 1 != 0 {
                    let local = e.mem.u32(pose + 0x10);
                    compose_or_copy(e, pose, parent, constants, local, offset);
                    let flags = e.mem.u32(pose + 0x1c);
                    let at = flags.wrapping_add(current.wrapping_mul(4));
                    let word = e.mem.u32(at) & 0xffff_fffe;
                    e.mem.set_u32(at, word);
                }
                let flags = e.mem.u32(pose + 0x1c);
                let at = flags.wrapping_add(current.wrapping_mul(4));
                let word = e.mem.u32(at) | 4;
                e.mem.set_u32(at, word);
                e.mem.set_u8(pose + 0x28, 0);
            }
            offset = offset.wrapping_add(0x30);
            current = current.wrapping_add(1);
            if (current as i32) >= count {
                break;
            }
        }
    }
    let mut later = first;
    while (later as i32) < count {
        let flags = e.mem.u32(pose + 0x1c);
        let at = flags.wrapping_add(later.wrapping_mul(4));
        let word = e.mem.u32(at);
        if word & 4 != 0 {
            e.mem.set_u32(at, (word & 0xffff_fffb) | 2);
        }
        later = later.wrapping_add(1);
    }
}

fn free_havok_array(e: &mut Engine, allocator: u32, array: u32, element: u32) {
    let flags = e.mem.u32(array + 8);
    e.mem.set_u32(array + 4, 0);
    if flags & 0x8000_0000 == 0 {
        let data = e.mem.u32(array);
        let bytes = (flags & 0x3fff_ffff).wrapping_mul(element);
        e.vcall(allocator, 0x10, &args![data, bytes]);
    }
    e.mem.set_u32(array, 0);
    e.mem.set_u32(array + 8, 0x8000_0000);
}

fn grow_array(e: &mut Engine, array: u32, wanted: u32, element_size: u32) {
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let allocator = e.mem.u32(router + 0x10);
    let mut capacity = e.mem.u32(array + 8) & 0x3fff_ffff;
    if (capacity as i32) < (wanted as i32) {
        capacity = capacity.wrapping_add(capacity);
        if (wanted as i32) >= (capacity as i32) {
            capacity = wanted;
        }
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c9_08c0,
            crate::havok::world::reserve(
                e,
                crate::word_as(allocator),
                crate::word_as(array),
                crate::word_as(capacity),
                crate::word_as(element_size)
            )
        );
    }
}

pub(in crate::havok) fn hk_body(e: &Engine, this: Ptr<BhkRigidBody>) -> u32 {
    if this.is_null() {
        0
    } else {
        e.get(this, BhkRigidBody::phkObject).addr()
    }
}

fn is_kind_of(e: &mut Engine, object: u32, rtti: u32) -> bool {
    let mut node = e.vcall(object, VSLOT_GET_RTTI, &args![]).u32();
    while node != 0 {
        if node == rtti {
            return true;
        }
        node = e.mem.u32(node + 4);
    }
    false
}

fn item_kind(e: &mut Engine, item: u32) -> (bool, bool) {
    if is_kind_of(e, item, CONSTRAINT_RTTI) {
        (true, false)
    } else {
        (false, is_kind_of(e, item, ACTION_RTTI))
    }
}

pub(in crate::havok) fn load_pose_constants(e: &Engine) -> PoseConstants {
    PoseConstants {
        half: load4(e, NEG_HALF_LANES),
        ones: load4(e, ONE_LANES),
        sign: load4(e, SIGN_LANES),
        sign_xyz: load4(e, SIGN_XYZ_LANES),
        mask_xyz: load4(e, MASK_XYZ_LANES),
    }
}

fn load_transform(e: &Engine, address: u32) -> [Lanes; 3] {
    [
        load4(e, address),
        load4(e, address + 0x10),
        load4(e, address + 0x20),
    ]
}

pub(in crate::havok) fn lock(e: &mut Engine, this: Ptr<BhkRigidBody>) {
    engine_core::typed_call!(crate::crt::FAMILY, 0x00a2_9680, crate::crt::ni_alloc::empty(e); words this);
}

fn look_at_update(e: &mut Engine, base: u32, index: u32, transform: u32, frame: u32) -> bool {
    let entry = index.wrapping_mul(0x50).wrapping_add(base);
    let block = index
        .wrapping_mul(5)
        .wrapping_add(0xf)
        .wrapping_shl(4)
        .wrapping_add(base);
    let (target, input, kept, copy) = (frame, frame + 0x10, frame + 0x50, frame + 0x80);
    let (solved_byte, check_byte) = (frame + 0xb0, frame + 0xb4);
    let constants = load_pose_constants(e);

    let angle = x87_store32(x87_load32(e.mem.u32(entry + 0xf8)));
    e.mem.set_u32(input + 0x30, angle);
    store4(e, input + 0x10, [0.0; 4]);
    copy_vec(e, entry + 0x100, input);
    let pose = e.mem.u32(block);
    let parent = i32::from(e.mem.u16(entry + 0xf6) as i16) as u32;
    let parent_model = pose_bone_model_transform(e, pose, parent);

    let rotated = rotate_lanes(
        load4(e, entry + 0x110),
        load4(e, parent_model + 0x10),
        constants.half,
        true,
    );
    let reference_direction = refined_normal(e, rotated);
    store4(e, input + 0x20, reference_direction);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c7_f840,
        crate::havok::strings_and_transforms::hkvector4_conversion::undoes_the_transform_of(
            e,
            crate::word_as(target),
            crate::word_as(transform),
            crate::word_as(base + 0xd0)
        )
    );
    if e.mem.u8(base + 0x190) != 0 && index == 1 {
        let object = e.mem.u32(base + 0xf0);
        let vector = engine_core::typed_call!(crate::havok::FAMILY, 0x00cd_a8e0, crate::havok::animation_tracks::hka_pose_access_bone_local_space(e, crate::word_as(object), crate::word_as(1u32)); registers object, 1u32).u32();
        let p = load4(e, vector);
        let d = load4(e, base + 0x150);
        let cross = sub4(
            mul4(shufps(p, p, 0xd2), shufps(d, d, 0xc9)),
            mul4(shufps(p, p, 0xc9), shufps(d, d, 0xd2)),
        );
        let side = refined_normal(e, cross);
        let second = sub4(
            mul4(shufps(side, side, 0xc9), shufps(d, d, 0xd2)),
            mul4(shufps(side, side, 0xd2), shufps(d, d, 0xc9)),
        );
        let unit = refined_normal(e, second);
        let squares = mul4(unit, unit);
        let object = e.mem.u32(base + 0xf0);
        let vector = engine_core::typed_call!(crate::havok::FAMILY, 0x00cd_a8e0, crate::havok::animation_tracks::hka_pose_access_bone_local_space(e, crate::word_as(object), crate::word_as(1u32)); registers object, 1u32).u32();
        let p = load4(e, vector);
        let along = dot_xyz(mul4(unit, p));
        let reach = along / dot_xyz(squares).sqrt();
        let other_pose = e.mem.u32(base + 0x140);
        let other_bone = i32::from(e.mem.u16(base + 0x144) as i16) as u32;
        let other = pose_bone_model_transform(e, other_pose, other_bone);
        let anchor = load4(e, other);
        let point = load4(e, target);
        let difference = sub4(point, anchor);
        let distance = dot_xyz(mul4(difference, difference)).sqrt();
        if reach > distance {
            let direction = refined_normal(e, difference);
            let moved = add4(mul4(direction, [reach; 4]), point);
            store4(e, target, moved);
        }
        let object = e.mem.u32(base + 0xf0);
        let vector = engine_core::typed_call!(crate::havok::FAMILY, 0x00cd_a8e0, crate::havok::animation_tracks::hka_pose_access_bone_local_space(e, crate::word_as(object), crate::word_as(1u32)); registers object, 1u32).u32();
        copy_vec(e, vector, input + 0x10);
    }
    let pose = e.mem.u32(block);
    let bone = i32::from(e.mem.u16(entry + 0xf4) as i16) as u32;
    let output = synced_bone_output(e, pose, bone, &constants);
    let reference = load4(e, LOOK_AT_REFERENCE);
    let current = load4(e, entry + 0x120);
    let difference = andps(sub4(current, reference), load4(e, QUATERNION_ABS_MASK));
    let tolerance = e.mem.f32(QUATERNION_TOLERANCE);
    for offset in [0, 0x10, 0x20] {
        copy_vec(e, output + offset, kept + offset);
    }
    if (0..3).all(|lane| difference[lane] <= tolerance) {
        copy_vec(e, output + 0x10, entry + 0x120);
    }
    let pose = e.mem.u32(block);
    let bone = i32::from(e.mem.u16(entry + 0xf4) as i16) as u32;
    let bone_info = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cd_ad80,
        crate::havok::animation_tracks::synchronize_local_pose(
            e,
            crate::word_as(pose),
            crate::word_as(bone),
            crate::word_as(1u32)
        )
    ))
    .u32();
    let answer = engine_core::typed_call!(crate::havok::FAMILY, 0x00ce_0290, crate::havok::animation_and_bounds::hkalookatiksolver_look_at::hka_look_at_ik_solver_solve(e,crate::word_as(solved_byte),crate::word_as(input),crate::word_as(target),crate::word_as(1.0f32.to_bits()),crate::word_as(bone_info),crate::word_as(0u32)); registers solved_byte,
                input,
                target,
                1.0f32.to_bits(),
                bone_info,
                0u32)
        .u32();
    let solved = e.mem.u8(answer) != 0;
    let pose = e.mem.u32(block);
    let bone = i32::from(e.mem.u16(entry + 0xf4) as i16) as u32;
    let output = synced_bone_output(e, pose, bone, &constants);
    for offset in [0, 0x10, 0x20] {
        copy_vec(e, output + offset, copy + offset);
    }
    let angle = if e.mem.u8(entry + 0x130) == 0 {
        0.0f32
    } else {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c7_55e0,
            crate::havok::ragdoll_motion::update_quaternion_target(
                e,
                crate::word_as(base),
                crate::word_as(index),
                crate::word_as(copy + 0x10)
            )
        )
    };
    let pose = e.mem.u32(block);
    let bone = i32::from(e.mem.u16(entry + 0xf4) as i16) as u32;
    let model = pose_bone_model_transform(e, pose, bone);
    let ok = engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_24c0, crate::havok::world_utilities::hkquaternion_vector::accepts_unit_quaternions_only(e,crate::word_as(model + 0x10),crate::word_as(check_byte)); registers model + 0x10, check_byte)
        .u32();
    if e.mem.u8(ok) == 0 {
        let pose = e.mem.u32(block);
        flag_descendants(e, pose, bone, &constants);
        let output = e.mem.u32(pose + 4).wrapping_add(bone.wrapping_mul(0x30));
        for offset in [0, 0x10, 0x20] {
            copy_vec(e, kept + offset, output + offset);
        }
        let flags = e.mem.u32(pose + 0x1c);
        e.mem.set_u32(flags.wrapping_add(bone.wrapping_mul(4)), 2);
        e.mem.set_u8(pose + 0x28, 0);
    }
    e.mem.set_u8(entry + 0x130, 1);
    if e.mem.u8(base + 0xb2) != 0 {
        let radians: f64 = e.global(DEGREES_TO_RADIANS);
        let limit = x87_mul(x87_load32(e.mem.u32(LOOK_AT_ANGLE_LIMIT)), radians);

        if limit > x87_load32(angle.to_bits()) {
            copy_vec(e, UNIT_QUATERNION, entry + 0x120);
            if index == 0 || e.mem.u8(base + 0x190) == 0 {
                e.mem.set_u8(base + 0xb2, 0);
                e.mem.set_u8(base + 0xb3, 0);
            } else {
                let count = e.mem.u32(base + 0x194);
                e.mem
                    .set_u8(count.wrapping_mul(0x50).wrapping_add(base) + 0x131, 0);
                e.mem.set_u32(base + 0x194, count.wrapping_sub(1));
            }
        }
    }
    !solved
}

fn motor_constraint(e: &mut Engine, controller: u32, index: u32) -> (u32, u32) {
    let table = e.mem.u32(controller + 0x20);
    let slot = e
        .mem
        .i32(table.wrapping_add(index.wrapping_mul(4)))
        .wrapping_sub(1);
    if slot < 0 {
        return (0, 0);
    }
    let array = e.mem.u32(controller + 0x14);
    let entry = e.mem.u32(array.wrapping_add((slot as u32).wrapping_mul(4)));
    if entry == 0 {
        return (0, 0);
    }
    let mut data = e.mem.u32(entry + 0xc);
    if e.vcall(data, DATA_KIND_SLOT, &args![]).u32() == 0xd {
        data = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cd_f6c0,
            crate::havok::fields::hkp_malleable_constraint_data_get_wrapped_constraint_data(
                e,
                crate::word_as(data)
            )
        )
        .addr();
    }
    (entry, data)
}

pub(in crate::havok) fn multiply(a: Lanes, b: Lanes) -> Lanes {
    [a[0] * b[0], a[1] * b[1], a[2] * b[2], a[3] * b[3]]
}

fn pose_bone_model_transform(e: &mut Engine, pose: u32, bone: u32) -> u32 {
    let flags = e.mem.u32(pose + 0x1c);
    if e.mem.u8(flags.wrapping_add(bone.wrapping_mul(4))) & 2 == 0 {
        let transforms = e.mem.u32(pose + 0x10);
        bone.wrapping_mul(0x30).wrapping_add(transforms)
    } else {
        engine_core::typed_call!(crate::havok::FAMILY, 0x00cd_a180, crate::havok::animation_tracks::hka_pose_calculate_bone_model_space(e, crate::word_as(pose), crate::word_as(bone)); registers pose, bone).u32()
    }
}

fn prepare_line_object(e: &mut Engine, object: u32) {
    let flags = e.mem.u32(object + 0x30);
    e.mem.set_u32(object + 0x30, flags | 0x800);
    if e.mem.u32(object + 0x20) == 0 {
        let block = e
            .call(MEMORY_ALLOCATE, &args![MEMORY_MANAGER, 0x10u32])
            .u32();
        e.vcall(object, 0x78, &args![block]);
        let data = e.mem.u32(object + 0x20);
        let first = e.mem.u32(LINE_BASE_COLOR);
        e.mem.set_u32(data, first);
        let second = e.mem.u32(LINE_BASE_COLOR + 4);
        e.mem.set_u32(data + 4, second);
        let third = e.mem.u32(LINE_BASE_COLOR + 8);
        e.mem.set_u32(data + 0xc, 0);
        e.mem.set_u32(data + 8, third);
    }
    let data = e.mem.u32(object + 0x20);
    e.mem.set_f32(data + 0xc, 1.0);
}

fn property_record(e: &mut Engine, body: u32) -> u32 {
    let property = e.with_stack(8, |e, out| {
        let result = e
            .call(WORLD_OBJECT_GET_PROPERTY, &args![out, body, PROPERTY_KEY])
            .u32();
        e.mem.u32(result)
    });
    if property == 0 {
        0
    } else {
        e.vcall(property, 0x3c, &args![]).u32()
    }
}

pub(in crate::havok) fn push_viewer_string(e: &mut Engine, strings: u32, text: u32) {
    let size = u32::from(e.mem.u16(strings + 0xa));
    if size >= u32::from(e.mem.u16(strings + 8)) {
        let step = u32::from(e.mem.u16(strings + 0xe));
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0096_ad30,
            crate::ai::run_0096ad00::fn_0096ad30(
                e,
                crate::word_as(strings),
                crate::word_as(step + size)
            )
        );
    }
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), text);
        engine_core::typed_call!(
            crate::process::FAMILY,
            0x0096_ae90,
            crate::process::array::set_element(
                e,
                crate::word_as(strings),
                crate::word_as(size),
                crate::word_as(slot)
            )
        );
    });
}

fn rcpps(a: Lanes) -> Lanes {
    a.map(engine_core::estimate::rcp)
}

fn reciprocal_scale(scale: Lanes, ones: Lanes, mask: Lanes) -> Lanes {
    let unpacked = unpckhps(scale, ones);
    let divisor = shufps(scale, unpacked, 0xc4);
    let estimate = rcpps(divisor);
    let product = mul4(mul4(estimate, divisor), estimate);
    andps(sub4(add4(estimate, estimate), product), mask)
}

fn refined_normal(e: &Engine, vector: Lanes) -> Lanes {
    let sum = dot_xyz(mul4(vector, vector));
    let fill = e.mem.f32(VECTOR_FILL);
    let three = e.mem.f32(ROOT_THREE);
    let half = e.mem.f32(ROOT_HALF);
    let estimate = engine_core::x87::rsqrt_estimate(sum);
    let refined = (half * estimate) * (three - (sum * estimate) * estimate);
    let scale = if sum == fill { 0.0 } else { refined };
    mul4([scale; 4], vector)
}

fn release_havok_array(e: &mut Engine, array: u32, element: u32) {
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let allocator = e.mem.u32(router + 0x10);
    free_havok_array(e, allocator, array, element);
}

fn release_property_array(e: &mut Engine, cinfo: u32) {
    let allocator = memory_allocator(e);
    let capacity = e.mem.u32(cinfo + 0x14);
    e.mem.set_u32(cinfo + 0x10, 0);
    if (capacity as i32) >= 0 {
        let bytes = (capacity & 0x3fff_ffff) * 8;
        let data = e.mem.u32(cinfo + 0xc);
        e.vcall(allocator, 0x10, &args![data, bytes]);
    }
}

pub(in crate::havok) fn release_reference(e: &mut Engine, object: u32) {
    if e.call(INTERLOCKED_DECREMENT, &args![object + 4]).u32() == 0 {
        e.vcall(object, 4, &args![]);
    }
}

fn release_scratch_array(e: &mut Engine, array: u32) {
    let backup = e.mem.u32(array + 0xc);
    if e.mem.u32(array) == backup {
        e.mem.set_u32(array + 4, 0);
    }
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    e.mem.set_u32(router, backup);
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let allocator = e.mem.u32(router + 0x10);
    let capacity = e.mem.u32(array + 8);
    e.mem.set_u32(array + 4, 0);
    if capacity & 0x8000_0000 == 0 {
        let data = e.mem.u32(array);
        e.vcall(
            allocator,
            0x10,
            &args![data, (capacity & 0x3fff_ffff).wrapping_mul(4)],
        );
    }
    e.mem.set_u32(array, 0);
    e.mem.set_u32(array + 8, 0x8000_0000);
}

fn root_bone_transform(e: &mut Engine, pose: u32) -> u32 {
    let flags = e.mem.u32(pose + 0x1c);
    if e.mem.u8(flags) & 2 == 0 {
        e.mem.u32(pose + 0x10)
    } else {
        engine_core::typed_call!(crate::havok::FAMILY, 0x00cd_a180, crate::havok::animation_tracks::hka_pose_calculate_bone_model_space(e, crate::word_as(pose), crate::word_as(0u32)); registers pose, 0u32).u32()
    }
}

fn rotate_lanes(vector: Lanes, quaternion: Lanes, half: Lanes, negated_cross: bool) -> Lanes {
    let dot = dot_xyz(mul4(vector, quaternion));
    let forward = mul4(
        shufps(vector, vector, 0xc9),
        shufps(quaternion, quaternion, 0xd2),
    );
    let backward = mul4(
        shufps(vector, vector, 0xd2),
        shufps(quaternion, quaternion, 0xc9),
    );
    let cross = if negated_cross {
        sub4(backward, forward)
    } else {
        sub4(forward, backward)
    };
    let w = shufps(quaternion, quaternion, 0xff);
    let by_w = mul4(cross, w);
    let scaled = mul4(add4(mul4(w, w), half), vector);
    let along = mul4([dot; 4], quaternion);
    let sum = add4(scaled, along);
    let total = add4(by_w, sum);
    add4(total, total)
}

fn set_viewer_string_counted(e: &mut Engine, strings: u32, text: u32) {
    let index = u32::from(e.mem.u16(strings + 0xa));
    if index >= u32::from(e.mem.u16(strings + 8)) {
        let step = u32::from(e.mem.u16(strings + 0xe));
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0096_ad30,
            crate::ai::run_0096ad00::fn_0096ad30(
                e,
                crate::word_as(strings),
                crate::word_as(step + index)
            )
        );
    }
    let size = u32::from(e.mem.u16(strings + 0xa));
    if index >= size {
        e.mem.set_u16(strings + 0xa, word_as(index + 1));
        if text != 0 {
            let count = e.mem.u16(strings + 0xc);
            e.mem.set_u16(strings + 0xc, count.wrapping_add(1));
        }
    } else {
        let slot = e.mem.u32(strings + 4) + 4 * index;
        let old = e.mem.u32(slot);
        let count = e.mem.u16(strings + 0xc);
        if text != 0 {
            if old == 0 {
                e.mem.set_u16(strings + 0xc, count.wrapping_add(1));
            }
        } else if old != 0 {
            e.mem.set_u16(strings + 0xc, count.wrapping_add(0xffff));
        }
    }
    let base = e.mem.u32(strings + 4);
    e.mem.set_u32(base + 4 * index, text);
}

fn splat(value: f32) -> Lanes {
    [value; 4]
}

fn store_scaled_counters(e: &mut Engine, controller: u32, settings: u32) {
    let factor: f64 = e.global(0x0102_90b0);
    let first = e.mem.u32(settings + 0x38);
    let first =
        engine_core::x87::fistp_chop64((x87_step(factor) * fild_unsigned(e, first)).value());
    e.mem.set_u32(controller + 0x29c, low_counter_word(first));
    let second = e.mem.u32(settings + 0x3c);
    let second =
        engine_core::x87::fistp_chop64((x87_step(factor) * fild_unsigned(e, second)).value());
    e.mem.set_u32(controller + 0x298, low_counter_word(second));
}

#[allow(clippy::cast_possible_truncation)] // The exe stores the FISTP result's low word.
fn low_counter_word(value: i64) -> u32 {
    value as u32
}

fn store_transform(e: &mut Engine, address: u32, transform: &[Lanes; 3]) {
    for (index, lanes) in (0u32..).zip(transform) {
        store4(e, address + 0x10 * index, *lanes);
    }
}

fn stream_write_word(e: &mut Engine, out: u32, data: u32) {
    let write = e.mem.u32(out + 0xc);
    let written = e.with_stack(4, |e, four| {
        e.mem.set_u32(four.addr(), 4);
        e.call(write, &args![out, data, 4u32, four, 1u32]).u32()
    });
    let position = e.mem.u32(out + 4);
    e.mem.set_u32(out + 4, position.wrapping_add(written));
}

fn synced_bone_output(e: &mut Engine, pose: u32, bone: u32, constants: &PoseConstants) -> u32 {
    let offset = bone.wrapping_mul(0x30);
    let flags = e.mem.u32(pose + 0x1c);
    if e.mem.u8(flags.wrapping_add(bone.wrapping_mul(4))) & 1 != 0 {
        let skeleton = e.mem.u32(pose);
        let parents = e.mem.u32(skeleton + 0xc);
        let parent = e.mem.u16(parents.wrapping_add(bone.wrapping_mul(2)));
        let local = e.mem.u32(pose + 0x10);
        compose_or_copy(e, pose, parent, constants, local, offset);
        let flags = e.mem.u32(pose + 0x1c);
        let at = flags.wrapping_add(bone.wrapping_mul(4));
        let word = e.mem.u32(at) & 0xffff_fffe;
        e.mem.set_u32(at, word);
    }
    e.mem.u32(pose + 4).wrapping_add(offset)
}

fn take_scratch_array(e: &mut Engine, array: u32) {
    e.mem.set_u32(array, 0);
    e.mem.set_u32(array + 4, 0);
    e.mem.set_u32(array + 8, 0x8000_0000);
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let chunk = e.mem.u32(router);
    e.mem.set_u32(router, chunk.wrapping_add(0x100));
    e.mem.set_u32(array, chunk);
    e.mem.set_u32(array + 8, 0x8000_0040);
    e.mem.set_u32(array + 0xc, chunk);
}

fn target_bone_offset(e: &mut Engine, base: u32) -> Lanes {
    let zero = [0.0f32; 4];
    if e.mem.u8(base + 0x190) == 0 {
        return zero;
    }
    let object = e.mem.u32(base + 0xf0);
    let vector = engine_core::typed_call!(crate::havok::FAMILY, 0x00cd_a8e0, crate::havok::animation_tracks::hka_pose_access_bone_local_space(e, crate::word_as(object), crate::word_as(1u32)); registers object, 1u32).u32();
    add4(zero, load4(e, vector))
}

fn target_bone_transform(e: &mut Engine, base: u32) -> u32 {
    let bone = i32::from(e.mem.u16(base + 0x144) as i16) as u32;
    let pose = e.mem.u32(base + 0x88);
    let flags = e.mem.u32(pose + 0x1c);
    if e.mem.u8(flags.wrapping_add(bone.wrapping_mul(4))) & 2 == 0 {
        let transforms = e.mem.u32(pose + 0x10);
        bone.wrapping_mul(3)
            .wrapping_shl(4)
            .wrapping_add(transforms)
    } else {
        engine_core::typed_call!(crate::havok::FAMILY, 0x00cd_a180, crate::havok::animation_tracks::hka_pose_calculate_bone_model_space(e, crate::word_as(pose), crate::word_as(bone)); registers pose, bone).u32()
    }
}

fn turn_bone_body(e: &mut Engine, this: u32, entry: u32, target: Ptr, turn: u32, axis: u32) -> f32 {
    let current_at = entry.wrapping_add(0x120);
    engine_core::typed_call!(
        crate::animation::FAMILY,
        0x00c7_4ac0,
        crate::animation::bhk_blend::relative_rotation(
            e,
            crate::word_as(turn),
            crate::word_as(target),
            crate::word_as(current_at)
        )
    );
    let mut angle = x87_store32(engine_core::typed_call!(crate::havok::FAMILY, 0x00c7_4c20, crate::havok::maths::quaternion_angle(e, crate::word_as(turn)); registers turn).f64());
    let limit_at = if e.mem.u8(this + 0xb2) == 0 {
        ANGLE_LIMIT_SOFT
    } else {
        ANGLE_LIMIT_HARD
    };
    let limit_degrees = x87_store32(x87_load32(e.mem.u32(limit_at)));
    let radians: f64 = e.global(DEGREES_TO_RADIANS);
    let limit = x87_mul(x87_load32(limit_degrees), radians);
    if x87_load32(angle) > limit {
        angle = x87_store32(limit);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c7_4c90,
            crate::havok::keyframe::quaternion_axis(e, crate::word_as(turn), crate::word_as(axis))
        );
        let normalised = refined_normal(e, load4(e, axis));
        store4(e, axis, normalised);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cb_2450,
            crate::havok::world::set_axis_angle(
                e,
                crate::word_as(turn),
                crate::word_as(axis),
                crate::word_as(angle)
            )
        );
    }
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c6_6320,
        crate::havok::maths::quaternion_set_mul(
            e,
            crate::word_as(axis),
            crate::word_as(turn),
            crate::word_as(current_at)
        )
    );
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x0056_11c0,
        crate::havok::maths::normalize(e, crate::word_as(axis))
    );
    let bone = i32::from(e.mem.u16(entry + 0xf4) as i16) as u32;
    let object = e.mem.u32(entry.wrapping_add(0xf0));
    let transform = engine_core::typed_call!(crate::havok::FAMILY, 0x00cd_a8e0, crate::havok::animation_tracks::hka_pose_access_bone_local_space(e, crate::word_as(object), crate::word_as(bone)); registers object, bone).u32();
    let result = load4(e, axis);
    store4(e, transform + 0x10, result);
    store4(e, current_at, result);
    f32::from_bits(angle)
}

pub(in crate::havok) fn unpckhps(destination: Lanes, source: Lanes) -> Lanes {
    [destination[2], source[2], destination[3], source[3]]
}

fn warn_if_misaligned(
    e: &mut Engine,
    record: u32,
    first: u32,
    second: u32,
    found: u32,
    line: u32,
) -> bool {
    if e.mem.u8(second + 4) == 0 || found != 0 {
        return false;
    }
    let lanes = load4(e, record + 0x10);
    let squares = mul4(lanes, lanes);
    let length = (squares[2] + (squares[1] + squares[0])).sqrt();
    let threshold = x87_quiet(e.mem.f32(ALIGNMENT_THRESHOLD));
    let above = f64::from(threshold) < f64::from(length);
    if !above {
        return false;
    }
    e.with_stack(0x20c, |e, builder| {
        let builder = builder.addr();
        let buffer = builder + 0xc;
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cb_1600,
            crate::havok::methods::hk_err_stream_construct(
                e,
                crate::word_as(builder),
                crate::word_as(buffer),
                0x200u32
            )
        );
        let step = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cc_01c0,
            crate::havok::operations::hkostream_query_offset(
                e,
                crate::word_as(builder),
                crate::word_as(TEXT_BONES_A)
            )
        )
        .addr();
        let step = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cc_05a0,
            crate::havok::methods::hk_ostream_shl_ov6(
                e,
                crate::word_as(step),
                crate::word_as(first)
            )
        )
        .addr();
        let step = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cc_01c0,
            crate::havok::operations::hkostream_query_offset(
                e,
                crate::word_as(step),
                crate::word_as(TEXT_AND_B)
            )
        )
        .addr();
        let step = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cc_05a0,
            crate::havok::methods::hk_ostream_shl_ov6(
                e,
                crate::word_as(step),
                crate::word_as(second)
            )
        )
        .addr();
        let step = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cc_01c0,
            crate::havok::operations::hkostream_query_offset(
                e,
                crate::word_as(step),
                crate::word_as(TEXT_NOT_ALIGNED)
            )
        )
        .addr();
        let bits = x87_quiet_bits(length.to_bits());
        let step = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cc_0320,
            crate::havok::display_streams::insert_float(
                e,
                crate::word_as(step),
                crate::word_as(bits)
            )
        ))
        .u32();
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cc_01c0,
            crate::havok::operations::hkostream_query_offset(
                e,
                crate::word_as(step),
                crate::word_as(TEXT_CLOSE)
            )
        );
        let logger = e.mem.u32(LOGGER);
        e.vcall(
            logger,
            0xc,
            &args![1u32, 0xbadb_adbau32, buffer, WARNING_FILE, line],
        );
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cc_00e0,
            crate::havok::methods::hk_ostream_destruct(e, crate::word_as(builder))
        );
    });
    true
}

fn within_tolerance_mask(e: &Engine, first: u32, second: u32, tolerance: f32) -> u32 {
    let a = load4(e, first);
    let b = load4(e, second);
    let mut mask = 0;
    for lane in 0..4 {
        let difference = f32::from_bits((a[lane] - b[lane]).to_bits() & 0x7fff_ffff);
        if difference <= tolerance {
            mask |= 1 << lane;
        }
    }
    mask
}

pub(in crate::havok) fn xorps(a: Lanes, mask: Lanes) -> Lanes {
    [0, 1, 2, 3].map(|lane| f32::from_bits(a[lane].to_bits() ^ mask[lane].to_bits()))
}

// Typed from 00c749f0
pub fn move_elements(e: &mut Engine, destination: u32, source: u32, count: u32) {
    if count == 0 {
        return;
    }
    if destination < source {
        for index in 0..count {
            let step = index.wrapping_mul(0x38);
            engine_core::typed_call!(
                crate::crt::FAMILY,
                0x00ec_7230,
                crate::crt::mem::memmove(
                    e,
                    crate::word_as(destination.wrapping_add(step)),
                    crate::word_as(source.wrapping_add(step)),
                    0x38u32
                )
            );
        }
    } else if destination > source {
        let mut index = count.wrapping_sub(1) as i32;
        while index >= 0 {
            let step = (index as u32).wrapping_mul(0x38);
            engine_core::typed_call!(
                crate::crt::FAMILY,
                0x00ec_7230,
                crate::crt::mem::memmove(
                    e,
                    crate::word_as(destination.wrapping_add(step)),
                    crate::word_as(source.wrapping_add(step)),
                    0x38u32
                )
            );
            index -= 1;
        }
    }
}

// Typed from 00c74b70
pub fn multiply_quaternions(e: &mut Engine, out: Ptr, a: Ptr, b: Ptr) {
    let a = load4(e, a.addr());
    let b = load4(e, b.addr());
    let minuend = [b[1] * a[2], b[2] * a[0], b[0] * a[1]];
    let subtrahend = [b[2] * a[1], b[0] * a[2], b[1] * a[0]];
    let products = [b[0] * a[0], b[1] * a[1], b[2] * a[2], b[3] * a[3]];
    let dot = (products[3] + products[1]) + (products[2] + products[0]);
    let mut result = [0.0f32; 4];
    for lane in 0..3 {
        let cross = minuend[lane] - subtrahend[lane];
        result[lane] = (a[3] * b[lane] + cross) - b[3] * a[lane];
    }
    result[3] = dot;
    store4(e, out.addr(), result);
}

// Typed from 00c74dd0
pub fn ni2hk_ov2(e: &mut Engine, destination: Ptr, source: Ptr) -> Ptr {
    let from = source.addr();
    let to = destination.addr();
    e.with_stack(0x10, |e, quaternion| {
        let q = quaternion.addr();
        engine_core::typed_call!(
            crate::collision::FAMILY,
            0x00a6_df40,
            crate::collision::body::quaternion_from_rotation(
                e,
                crate::word_as(quaternion),
                crate::word_as(source)
            )
        );
        copy_quiet(e, q + 4, to + 0x10);
        copy_quiet(e, q + 8, to + 0x14);
        copy_quiet(e, q + 0xc, to + 0x18);
        copy_quiet(e, q, to + 0x1c);
    });
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x0056_11c0,
        crate::havok::maths::normalize(e, crate::word_as(to + 0x10))
    );
    let factor: f32 = e.global(SCALE_FACTOR);
    let scaled = [0x24, 0x28, 0x2c]
        .map(|offset| to_float(f64::from(e.mem.f32(from + offset)) * f64::from(factor)));
    store4(e, to, [scaled[0], scaled[1], scaled[2], 0.0]);
    let fill = e.mem.u32(from + 0x30);
    for offset in [0x20, 0x24, 0x28, 0x2c] {
        e.mem.set_u32(to + offset, fill);
    }
    destination
}

// Typed from 00c74ea0
pub fn align_storage(e: &mut Engine, size: u32) -> u32 {
    let raw = e
        .call(
            MEMORY_ALLOCATE,
            &args![MEMORY_MANAGER, size.wrapping_add(0x10)],
        )
        .u32();
    let shift = 0x10 - (word_as::<u8>(raw) & 0xf);
    let aligned = raw.wrapping_add(u32::from(shift));
    e.mem.set_u8(aligned.wrapping_sub(1), shift);
    aligned
}

// Typed from 00c74fb0
pub fn records_differ(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    let a = this.addr();
    let b = other.addr();
    let count = e.mem.u32(a + 0x48);
    if count != e.mem.u32(b + 0x48) {
        return true;
    }
    if count != 0 {
        let first = e.mem.u32(a + 0x44);
        let second = e.mem.u32(b + 0x44);
        for index in 0..count {
            let offset = index.wrapping_mul(2);
            if e.mem.u16(first.wrapping_add(offset)) != e.mem.u16(second.wrapping_add(offset)) {
                return true;
            }
        }
    }
    if e.mem.u8(a) != e.mem.u8(b) {
        return true;
    }
    let floats_equal = |e: &Engine, offset: u32| e.mem.f32(a + offset) == e.mem.f32(b + offset);
    for offset in (4..=0x30).step_by(4) {
        if !floats_equal(e, offset) {
            return true;
        }
    }
    if e.mem.u32(a + 0x38) != e.mem.u32(b + 0x38) || e.mem.u32(a + 0x3c) != e.mem.u32(b + 0x3c) {
        return true;
    }
    !floats_equal(e, 0x34)
}

// Typed from 00c75180
pub fn get_capsule_bone_shape_info(e: &mut Engine, handle: u32) -> u32 {
    let holder = 'chain: {
        if handle == 0 {
            break 'chain 0;
        }
        let found = engine_core::typed_call!(crate::havok::FAMILY, 0x00c8_02d0, crate::havok::world_queries::bhk_util_functions_find_next_collision_object(e, crate::word_as(handle)); registers handle).u32();
        if found == 0 {
            break 'chain 0;
        }
        let shape = e.mem.u32(found + 0x10);
        if shape == 0 {
            break 'chain 0;
        }
        let object = e.mem.u32(shape + 8);
        if object == 0 {
            break 'chain 0;
        }
        engine_core::typed_call!(crate::crt::FAMILY, 0x00a2_9680, crate::crt::ni_alloc::empty(e); words shape);
        let slot = object.wrapping_add(0x10);
        engine_core::typed_call!(crate::crt::FAMILY, 0x00a2_9680, crate::crt::ni_alloc::empty(e); words shape);
        if slot == 0 {
            break 'chain 0;
        }
        let inner = e.mem.u32(slot);
        if inner == 0 {
            break 'chain 0;
        }
        e.mem.u32(inner + 8)
    };
    if holder == 0 {
        return 0;
    }
    e.with_stack(4, |e, argument| {
        e.mem.set_u32(argument.addr(), handle);
        e.vcall(holder, 0xb4, &args![argument]).u32()
    })
}

// Typed from 00c751f0
pub fn do_grab_ik(e: &mut Engine, this: Ptr, transform: u32) {
    const RATE: u32 = 0x0126_7dfc;
    const RELEASE_BELOW: u32 = 0x0101_3ea4;
    let base = this.addr();
    let mut factor: f32 = e.global(SCALE_FACTOR);
    for index in 0..2u32 {
        let entry = base + 0x1b0 + 0x30 * index;
        let triple = base + 0x210 + 6 * index;
        if e.mem.u8(entry + 0xc) == 0 {
            continue;
        }
        let held = e.mem.u8(entry + 0xd);
        let goal = if held == 0 {
            let target = e.mem.u32(entry);
            let scale = f64::from(factor);
            let [x, y, z] = [0x8c, 0x90, 0x94].map(|offset| f64::from(e.mem.f32(target + offset)));
            let vector = [
                to_float(scale * x),
                to_float(y * scale),
                to_float(z * scale),
                0.0,
            ];
            let towards = [0.0, 1.0, 0.0, 0.0];
            if 0.0 < e.mem.f32(entry + 8) {
                let blend = e.mem.f32(entry + 4);
                let ones = load4(e, ONES_VECTOR);
                for (offset, new) in [(0x10, vector), (0x20, towards)] {
                    let old = load4(e, entry + offset);
                    let mixed = [0, 1, 2, 3]
                        .map(|lane| (ones[lane] - blend) * old[lane] + new[lane] * blend);
                    store4(e, entry + offset, mixed);
                }
            } else {
                store4(e, entry + 0x10, vector);
                store4(e, entry + 0x20, towards);
            }
            1.0f32
        } else {
            0.0f32
        };
        let weight = e.mem.f32(entry + 8);
        let rate: f32 = e.global(RATE);
        let moved = ((x87_step(f64::from(goal)) - f64::from(weight)) * f64::from(rate)
            + f64::from(weight))
        .single();
        e.mem.set_f32(entry + 8, moved);
        let release_below: f32 = e.global(RELEASE_BELOW);
        if moved < release_below && held != 0 {
            e.mem.set_u8(entry + 0xd, 0);
            e.mem.set_f32(entry + 8, 0.0);
            e.mem.set_u8(entry + 0xc, 0);
            continue;
        }
        e.with_stack(0x10, |e, result| {
            engine_core::typed_call!(crate::havok::FAMILY, 0x00c7_f840, crate::havok::strings_and_transforms::hkvector4_conversion::undoes_the_transform_of(e,crate::word_as(result),crate::word_as(transform),crate::word_as(entry + 0x10)));
            e.with_stack(0x90, |e, record| {
                let r = record.addr();
                engine_core::typed_call!(
                    crate::havok::FAMILY,
                    0x00c7_4ed0,
                    crate::havok::ragdoll_controller_ops::bhkragdollcontroller_dispatch::fills_the_record_with_defaults(e, record)
                );
                copy_quiet(e, entry + 8, r + 0x28);
                copy_quiet(e, entry + 8, r + 0x2c);
                let bones = [0, 2, 4].map(|offset| e.mem.u16(triple + offset));
                for (offset, bone) in [0, 2, 4].into_iter().zip(bones) {
                    e.mem.set_u16(r + offset, bone);
                }
                store4(e, r + 0x10, [0.0, 0.0, 1.0, 0.0]);
                copy_vec(e, result.addr(), r + 0x40);
                let skeleton = e.mem.u32(base + 0x88);
                e.with_stack(4, |e, flag| {
                    engine_core::typed_call!(crate::havok::FAMILY, 0x00cd_bae0, crate::havok::spline_and_track_analysis::hkatwojointsiksolver_joint_chain::hka_two_joints_ik_solver_solve(e,crate::word_as(flag),crate::word_as(record),crate::word_as(skeleton)));
                });
            });
        });
        factor = e.global(SCALE_FACTOR);
    }
    if e.mem.u8(base + 0x1bc) == 0 && e.mem.u8(base + 0x1ec) == 0 {
        e.mem.set_u8(base + 0x21e, 0);
    }
}

// Typed from 00c75460
pub fn init_grab_ik(e: &mut Engine, this: Ptr) -> u8 {
    const NAMES: [u32; 6] = [
        0x0102_03c4,
        0x010c_4c50,
        0x010c_4c40,
        0x0102_03a0,
        0x010c_4c30,
        0x010c_4c20,
    ];
    let base = this.addr();
    let mut flag = e.mem.u8(base + 0x42);
    if flag != 0 {
        let owner = e.mem.u32(base + 0x2a4);
        let skeleton = e.mem.u32(owner + 0xc);
        if skeleton != 0 {
            for (index, name) in (0u32..).zip(NAMES) {
                let slot = word_as(engine_core::typed_call!(crate::havok::FAMILY, 0x00cd_d390, crate::havok::animation_tracks::hka_skeleton_utils_find_bone_with_name(e, crate::word_as(skeleton), crate::word_as(name), crate::word_as(0u32)); registers skeleton, name, 0u32).u32());
                e.mem.set_u16(base + 0x210 + 2 * index, slot);
            }
            let missing = |e: &Engine, first: u32| {
                [0, 2, 4]
                    .into_iter()
                    .any(|offset| e.mem.u16(base + first + offset) == 0xffff)
            };
            if missing(e, 0x210) {
                flag = 0;
            }
            if missing(e, 0x216) {
                flag = 0;
            }
        }
    }
    for index in 0..2u32 {
        let entry = base + 0x1b0 + 0x30 * index;
        e.mem.set_u32(entry, 0);
        e.mem.set_f32(entry + 4, 0.0);
        e.mem.set_f32(entry + 8, 0.0);
        e.mem.set_u8(entry + 0xc, 0);
    }
    flag
}

// Typed from 00c75580
pub fn enable_target(e: &mut Engine, this: Ptr, enable: u8) {
    let base = this.addr();
    let flag = if e.mem.u8(base + 0x43) == 0 {
        u8::from(e.mem.u8(base + 0xb1) != 0 && enable != 0)
    } else {
        e.mem.u8(base + 0xb3)
    };
    e.mem.set_u8(base + 0xb3, flag);
    if enable == 0 {
        let identity = load4(e, 0x010c_71b0);
        store4(e, base + 0x120, identity);
        store4(e, base + 0x170, load4(e, 0x010c_71b0));
        e.mem.set_u8(base + 0x180, 1);
        e.mem.set_u8(base + 0x130, 1);
    }
}

// Typed from 00c755e0
pub fn update_quaternion_target(e: &mut Engine, this: Ptr, index: u32, target: Ptr) -> f32 {
    let this = this.addr();
    let entry = this.wrapping_add(index.wrapping_mul(5) << 4);
    let current_at = entry.wrapping_add(0x120);
    let difference = sub4(load4(e, target.addr()), load4(e, current_at));
    let absolute = andps(difference, load4(e, QUATERNION_ABS_MASK));
    let tolerance = e.mem.f32(QUATERNION_TOLERANCE);
    if (0..3).all(|lane| absolute[lane] <= tolerance) {
        return 0.0;
    }

    e.with_stack(0x60, |e, raw| {
        let frame = (raw.addr() + 0xf) & !0xf;
        turn_bone_body(e, this, entry, target, frame + 0x30, frame + 0x20)
    })
}

// Typed from 00c75850
pub fn is_powered_ragdoll(e: &mut Engine, this: Ptr) -> bool {
    let base = this.addr();
    let list = e.mem.u32(base + 0x48);
    if list == 0 {
        return false;
    }
    let count = e.mem.i32(list + 0x18);
    let mut ok = true;
    let mut index = 0;
    while index < count {
        if !ok {
            return false;
        }
        let array = e.mem.u32(list + 0x14);
        let entry = e
            .mem
            .u32(array.wrapping_add((index as u32).wrapping_mul(4)));
        let data = e.mem.u32(entry + 0xc);
        if e.vcall(data, 0x20, &args![]).u32() == 0xd || e.vcall(data, 0x20, &args![]).u32() == 0xc
        {
            ok = false;
        } else {
            match e.vcall(data, 0x20, &args![]).u32() {
                2 => {
                    if e.mem.u32(data + 0xb0) == 0 {
                        ok = false;
                    }
                }
                7 if engine_core::typed_call!(
                    crate::havok::FAMILY,
                    0x00cd_ea20,
                    crate::havok::ragdoll::ragdoll_get_twist_motor(e, Ptr::new(data))
                )
                .is_null()
                    || engine_core::typed_call!(
                        crate::havok::FAMILY,
                        0x00cd_ea80,
                        crate::havok::ragdoll::ragdoll_get_cone_motor(e, Ptr::new(data))
                    )
                    .is_null()
                    || engine_core::typed_call!(
                        crate::havok::FAMILY,
                        0x00cd_eaa0,
                        crate::havok::ragdoll::ragdoll_get_plane_motor(e, Ptr::new(data))
                    )
                    .is_null() =>
                {
                    ok = false;
                }
                _ => {}
            }
        }
        index += 1;
    }
    ok && e.mem.u32(base + 0x48) != 0
}

// Typed from 00c75910
pub fn scale_drive(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    let owner = e.mem.u32(base + 0x2a4);
    let settings = e.mem.u32(owner + 0x18);
    if settings == 0 {
        return;
    }
    let target = e.mem.u32(e.mem.u32(base + 0x4c));
    for (to, from, factor) in [
        (0xc, 0x10, 0x0102_90d0),
        (0x10, 0xc, 0x0101_ffa0),
        (0x1c, 0x18, 0x0101_2060),
    ] {
        let scale: f64 = e.global(factor);
        let value = f64::from(e.mem.f32(settings + from));
        e.mem
            .set_f32(target + to, (x87_step(value) * scale).single());
    }
    store_scaled_counters(e, base, settings);
}

// Typed from 00c759f0
pub fn copy_scaled_drive(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    let owner = e.mem.u32(base + 0x2a4);
    let settings = e.mem.u32(owner + 0x18);
    if settings == 0 {
        return;
    }
    let target = e.mem.u32(e.mem.u32(base + 0x4c));
    copy_quiet(e, settings + 0x10, target + 0xc);
    copy_quiet(e, settings + 0xc, target + 0x10);
    copy_quiet(e, settings + 0x18, target + 0x1c);
    copy_quiet(e, settings + 4, base + 0x290);
    store_scaled_counters(e, base, settings);
}

// Typed from 00c75b40
pub fn convert_bone_transforms(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    let source = e.mem.u32(base + 0x58);
    let divisor = f64::from(e.mem.f32(source + 0x98));
    let owner = e.mem.u32(base + 0x2a4);
    let skeleton = e.mem.u32(owner + 0xc);
    let inverse = to_float(1.0 / divisor);
    let count = e.mem.i32(skeleton + 0x1c);
    let mut index = 0i32;
    while index < count {
        let transform = e
            .mem
            .u32(base + 0x94)
            .wrapping_add((index as u32).wrapping_mul(0x30));
        let table = e.mem.u32(base + 0xa4);
        let bone = e
            .mem
            .u32(table.wrapping_add((index as u32).wrapping_mul(4)));
        e.with_stack(0x34, |e, block| {
            let b = block.addr();
            {
                let parameters = args![block, Ptr::<()>::new(transform)];
                e.inline_helper().call(0x00c7_4d50, &parameters).ptr::<()>()
            };
            let scaled = [0x24, 0x28, 0x2c]
                .map(|offset| to_float(f64::from(e.mem.f32(b + offset)) * f64::from(inverse)));
            for (offset, value) in [0x24, 0x28, 0x2c].into_iter().zip(scaled) {
                e.mem.set_f32(b + offset, value);
            }
            for (offset, value) in [0x58, 0x5c, 0x60].into_iter().zip(scaled) {
                e.mem.set_u32(bone + offset, value.to_bits());
            }
            for word in 0..9 {
                let value = e.mem.u32(b + 4 * word);
                e.mem.set_u32(bone + 0x34 + 4 * word, value);
            }
        });
        index += 1;
    }
}

// Typed from 00c76350
pub fn do_foot_ik(e: &mut Engine, this: Ptr, transform: u32) {
    let base = this.addr();
    let constants = load_pose_constants(e);
    e.with_stack(0x90, |e, input| {
        let input = input.addr();
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cd_8a10,
            crate::havok::methods::hka_foot_placement_ik_solver_input_input(
                e,
                crate::word_as(input)
            )
        );
        for lane_offset in [0, 0x10, 0x20] {
            copy_vec(e, transform + lane_offset, input + 0x30 + lane_offset);
        }
        let flag = e.mem.u8(base + 0x223);
        let first = if flag == 0 {
            x87_quiet_bits(e.mem.u32(FOOT_INPUT_FIRST))
        } else {
            1.0f32.to_bits()
        };
        e.mem.set_u32(input + 0x68, first);
        for (source, field) in FOOT_INPUT_FLOATS {
            let bits = x87_quiet_bits(e.mem.u32(source));
            e.mem.set_u32(input + field, bits);
        }
        let idle = if flag == 0 {
            u8::from(e.mem.u8(base + 0x221) == 0)
        } else {
            0
        };
        e.mem.set_u8(input + 0x60, idle);
        e.mem.set_u32(input + 0x64, base);
        let pose = e.mem.u32(base + 0x88);
        let root = root_bone_transform(e, pose);
        let mut saved = load_transform(e, root);
        let height = x87_quiet(saved[0][2]);
        let offset = e.mem.f32(base + 0x23c);
        let shifted = to_float(f64::from(height) + f64::from(offset));
        let scale = e.mem.f32(FOOT_HEIGHT_SCALE);
        let mut lifted =
            (x87_step(f64::from(scale)) * f64::from(offset) + f64::from(height)).single();
        let delta = to_float(f64::from(lifted) - f64::from(shifted));
        let limit = x87_quiet(e.mem.f32(FOOT_HEIGHT_LIMIT));
        if limit < delta {
            lifted = to_float(f64::from(limit) + f64::from(shifted));
        }
        if -limit > delta {
            lifted = to_float(f64::from(shifted) - f64::from(limit));
        }
        let rise = to_float(f64::from(lifted) - f64::from(height));
        saved[0][2] = f32::from_bits(x87_quiet_bits(lifted.to_bits()));
        let fill = e.mem.f32(VECTOR_FILL);
        let target = add4([fill, fill, rise, fill], load4(e, input + 0x30));
        store4(e, input + 0x30, target);
        flag_descendants(e, pose, 0, &constants);
        let local = e.mem.u32(pose + 0x10);
        store_transform(e, local, &saved);
        let flags = e.mem.u32(pose + 0x1c);
        e.mem.set_u32(flags, 1);
        e.mem.set_u8(pose + 0x29, 0);
        let mut counter = 0u32;
        if e.mem.i32(base + 0x230) > 0 {
            let mut record = 0u32;
            loop {
                do_foot_ik_foot(e, base, input, record, counter, &constants);
                counter += 1;
                record += 0xd0;
                if counter as i32 >= e.mem.i32(base + 0x230) {
                    break;
                }
            }
        }
    });
    if e.mem.u8(base + 0x242) != 0 {
        e.mem.set_u8(base + 0x242, 0);
    }
    let selector = if e.mem.u8(base + 0x243) != 0 {
        1.0
    } else {
        x87_quiet(e.mem.f32(SELECTOR_DEFAULT))
    };
    let records = e.mem.u32(base + 0x22c);
    let first = x87_quiet(e.mem.f32(records + 4));
    let second = x87_quiet(e.mem.f32(records + 0xd4));
    let low = if first < second { first } else { second };
    let high = if second < first { first } else { second };
    let tracking = e.mem.u8(base + 0x221);
    if tracking == 0 {
        let mixed = ((x87_step(1.0) - f64::from(selector)) * f64::from(high)
            + x87_step(f64::from(low)) * f64::from(selector))
        .single();
        let smoothing = e.mem.f32(SMOOTHING_SCALE);
        let scaled = to_float(f64::from(mixed) * f64::from(smoothing));
        let current = e.mem.f32(base + 0x23c);
        e.mem.set_f32(
            base + 0x23c,
            to_float(f64::from(scaled) + f64::from(current)),
        );
    }
    let value = x87_quiet(e.mem.f32(base + 0x23c));
    let lower = e.mem.f32(OFFSET_LOW);
    let limited = if value > lower { value } else { lower };
    let upper = e.mem.f32(OFFSET_HIGH);
    let limited = if limited < upper { limited } else { upper };
    e.mem.set_f32(base + 0x23c, limited);
    if tracking == 0 {
        e.mem.set_u8(base + 0x223, 0);
        return;
    }
    let decayed = (x87_step(f64::from(limited)) * e.mem.f64(OFFSET_DECAY)).single();
    let steps = e.mem.u32(base + 0x228).wrapping_add(1);
    e.mem.set_u32(base + 0x228, steps);
    e.mem.set_f32(base + 0x23c, decayed);
    e.mem.set_u8(base + 0x223, 0);
    if e.mem.u32(DECAY_STEPS) == steps {
        e.mem.set_u32(base + 0x228, 0);
        e.mem.set_u8(base + 0x221, 0);
        e.mem.set_u8(base + 0x222, 0);
        e.mem.set_u8(base + 0x242, 1);
    }
}

// Typed from 00c78090
pub fn find_enabled_bone(e: &mut Engine, this: Ptr) -> bool {
    let base = this.addr();
    let count = e.mem.i32(base + 0x230);
    let mut found = false;
    let mut index = 0i32;
    while index < count {
        if found {
            break;
        }
        let records = e.mem.u32(base + 0x22c);
        let block = e
            .mem
            .u32(records.wrapping_add((index as u32).wrapping_mul(0xd0)));
        let size = e.mem.u32(base + 0xa8);
        let bones = [0x18, 0x16, 0x14].map(|offset| {
            let slot = i32::from(e.mem.i16(block + offset)) as u32;
            if size > slot {
                let table = e.mem.u32(base + 0xa4);
                e.mem.u32(table.wrapping_add(slot.wrapping_mul(4)))
            } else {
                0
            }
        });
        found = bones
            .into_iter()
            .any(|bone| bone != 0 && (e.mem.u32(bone + 0x30) >> 1) & 1 == 0);
        index += 1;
    }
    found
}

// Typed from 00c78160
pub fn adjust_current_target(e: &mut Engine, this: Ptr) {
    let base = this.addr();

    e.with_stack(0x90, |e, raw| {
        let frame = (raw.addr() + 0xf) & !0xf;
        adjust_current_target_body(e, base, frame + 0x60, frame + 0x50, frame + 0x40);
    });
}

// Typed from 00c78610
pub fn solve_bone_axis(e: &mut Engine, this: Ptr, index: u32, transform: u32) -> bool {
    e.with_stack(0x100, |e, frame| {
        look_at_update(e, this.addr(), index, transform, frame.addr())
    })
}

// Typed from 00c79340
pub fn init_bone_params(e: &mut Engine, this: Ptr, pose: u32, name: u32, index: u32) -> bool {
    let base = this.addr();
    let owner = e.mem.u32(base + 0x2a4);
    let skeleton = e.mem.u32(owner + 0xc);
    let found: u16 = word_as(
        engine_core::typed_call!(crate::havok::FAMILY, 0x00cd_d390, crate::havok::animation_tracks::hka_skeleton_utils_find_bone_with_name(e, crate::word_as(skeleton), crate::word_as(name), crate::word_as(0u32)); registers skeleton, name, 0u32)
            .u32(),
    );
    let entry = index.wrapping_mul(0x50).wrapping_add(base);
    e.mem.set_u16(entry + 0xf4, found);
    let mut valid = true;
    if found != 0xffff {
        let owner = e.mem.u32(base + 0x2a4);
        let skeleton = e.mem.u32(owner + 0xc);
        let parents = e.mem.u32(skeleton + 0xc);
        let signed = i32::from(found as i16) as u32;
        let parent = e.mem.u16(parents.wrapping_add(signed.wrapping_mul(2)));
        e.mem.set_u16(entry + 0xf6, parent);
        if parent == 0xffff {
            valid = false;
        }
    } else {
        valid = false;
    }
    e.mem.set_u8(base + 0xb2, 0);
    if !valid {
        return false;
    }
    let world = e.mem.u32(base + 0x58);
    e.with_stack(0x34, |e, record| {
        let record = record.addr();
        for word in 0..13 {
            let value = e.mem.u32(world + 0x68 + 4 * word);
            e.mem.set_u32(record + 4 * word, value);
        }
        e.with_stack(0x24, |e, result| {
            let product = e
                .call(MATRIX_MULTIPLY, &args![base + 0x60, result, record])
                .u32();
            for word in 0..9 {
                let value = e.mem.u32(product + 4 * word);
                e.mem.set_u32(record + 4 * word, value);
            }
        });
        e.mem.set_f32(record + 0x30, 1.0);
        e.with_stack(0x3c, |e, scratch| {
            typed_call!(crate::havok::FAMILY, 0x00c7_4dd0, crate::havok::ragdoll_motion::ni2hk_ov2(e, scratch, Ptr::new(record)); inline);
        });
    });
    let fill = e.mem.f32(VECTOR_FILL);
    let one = e.mem.f32(VECTOR_THIRD);
    let vector = [fill, one, fill, fill];
    let bone = i32::from(e.mem.u16(entry + 0xf4) as i16) as u32;
    let bone_transform = pose_bone_model_transform(e, pose, bone);
    let parent = i32::from(e.mem.u16(entry + 0xf6) as i16) as u32;
    let parent_transform = pose_bone_model_transform(e, pose, parent);
    let half = load4(e, NEG_HALF_LANES);
    let parent_quaternion = load4(e, parent_transform + 0x10);
    let turned = rotate_lanes(vector, parent_quaternion, half, false);
    store4(e, entry + 0x110, turned);
    let bone_quaternion = load4(e, bone_transform + 0x10);
    let turned = rotate_lanes(vector, bone_quaternion, half, false);
    store4(e, entry + 0x100, turned);
    let stored = load4(e, entry + 0x100);
    let normalised = refined_normal(e, stored);
    store4(e, entry + 0x100, normalised);
    let owner = e.mem.u32(base + 0x2a4);
    let extra = e.mem.u32(owner + 0x1c);
    if extra != 0 && index == 1 {
        copy_vec(e, extra + 0x10, base + 0x160);
        let owner = e.mem.u32(base + 0x2a4);
        let extra = e.mem.u32(owner + 0x1c);
        copy_vec(e, extra + 0x20, base + 0x150);
    }
    let pose_word = e.mem.u32(base + 0x88);
    let block = index.wrapping_mul(5).wrapping_add(0xf) << 4;
    e.mem.set_u32(block.wrapping_add(base), pose_word);
    true
}

// Typed from 00c79680
pub fn get_sg_pose_local_space(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    let world = e.mem.u32(base + 0x58);
    let scale = f32::from_bits(x87_quiet_bits(e.mem.u32(world + 0x98)));
    let source = e.mem.u32(base + 0x2a4);
    let source = e.mem.u32(source + 0xc);
    let count = e.mem.i32(source + 0x1c);
    let constants = load_pose_constants(e);
    if count > 0 {
        for index in 0..count as u32 {
            let bodies = e.mem.u32(base + 0xa4);
            let body = e.mem.u32(bodies.wrapping_add(4 * index));
            let (converted, rest_one, rest_two) = e.with_stack(0x30, |e, record| {
                let record = record.addr();
                typed_call!(crate::havok::FAMILY, 0x00c7_4dd0, crate::havok::ragdoll_motion::ni2hk_ov2(e, Ptr::new(record), Ptr::new(body + 0x34)); inline);
                (
                    load4(e, record),
                    load4(e, record + 0x10),
                    load4(e, record + 0x20),
                )
            });
            let pose = e.mem.u32(base + 0x88);
            let skeleton = e.mem.u32(pose);
            let bones = e.mem.i32(skeleton + 0x1c);
            let flags = e.mem.u32(pose + 0x1c);
            let word = e.mem.u32(flags + 4 * index) | 4;
            e.mem.set_u32(flags + 4 * index, word);
            let first = mul4([scale; 4], converted);
            let mut bone = index + 1;
            if (bone as i32) < bones {
                let mut offset = 0x30 * index + 0x30;
                loop {
                    let skeleton = e.mem.u32(pose);
                    let parents = e.mem.u32(skeleton + 0xc);
                    let parent = e.mem.u16(parents + 2 * bone);
                    let flags = e.mem.u32(pose + 0x1c);
                    let parent_index = i32::from(parent as i16) as u32;
                    if parent != 0xffff
                        && e.mem.u8(flags.wrapping_add(parent_index.wrapping_mul(4))) & 4 != 0
                    {
                        if e.mem.u8(flags + 4 * bone) & 1 != 0 {
                            let local = e.mem.u32(pose + 0x10);
                            if parent == 0xffff {
                                let output = e.mem.u32(pose + 4) + offset;
                                copy_vec(e, local + offset, output);
                                copy_vec(e, local + offset + 0x10, output + 0x10);
                                copy_vec(e, local + offset + 0x20, output + 0x20);
                            } else {
                                compose_with_parent(e, pose, parent, &constants, local, offset);
                            }
                            let flags = e.mem.u32(pose + 0x1c);
                            let word = e.mem.u32(flags + 4 * bone) & 0xffff_fffe;
                            e.mem.set_u32(flags + 4 * bone, word);
                        }
                        let flags = e.mem.u32(pose + 0x1c);
                        let word = e.mem.u32(flags + 4 * bone) | 4;
                        e.mem.set_u32(flags + 4 * bone, word);
                        e.mem.set_u8(pose + 0x28, 0);
                    }
                    offset += 0x30;
                    bone += 1;
                    if (bone as i32) >= bones {
                        break;
                    }
                }
            }
            let mut later = index + 1;
            while (later as i32) < bones {
                let flags = e.mem.u32(pose + 0x1c);
                let word = e.mem.u32(flags + 4 * later);
                if word & 4 != 0 {
                    e.mem.set_u32(flags + 4 * later, (word & 0xffff_fffb) | 2);
                }
                later += 1;
            }
            let output = e.mem.u32(pose + 4) + 0x30 * index;
            store4(e, output, first);
            store4(e, output + 0x10, rest_one);
            store4(e, output + 0x20, rest_two);
            let flags = e.mem.u32(pose + 0x1c);
            e.mem.set_u32(flags + 4 * index, 2);
            e.mem.set_u8(pose + 0x28, 0);
        }
    }
    let pose = e.mem.u32(base + 0x88);
    engine_core::typed_call!(crate::havok::FAMILY, 0x00cd_a340, crate::havok::animation_tracks::hka_pose_sync_model_space(e, crate::word_as(pose)); registers pose);
    let pose = e.mem.u32(base + 0x88);
    let synced = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cd_b290,
        crate::havok::lifecycle::hka_pose_get_synced_pose_local_space(e, crate::word_as(pose))
    );
    let transforms = e.mem.u32(synced);
    let destination = e.mem.u32(base + 0x94);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00cb_1260,
        crate::dispatch::forward::hk_string_mem_cpy(
            e,
            crate::word_as(destination),
            crate::word_as(transforms),
            crate::word_as((count as u32).wrapping_mul(0x30))
        )
    );
}

// Typed from 00c79a50
pub fn set_sg_pose_local_space(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    let source = e.mem.u32(base + 0x2a4);
    let source = e.mem.u32(source + 0xc);
    let count = e.mem.i32(source + 0x1c);
    let pose = e.mem.u32(base + 0x88);
    engine_core::typed_call!(crate::havok::FAMILY, 0x00cd_a690, crate::havok::animation_tracks::hka_pose_sync_local_space(e, crate::word_as(pose)); registers pose);
    let world = e.mem.u32(base + 0x58);
    let scale = x87_quiet(e.mem.f32(world + 0x98));
    let inverse_scale = to_float(1.0f64 / f64::from(scale));
    if count <= 0 {
        return;
    }
    let constants = load_pose_constants(e);
    for index in 0..count as u32 {
        let offset = 0x30 * index;
        let bodies = e.mem.u32(base + 0xa4);
        let body = e.mem.u32(bodies + 4 * index);
        let pose = e.mem.u32(base + 0x88);
        let flags = e.mem.u32(pose + 0x1c);
        if e.mem.u8(flags + 4 * index) & 1 != 0 {
            let skeleton = e.mem.u32(pose);
            let parents = e.mem.u32(skeleton + 0xc);
            let parent = e.mem.u16(parents + 2 * index);
            let local = e.mem.u32(pose + 0x10);
            if parent == 0xffff {
                let output = e.mem.u32(pose + 4) + offset;
                copy_vec(e, local + offset, output);
                copy_vec(e, local + offset + 0x10, output + 0x10);
                copy_vec(e, local + offset + 0x20, output + 0x20);
            } else {
                compose_with_parent(e, pose, parent, &constants, local, offset);
            }
            let flags = e.mem.u32(pose + 0x1c);
            let word = e.mem.u32(flags + 4 * index) & 0xffff_fffe;
            e.mem.set_u32(flags + 4 * index, word);
        }
        let output = e.mem.u32(pose + 4) + offset;
        e.with_stack(0x34, |e, transform| {
            let transform = transform.addr();
            {
                let parameters = args![Ptr::<()>::new(transform), Ptr::<()>::new(output)];
                e.inline_helper().call(0x00c7_4d50, &parameters).ptr::<()>()
            };
            let x = x87_quiet(e.mem.f32(transform + 0x24));
            let y = x87_quiet(e.mem.f32(transform + 0x28));
            let z = x87_quiet(e.mem.f32(transform + 0x2c));
            let factor = f64::from(inverse_scale);
            e.mem.set_f32(body + 0x58, to_float(f64::from(x) * factor));
            e.mem.set_f32(body + 0x5c, to_float(f64::from(y) * factor));
            e.mem.set_f32(body + 0x60, to_float(factor * f64::from(z)));
            for word in 0..9 {
                let value = e.mem.u32(transform + 4 * word);
                e.mem.set_u32(body + 0x34 + 4 * word, value);
            }
        });
        let object = e.mem.u32(body + 0x1c);
        if object != 0 {
            let record = e.vcall(object, 0x3c, &args![]).u32();
            if record != 0 {
                e.mem.set_u8(record + 0x14, 1);
            }
        }
    }
}

// Typed from 00c79d60
pub fn notify_flags(e: &mut Engine, this: Ptr, a: u8, b: u8, c: u8) {
    let base = this.addr();
    let object = e.mem.u32(base + 0x84);
    for (slot, argument) in [(0, a), (4, b), (8, c)] {
        let entries = e.mem.u32(object + 0xa0);
        let entry = e.mem.u32(entries + slot);
        let flags = e.mem.u32(entry + 0x30);
        let flags = if argument == 0 { flags | 1 } else { flags & !1 };
        e.mem.set_u32(entry + 0x30, flags);
    }
    let owner = e.mem.u32(base + 0x58);
    let handler = e.vcall(owner, 0xc, &args![]).u32();
    if handler == 0 {
        return;
    }
    if a == 0 && b == 0 && c == 0 {
        let object = e.mem.u32(base + 0x84);
        e.vcall(handler, 0xe8, &args![object]);
    } else {
        let object = e.mem.u32(base + 0x84);
        if e.mem.u32(object + 0x18) == 0 {
            e.vcall(handler, 0xdc, &args![object, 1u32]);
        }
    }
}

// Typed from 00c79e20
pub fn check_mappers_for_warnings(e: &mut Engine, this: Ptr) -> bool {
    let base = this.addr();
    let mappers = e.mem.u32(base + 0x2a4);
    if mappers == 0 || e.mem.u32(mappers + 0x10) == 0 || e.mem.u32(mappers + 0x14) == 0 {
        return true;
    }
    let mut warned = false;
    let first = e.mem.u32(mappers + 0x10);
    let count = e.mem.i32(first + 0x1c);
    if count > 0 {
        let mut index = 0i32;
        let mut offset = 0u32;
        loop {
            let mappers = e.mem.u32(base + 0x2a4);
            let mapper = e.mem.u32(mappers + 0x10);
            let record = e.mem.u32(mapper + 0x18).wrapping_add(offset);
            let from = e.mem.u32(mapper + 0x10);
            let first_bones = e.mem.u32(from + 0x18);
            let word_a = i32::from(e.mem.i16(record));
            let word_b = i32::from(e.mem.i16(record + 2));
            let first_bone = first_bones.wrapping_add((word_a as u32).wrapping_mul(8));
            let to = e.mem.u32(mapper + 0x14);
            let second_bones = e.mem.u32(to + 0x18);
            let second_bone = second_bones.wrapping_add((word_b as u32).wrapping_mul(8));
            let list = e.mem.u32(base + 0x48);
            let table = e.mem.u32(list + 0x20);
            let slot = e
                .mem
                .i32(table.wrapping_add((word_b as u32).wrapping_mul(4)));
            let mut found = 0;
            if slot >= 0 {
                let entries = e.mem.u32(list + 8);
                let entry = e
                    .mem
                    .u32(entries.wrapping_add((slot as u32).wrapping_mul(4)));
                if entry != 0 {
                    let object = e.mem.u32(entry + 0xc);
                    if object != 0 {
                        found = engine_core::typed_call!(
                            crate::dispatch::FAMILY,
                            0x0065_3290,
                            crate::dispatch::scene::cast(
                                e,
                                crate::word_as(object),
                                crate::word_as(MAPPED_TYPE)
                            )
                        )
                        .addr();
                    }
                }
            }
            if warn_if_misaligned(e, record, first_bone, second_bone, found, 0xc1f) {
                warned = true;
            }
            let mappers = e.mem.u32(base + 0x2a4);
            let mapper = e.mem.u32(mappers + 0x10);
            offset += 0x40;
            index += 1;
            if index >= e.mem.i32(mapper + 0x1c) {
                break;
            }
        }
    }
    let mappers = e.mem.u32(base + 0x2a4);
    let second = e.mem.u32(mappers + 0x14);
    if e.mem.i32(second + 0x1c) > 0 {
        let mut index = 0i32;
        let mut offset = 0u32;
        loop {
            let mappers = e.mem.u32(base + 0x2a4);
            let mapper = e.mem.u32(mappers + 0x14);
            let record = e.mem.u32(mapper + 0x18).wrapping_add(offset);
            let from = e.mem.u32(mapper + 0x10);
            let first_bones = e.mem.u32(from + 0x18);
            let to = e.mem.u32(mapper + 0x14);
            let second_bones = e.mem.u32(to + 0x18);
            let word_a = i32::from(e.mem.i16(record));
            let word_b = i32::from(e.mem.i16(record + 2));
            let first_bone = first_bones.wrapping_add((word_a as u32).wrapping_mul(8));
            let second_bone = second_bones.wrapping_add((word_b as u32).wrapping_mul(8));
            let list = e.mem.u32(base + 0x48);
            let table = e.mem.u32(list + 0x20);
            let slot = e
                .mem
                .i32(table.wrapping_add((word_a as u32).wrapping_mul(4)));
            let mut found = 0;
            if slot >= 0 {
                let entries = e.mem.u32(list + 8);
                let entry = e
                    .mem
                    .u32(entries.wrapping_add((slot as u32).wrapping_mul(4)));
                if entry != 0 {
                    let object = e.mem.u32(entry + 0xc);
                    if object != 0 {
                        let mut chain = e.vcall(object, 8, &args![]).u32();
                        while chain != 0 {
                            if chain == MAPPED_TYPE {
                                found = object;
                                break;
                            }
                            chain = e.mem.u32(chain + 4);
                        }
                    }
                }
            }
            if warn_if_misaligned(e, record, first_bone, second_bone, found, 0xc39) {
                warned = true;
            }
            let mappers = e.mem.u32(base + 0x2a4);
            let mapper = e.mem.u32(mappers + 0x14);
            offset += 0x40;
            index += 1;
            if index >= e.mem.i32(mapper + 0x1c) {
                break;
            }
        }
    }
    warned
}

// Typed from 00c7a2d0
pub fn start_motors(e: &mut Engine, controller: u32) {
    let motors = e.mem.u32(controller + 0x2c);
    let count = e.mem.i32(motors + 0x1c);
    for index in 0..count {
        let (entry, data) = motor_constraint(e, controller, index as u32);
        if entry == 0 || data == 0 {
            continue;
        }
        match e.vcall(data, DATA_KIND_SLOT, &args![]).u32() {
            2 => {
                typed_call!(super::FAMILY, 0x00cb_8fe0, super::entity_simulation::hkp_limited_hinge_constraint_data_set_motor_active(e, Ptr::new(data), Ptr::new(entry), 1u8); words data, entry, 1u32);
                e.mem.set_f32(data + 0xac, 0.0);
            }
            7 => {
                engine_core::typed_call!(crate::havok::FAMILY, 0x00cd_f290, crate::havok::ragdoll::ragdoll_set_motors_active(e, crate::word_as(data), crate::word_as(entry), 1u8); words data, entry, 1u32);
                engine_core::typed_call!(
                    crate::havok::FAMILY,
                    0x00cd_f230,
                    crate::havok::ragdoll::ragdoll_set_target(
                        e,
                        crate::word_as(data),
                        0x0126_8370u32
                    )
                );
            }
            _ => {}
        }
    }
}

// Typed from 00c7a380
pub fn stop_motors(e: &mut Engine, controller: u32) {
    let motors = e.mem.u32(controller + 0x2c);
    let count = e.mem.i32(motors + 0x1c);
    for index in 0..count {
        let (entry, data) = motor_constraint(e, controller, index as u32);
        if entry == 0 || data == 0 {
            continue;
        }
        match e.vcall(data, DATA_KIND_SLOT, &args![]).u32() {
            2 => {
                typed_call!(super::FAMILY, 0x00cb_8fe0, super::entity_simulation::hkp_limited_hinge_constraint_data_set_motor_active(e, Ptr::new(data), Ptr::new(entry), 0u8); words data, entry, 0u32);
            }
            7 => {
                engine_core::typed_call!(crate::havok::FAMILY, 0x00cd_f290, crate::havok::ragdoll::ragdoll_set_motors_active(e, crate::word_as(data), crate::word_as(entry), 0u8); words data, entry, 0u32);
            }
            _ => {}
        }
    }
}

// Typed from 00c7a410
pub fn drive_to_pose(e: &mut Engine, controller: u32, pose: u32) {
    let motors = e.mem.u32(controller + 0x2c);
    let count = e.mem.i32(motors + 0x1c);
    let mut cursor = pose.wrapping_add(0x10);
    for index in 0..count {
        let table = e.mem.u32(controller + 0x20);
        let slot = e
            .mem
            .i32(table.wrapping_add((index as u32).wrapping_mul(4)))
            .wrapping_sub(1);
        let array = e.mem.u32(controller + 0x14);
        let entry = if slot >= 0 {
            e.mem.u32(array.wrapping_add((slot as u32).wrapping_mul(4)))
        } else {
            0
        };
        if entry != 0 {
            let mut data = e.mem.u32(entry + 0xc);
            if e.vcall(data, DATA_KIND_SLOT, &args![]).u32() == 0xd {
                data = engine_core::typed_call!(
                    crate::havok::FAMILY,
                    0x00cd_f6c0,
                    crate::havok::fields::hkp_malleable_constraint_data_get_wrapped_constraint_data(
                        e,
                        crate::word_as(data)
                    )
                )
                .addr();
            }
            e.with_stack(0xb0, |e, frame| {
                let f = frame.addr();
                match e.vcall(data, DATA_KIND_SLOT, &args![]).u32() {
                    2 => {
                        engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_26e0, crate::havok::operations::hk_quaternion_set(e, crate::word_as(f + 0x54), crate::word_as(data + 0x20)));
                        engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_26e0, crate::havok::operations::hk_quaternion_set(e, crate::word_as(f + 0x44), crate::word_as(data + 0x60)));
                        engine_core::typed_call!(crate::havok::FAMILY, 0x00c6_6320, crate::havok::maths::quaternion_set_mul(e, crate::word_as(f + 0x14), crate::word_as(cursor), crate::word_as(f + 0x54)));
                        typed_call!(crate::havok::FAMILY, 0x00c7_4b70, crate::havok::ragdoll_motion::multiply_quaternions(e,
                            Ptr::new(f + 0x34),
                            Ptr::new(f + 0x44),
                            Ptr::new(f + 0x14)); inline);
                        store4(e, f + 0x24, [1.0, 0.0, 0.0, 0.0]);
                        engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_2ca0, crate::havok::world_utilities::hkquaternion_query::hk_quaternion_decompose_rest_axis(e,crate::word_as(f + 0x34),crate::word_as(f + 0x24),crate::word_as(f + 0x64),crate::word_as(f + 0xc)));
                        copy_quiet(e, f + 0xc, data + 0xac);
                    }
                    7 => {
                        engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_2d90, crate::havok::maths::rotation_from_quaternion(e, crate::word_as(f + 0x74), crate::word_as(cursor)));
                        engine_core::typed_call!(crate::havok::FAMILY, 0x00cd_f230, crate::havok::ragdoll::ragdoll_set_target(e, crate::word_as(data), crate::word_as(f + 0x74)));
                    }
                    _ => {}
                }
            });
        }
        cursor = cursor.wrapping_add(0x30);
    }
}

// Typed from 00c7a990
pub fn collect_typed_items(e: &mut Engine, node: u32, first: u32, second: u32) {
    const WANTED_TYPE: u32 = 0x0126_818c;
    if node == 0 {
        return;
    }
    let value = e.mem.u32(node + 8);
    push_word(e, first, value);
    let mut link = node + 0x14;
    while link != 0 {
        let item = e.mem.u32(link);
        if item == 0 {
            break;
        }
        let mut kind = e.vcall(item, 8, &args![]).u32();
        let mut found = false;
        while kind != 0 {
            if kind == WANTED_TYPE {
                found = true;
                break;
            }
            kind = e.mem.u32(kind + 4);
        }
        if found {
            let value = e.mem.u32(item + 8);
            push_word(e, second, value);
        }
        link = e.mem.u32(link + 4);
    }
}

// Typed from 00c7b140
pub fn collect_cast_nodes(e: &mut Engine, node: u32, first: u32, second: u32) {
    if node == 0 {
        return;
    }
    let object = e.mem.u32(node + 0x1c);
    if object != 0 {
        let outer = engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0065_3290,
            crate::dispatch::scene::cast(e, crate::word_as(object), 0x0126_7e64u32)
        )
        .addr();
        if outer != 0 {
            let flagged = engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x0065_3290,
                crate::dispatch::scene::cast(e, crate::word_as(outer), 0x0126_817cu32)
            )
            .addr();
            let inner = e.mem.u32(outer + 0x10);
            if inner != 0 {
                let target = engine_core::typed_call!(
                    crate::dispatch::FAMILY,
                    0x0065_3290,
                    crate::dispatch::scene::cast(e, crate::word_as(inner), 0x0126_81c0u32)
                )
                .addr();
                if target != 0 && flagged == 0 {
                    typed_call!(crate::havok::FAMILY, 0x00c7_a990, crate::havok::ragdoll_motion::collect_typed_items(e, target, first, second); inline);
                }
            }
        }
    }
    let group = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0065_3290,
        crate::dispatch::scene::cast(e, crate::word_as(node), 0x011f_4428u32)
    )
    .addr();
    if group != 0 {
        let mut index = 0u32;
        while index < u32::from(e.mem.u16(group + 0xa6)) {
            let children = e.mem.u32(group + 0xa0);
            let child = e.mem.u32(children.wrapping_add(index.wrapping_mul(4)));
            typed_call!(crate::havok::FAMILY, 0x00c7_b140, crate::havok::ragdoll_motion::collect_cast_nodes(e, child, first, second); inline);
            index += 1;
        }
    }
}

// Typed from 00c7b1f0
pub fn init_pose_matching(e: &mut Engine, this: Ptr, name: u32, root: u16, head: u16, arm: u16) {
    let base = this.addr();
    if e.mem.u8(base + 0x42) == 0 {
        return;
    }
    let previous = e.mem.u32(base + 0x24c);
    if previous != name {
        let copy = e.call(STRING_COPY, &args![name]).u32();
        e.mem.set_u32(base + 0x24c, copy);
        if previous != e.mem.u32(NULL_STRING) {
            e.call(INTERLOCKED_DECREMENT, &args![previous.wrapping_sub(8)]);
        }
    }
    let owner = e.mem.u32(base + 0x2a4);
    let skeleton = e.mem.u32(owner + 8);
    let root = if root == 0xffff {
        u32::from(word_as::<u16>(
            engine_core::typed_call!(crate::havok::FAMILY, 0x00cd_d390, crate::havok::animation_tracks::hka_skeleton_utils_find_bone_with_name(e, crate::word_as(skeleton), crate::word_as(NAME_NON_ACCUM), crate::word_as(0u32)); registers skeleton, NAME_NON_ACCUM, 0u32)
                .u32(),
        ))
    } else {
        u32::from(root)
    };
    let head = if head == 0xffff {
        u32::from(word_as::<u16>(
            engine_core::typed_call!(crate::havok::FAMILY, 0x00cd_d390, crate::havok::animation_tracks::hka_skeleton_utils_find_bone_with_name(e, crate::word_as(skeleton), crate::word_as(NAME_HEAD), crate::word_as(0u32)); registers skeleton, NAME_HEAD, 0u32)
                .u32(),
        ))
    } else {
        u32::from(head)
    };
    let arm = if arm == 0xffff {
        word_as(
            engine_core::typed_call!(crate::havok::FAMILY, 0x00cd_d390, crate::havok::animation_tracks::hka_skeleton_utils_find_bone_with_name(e, crate::word_as(skeleton), crate::word_as(NAME_R_UPPER_ARM), crate::word_as(0u32)); registers skeleton, NAME_R_UPPER_ARM, 0u32)
            .u32(),
        )
    } else {
        arm
    };
    let fill = e.mem.u32(VECTOR_FILL);
    let third = e.mem.u32(VECTOR_THIRD);
    let powered = typed_call!(crate::havok::FAMILY, 0x00c7_5850, crate::havok::ragdoll_motion::is_powered_ragdoll(e, this); inline);
    if !(powered
        || word_as::<u16>(root) == 0xffff
        || word_as::<u16>(head) == 0xffff
        || arm == 0xffff)
    {
        return;
    }
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let allocator = e.mem.u32(router + 0x10);
    let object = e.vcall(allocator, 4, &args![0x30u32]).u32();
    let matching = if object != 0 {
        e.with_stack(0x10, |e, vector_ptr| {
            let vector = vector_ptr.addr();
            for (lane, bits) in (0u32..).zip([fill, fill, third, fill]) {
                e.mem.set_u32(vector + 4 * lane, bits);
            }
            typed_call!(super::FAMILY, 0x00ce_14b0, super::entity_simulation::construct(e, Ptr::new(object), word_as(root), word_as(head), arm, Ptr::new(vector)); words object, root, head, u32::from(arm), vector).addr()
        })
    } else {
        0
    };
    e.mem.set_u32(base + 0x248, matching);
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00e9_2760,
        crate::shader::d3d_shader_factory::pointer_map_get_at_ref(
            e,
            Ptr::new(POSE_LOADER),
            name,
            Ptr::new(base + 0x250),
        )
    );
    let candidates = e.mem.u32(base + 0x250);
    if candidates == 0 {
        return;
    }
    let mut index = 0u32;
    if e.mem.u32(candidates + 0x10) != 0 {
        loop {
            let candidates = e.mem.u32(base + 0x250);
            let list = e.mem.u32(candidates + 0x14);
            let item = e.mem.u32(list.wrapping_add(index.wrapping_mul(4)));
            let count = e.mem.i32(skeleton + 0x1c);
            let rounded = (count as u32).wrapping_mul(0x30).wrapping_add(0x7f) & 0xffff_ff80;
            let router = engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00c8_5750,
                crate::havok::agents::memory_router(e)
            );
            let local = e.mem.u32(router);
            e.mem.set_u32(router, local.wrapping_add(rounded));
            let router = engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00c8_5750,
                crate::havok::agents::memory_router(e)
            );
            let model = e.mem.u32(router);
            e.mem.set_u32(router, model.wrapping_add(rounded));
            for pose in 0..count.max(0) as u32 {
                let source = e.mem.u32(item + 4).wrapping_add(0x30 * pose);
                copy_vec(e, source, local.wrapping_add(0x30 * pose));
                copy_vec(e, source + 0x10, local.wrapping_add(0x30 * pose + 0x10));
                copy_vec(e, source + 0x20, local.wrapping_add(0x30 * pose + 0x20));
            }
            let parents = e.mem.u32(skeleton + 0xc);
            engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x00cd_dcf0,
                crate::dispatch::forward::hka_skeleton_utils_transform_local_pose_to_model_pose(
                    e,
                    crate::word_as(count as u32),
                    crate::word_as(parents),
                    crate::word_as(local),
                    crate::word_as(model)
                )
            );
            let matching = e.mem.u32(base + 0x248);
            engine_core::typed_call!(crate::havok::FAMILY, 0x00ce_1420, crate::havok::animation_and_ragdoll::hkaposematchingutility_group::hka_pose_matching_utility_add_candidate_pose(e,crate::word_as(matching),crate::word_as(model),crate::word_as(0u32),crate::word_as(0u32)));
            let router = engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00c8_5750,
                crate::havok::agents::memory_router(e)
            );
            e.mem.set_u32(router, model);
            let router = engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00c8_5750,
                crate::havok::agents::memory_router(e)
            );
            e.mem.set_u32(router, local);
            index += 1;
            let candidates = e.mem.u32(base + 0x250);
            if index >= e.mem.u32(candidates + 0x10) {
                break;
            }
        }
    }
    let candidates = e.mem.u32(base + 0x250);
    let finished = u8::from(engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00cc_1360,
        crate::dispatch::unplaced_b_g4_b::bhk_pose_array_matches_skeleton(
            e,
            Ptr::new(candidates),
            Ptr::new(skeleton),
        )
    ));
    e.mem.set_u8(base + 0x254, finished);
}

// Typed from 00c7b4f0
pub fn collect_collision_nodes(e: &mut Engine, this: Ptr, node: u32, records: u32, map: u32) {
    let controller = this.addr();
    let raw = e
        .call(MEMORY_ALLOCATE, &args![MEMORY_MANAGER, 0x60u32])
        .u32();
    let pad: u8 = word_as(0x10u32.wrapping_sub(raw & 0xf));
    let block = raw.wrapping_add(u32::from(pad));
    e.mem.set_u8(block.wrapping_sub(1), pad);
    let width = e.mem.u32(node + 8);
    e.mem.set_u32(block, width);
    let vector = block + 0x10;
    typed_call!(crate::havok::FAMILY, 0x00c7_4dd0, crate::havok::ragdoll_motion::ni2hk_ov2(e, Ptr::new(vector), Ptr::new(node + 0x34)); inline);
    let key = e.mem.u32(node + 0x18);
    let found = e.with_stack(4, |e, out_ptr| {
        let out = out_ptr.addr();
        e.mem.set_u32(out, 0xffff_ffff);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c7_4990,
            crate::havok::inertia_vectors::get_at_get_slot(
                e,
                crate::word_as(map),
                crate::word_as(key),
                crate::word_as(out)
            )
        );
        e.mem.u32(out)
    });
    e.mem.set_u16(block + 0x40, word_as(found));
    if word_as::<u16>(found) != 0xffff {
        let owner = e.mem.u32(controller + 0x58);
        let scale = e.mem.f32(owner + 0x98);
        for lane in 0..4 {
            let value = e.mem.f32(vector + 4 * lane);
            e.mem.set_f32(vector + 4 * lane, scale * value);
        }
    }
    let number = u32::from(e.mem.u16(records + 8));
    {
        let parameters = args![Ptr::<()>::new(map), node, number];
        e.inline_helper().call(0x00c7_4910, &parameters);
    };
    let slot = engine_core::typed_call!(
        crate::scene_node::FAMILY,
        0x00b5_c360,
        crate::scene_node::lists::reserve_slot(e, crate::word_as(records))
    );
    let data = e.mem.u32(records + 4);
    e.mem
        .set_u32(data.wrapping_add(slot.wrapping_mul(4)), block);
    let nodes = controller + 0xa0;
    let slot = engine_core::typed_call!(
        crate::scene::FAMILY,
        0x0076_1540,
        crate::scene::helpers::array_add_slot(e, crate::word_as(nodes))
    );
    let data = e.mem.u32(nodes + 4);
    e.mem.set_u32(data.wrapping_add(slot.wrapping_mul(4)), node);
    let group = e.vcall(node, 0xc, &args![]).u32();
    if group == 0 {
        return;
    }
    let mut index = 0u32;
    while index < u32::from(e.mem.u16(group + 0xa6)) {
        let children = e.mem.u32(group + 0xa0);
        let child = e.mem.u32(children.wrapping_add(index.wrapping_mul(4)));
        let mut object = 0;
        let mut flagged = 0;
        if child != 0 {
            let collision = engine_core::typed_call!(crate::havok::FAMILY, 0x00c8_02d0, crate::havok::world_queries::bhk_util_functions_find_next_collision_object(e, crate::word_as(child)); registers child).u32();
            if collision != 0 {
                object = e.vcall(collision, 0x3c, &args![]).u32();
                if object != 0 {
                    let mut kind = e.vcall(object, 8, &args![]).u32();
                    while kind != 0 {
                        if kind == SKIPPED_TYPE {
                            flagged = object;
                            break;
                        }
                        kind = e.mem.u32(kind + 4);
                    }
                }
            }
        }
        if child != 0 && object != 0 && flagged == 0 {
            typed_call!(crate::havok::FAMILY, 0x00c7_b4f0, crate::havok::ragdoll_motion::collect_collision_nodes(e, this, child, records, map); inline);
        }
        index += 1;
    }
}

// Typed from 00c7b6a0
pub fn set_ragdoll_feedback_active(e: &mut Engine, this: Ptr, active: u8) {
    let base = this.addr();
    if e.mem.u8(base + 0x28d) == 0 {
        return;
    }
    if active == 0 && e.mem.u8(base + 0x28e) == 0 {
        return;
    }
    if e.mem.u8(base + 0x28e) != 0 && active != 0 {
        let seconds = x87_quiet_bits(e.mem.u32(TIMER_SECONDS));
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0044_8e30,
            crate::cell_refs::loader_members::timer_reset(
                e,
                crate::word_as(base + 0x2a8),
                crate::word_as(seconds)
            )
        );
        return;
    }
    {
        let parameters = args![this, active];
        e.inline_helper().call(0x00c7_a230, &parameters);
    };
    let ticks_low = if active != 0 {
        let seconds = f32::from_bits(x87_quiet_bits(e.mem.u32(TIMER_SECONDS)));
        let timer = engine_core::typed_call!(crate::bs_core::FAMILY, 0x00aa_4d80, crate::bs_core::bsprecisiontimer::bs_precision_timer_get_timer(e); registers);
        e.mem.set_u32(base + 0x2a8, timer.eax);
        e.mem.set_u32(base + 0x2ac, timer.edx);
        let factor = e.global::<f32>(TICK_FACTOR);
        let ticks = engine_core::typed_call!(crate::crt::FAMILY, 0x00ec_62f6,crate::crt::math::ftol2_x87(e,f64::from(factor) * f64::from(seconds)); registers f64::from(factor) * f64::from(seconds));
        e.mem.set_u32(base + 0x2b4, ticks.edx);
        ticks.eax
    } else {
        e.mem.set_u32(base + 0x2b4, 0);
        0
    };
    e.mem.set_u32(base + 0x2b0, ticks_low);
    let list = e.mem.u32(base + 0x48);
    let bodies_object = e.mem.u32(list + 0x2c);
    let count = e.mem.i32(bodies_object + 0x1c);
    let bytes = (count as u32).wrapping_shl(4);
    let rounded = bytes.wrapping_add(0x7f) & 0xffff_ff80;
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let stored = e.mem.u32(router);
    e.mem.set_u32(router, stored.wrapping_add(rounded));
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let current = e.mem.u32(router);
    e.mem.set_u32(router, current.wrapping_add(rounded));

    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00cb_1280,
        crate::dispatch::forward::hk_string_mem_set(
            e,
            crate::word_as(stored),
            crate::word_as(0u32),
            crate::word_as(bytes)
        )
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00cb_1280,
        crate::dispatch::forward::hk_string_mem_set(
            e,
            crate::word_as(current),
            crate::word_as(0u32),
            crate::word_as(bytes)
        )
    );
    for index in 0..count {
        let list = e.mem.u32(base + 0x48);
        let slots = e.mem.u32(list + 0x20);
        let slot = e
            .mem
            .i32(slots.wrapping_add((index as u32).wrapping_mul(4)));
        if slot < 0 {
            continue;
        }
        let bodies = e.mem.u32(list + 8);
        let body = e
            .mem
            .u32(bodies.wrapping_add((slot as u32).wrapping_mul(4)));
        if body == 0 {
            continue;
        }
        let kind = u32::from(e.mem.u8(body + 0xe8));
        let passes = e.with_stack(4, |e, scratch_ptr| {
            let scratch = scratch_ptr.addr();
            e.mem.set_u32(scratch, kind);
            engine_core::typed_call!(crate::havok::FAMILY, 0x00c8_cce0, crate::havok::methods::bhkrigidbody_get_limit(e, crate::word_as(scratch)); registers scratch).u32() & 0xff != 0
        });
        if passes {
            let offset = 16 * index as u32;
            copy_vec(e, body + 0x1b0, stored.wrapping_add(offset));
            copy_vec(e, body + 0x1c0, current.wrapping_add(offset));
        }
    }
    for index in 0..count {
        let list = e.mem.u32(base + 0x48);
        let slots = e.mem.u32(list + 0x20);
        let slot = e
            .mem
            .i32(slots.wrapping_add((index as u32).wrapping_mul(4)));
        if slot < 0 {
            continue;
        }
        let bodies = e.mem.u32(list + 8);
        let body = e
            .mem
            .u32(bodies.wrapping_add((slot as u32).wrapping_mul(4)));
        if body == 0 {
            continue;
        }
        let owner = e.mem.u32(base + 0x2a4);
        let skeleton = e.mem.u32(owner + 0x18);
        let table_count = e.mem.u32(skeleton + 0x48);
        let table = e.mem.u32(skeleton + 0x44);
        let mut found = None;
        let mut position = 0u32;
        while position < table_count {
            if table != 0 && e.mem.u16(table.wrapping_add(position * 2)) == word_as(index) {
                found = Some(position);
                break;
            }
            position += 1;
        }
        if let Some(position) = found {
            if position != 0xffff_ffff {
                let kind = e.mem.u8(body + 0xe8);
                let motion = e.mem.u8(body + 0x2a);
                if active != 0 {
                    if kind == 4 || motion != 4 {
                        engine_core::typed_call!(
                            crate::havok::FAMILY,
                            0x00ca_8420,
                            crate::havok::rigid_body::rigid_body_set_motion_type(
                                e,
                                crate::word_as(body),
                                1u32,
                                1u32,
                                0u32
                            )
                        );
                        e.mem.set_u8(body + 0x2a, 4);
                        engine_core::typed_call!(crate::havok::FAMILY, 0x00ca_8630, crate::havok::rigid_body::rigid_body_apply_deactivation(e, crate::word_as(body), 0u8); words body, 0u32);
                    }
                } else if kind != 4 || motion != 1 {
                    engine_core::typed_call!(
                        crate::havok::FAMILY,
                        0x00ca_8420,
                        crate::havok::rigid_body::rigid_body_set_motion_type(
                            e,
                            crate::word_as(body),
                            4u32,
                            1u32,
                            0u32
                        )
                    );
                    e.mem.set_u8(body + 0x2a, 1);
                    engine_core::typed_call!(crate::havok::FAMILY, 0x00ca_8630, crate::havok::rigid_body::rigid_body_apply_deactivation(e, crate::word_as(body), 1u8); words body, 1u32);
                }
            }
        }
        let offset = 16 * index as u32;
        let tolerance = e.global::<f32>(POSE_TOLERANCE);
        let first = stored.wrapping_add(offset);
        if within_tolerance_mask(e, first, body + 0x1b0, tolerance) != 0xf {
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00c9_c1d0,
                crate::havok::bodies::activate(e, crate::word_as(body))
            );
            e.vcall(body + 0xe0, 0x40, &args![first]);
        }
        let second = current.wrapping_add(offset);
        if within_tolerance_mask(e, second, body + 0x1c0, tolerance) != 0xf {
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00c9_c1d0,
                crate::havok::bodies::activate(e, crate::word_as(body))
            );
            e.vcall(body + 0xe0, 0x44, &args![second]);
        }
    }
    e.mem.set_u8(base + 0x28e, active);
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    e.mem.set_u32(router, current);
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    e.mem.set_u32(router, stored);
}

// Typed from 00c7ba50
pub fn do_pose_matching(e: &mut Engine, this: Ptr, pose: u32, target: u32, flag: u32) {
    let base = this.addr();
    let world = e.mem.u32(base + 0x58);
    let dx = to_float(f64::from(e.mem.f32(base + 0x270)) - f64::from(e.mem.f32(world + 0x8c)));
    let dy = to_float(f64::from(e.mem.f32(base + 0x274)) - f64::from(e.mem.f32(world + 0x90)));
    let dz = to_float(f64::from(e.mem.f32(base + 0x278)) - f64::from(e.mem.f32(world + 0x94)));
    let (dx, dy, dz) = (f64::from(dx), f64::from(dy), f64::from(dz));
    let sum = ((x87_step(dy) * dy + x87_step(dx) * dx) + x87_step(dz) * dz).single();
    let distance = x87_quiet(
        engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00ec_6040,
            crate::crt::math::ci_sqrt(e, f64::from(sum))
        ))
        .f32(),
    );
    let now = engine_core::typed_call!(crate::bs_core::FAMILY, 0x00aa_4d80, crate::bs_core::bsprecisiontimer::bs_precision_timer_get_timer(e); registers);
    let elapsed = (u64::from(now.edx) << 32 | u64::from(now.eax))
        .wrapping_sub(u64::from(e.mem.u32(base + 0x264)) << 32 | u64::from(e.mem.u32(base + 0x260)))
        as i64;
    let limit =
        (u64::from(e.mem.u32(base + 0x26c)) << 32 | u64::from(e.mem.u32(base + 0x268))) as i64;
    let run = elapsed > limit
        || (e.mem.u8(base + 0x284) != 0 && e.mem.f32(base + 0x27c) < distance)
        || e.mem.i32(base + 0x288) != -1;
    if !run {
        return;
    }
    let stored = e.mem.i32(base + 0x288);
    let objects = e.mem.u32(base + 0x48);
    let object = e.mem.u32(objects + 0x2c);
    if stored != -1 {
        let applier = e.mem.u32(base + 0x250);
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00cc_1420,
            crate::dispatch::unplaced_b_g4_b::bhk_pose_array_copy_pose(
                e,
                Ptr::new(applier),
                Ptr::new(target),
                Ptr::new(object),
                stored as u32,
            )
        );
        e.mem.set_u32(base + 0xc, 3);
        e.mem.set_u8(flag, 1);
        let chosen = e.mem.u32(base + 0x288);
        e.mem.set_u32(base + 0x258, chosen);
        e.mem.set_u32(base + 0x288, 0xffff_ffff);
    } else {
        for offset in [0, 4, 8] {
            let value = e.mem.u32(world + 0x8c + offset);
            e.mem.set_u32(base + 0x270 + offset, value);
        }
        let count = e.mem.i32(object + 0x1c);
        let router = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c8_5750,
            crate::havok::agents::memory_router(e)
        );
        let block = e.mem.u32(router);
        let size = (count as u32).wrapping_mul(0x30).wrapping_add(0x7f) & 0xffff_ff80;
        e.mem.set_u32(router, block.wrapping_add(size));
        engine_core::typed_call!(crate::havok::FAMILY, 0x00ce_18f0, crate::havok::animation_and_ragdoll::hkaragdollinstance_state::hka_ragdoll_instance_get_pose_model_space(e,crate::word_as(objects),crate::word_as(block),crate::word_as(pose)));
        let matching = e.mem.u32(base + 0x248);
        let index = engine_core::typed_call!(crate::havok::FAMILY, 0x00ce_11f0, crate::havok::animation_and_ragdoll::hkaposematchingutility_group::hka_pose_matching_utility_find_best_candidate_pose_index(e,crate::word_as(matching),crate::word_as(block),crate::word_as(base + 8)); registers matching, block, base + 8)
            .u32();
        let score = e.mem.f32(base + 8);
        let limit = e.mem.f32(SCORE_LIMIT);
        let mut applies = false;
        if limit > score && index != e.mem.u32(base + 0x258) {
            e.mem.set_u32(base + 0x258, index);
            applies = index != 0xffff_ffff;
        }
        if applies {
            let applier = e.mem.u32(base + 0x250);
            engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x00cc_1420,
                crate::dispatch::unplaced_b_g4_b::bhk_pose_array_copy_pose(
                    e,
                    Ptr::new(applier),
                    Ptr::new(target),
                    Ptr::new(object),
                    index,
                )
            );
            e.mem.set_u32(base + 0xc, 3);
            e.mem.set_u8(flag, 1);
        } else if e.mem.u8(flag) == 0 {
            e.mem.set_u32(base + 0xc, 0);
            e.mem.set_u8(flag, 0);
            e.mem.set_u8(base + 4, 1);
        }
        let router = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c8_5750,
            crate::havok::agents::memory_router(e)
        );
        e.mem.set_u32(router, block);
    }
    let interval = x87_quiet(e.mem.f32(base + 0x280));
    let now = engine_core::typed_call!(crate::bs_core::FAMILY, 0x00aa_4d80, crate::bs_core::bsprecisiontimer::bs_precision_timer_get_timer(e); registers);
    e.mem.set_u32(base + 0x260, now.eax);
    e.mem.set_u32(base + 0x264, now.edx);
    let factor = e.global::<f32>(TICK_FACTOR);
    let elapsed = (x87_step(f64::from(factor)) * f64::from(interval)).value();
    let ticks = engine_core::typed_call!(crate::crt::FAMILY, 0x00ec_62f6,crate::crt::math::ftol2_x87(e,elapsed); registers elapsed);
    e.mem.set_u32(base + 0x268, ticks.eax);
    e.mem.set_u32(base + 0x26c, ticks.edx);
}

// Typed from 00c7bcb0
pub fn copy_pose_to_3d_rec(e: &mut Engine, root: u32, node: u32, transforms: Ptr) {
    e.with_stack(4, |e, name_ptr| {
        let name = name_ptr.addr();
        let held = e.mem.u32(node + 8);
        if held != e.mem.u32(NULL_STRING) {
            e.call(INTERLOCKED_INCREMENT, &args![held.wrapping_sub(8)]);
        }
        let kept = e.mem.u32(node + 8);
        e.mem.set_u32(name, kept);
        let mut source = node;
        if engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a3_05e0, crate::dispatch::unplaced_b_g2::fixed_string_equals_cstr(e, crate::word_as(name), crate::word_as(NAME_NON_ACCUM))) {
            source = e.mem.u32(node + 0x18);
        }
        let found = engine_core::typed_call!(
            crate::geometry::FAMILY,
            0x00c4_b470,
            crate::geometry::utilities::lookup_handle(
                e,
                crate::word_as(root),
                crate::word_as(name),
                crate::word_as(1u32)
            );
            words root, name, 1u32
        ).addr();
        if found != 0 {
            let mut record = vec![found];
            for index in 0..13 {
                record.push(e.mem.u32(found + 0x34 + 4 * index));
            }
            let slot = engine_core::typed_call!(crate::havok::FAMILY, 0x00c7_a730, crate::havok::operations::bhkragdollcontroller_update(e, crate::word_as(transforms)));
            let element = e
                .mem
                .u32(transforms.addr() + 4)
                .wrapping_add(slot.wrapping_mul(0x38));
            {let parameters=args![element, 1]; e.inline_helper().call(0x00c7_60f0,&parameters);};
            let element = e
                .mem
                .u32(transforms.addr() + 4)
                .wrapping_add(slot.wrapping_mul(0x38));
            for (index, value) in (0u32..).zip(record) {
                e.mem.set_u32(element + 4 * index, value);
            }
            for index in 0..9 {
                let value = e.mem.u32(source + 0x34 + 4 * index);
                e.mem.set_u32(found + 0x34 + 4 * index, value);
            }
            for offset in [0x58, 0x5c, 0x60] {
                let value = e.mem.u32(source + offset);
                e.mem.set_u32(found + offset, value);
            }
        }
        let group = e.vcall(node, 0xc, &args![]).u32();
        if group != 0 {
            let mut index = 0u32;
            while index < u32::from(e.mem.u16(group + 0xa6)) {
                let children = e.mem.u32(group + 0xa0);
                let child = e.mem.u32(children.wrapping_add(index.wrapping_mul(4)));
                if child != 0 {
                    typed_call!(crate::havok::FAMILY, 0x00c7_bcb0, crate::havok::ragdoll_motion::copy_pose_to_3d_rec(e, root, child, transforms); inline);
                }
                index += 1;
            }
        }
        let held = e.mem.u32(name);
        if held != e.mem.u32(NULL_STRING) {
            e.call(INTERLOCKED_DECREMENT, &args![held.wrapping_sub(8)]);
        }
    });
}

// Typed from 00c7beb0
pub fn release_item(e: &mut Engine, _this: u32, item: u32) {
    let held = e.mem.u32(item + 8);
    if held != 0 {
        release_reference(e, held);
        e.mem.set_u32(item + 8, 0);
    }
    if item == 0 {
        return;
    }
    let held = e.mem.u32(item + 8);
    if held != 0 {
        release_reference(e, held);
    }
    e.call(MEMORY_DEALLOCATE, &args![MEMORY_MANAGER, item]);
}

// Typed from 00c7c150
pub fn disable_ragdoll_anim(e: &mut Engine, this: Ptr, add_to_world: u8) {
    if e.hook_users(engine_core::extend::Hook::OnRagdoll) != 0 {
        e.site(0x00c7_c151, &[this.addr()]);
    }
    let base = this.addr();
    if e.mem.u8(base + 0x42) == 0 {
        return;
    }
    let previous = e.mem.u8(base + 0x222);
    e.mem.set_u8(base + 0x41, 0);
    e.mem.set_u8(base + 0x43, 0);
    e.mem.set_u8(base + 0x222, 0);
    if previous != 0 {
        e.mem.set_u8(base + 0x223, 1);
    }
    e.mem.set_u8(base + 0x21e, 0);
    e.mem.set_u8(base + 0xb3, 0);
    copy_vec(e, 0x010c_71b0, base + 0x120);
    copy_vec(e, 0x010c_71b0, base + 0x170);
    e.mem.set_u8(base + 0x180, 1);
    e.mem.set_u8(base + 0x130, 1);
    if e.mem.u8(base + 0x28d) != 0 {
        typed_call!(crate::havok::FAMILY, 0x00c7_b6a0, crate::havok::ragdoll_motion::set_ragdoll_feedback_active(e, this, 0); inline);
    }
    let owner = e.mem.u32(base + 0x2a4);
    if owner != 0 {
        let skeleton = e.mem.u32(owner + 0xc);
        let count = e.mem.i32(skeleton + 0x1c);
        for index in 0..count {
            let bones = e.mem.u32(base + 0xa4);
            let bone = e
                .mem
                .u32(bones.wrapping_add((index as u32).wrapping_mul(4)));
            let object = e.mem.u32(bone + 0x1c);
            if object != 0 {
                let found = e.vcall(object, 0x3c, &args![]).u32();
                if found != 0 {
                    e.mem.set_u8(found + 0x14, 0);
                }
            }
        }
    }
    e.mem.set_u8(base + 0xb2, 0);
    e.mem.set_f32(base + 0x1e8, 0.0);
    e.mem.set_u8(base + 0x1ec, 0);
    e.mem.set_f32(base + 0x1b8, 0.0);
    e.mem.set_u8(base + 0x1bc, 0);
    e.mem.set_u8(base + 0x221, 0);
    e.mem.set_f32(base + 0x290, 1.0);
    e.mem.set_u32(base + 0x228, 0);
    e.mem.set_u8(base + 0x28f, 0);
    e.mem.set_u32(base + 0x294, 0);
    if add_to_world != 0 {
        {
            let parameters = args![this, 1];
            e.inline_helper().call(0x00c7_a230, &parameters);
        };
    }
}

// Typed from 00c7c3a0
pub fn init_foot_ik(e: &mut Engine, this: Ptr, setup: u32) {
    let base = this.addr();
    let count = e.mem.u32(setup + 8);
    if count == 0 || e.mem.u8(base + 0x42) == 0 {
        return;
    }
    e.with_stack(FOOT_RECORD_SIZE, |e, record| {
        let record = record.addr();
        engine_core::typed_call!(crate::havok::FAMILY, 0x00cd_8920, crate::havok::animation_and_bounds::hkafootplacementiksolver_sweep::the_second_constructor_sets_words_vectors_and_floats(e,crate::word_as(record)));
        let succeeded = engine_core::typed_call!(crate::havok::FAMILY, 0x00c7_7ac0, crate::havok::ragdoll_controller_ops::bhkragdollcontroller_ragdoll_pose::resolve_leg_bones(e,crate::word_as(this),crate::word_as(record),crate::word_as(setup)));
        let mappers = e.mem.u32(base + 0x2a4);
        let skeleton = e.mem.u32(mappers + 0xc);
        if !succeeded {
            return;
        }
        let weight_bits = x87_quiet_bits(e.mem.u32(0x0126_7d90));
        let fill = e.mem.u32(0x0101_1d78);
        let third = e.mem.u32(0x0101_2068);
        e.mem.set_u32(record + 0x50, weight_bits);
        e.mem.set_u32(record, skeleton);
        for lanes_at in [0x30, 0x40] {
            for (lane, value) in (0u32..).zip([fill, fill, third, fill]) {
                e.mem.set_u32(record + lanes_at + 4 * lane, value);
            }
        }
        let router = engine_core::typed_call!(crate::havok::FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        let allocator = e.mem.u32(router + 0x10);
        let array = base + 0x22c;
        let mut capacity = e.mem.u32(array + 8) & 0x3fff_ffff;
        if (capacity as i32) < (count as i32) {
            capacity = capacity.wrapping_add(capacity);
            if (count as i32) >= (capacity as i32) {
                capacity = count;
            }
            engine_core::typed_call!(crate::havok::FAMILY, 0x00c9_08c0, crate::havok::world::reserve(e, crate::word_as(allocator), crate::word_as(array), crate::word_as(capacity), crate::word_as(0xd0u32)));
        }
        let size = e.mem.u32(array + 4);
        let mut missing = count.wrapping_sub(size) as i32;
        let mut element = size.wrapping_mul(0xd0).wrapping_add(e.mem.u32(array));
        while missing > 0 {
            if element != 0 {
                e.mem.set_f32(element + 4, 0.0);
                e.mem.set_u32(element, 0);
                e.mem.set_u16(element + 0xc0, 0xffff);
            }
            element = element.wrapping_add(0xd0);
            missing -= 1;
        }
        e.mem.set_u32(base + 0x230, count);
        let mut offset = 0u32;
        for index in 0..count {
            let names = e.mem.u32(setup + 4);
            let name = e.mem.u32(names + 4 * index);
            let world = e.mem.u32(base + 0x58);
            let found = find_object_by_name(e, world, name);
            let mut child = 0;
            if found != 0 {
                child = first_child(e, found);
            }
            let mut grandchild = 0;
            if child != 0 {
                grandchild = first_child(e, child);
            }
            let mut first_collision = 0;
            if found != 0 {
                first_collision = engine_core::typed_call!(crate::havok::FAMILY, 0x00c8_02d0, crate::havok::world_queries::bhk_util_functions_find_next_collision_object(e, crate::word_as(found)); registers found).u32();
            }
            let mut second_collision = 0;
            if child != 0 {
                second_collision = engine_core::typed_call!(crate::havok::FAMILY, 0x00c8_02d0, crate::havok::world_queries::bhk_util_functions_find_next_collision_object(e, crate::word_as(child)); registers child).u32();
            }
            let mut third_collision = 0;
            if grandchild != 0 {
                third_collision = engine_core::typed_call!(crate::havok::FAMILY, 0x00c8_02d0, crate::havok::world_queries::bhk_util_functions_find_next_collision_object(e, crate::word_as(grandchild)); registers grandchild).u32();
            }
            let info = typed_call!(crate::havok::FAMILY, 0x00c7_5180, crate::havok::ragdoll_motion::get_capsule_bone_shape_info(e, grandchild); inline);
            let weight = if info != 0 {
                x87_quiet(e.mem.f32(info + 4))
            } else {
                0.0
            };
            let weight_offset = e.mem.f64(WEIGHT_OFFSET);
            let adjusted = (x87_step(f64::from(weight)) + weight_offset).single();
            let ray_up = e.mem.f64(RAY_UP_OFFSET);
            e.mem
                .set_f32(record + 0x6c, (x87_step(f64::from(weight)) + ray_up).single());
            e.mem.set_f32(record + 0x70, adjusted);
            e.mem.set_f32(base + 0x244, adjusted);
            let first_name = collision_name(e, first_collision);
            let second_name = collision_name(e, second_collision);
            let third_name = collision_name(e, third_collision);
            if second_name != 0
                && third_name != 0
                && first_collision != second_collision
                && first_collision != third_collision
                && third_collision != second_collision
            {
                let lookups = [first_name, second_name, third_name].map(|name| {
                    word_as::<u16>(engine_core::typed_call!(crate::havok::FAMILY, 0x00cd_d390, crate::havok::animation_tracks::hka_skeleton_utils_find_bone_with_name(e, crate::word_as(skeleton), crate::word_as(name), crate::word_as(0u32)); registers skeleton, name, 0u32)
                        .u32())
                });
                for (lane, value) in (0u32..).zip(lookups) {
                    e.mem.set_u16(record + 4 + 2 * lane, value);
                }
                if lookups.iter().all(|&value| value != 0xffff) {
                    let router = engine_core::typed_call!(crate::havok::FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
                    let allocator = e.mem.u32(router + 0x10);
                    let block = e.vcall(allocator, 4, &args![0xf0u32]).u32();
                    e.mem.set_u16(block + 4, 0xf0);
                    let object = engine_core::typed_call!(crate::havok::FAMILY, 0x00cd_8820, crate::havok::animation_and_bounds::hkafootplacementiksolver_sdk::the_first_constructor_is_reachable_through_the_uniform_form(e,crate::word_as(block),crate::word_as(record)); registers block, record).u32();
                    let data = e.mem.u32(base + 0x22c);
                    e.mem.set_u32(data + offset, object);
                }
            }
            let mappers = e.mem.u32(base + 0x2a4);
            let mapper = e.mem.u32(mappers + 0x10);
            if mapper != 0 && e.mem.i32(mapper + 0x1c) > 0 {
                let mut position = 0i32;
                let mut at = 0u32;
                loop {
                    let mappers = e.mem.u32(base + 0x2a4);
                    let mapper = e.mem.u32(mappers + 0x10);
                    let records = e.mem.u32(mapper + 0x18);
                    let wanted = e.mem.u16(record + 8);
                    let current = records.wrapping_add(at);
                    if e.mem.u16(current) == wanted {
                        let data = e.mem.u32(base + 0x22c);
                        let target = e.mem.u16(current + 2);
                        e.mem.set_u16(data + offset + 0xc0, target);
                    }
                    let mappers = e.mem.u32(base + 0x2a4);
                    let mapper = e.mem.u32(mappers + 0x10);
                    position += 1;
                    at += 0x40;
                    if position >= e.mem.i32(mapper + 0x1c) {
                        break;
                    }
                }
            }
            offset += 0xd0;
        }
        let complete = (0..count).all(|index| {
            let data = e.mem.u32(base + 0x22c);
            e.mem.u32(data + 0xd0 * index) != 0
        });
        if !complete {
            for index in 0..count {
                let data = e.mem.u32(base + 0x22c);
                let object = e.mem.u32(data + 0xd0 * index);
                if object != 0 {
                    e.call(ELEMENT_DESTRUCT, &args![object]);
                }
            }
            e.mem.set_u32(base + 0x230, 0);
        }
        e.mem.set_u8(base + 0x21f, u8::from(complete));
    });
}

// Typed from 00c7c870
pub fn do_ragdoll_feedback(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    let now = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::bs_core::FAMILY,
        0x00aa_4d80,
        crate::bs_core::bsprecisiontimer::bs_precision_timer_get_timer(e)
    ))
    .u64() as i64;
    let started =
        (u64::from(e.mem.u32(base + 0x2ac)) << 32 | u64::from(e.mem.u32(base + 0x2a8))) as i64;
    let limit =
        (u64::from(e.mem.u32(base + 0x2b4)) << 32 | u64::from(e.mem.u32(base + 0x2b0))) as i64;
    if now.wrapping_sub(started) > limit {
        typed_call!(crate::havok::FAMILY, 0x00c7_b6a0, crate::havok::ragdoll_motion::set_ragdoll_feedback_active(e, this, 0); inline);
        return;
    }
    let list = e.mem.u32(base + 0x48);
    let skeleton = e.mem.u32(list + 0x2c);
    let count = e.mem.u32(skeleton + 0x1c);
    let rounded = count.wrapping_mul(0x30).wrapping_add(0x7f) & 0xffff_ff80;
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let first = e.mem.u32(router);
    e.mem.set_u32(router, first.wrapping_add(rounded));
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let second = e.mem.u32(router);
    e.mem.set_u32(router, second.wrapping_add(rounded));
    engine_core::typed_call!(crate::havok::FAMILY, 0x00ce_18f0, crate::havok::animation_and_ragdoll::hkaragdollinstance_state::hka_ragdoll_instance_get_pose_model_space(e,crate::word_as(list),crate::word_as(second),crate::word_as(base + 0x10)));
    let parents = e.mem.u32(skeleton + 0xc);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00cd_def0,
        crate::dispatch::forward::hka_skeleton_utils_transform_model_pose_to_local_pose(
            e,
            crate::word_as(count),
            crate::word_as(parents),
            crate::word_as(second),
            crate::word_as(first)
        )
    );
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    e.mem.set_u32(router, second);
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let first_pose_block = e.mem.u32(router);
    e.mem
        .set_u32(router, first_pose_block.wrapping_add(rounded));
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let model_block = e.mem.u32(router);
    e.mem.set_u32(router, model_block.wrapping_add(rounded));
    let parents = e.mem.u32(skeleton + 0xc);
    let skeleton_local = e.mem.u32(skeleton + 0x24);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00cd_dcf0,
        crate::dispatch::forward::hka_skeleton_utils_transform_local_pose_to_model_pose(
            e,
            crate::word_as(count),
            crate::word_as(parents),
            crate::word_as(skeleton_local),
            crate::word_as(model_block)
        )
    );
    let skeleton_local = e.mem.u32(skeleton + 0x24);
    let pose = e.mem.u32(base + 0x88);
    let synced = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cd_a8d0,
        crate::havok::lifecycle::hka_pose_get_synced_pose_model_space(e, crate::word_as(pose))
    );
    let owner = e.mem.u32(base + 0x2a4);
    let mapper = e.mem.u32(owner + 0x10);
    let synced_pose = e.mem.u32(synced);
    engine_core::typed_call!(crate::havok::FAMILY, 0x00ce_3a00, crate::havok::animation_and_ragdoll::hkaskeletonmapper_numeric::hka_skeleton_mapper_map_pose(e,crate::word_as(mapper),crate::word_as(synced_pose),crate::word_as(skeleton_local),crate::word_as(model_block),crate::word_as(2u32)));
    let parents = e.mem.u32(skeleton + 0xc);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00cd_def0,
        crate::dispatch::forward::hka_skeleton_utils_transform_model_pose_to_local_pose(
            e,
            crate::word_as(count),
            crate::word_as(parents),
            crate::word_as(model_block),
            crate::word_as(first_pose_block)
        )
    );
    let list = e.mem.u32(base + 0x48);
    let bodies = e.mem.i32(list + 0xc);
    for body in 0..bodies.max(0) {
        let owner = e.mem.u32(base + 0x2a4);
        let table = e.mem.u32(owner + 0x18);
        let size = e.mem.u32(table + 0x48);
        let mut found = None;
        let mut index = 0u32;
        while index < size {
            let data = e.mem.u32(table + 0x44);
            if data != 0 && e.mem.u16(data + 2 * index) == word_as(body) {
                found = Some(index);
                break;
            }
            index += 1;
        }
        if let Some(index) = found {
            if index != 0xffff_ffff {
                let weight = x87_quiet_bits(e.mem.u32(base + 0x290));
                let rotation = 0x10 + 0x30 * body as u32;
                let from = first + rotation;
                let to = first_pose_block + rotation;
                e.with_stack(0x10, |e, result| {
                    let result = result.addr();
                    engine_core::typed_call!(
                        crate::havok::FAMILY,
                        0x00cb_2850,
                        crate::havok::world_utilities::hkquaternion_vector::hk_quaternion_set_slerp(
                            e,
                            crate::word_as(result),
                            crate::word_as(from),
                            crate::word_as(to),
                            crate::word_as(weight)
                        )
                    );
                    copy_vec(e, result, to);
                });
            }
        }
    }
    let parents = e.mem.u32(skeleton + 0xc);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00cd_dcf0,
        crate::dispatch::forward::hka_skeleton_utils_transform_local_pose_to_model_pose(
            e,
            crate::word_as(count),
            crate::word_as(parents),
            crate::word_as(first_pose_block),
            crate::word_as(model_block)
        )
    );
    let pose = e.mem.u32(base + 0x88);
    let access = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cd_a4b0,
        crate::havok::lifecycle::hka_pose_access_synced_pose_model_space(e, crate::word_as(pose))
    );
    let model_pose = e.mem.u32(access);
    let pose = e.mem.u32(base + 0x88);
    let synced = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cd_b290,
        crate::havok::lifecycle::hka_pose_get_synced_pose_local_space(e, crate::word_as(pose))
    );
    let local_pose = e.mem.u32(synced);
    let owner = e.mem.u32(base + 0x2a4);
    let mapper = e.mem.u32(owner + 0x14);
    engine_core::typed_call!(crate::havok::FAMILY, 0x00ce_3a00, crate::havok::animation_and_ragdoll::hkaskeletonmapper_numeric::hka_skeleton_mapper_map_pose(e,crate::word_as(mapper),crate::word_as(model_block),crate::word_as(local_pose),crate::word_as(model_pose),crate::word_as(2u32)));
    let pose = e.mem.u32(base + 0x88);
    engine_core::typed_call!(crate::havok::FAMILY, 0x00cd_9fe0, crate::havok::runtime_helpers::support_90_sets_every_word_to_one_and_flags_the_object_sdk::sets_every_word_to_one_and_flags_the_object(e,crate::word_as(pose)));
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    e.mem.set_u32(router, model_block);
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    e.mem.set_u32(router, first_pose_block);
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    e.mem.set_u32(router, first);
}

// Typed from 00c7cb50
pub fn update_debug_lines(e: &mut Engine, this: Ptr, stage: u32) {
    let base = this.addr();
    let world = e.mem.u32(base + 0x58);
    let scale = x87_quiet(e.mem.f32(world + 0x98));
    let inverse_scale = to_float(1.0f64 / f64::from(scale));
    let owner = e.mem.u32(base + 0x84);
    if owner == 0 {
        return;
    }
    let entries = e.mem.u32(owner + 0xa0);
    let entry = e.mem.u32(entries.wrapping_add(stage.wrapping_mul(4)));
    let lines = e.vcall(entry, 0xc, &args![]).u32();
    if e.mem.u8(entry + 0x30) & 1 != 0 {
        return;
    }
    let first = e.mem.u32(base + 0x58);
    prepare_line_object(e, first);
    let second = e.mem.u32(base + 0x84);
    prepare_line_object(e, second);
    prepare_line_object(e, lines);
    let mappers = e.mem.u32(base + 0x2a4);
    let skeleton = if stage == 1 {
        e.mem.u32(mappers + 8)
    } else {
        e.mem.u32(mappers + 0xc)
    };
    let count = e.mem.u32(skeleton + 0x1c);
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let allocator = e.mem.u32(router + 0x10);
    let (block, flags) = if count != 0 {
        let (block, bytes) = e.with_stack(4, |e, requested| {
            let requested = requested.addr();
            e.mem.set_u32(requested, count.wrapping_mul(0x30));
            let block = e.vcall(allocator, 0xc, &args![requested]).u32();
            (block, e.mem.i32(requested))
        });
        let capacity = bytes / 0x30;
        (
            block,
            if capacity == 0 {
                0x8000_0000
            } else {
                capacity as u32
            },
        )
    } else {
        (0, 0x8000_0000)
    };
    let list = e.mem.u32(base + 0x48);
    engine_core::typed_call!(crate::havok::FAMILY, 0x00ce_18f0, crate::havok::animation_and_ragdoll::hkaragdollinstance_state::hka_ragdoll_instance_get_pose_model_space(e,crate::word_as(list),crate::word_as(block),crate::word_as(base + 0x10)));
    let access = if stage == 1 {
        0
    } else {
        let pose = e.mem.u32(base + 0x88);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cd_a4b0,
            crate::havok::lifecycle::hka_pose_access_synced_pose_model_space(
                e,
                crate::word_as(pose)
            )
        )
    };
    let mut line_offset = 0u32;
    for bone in 0..count {
        let parents = e.mem.u32(skeleton + 0xc);
        let parent = e.mem.i16(parents + 2 * bone);
        if parent == -1 {
            continue;
        }
        let line_objects = e.mem.u32(lines + 0xa0);
        let line = e.mem.u32(line_objects.wrapping_add(line_offset));
        if line == 0 {
            continue;
        }
        prepare_line_object(e, line);
        if stage == 1 {
            let weight = x87_quiet_bits(e.mem.u32(LINE_DEFAULT_WEIGHT));
            let one = x87_store32(1.0);
            let mut color = [0, weight, one, one];
            let list = e.mem.u32(base + 0x48);
            let table = e.mem.u32(list + 0x20);
            let slot = e.mem.i32(table.wrapping_add(bone.wrapping_mul(4)));
            let entries = e.mem.u32(list + 8);
            if slot >= 0
                && e.mem
                    .u32(entries.wrapping_add((slot as u32).wrapping_mul(4)))
                    != 0
            {
                let body = e
                    .call(0x00c7_6220, &engine_core::args![Ptr::<()>::new(list), bone])
                    .u32();
                let active = e.with_stack(4, |e, out| {
                    let out = out.addr();
                    engine_core::typed_call!(
                        crate::havok::FAMILY,
                        0x00c7_61f0,
                        crate::havok::methods::bhkragdollcontroller_initialize_offset(
                            e,
                            crate::word_as(Ptr::<()>::new(body)),
                            crate::word_as(Ptr::<()>::new(out))
                        )
                    );
                    e.mem.u8(out) != 0
                });
                if active {
                    color = [0, 4, 8, 12].map(|offset| e.mem.u32(LINE_ACTIVE_COLOR + offset));
                }
            }
            let geometry = e.mem.u32(line + 0xb8);
            let target = e.mem.u32(geometry + 0x28);
            for (lane, value) in (0u32..).zip(color) {
                e.mem.set_u32(target + 4 * lane, value);
            }
            let geometry = e.mem.u32(line + 0xb8);
            let target = e.mem.u32(geometry + 0x28);
            for (lane, value) in (0u32..).zip(color) {
                e.mem.set_u32(target + 0x10 + 4 * lane, value);
            }
        }
        let poses = if stage == 1 { block } else { e.mem.u32(access) };
        let parents = e.mem.u32(skeleton + 0xc);
        let parent = i32::from(e.mem.i16(parents + 2 * bone));
        let parent_offset = (parent as u32).wrapping_mul(0x30);
        let parent_lanes = load4(e, poses.wrapping_add(parent_offset));
        let from = mul4([inverse_scale; 4], parent_lanes);
        let own_lanes = load4(e, poses.wrapping_add(0x30 * bone));
        let to = mul4(own_lanes, [inverse_scale; 4]);
        let vertices = e.with_stack(0x40, |e, scratch| {
            let scratch = scratch.addr();
            store4(e, scratch, from);
            store4(e, scratch + 0x10, to);
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0045_8620,
                crate::cell_refs::tes_p2::fn_00458620(
                    e,
                    crate::word_as(scratch + 0x20),
                    crate::word_as(scratch)
                )
            );
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0045_8620,
                crate::cell_refs::tes_p2::fn_00458620(
                    e,
                    crate::word_as(scratch + 0x2c),
                    crate::word_as(scratch + 0x10)
                )
            );
            [0, 4, 8, 12, 16, 20].map(|offset| e.mem.u32(scratch + 0x20 + offset))
        });
        let geometry = e.mem.u32(line + 0xb8);
        let data = e.mem.u32(geometry + 0x20);
        e.mem.set_u32(data, vertices[0]);
        e.mem.set_u32(data + 4, vertices[1]);
        e.mem.set_u32(data + 0xc, vertices[3]);
        e.mem.set_u32(data + 8, vertices[2]);
        e.mem.set_u32(data + 0x10, vertices[4]);
        e.mem.set_u32(data + 0x14, vertices[5]);
        line_offset += 4;
    }
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let allocator = e.mem.u32(router + 0x10);
    if flags & 0x8000_0000 == 0 {
        e.vcall(
            allocator,
            0x10,
            &args![block, (flags & 0x3fff_ffff).wrapping_mul(0x30)],
        );
    }
}

// Typed from 00c7d030
pub fn update_ragdoll_rigid_bodies(e: &mut Engine, this: Ptr, source: u32) {
    let base = this.addr();
    let list = e.mem.u32(base + 0x48);
    let skeleton = e.mem.u32(list + 0x2c);
    let count = e.mem.i32(skeleton + 0x1c);
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let rounded = (count as u32).wrapping_mul(0x30).wrapping_add(0x7f) & 0xffff_ff80;
    let first = e.mem.u32(router);
    e.mem.set_u32(router, first.wrapping_add(rounded));
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let second = e.mem.u32(router);
    e.mem.set_u32(router, second.wrapping_add(rounded));
    let saved_mode = e.mem.u32(base + 0xc);
    if e.mem.u8(base + 0x44) != 0 {
        e.mem.set_u32(base + 0xc, 1);
    }
    if e.mem.u8(base + 4) != 0 {
        typed_call!(crate::havok::FAMILY, 0x00c7_a380, crate::havok::ragdoll_motion::stop_motors(e, list); inline);
        e.mem.set_u8(base + 4, 0);
    }
    if source == 0 {
        let parents = e.mem.u32(skeleton + 0xc);
        let local = e.mem.u32(skeleton + 0x24);
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00cd_dcf0,
            crate::dispatch::forward::hka_skeleton_utils_transform_local_pose_to_model_pose(
                e,
                crate::word_as(count as u32),
                crate::word_as(parents),
                crate::word_as(local),
                crate::word_as(second)
            )
        );
        let local = e.mem.u32(skeleton + 0x24);
        let synced_owner = e.mem.u32(base + 0x88);
        let synced = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cd_a8d0,
            crate::havok::lifecycle::hka_pose_get_synced_pose_model_space(
                e,
                crate::word_as(synced_owner)
            )
        );
        let synced_pose = e.mem.u32(synced);
        let owner = e.mem.u32(base + 0x2a4);
        let mapper = e.mem.u32(owner + 0x10);
        engine_core::typed_call!(crate::havok::FAMILY, 0x00ce_3a00, crate::havok::animation_and_ragdoll::hkaskeletonmapper_numeric::hka_skeleton_mapper_map_pose(e,crate::word_as(mapper),crate::word_as(synced_pose),crate::word_as(local),crate::word_as(second),crate::word_as(2u32)));
        if e.mem.u32(base + 0xc) != 1 {
            let parents = e.mem.u32(skeleton + 0xc);
            engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x00cd_def0,
                crate::dispatch::forward::hka_skeleton_utils_transform_model_pose_to_local_pose(
                    e,
                    crate::word_as(count as u32),
                    crate::word_as(parents),
                    crate::word_as(second),
                    crate::word_as(first)
                )
            );
        }
    } else if count > 0 {
        for index in 0..count as u32 {
            copy_vec(e, source + 0x30 * index, first + 0x30 * index);
            copy_vec(e, source + 0x30 * index + 0x10, first + 0x30 * index + 0x10);
            copy_vec(e, source + 0x30 * index + 0x20, first + 0x30 * index + 0x20);
        }
    }
    match e.mem.u32(base + 0xc) {
        1 => {
            engine_core::typed_call!(crate::havok::FAMILY, 0x00ce_1ad0, crate::havok::animation_and_ragdoll::hkaragdollinstance_vector::placing_the_bodies_sets_their_transform_and_stops_the_ones_that_move(e,crate::word_as(list),crate::word_as(second),crate::word_as(base + 0x10)));
        }
        2 => drive_rigid_bodies(e, this, list, count, first, second),
        3 => {
            typed_call!(crate::havok::FAMILY, 0x00c7_a2d0, crate::havok::ragdoll_motion::start_motors(e, list); inline);
            typed_call!(crate::havok::FAMILY, 0x00c7_a410, crate::havok::ragdoll_motion::drive_to_pose(e, list, first); inline);
            e.mem.set_u32(base + 0xc, 0);
        }
        _ => {}
    }
    if e.mem.u8(base + 0x44) != 0 {
        e.mem.set_u32(base + 0xc, saved_mode);
        e.mem.set_u8(base + 0x44, 0);
    }
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    e.mem.set_u32(router, second);
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    e.mem.set_u32(router, first);
}

// Typed from 00c7d3b0
pub fn copy_pose_to_3d(
    e: &mut Engine,
    object: u32,
    node: u32,
    transforms: Ptr,
    moved: u32,
    motion: u32,
) {
    let collision = engine_core::typed_call!(crate::havok::FAMILY, 0x00c8_02d0, crate::havok::world_queries::bhk_util_functions_find_next_collision_object(e, crate::word_as(object)); registers object).u32();
    let flag = if collision != 0 {
        let flags = e.mem.u16(collision + 0xc);
        u8::from(flags & 0x20 != 0 && (word_as::<u8>(flags) >> 6) & 1 == 0)
    } else {
        0
    };
    e.mem.set_u8(moved, flag);
    if flag != 0 {
        engine_core::typed_call!(crate::havok::FAMILY, 0x00c8_0330, crate::havok::world_queries::bhk_util_functions_set_c_o_use_vel(e, crate::word_as(0u32), crate::word_as(object)); registers 0u32, object);
    }
    if collision != 0 {
        let body = e.mem.u32(collision + 0x10);
        let kind = if body != 0 {
            let body = e.mem.u32(body + 8);
            if body != 0 {
                u32::from(e.mem.u8(body + 0xe8))
            } else {
                5
            }
        } else {
            5
        };
        e.mem.set_u32(motion, kind);
    }
    if e.mem.u32(motion) != 4 {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c6_a350,
            crate::havok::display_streams::bhk_world_set_motion(
                e,
                crate::word_as(object),
                crate::word_as(4u32),
                crate::word_as(1u32),
                crate::word_as(0u32),
                crate::word_as(1u32)
            )
        ; words object, 4u32, 1u32, 0u32, 1u32);
    }
    if object != 0 && node != 0 {
        typed_call!(crate::havok::FAMILY, 0x00c7_bcb0, crate::havok::ragdoll_motion::copy_pose_to_3d_rec(e, object, node, transforms); inline);
        e.with_stack(0xc, |e, record_ptr| {
            let record = record_ptr.addr();
            e.mem.set_f32(record, 0.0);
            for offset in 4..9 {
                e.mem.set_u8(record + offset, 0);
            }
            engine_core::typed_call!(
                crate::scene::FAMILY,
                0x00a5_9c60,
                crate::scene::walk::update(e, crate::word_as(object), crate::word_as(record))
            );
        });
    }
}

// Typed from 00c7d630
pub fn do_ragdoll_anim(e: &mut Engine, this: Ptr, _unused: u32) {
    let base = this.addr();
    if e.mem.u8(base + 0x43) != 0
        && e.mem.u8(base + 0xb3) == 0
        && e.mem.u8(base + 0x222) == 0
        && e.mem.u8(base + 0x21e) == 0
        && e.mem.u8(base + 0x28e) == 0
    {
        e.mem.set_u8(base + 0x43, 0);
        e.mem.set_u8(base + 0x41, 0);
    }
    if e.mem.u8(0x0126_7c28) == 0 || e.mem.u8(base + 0x41) == 0 {
        return;
    }
    let world = e.mem.u32(base + 0x58);
    let owner = e.mem.u32(world + 0x18);
    let transform = base + 0x10;
    e.with_stack(0x34, |e, record| {
        let record = record.addr();
        engine_core::typed_call!(crate::dispatch::FAMILY, 0x0062_c250, crate::dispatch::math::compose(e, crate::word_as(owner + 0x68), crate::word_as(record), crate::word_as(world + 0x34)));
        e.with_stack(0x24, |e, result| {
            let product = e
                .call(MATRIX_MULTIPLY, &args![base + 0x60, result, record])
                .u32();
            for index in 0..9 {
                let value = e.mem.u32(product + 4 * index);
                e.mem.set_u32(record + 4 * index, value);
            }
        });
        e.mem.set_f32(record + 0x30, 1.0);
        typed_call!(crate::havok::FAMILY, 0x00c7_4dd0, crate::havok::ragdoll_motion::ni2hk_ov2(e, Ptr::new(transform), Ptr::new(record)); inline);
    });
    if e.mem.u8(base + 0x40) == 0 {
        typed_call!(crate::havok::FAMILY, 0x00c7_9680, crate::havok::ragdoll_motion::get_sg_pose_local_space(e, this); inline);
        typed_call!(crate::havok::FAMILY, 0x00c7_cb50, crate::havok::ragdoll_motion::update_debug_lines(e, this, 0); inline);
        if e.mem.u8(0x0126_7c34) != 0
            && (e.mem.u8(base + 0x222) != 0 || e.mem.u8(base + 0x223) != 0)
        {
            typed_call!(crate::havok::FAMILY, 0x00c7_6350, crate::havok::ragdoll_motion::do_foot_ik(e, this, transform); inline);
        }
        if e.mem.u8(0x0126_7c40) != 0 && e.mem.u8(base + 0x21e) != 0 {
            typed_call!(crate::havok::FAMILY, 0x00c7_51f0, crate::havok::ragdoll_motion::do_grab_ik(e, this, transform); inline);
        }
        if e.mem.u8(0x0126_7c4c) != 0 && e.mem.u8(base + 0xb3) != 0 {
            engine_core::typed_call!(crate::havok::FAMILY, 0x00c7_aa60, crate::havok::ragdoll_look_at::bhkragdollcontroller_ragdoll_pose::bhk_ragdoll_controller_do_look_at_ik(e,crate::word_as(base),crate::word_as(transform)));
        }
    }
    let list = e.mem.u32(base + 0x48);
    let skeleton = e.mem.u32(list + 0x2c);
    let count = e.mem.u32(skeleton + 0x1c);
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let rounded = count.wrapping_mul(0x30).wrapping_add(0x7f) & 0xffff_ff80;
    let cursor = e.mem.u32(router);
    e.mem.set_u32(router, cursor.wrapping_add(rounded));
    let source = if e.mem.u8(0x0126_7c64) != 0 && e.mem.u8(base + 0x256) != 0 {
        e.with_stack(4, |e, flag| {
            let flag = flag.addr();
            e.mem.set_u8(flag, 0);
            typed_call!(crate::havok::FAMILY, 0x00c7_ba50, crate::havok::ragdoll_motion::do_pose_matching(e, this, transform, cursor, flag); inline);
            if e.mem.u8(flag) != 0 {
                cursor
            } else {
                0
            }
        })
    } else {
        0
    };
    typed_call!(crate::havok::FAMILY, 0x00c7_d030, crate::havok::ragdoll_motion::update_ragdoll_rigid_bodies(e, this, source); inline);
    typed_call!(crate::havok::FAMILY, 0x00c7_cb50, crate::havok::ragdoll_motion::update_debug_lines(e, this, 1); inline);
    if e.mem.u8(base + 0x40) == 0 {
        if e.mem.u8(0x0126_7c58) != 0 && e.mem.u8(base + 0x28e) != 0 {
            typed_call!(crate::havok::FAMILY, 0x00c7_c870, crate::havok::ragdoll_motion::do_ragdoll_feedback(e, this); inline);
        }
        typed_call!(crate::havok::FAMILY, 0x00c7_cb50, crate::havok::ragdoll_motion::update_debug_lines(e, this, 2); inline);
        typed_call!(crate::havok::FAMILY, 0x00c7_9a50, crate::havok::ragdoll_motion::set_sg_pose_local_space(e, this); inline);
    }
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    e.mem.set_u32(router, cursor);
}

// Typed from 00c7d900
pub fn destroy_controller_members(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.mem.set_u32(base, CONTROLLER_DERIVED_VTABLE);
    let mut remaining = e.mem.i32(base + 0x230);
    if remaining > 0 {
        let mut offset = 0u32;
        while remaining != 0 {
            let table = e.mem.u32(base + 0x22c);
            let element = e.mem.u32(table.wrapping_add(offset));
            e.call(ELEMENT_DESTRUCT, &args![element]);
            offset = offset.wrapping_add(0xd0);
            remaining = remaining.wrapping_sub(1);
        }
    }
    e.mem.set_u32(base + 0x230, 0);
    let rigid_bodies = e.mem.u32(base + 0x4c);
    if rigid_bodies != 0 {
        engine_core::typed_call!(crate::havok::FAMILY, 0x00cd_b6f0, crate::havok::animation_and_ragdoll::hkaragdollrigidbodycontroller_simulation_records::release_ragdoll_arrays(e,crate::word_as(rigid_bodies)));
        let router = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c8_5750,
            crate::havok::agents::memory_router(e)
        );
        let allocator = e.mem.u32(router + 0x10);
        e.vcall(allocator, 8, &args![rigid_bodies, 0x48u32]);
    }
    let list = e.mem.u32(base + 0x48);
    if list != 0 {
        e.call(ELEMENT_DESTRUCT, &args![list]);
    }
    for field in [0x54, 0x88] {
        let object = e.mem.u32(base + field);
        if object != 0 {
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00c7_c030,
                crate::havok::components::bhkragdollcontroller_update_offset(
                    e,
                    crate::word_as(Ptr::<()>::new(object))
                )
            );
            let router = engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00c8_5750,
                crate::havok::agents::memory_router(e)
            );
            let allocator = e.mem.u32(router + 0x10);
            e.vcall(allocator, 8, &args![object, 0x38u32]);
        }
    }
    let name = e.mem.u32(base + 0x24c);
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00e9_2760,
        crate::shader::d3d_shader_factory::pointer_map_get_at_ref(
            e,
            Ptr::new(POSE_LOADER),
            name,
            Ptr::new(base + 0x250),
        )
    );
    let candidates = e.mem.u32(base + 0x250);
    if candidates != 0 && e.mem.u32(candidates + 4) == 2 {
        let name = e.mem.u32(base + 0x24c);
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00e9_1fd0,
            crate::dispatch::object_callbacks::remove_at_get_slot(
                e,
                crate::word_as(POSE_LOADER),
                crate::word_as(name)
            )
        );
    }
    let owner = e.mem.u32(base + 0x2a4);
    if owner != 0 && e.mem.u32(owner + 4) == 2 {
        let name = e.mem.u32(base + 0x2a0);
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00e9_1fd0,
            crate::dispatch::object_callbacks::remove_at_get_slot(
                e,
                crate::word_as(SECOND_LOADER),
                crate::word_as(name)
            )
        );
    }
    let owner = e.mem.u32(base + 0x2a4);
    if owner != 0 {
        release_reference(e, owner);
        e.mem.set_u32(base + 0x2a4, 0);
    }
    let candidates = e.mem.u32(base + 0x250);
    if candidates != 0 {
        release_reference(e, candidates);
        e.mem.set_u32(base + 0x250, 0);
    }
    let matching = e.mem.u32(base + 0x248);
    if matching != 0 {
        release_havok_array(e, matching, 0x20);
        let router = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c8_5750,
            crate::havok::agents::memory_router(e)
        );
        let allocator = e.mem.u32(router + 0x10);
        e.vcall(allocator, 8, &args![matching, 0x30u32]);
    }
    let owner = e.mem.u32(base + 0x2a4);
    if owner != 0 {
        release_reference(e, owner);
    }
    let name = e.mem.u32(base + 0x2a0);
    if name != e.mem.u32(NULL_STRING) {
        e.call(INTERLOCKED_DECREMENT, &args![name.wrapping_sub(8)]);
    }
    let candidates = e.mem.u32(base + 0x250);
    if candidates != 0 {
        release_reference(e, candidates);
    }
    let name = e.mem.u32(base + 0x24c);
    if name != e.mem.u32(NULL_STRING) {
        e.call(INTERLOCKED_DECREMENT, &args![name.wrapping_sub(8)]);
    }
    release_havok_array(e, base + 0x22c, 0xd0);
    let member = base + 0xa0;
    let storage = e.mem.u32(member + 4);
    e.mem.set_u32(member, ARRAY_BASE_VTABLE);
    if storage != 0 {
        e.vcall(member, 8, &args![storage]);
        e.mem.set_u32(member + 4, 0);
        e.mem.set_u32(member + 0xc, 0);
        e.mem.set_u32(member + 8, 0);
    }
    release_havok_array(e, base + 0x94, 0x30);
    let reference = e.mem.u32(base + 0x84);
    if reference != 0 {
        release_reference(e, reference);
    }
    e.mem.set_u32(base, CONTROLLER_BASE_VTABLE);
}

// Typed from 00c7de60
pub fn init_look_ik(e: &mut Engine, this: Ptr, name: u32) {
    let base = this.addr();
    if e.mem.u8(base + 0x42) == 0 {
        return;
    }
    let pose = e.mem.u32(base + 0x88);
    let found: u8 = word_as(engine_core::typed_call!(crate::havok::FAMILY, 0x00c7_9340, crate::havok::ragdoll_motion::init_bone_params(e, crate::word_as(base), crate::word_as(pose), crate::word_as(name), 1u32); registers base, pose, name, 1u32).u32());
    if found != 0 {
        e.mem.set_u32(base + 0x194, 1);
        if e.mem.u8(base + 0x190) != 0 {
            let mappers = e.mem.u32(base + 0x2a4);
            if e.mem.u32(mappers + 0x1c) == 0 {
                build_look_ik_skeleton(e, base);
            }
            let pose = build_look_ik_pose(e, base);
            e.mem.set_u32(base + 0x54, pose);
            engine_core::typed_call!(crate::havok::FAMILY, 0x00cd_a110, crate::havok::animation_tracks::hka_pose_set_to_reference_pose(e, crate::word_as(pose)); registers pose);
            let pose = e.mem.u32(base + 0x54);
            engine_core::typed_call!(crate::havok::FAMILY, 0x00cd_a340, crate::havok::animation_tracks::hka_pose_sync_model_space(e, crate::word_as(pose)); registers pose);
            let fill = e.mem.u32(VECTOR_FILL);
            let one = e.mem.u32(VECTOR_THIRD);
            e.mem.set_u16(base + 0xf4, 1);
            let pose = e.mem.u32(base + 0x54);
            for offset in [0x100, 0x110] {
                for (lane, bits) in (0u32..).zip([fill, one, fill, fill]) {
                    e.mem.set_u32(base + offset + 4 * lane, bits);
                }
            }
            e.mem.set_u16(base + 0xf6, 0);
            e.mem.set_u32(base + 0xf0, pose);
            e.mem.set_u32(base + 0x194, 0);
        }
    }
    e.mem.set_u8(base + 0xb0, found);
}

// Typed from 00c7e3b0
pub fn create_skeleton_pose(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    let root = e.mem.u32(base + 0x58);
    if root == 0 {
        return;
    }
    e.with_stack(0x20, |e, frame| {
        let records = frame.addr();
        let map = records + 0x10;
        let collision = engine_core::typed_call!(crate::havok::FAMILY, 0x00c8_02d0, crate::havok::world_queries::bhk_util_functions_find_next_collision_object(e, crate::word_as(root)); registers root).u32();
        let node = e.mem.u32(collision + 8);
        e.mem.set_u32(records, BONE_ARRAY_VTABLE);
        e.mem.set_u32(records + 4, 0);
        e.mem.set_u32(records + 8, 0);
        e.mem.set_u32(records + 0xc, 0);
        e.mem.set_u32(map, NODE_MAP_BASE_VTABLE);
        e.mem.set_u32(map + 4, 0x25);
        e.mem.set_u32(map + 0xc, 0);
        let table = typed_call!(crate::dispatch::FAMILY, 0x00aa_1070, crate::dispatch::runtime_objects::allocate_bytes(e, 0x94u32)).addr();
        e.mem.set_u32(map + 8, table);
        let table_bytes = e.mem.u32(map + 4).wrapping_mul(4);
        engine_core::typed_call!(crate::crt::FAMILY, 0x00ec_61c0, crate::crt::mem::memset(e, crate::word_as(table), 0u32, crate::word_as(table_bytes)));
        e.mem.set_u32(map, NODE_MAP_VTABLE);
        typed_call!(crate::havok::FAMILY, 0x00c7_b4f0, crate::havok::ragdoll_motion::collect_collision_nodes(e, this, node, records, map); inline);
        let mappers = e.mem.u32(base + 0x2a4);
        if e.mem.u32(mappers + 0xc) == 0 {
            build_skeleton(e, base, records);
        }
        let used = e.mem.u32(records + 8);
        for index in 0..used {
            let data = e.mem.u32(records + 4);
            let record = e.mem.u32(data + 4 * index);
            if record != 0 {
                let pad = u32::from(e.mem.u8(record - 1));
                e.call(MEMORY_DEALLOCATE, &args![MEMORY_MANAGER, record - pad]);
            }
        }
        let data = e.mem.u32(records + 4);
        if data != 0 {
            e.vcall(records, 8, &args![data]);
            e.mem.set_u32(records + 4, 0);
            e.mem.set_u32(records + 0xc, 0);
            e.mem.set_u32(records + 8, 0);
        }
        let pose = build_pose(e, base);
        e.mem.set_u32(base + 0x88, pose);
        engine_core::typed_call!(crate::havok::FAMILY, 0x00cd_a110, crate::havok::animation_tracks::hka_pose_set_to_reference_pose(e, crate::word_as(pose)); registers pose);
        let mappers = e.mem.u32(base + 0x2a4);
        let skeleton = e.mem.u32(mappers + 0xc);
        let bones = e.mem.u32(skeleton + 0x1c);
        grow_array(e, base + 0x94, bones, 0x30);
        e.mem.set_u32(base + 0x98, bones);
        e.mem.set_u32(map, NODE_MAP_VTABLE);
        engine_core::typed_call!(crate::dispatch::FAMILY, 0x00b6_01a0, crate::dispatch::object_callbacks::remove_all_initialize_bucket_count(e, crate::word_as(map)));
        e.mem.set_u32(map, NODE_MAP_BASE_VTABLE);
        engine_core::typed_call!(crate::dispatch::FAMILY, 0x00b6_01a0, crate::dispatch::object_callbacks::remove_all_initialize_bucket_count(e, crate::word_as(map)));
        let table = e.mem.u32(map + 8);
        engine_core::typed_call!(crate::dispatch::FAMILY, 0x00aa_10f0, crate::dispatch::object_callbacks::release(e, crate::word_as(table)));
        let data = e.mem.u32(records + 4);
        e.mem.set_u32(records, BONE_ARRAY_VTABLE);
        if data != 0 {
            let free = e.mem.u32(BONE_ARRAY_FREE_SLOT);
            e.call(free, &args![records, data]);
        }
    });
}

// Typed from 00c7e9a0
pub fn initialize_controller(e: &mut Engine, this: Ptr, node: u32, name: u32) {
    const COLLISION_CAST_TYPE: u32 = 0x0126_83c8;
    const HEAD_BONE_NAME: u32 = 0x0101_f604;
    let base = this.addr();

    let previous = e.mem.u32(base + 0x2a0);
    if previous != name {
        let copy = e.call(STRING_COPY, &args![name]).u32();
        e.mem.set_u32(base + 0x2a0, copy);
        if previous != e.mem.u32(NULL_STRING) {
            e.call(INTERLOCKED_DECREMENT, &args![previous.wrapping_sub(8)]);
        }
    }
    if name == 0 {
        let held = e.mem.u32(node + 8);
        if e.mem.u32(base + 0x2a0) != held {
            if held != e.mem.u32(NULL_STRING) {
                e.call(INTERLOCKED_INCREMENT, &args![held.wrapping_sub(8)]);
            }
            let current = e.mem.u32(base + 0x2a0);
            if current != e.mem.u32(NULL_STRING) {
                e.call(INTERLOCKED_DECREMENT, &args![current.wrapping_sub(8)]);
            }
            e.mem.set_u32(base + 0x2a0, held);
        }
    }

    let share_slot = base + 0x2a4;
    let name_word = e.mem.u32(base + 0x2a0);
    engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00e9_2760,
        crate::shader::d3d_shader_factory::pointer_map_get_at_ref(
            e,
            Ptr::new(0x011b_0300u32),
            name_word,
            Ptr::new(share_slot),
        )
    );
    if e.mem.u32(share_slot) == 0 {
        let object = engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00aa_13e0,
            crate::crt::ni_file::allocate(e, 0x20u32)
        );
        let object = if object != 0 {
            engine_core::typed_call!(crate::nimain::FAMILY, 0x00a5_d3a0, crate::nimain::object::construct(e, crate::word_as(object)); registers object);
            e.mem.set_u32(object, 0x010c_4b74);
            for offset in [8, 0xc, 0x10, 0x14, 0x1c] {
                e.mem.set_u32(object + offset, 0);
            }
            object
        } else {
            0
        };
        let old = e.mem.u32(share_slot);
        if old != object {
            if old != 0 {
                release_reference(e, old);
            }
            e.mem.set_u32(share_slot, object);
            if object != 0 {
                e.call(INTERLOCKED_INCREMENT, &args![object + 4]);
            }
        }
        let pointer = e.mem.u32(share_slot);
        if pointer != 0 {
            e.call(INTERLOCKED_INCREMENT, &args![pointer + 4]);
        }
        let name_word = e.mem.u32(base + 0x2a0);
        engine_core::typed_call!(
            crate::shader::FAMILY,
            0x00b5_82b0,
            crate::shader::distant::set_shared(e, Ptr::new(0x011b_0300), name_word, pointer)
        );
    }

    if engine_core::typed_call!(crate::havok::FAMILY, 0x00c8_02d0, crate::havok::world_queries::bhk_util_functions_find_next_collision_object(e, crate::word_as(node)); registers node).u32() == 0 {
        return;
    }
    let collision = engine_core::typed_call!(crate::havok::FAMILY, 0x00c8_02d0, crate::havok::world_queries::bhk_util_functions_find_next_collision_object(e, crate::word_as(node)); registers node).u32();
    let collision_node = e.mem.u32(collision + 8);
    let world = e.mem.u32(collision_node + 0x18);
    e.mem.set_u32(base + 0x58, world);
    e.with_stack(0x200, |e, frame| {
        let frame = frame.addr();
        let first = frame + 0x2c;
        let second = frame + 0x1c;
        take_scratch_array(e, first);
        take_scratch_array(e, second);
        typed_call!(crate::havok::FAMILY, 0x00c7_b140, crate::havok::ragdoll_motion::collect_cast_nodes(e, collision_node, first, second); inline);
        if engine_core::typed_call!(crate::havok::FAMILY, 0x00ce_a030, crate::havok::animation_and_ragdoll::hkaragdollutils_group::hka_ragdoll_utils_reorder_for_ragdoll(e,crate::word_as(first),crate::word_as(second)); registers first, second).u32() != 1 {
            let share = e.mem.u32(share_slot);
            if e.mem.u32(share + 8) == 0 {
                let skeleton = engine_core::typed_call!(crate::havok::FAMILY, 0x00ce_b2c0, crate::havok::animation_and_ragdoll::hkaragdollutils_group::hka_ragdoll_utils_construct_skeleton_for_ragdoll(e,crate::word_as(first),crate::word_as(second)); registers first, second).u32();
                e.mem.set_u32(share + 8, skeleton);
                let skeleton_transform = e.mem.u32(skeleton + 0x24);
                typed_call!(crate::havok::FAMILY, 0x00c7_4dd0, crate::havok::ragdoll_motion::ni2hk_ov2(e,
                    Ptr::new(skeleton_transform),
                    Ptr::new(collision_node + 0x34)); inline);
                let object = e.mem.u32(collision + 0x10);
                let cast = if object == 0 {
                    0
                } else {
                    engine_core::typed_call!(crate::dispatch::FAMILY, 0x0065_3290, crate::dispatch::scene::cast(e, crate::word_as(object), crate::word_as(COLLISION_CAST_TYPE))).addr()
                };
                let transform = frame + 0x3c;
                let buffer = frame + 0xa4;
                engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a8_6bf0, crate::dispatch::math::make_identity(e, crate::word_as(transform)));
                if cast != 0 {
                    for offset in [0, 4, 8, 0xc] {
                        let word = e.mem.u32(cast + 0x30 + offset);
                        e.mem.set_u32(buffer + 0x30 + offset, word);
                    }
                    engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_2d90, crate::havok::maths::rotation_from_quaternion(e, crate::word_as(buffer), crate::word_as(cast + 0x20)));
                    engine_core::typed_call!(crate::havok::FAMILY, 0x0062_4ad0, crate::havok::unplaced_a_006::hk_to_ni_transform_copy(e, crate::word_as(transform), crate::word_as(buffer)); registers transform, buffer);
                }
                let result = engine_core::typed_call!(crate::dispatch::FAMILY, 0x0062_c250, crate::dispatch::math::compose(e, crate::word_as(collision_node + 0x34), crate::word_as(buffer), crate::word_as(transform))).addr();
                let copy = frame + 0x70;
                for index in 0..13 {
                    let word = e.mem.u32(result + 4 * index);
                    e.mem.set_u32(copy + 4 * index, word);
                }
                let share = e.mem.u32(share_slot);
                let skeleton = e.mem.u32(share + 8);
                let skeleton_transform = e.mem.u32(skeleton + 0x24);
                typed_call!(crate::havok::FAMILY, 0x00c7_4dd0, crate::havok::ragdoll_motion::ni2hk_ov2(e, Ptr::new(skeleton_transform), Ptr::new(copy)); inline);
            }
            let share = e.mem.u32(share_slot);
            let skeleton = e.mem.u32(share + 8);
            if skeleton != 0 {
                let instance = engine_core::typed_call!(crate::havok::FAMILY, 0x00ce_a810, crate::havok::animation_and_ragdoll::hkaragdollutils_agent::hka_ragdoll_utils_create_ragdoll_instance_from_skeleton(e,crate::word_as(skeleton),crate::word_as(first),crate::word_as(second)); registers skeleton, first, second)
                    .u32();
                e.mem.set_u32(base + 0x48, instance);
                let mut index = 0u32;
                while (index as i32) < e.mem.u32(skeleton + 0x1c) as i32 {
                    let bones = e.mem.u32(skeleton + 0x18);
                    let bone_name =
                        e.mem.u32(bones.wrapping_add(index.wrapping_mul(8))) & 0xffff_fffe;
                    if (engine_core::typed_call!(crate::crt::FAMILY, 0x00ec_7750, crate::crt::unplaced_b_g5::strstr(e, crate::word_as(bone_name), crate::word_as(HEAD_BONE_NAME)))).addr()
                        != 0
                    {
                        e.mem.set_u32(base + 0x2b8, index);
                    }
                    index = index.wrapping_add(1);
                }
                if e.mem.u32(base + 0x48) != 0 {
                    let block = allocate_from_router(e, 0x48);
                    let controller = if block != 0 {
                        let instance = e.mem.u32(base + 0x48);
                        engine_core::typed_call!(crate::havok::FAMILY, 0x00cd_b400, crate::havok::animation_and_ragdoll::hkaragdollrigidbodycontroller_link::hka_ragdoll_rigid_body_controller_constructor(e,crate::word_as(block),crate::word_as(instance)); registers block, instance)
                            .u32()
                    } else {
                        0
                    };
                    e.mem.set_u32(base + 0x4c, controller);
                    let target = e.mem.u32(controller);
                    for index in 0..12 {
                        let source = 0x0126_7c7c + 0xc * index;
                        copy_quiet(e, source, target + 4 * index);
                    }
                    e.mem.set_u8(base + 0x42, 1);
                    let grab = typed_call!(crate::havok::FAMILY, 0x00c7_5460, crate::havok::ragdoll_motion::init_grab_ik(e, this); inline);
                    e.mem.set_u8(base + 0x21c, grab);
                }
            }
            typed_call!(crate::havok::FAMILY, 0x00c7_e3b0, crate::havok::ragdoll_motion::create_skeleton_pose(e, this); inline);
            let share = e.mem.u32(share_slot);
            if e.mem.u32(share + 0x10) == 0 && e.mem.u32(share + 0x14) == 0 {
                let structure = e.mem.u32(e.mem.u32(share + 0xc) + 0x18);
                e.mem.set_u8(structure + 4, 0);
                let structure = e.mem.u32(e.mem.u32(e.mem.u32(share_slot) + 8) + 0x18);
                e.mem.set_u8(structure + 4, 0);
                let params = frame + 0xa4;
                let first_buffer = frame + 0x174;
                let second_buffer = frame + 0x104;
                engine_core::typed_call!(crate::havok::FAMILY, 0x00ce_5310, crate::havok::inertia_vectors::hk_array_initialize_offset(e, crate::word_as(first_buffer)));
                engine_core::typed_call!(crate::havok::FAMILY, 0x00ce_5310, crate::havok::inertia_vectors::hk_array_initialize_offset(e, crate::word_as(second_buffer)));
                {let parameters=args![Ptr::<()>::new(params)]; e.inline_helper().call(0x00c7_bfd0,&parameters).ptr::<()>()};
                let share = e.mem.u32(share_slot);
                let word = e.mem.u32(share + 0xc);
                e.mem.set_u32(params, word);
                let word = e.mem.u32(share + 8);
                e.mem.set_u32(params + 4, word);
                e.mem.set_u8(params + 0x39, 0);
                engine_core::typed_call!(crate::havok::FAMILY, 0x00ce_61c0, crate::havok::animation_and_ragdoll::hkaskeletonmapperutils_skeleton_map::hka_skeleton_mapper_utils_create_mapping(e,crate::word_as(params),crate::word_as(first_buffer),crate::word_as(second_buffer)));
                engine_core::typed_call!(crate::havok::FAMILY, 0x00c7_c2b0, crate::havok::components::bhkragdollcontroller_destruct_10(e, crate::word_as(Ptr::<()>::new(params))));
                typed_call!(crate::havok::FAMILY, 0x00c7_9e20, crate::havok::ragdoll_motion::check_mappers_for_warnings(e, this); inline);
                let block = allocate_from_router(e, 0x80);
                e.mem.set_u16(block + 4, 0x80);
                let mapping = engine_core::typed_call!(crate::havok::FAMILY, 0x00ce_4a20, crate::havok::lifecycle::hkaskeletonmapper_copy_construct(e, crate::word_as(block), crate::word_as(first_buffer))).addr();
                let share = e.mem.u32(share_slot);
                e.mem.set_u32(share + 0x10, mapping);
                let block = allocate_from_router(e, 0x80);
                e.mem.set_u16(block + 4, 0x80);
                let mapping = engine_core::typed_call!(crate::havok::FAMILY, 0x00ce_4a20, crate::havok::lifecycle::hkaskeletonmapper_copy_construct(e, crate::word_as(block), crate::word_as(second_buffer))).addr();
                let share = e.mem.u32(share_slot);
                e.mem.set_u32(share + 0x14, mapping);
                engine_core::typed_call!(crate::havok::FAMILY, 0x00ce_5370, crate::havok::runtime_helpers::support_90_initialiser_writes_the_defaults_sdk::destructor_frees_owned_arrays_and_releases_the_pointers(e,crate::word_as(second_buffer)));
                engine_core::typed_call!(crate::havok::FAMILY, 0x00ce_5370, crate::havok::runtime_helpers::support_90_initialiser_writes_the_defaults_sdk::destructor_frees_owned_arrays_and_releases_the_pointers(e,crate::word_as(first_buffer)));
            }
        }
        release_scratch_array(e, second);
        release_scratch_array(e, first);
    });
}

// Typed from 00c8ce70
pub fn cinfo_endian(e: &mut Engine, this: Ptr<BhkRigidBodyCinfo>) {
    let base = this.addr();
    for word in 0..16 {
        swap_word(e, base + 0x30 + 4 * word);
    }
    {
        let parameters = args![Ptr::<()>::new(base + 0x70)];
        e.inline_helper().call(0x00c8_cdb0, &parameters);
    };
    for word in 0..4 {
        swap_word(e, base + 0xa0 + 4 * word);
    }
    let delay = e.mem.u16(base + 0x2e);
    e.mem.set_u16(base + 0x2e, delay.swap_bytes());
    for word in 0..9 {
        swap_word(e, base + 0xb0 + 4 * word);
    }
}

// Typed from 00c8cfd0
pub fn copy_cinfo(e: &mut Engine, this: Ptr<BhkRigidBody>, cinfo: Ptr<BhkRigidBodyCinfo>) {
    let info = cinfo.addr();
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5880,
        crate::havok::world_object::copy_cinfo(e, crate::word_as(this), crate::word_as(cinfo))
    );
    let body = e.get(this, BhkRigidBody::phkObject);
    if body.is_null() {
        return;
    }
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00ca_8f50,
        crate::havok::rigid_body::rigid_body_get_cinfo(
            e,
            crate::word_as(body),
            crate::word_as(info + 0x20)
        )
    );
    let body = e.get(this, BhkRigidBody::phkObject);
    if !body.is_null() {
        let motion = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00ca_86c0,
            crate::havok::bodies::keyframed_word(e, crate::word_as(body))
        );
        if motion != 0 {
            let mass = engine_core::typed_call!(crate::havok::FAMILY, 0x00c8_6430, crate::havok::mopp_compilation::hkpmotion_sdk::hkp_motion_get_mass(e,crate::word_as(motion)); registers motion).f32();
            e.mem.set_f32(info + BhkRigidBodyCinfo::m_mass.off, mass);
            copy_vec(e, motion + 0x90, info + 0xa0);
            copy_float(e, info + 0xb4, motion + 0xb4);
            copy_float(e, info + 0xb8, motion + 0xb8);
            e.vcall(motion, 0x14, &args![info + 0x70]);
            copy_vec(e, motion + 0x90, info + 0xa0);
        }
    }
    if !e.get(this, BhkRigidBody::phkObject).is_null() {
        let linear = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0057_7b50,
            crate::cell_refs::reference_streams::bhk_rigid_body_gethk_max_linear_velocity(
                e,
                crate::word_as(this)
            )
        ))
        .f32();
        e.mem
            .set_f32(info + BhkRigidBodyCinfo::m_maxLinearVelocity.off, linear);
        let angular = engine_core::typed_call!(crate::havok::FAMILY, 0x00c8_cd20, crate::havok::rigid_body_updates::bhkrigidbody_dispatch::bhk_rigid_body_get_max_angular_velocity(e, this.cast()));
        e.mem
            .set_f32(info + BhkRigidBodyCinfo::m_maxAngularVelocity.off, angular);
    }
}

// Typed from 00c8d390
pub fn get_aabb_local(e: &mut Engine, this: Ptr<BhkRigidBody>, out: Ptr) {
    let mut shape = 0;
    if !this.is_null() {
        let body = e.get(this, BhkRigidBody::phkObject);
        if !body.is_null() {
            lock(e, this);
            lock(e, this);
            shape = e.mem.u32(body.addr() + 0x10);
        }
    }
    if shape != 0 {
        let margin = x87_quiet_bits(e.mem.u32(AABB_HIGH_FILL));
        e.vcall(shape, 0x1c, &args![SHAPE_QUERY_CONTEXT, margin, out]);
    } else {
        let low = e.mem.u32(AABB_LOW_FILL);
        let high = e.mem.u32(AABB_HIGH_FILL);
        let w = e.mem.u32(AABB_W_FILL);
        for (lane, value) in (0u32..).zip([low, low, low, w]) {
            e.mem.set_u32(out.addr() + 4 * lane, value);
        }
        for (lane, value) in (0u32..).zip([high, high, high, w]) {
            e.mem.set_u32(out.addr() + 0x10 + 4 * lane, value);
        }
    }
}

// Typed from 00c8d650
pub fn initialize_rigid_body(
    e: &mut Engine,
    this: Ptr<BhkRigidBody>,
    cinfo: Ptr<BhkRigidBodyCinfo>,
) {
    let (word, saved) = body_enter_scope(e);
    let info = cinfo.addr();
    let floor = e.global::<f32>(PENETRATION_DEPTH_FLOOR);
    let depth = e.get(cinfo, BhkRigidBodyCinfo::m_allowedPenetrationDepth);
    if floor >= depth || depth as f64 > e.global::<f64>(PENETRATION_DEPTH_CEILING) {
        copy_float(e, info + 0xd0, DEFAULT_PENETRATION_DEPTH);
    }
    let max_velocity = e.get(cinfo, BhkRigidBodyCinfo::m_maxLinearVelocity);
    if (max_velocity as f64) < e.global::<f64>(MAX_LINEAR_VELOCITY_FLOOR) {
        copy_float(e, info + 0xc8, DEFAULT_MAX_LINEAR_VELOCITY);
    }
    let restitution = e.get(cinfo, BhkRigidBodyCinfo::m_restitution);
    if (restitution as f64) >= e.global::<f64>(RESTITUTION_CEILING) {
        copy_float(e, info + 0xc4, DEFAULT_RESTITUTION);
    }
    let mut override_motion = 8i32;
    if e.get(cinfo, BhkRigidBodyCinfo::m_mass) == 0.0 {
        if e.mem.u8(info + 0xd4) == 5 {
            e.mem.set_u8(info + 0xd7, 0);
        }
    } else {
        let motion = e.mem.i8(info + 0xd4) as i32;
        if motion == 4 || motion == 5 {
            override_motion = motion;
            e.mem.set_u8(info + 0xd4, 1);
            e.mem.set_u8(info + 0xd7, 4);
        } else if e.mem.u8(info + 0xd7) == 0xff {
            e.mem.set_u8(info + 0xd7, 4);
        }
    }
    let solver = e.mem.i8(info + 0xd6);
    if !(solver < 5 && solver > 0) {
        e.mem.set_u8(info + 0xd6, 2);
    }
    let filter = e.mem.u32(info);
    let shape = e.mem.u32(info + 4);
    e.mem.set_u8(info + 0xda, 3);
    e.mem.set_u32(info + 0x20, filter);
    e.mem.set_u32(info + 0x24, shape);
    let allocator = memory_allocator(e);
    let raw = e.vcall(allocator, 4, &args![0x220u32]).u32();
    e.mem.set_u16(raw + 4, 0x220);
    let body = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00ca_8c90,
        crate::havok::rigid_body::rigid_body_ctor(
            e,
            crate::word_as(raw),
            crate::word_as(info + 0x20)
        )
    )
    .addr();
    if override_motion != 8 {
        e.mem.set_u8(info + 0xd4, word_as(override_motion));
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00ca_8420,
            crate::havok::rigid_body::rigid_body_set_motion_type(
                e,
                crate::word_as(body),
                override_motion as u32,
                1u32,
                0u32
            )
        );
    }
    e.vcall(this.addr(), VSLOT_SET_HK_OBJECT, &args![body]);
    e.call(REMOVE_REFERENCE, &args![body]);
    let motion = e.mem.i8(info + 0xd4) as i32;
    if motion > 0 && (motion <= 3 || motion == 6) {
        let body = e.get(this, BhkRigidBody::phkObject);
        if !body.is_null() {
            lock(e, this);
            lock(e, this);
            let handle = body.addr() + 0x10;
            let extent = e.with_stack(0x20, |e, boxes| {
                let low = boxes.addr();
                let high = low + 0x10;
                typed_call!(crate::havok::FAMILY, 0x00c8_d390, crate::havok::ragdoll_motion::get_aabb_local(e, this, boxes); inline);
                [0, 4, 8].map(|lane| e.mem.f32(high + lane) - e.mem.f32(low + lane))
            });
            let smallest = if extent[1] < extent[0] {
                if extent[2] < extent[1] {
                    2
                } else {
                    1
                }
            } else if extent[2] < extent[0] {
                2
            } else {
                0
            };
            let limit = e.global::<f32>(QUALITY_EXTENT_LIMIT);
            let set_quality = |e: &mut Engine, quality: u8| {
                e.mem.set_u8(handle + 0x1a, quality);
                e.mem.set_u8(info + 0xd7, quality);
            };
            if limit < extent[smallest] {
                set_quality(e, 2);
            } else {
                let velocity = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0057_7b50,
                    crate::cell_refs::reference_streams::bhk_rigid_body_gethk_max_linear_velocity(
                        e,
                        crate::word_as(this)
                    )
                ))
                .f32();
                let scaled =
                    to_float(e.global::<f32>(QUALITY_VELOCITY_SCALE) as f64 * velocity as f64);
                if e.global::<f32>(QUALITY_VELOCITY_LIMIT) > scaled {
                    set_quality(e, 2);
                } else if e.mem.u8(info + 0xd7) == 2 {
                    set_quality(e, 4);
                }
            }
        }
    }
    e.vcall(this.addr(), VSLOT_POST_INIT, &args![cinfo]);
    e.mem.set_u32(word, saved);
}

// Typed from 00c8d960
pub fn save_binary(e: &mut Engine, this: Ptr<BhkRigidBody>, stream: u32) {
    let cinfo = e
        .with_stack(4, |e, flag| {
            e.vcall(this.addr(), VSLOT_CREATE_CINFO, &args![flag])
        })
        .u32();
    if e.mem.u8(stream + 0x1e4) != 1 {
        typed_call!(crate::havok::FAMILY, 0x00c8_ce70, crate::havok::ragdoll_motion::cinfo_endian(e, Ptr::new(cinfo)); inline);
    }
    engine_core::typed_call!(crate::havok::FAMILY, 0x00c9_d530, crate::havok::constraints_and_entities::bhkentity_group::bhk_entity_save_binary(e, crate::word_as(this), crate::word_as(stream)); words this, stream);
    let count = {
        let parameters = args![this];
        e.inline_helper().call(0x00c8_d0d0, &parameters).u32()
    };
    let out = e.mem.u32(stream + 0x250);
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), count);
        stream_write_word(e, out, slot.addr());
    });
    let mut node = this.at(BhkRigidBody::ActionConstraint);
    loop {
        let item = e.get(node, BSSimpleList::m_item);
        if item == 0 {
            break;
        }
        e.vcall(stream, 0x30, &args![item]);
        node = Ptr::new(e.get(node, BSSimpleList::m_pkNext));
        if node.is_null() {
            break;
        }
    }
    let out = e.mem.u32(stream + 0x250);
    stream_write_word(e, out, this.addr() + BhkRigidBody::iFlags.off);
    if e.mem.u8(stream + 0x1e4) != 1 {
        typed_call!(crate::havok::FAMILY, 0x00c8_ce70, crate::havok::ragdoll_motion::cinfo_endian(e, Ptr::new(cinfo)); inline);
    }
}

// Typed from 00c8dac0
pub fn add_act_con_to_world(e: &mut Engine, this: Ptr<BhkRigidBody>, world: u32) {
    let restricted = (e.get(this, BhkRigidBody::iFlags) >> 2) & 1 != 0;
    let mut node = this.at(BhkRigidBody::ActionConstraint);
    loop {
        let item = e.get(node, BSSimpleList::m_item);
        if item == 0 {
            break;
        }
        let add = if restricted {
            is_kind_of(e, item, CONSTRAINT_RTTI) && {
                let item = e.get(node, BSSimpleList::m_item);
                item != 0 && is_kind_of(e, item, FIXED_CONSTRAINT_RTTI)
            }
        } else {
            true
        };
        if add {
            let item = e.get(node, BSSimpleList::m_item);
            e.vcall(item, VSLOT_ADD, &args![world]);
        }
        node = Ptr::new(e.get(node, BSSimpleList::m_pkNext));
        if node.is_null() {
            break;
        }
    }
}

// Typed from 00c8db50
pub fn add(e: &mut Engine, this: Ptr<BhkRigidBody>, world: u32) -> bool {
    let body = if this.is_null() {
        0
    } else {
        e.get(this, BhkRigidBody::phkObject).addr()
    };
    let record = property_record(e, body);
    let marked =
        record != 0 && 1.0f32 == e.mem.f32(record + 0x18) && 1.0f32 == e.mem.f32(record + 0x1c);
    let wanted = !marked || e.mem.i32(record + 0x28) > 0 || e.mem.u8(ASSERT_STATE_BYTE) != 0;
    if !wanted || (e.get(this, BhkRigidBody::iFlags) >> 6) & 1 != 0 {
        if engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c8_7a40,
            crate::havok::bodies::world_of(e, crate::word_as(this))
        ) != 0
        {
            e.vcall(this.addr(), VSLOT_REMOVE, &args![]);
        }
        if record != 0 {
            e.mem.set_u32(record + 0x24, world);
        }
        return true;
    }
    let added = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5810,
        crate::havok::world_object::add(e, crate::word_as(this), crate::word_as(world))
    );
    let mut proceed = true;
    if !added {
        let hk_object = e.get(this, BhkRigidBody::phkObject);
        proceed = false;
        if !hk_object.is_null() {
            lock(e, this);
            let in_world = e.mem.u32(hk_object.addr() + 8) != 0;
            lock(e, this);
            if in_world {
                let hk_object = e.get(this, BhkRigidBody::phkObject);
                if !hk_object.is_null() {
                    let motion = e.mem.u8(hk_object.addr() + 0xe8);
                    proceed = motion > 0 && (motion <= 3 || motion == 6);
                }
            }
        }
    }
    if proceed
        && !(marked && e.mem.i32(record + 0x28) <= 0)
        && (e.get(this, BhkRigidBody::iFlags) >> 6) & 1 == 0
    {
        typed_call!(crate::havok::FAMILY, 0x00c8_dac0, crate::havok::ragdoll_motion::add_act_con_to_world(e, this, world); inline);
    }
    if record != 0 {
        e.mem.set_u32(record + 0x24, world);
    }
    added
}

// Typed from 00c8e670
pub fn get_aabb(e: &mut Engine, this: Ptr<BhkRigidBody>, out: Ptr) {
    e.with_stack(0x60, |e, scratch| {
        let transform = scratch.addr();
        let low = transform + 0x40;
        let high = transform + 0x50;
        e.vcall(this.addr(), VSLOT_GET_TRANSFORM, &args![transform]);
        let mut shape = 0;
        let body = e.get(this, BhkRigidBody::phkObject);
        if !body.is_null() {
            lock(e, this);
            lock(e, this);
            shape = e.mem.u32(body.addr() + 0x10);
        }
        if shape != 0 {
            let tolerance = x87_quiet_bits(e.mem.u32(AABB_HIGH_FILL));
            e.vcall(shape, 0x1c, &args![transform, tolerance, out]);
            return;
        }
        let (low_fill, high_fill, w_fill) = (
            e.mem.u32(AABB_LOW_FILL),
            e.mem.u32(AABB_HIGH_FILL),
            e.mem.u32(AABB_W_FILL),
        );
        for (lane, value) in (0u32..).zip([low_fill, low_fill, low_fill, w_fill]) {
            e.mem.set_u32(low + 4 * lane, value);
        }
        for (lane, value) in (0u32..).zip([high_fill, high_fill, high_fill, w_fill]) {
            e.mem.set_u32(high + 4 * lane, value);
        }
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c7_f640,
            crate::havok::maths::set_transformed_pos(
                e,
                crate::word_as(out),
                crate::word_as(transform),
                crate::word_as(low)
            )
        );
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c7_f640,
            crate::havok::maths::set_transformed_pos(
                e,
                crate::word_as(out.addr() + 0x10),
                crate::word_as(transform),
                crate::word_as(high)
            )
        );
    });
}

// Typed from 00c8e770
pub fn remove_action_constraints_from_world(e: &mut Engine, this: Ptr<BhkRigidBody>) {
    let mut node = this.at(BhkRigidBody::ActionConstraint);
    loop {
        if e.get(node, BSSimpleList::m_pkNext) == 0 && e.get(node, BSSimpleList::m_item) == 0 {
            return;
        }
        let item = e.get(node, BSSimpleList::m_item);
        if item != 0 {
            let in_world = match item_kind(e, item) {
                (true, _) => {
                    engine_core::typed_call!(
                        crate::havok::FAMILY,
                        0x00c8_9a00,
                        crate::havok::bhk_constraint::bhk_constraint_gethk_world(
                            e,
                            crate::word_as(item)
                        )
                    ) != 0
                }
                (false, true) => {
                    engine_core::typed_call!(
                        crate::havok::FAMILY,
                        0x00c8_7a40,
                        crate::havok::bodies::world_of(e, crate::word_as(item))
                    ) != 0
                }
                (false, false) => false,
            };
            if in_world {
                e.vcall(item, VSLOT_REMOVE, &args![]);
            }
        }
        node = Ptr::new(e.get(node, BSSimpleList::m_pkNext));
        if node.is_null() {
            return;
        }
    }
}

// Typed from 00c8e800
pub fn accumulate_mass_centre(e: &mut Engine, node: Ptr, centre: Ptr, total: Ptr) {
    if node.is_null() {
        return;
    }
    let as_node = e.vcall(node.addr(), VSLOT_IS_NODE, &args![]).u32();
    if as_node != 0 {
        let mut index = 0u32;
        if e.mem.u16(as_node + 0xa6) != 0 {
            loop {
                let children = e.mem.u32(as_node + 0xa0);
                let child = e.mem.u32(children + 4 * index);
                typed_call!(crate::havok::FAMILY, 0x00c8_e800, crate::havok::ragdoll_motion::accumulate_mass_centre(e, Ptr::new(child), centre, total); inline);
                index += 1;
                if index >= u32::from(e.mem.u16(as_node + 0xa6)) {
                    break;
                }
            }
        }
    }
    let collision = e.mem.u32(node.addr() + 0x1c);
    if collision == 0 {
        return;
    }
    if !is_kind_of(e, collision, COLLISION_OBJECT_KEY) {
        return;
    }
    let body = e.mem.u32(collision + 0x10);
    if body == 0 {
        return;
    }
    let mass = engine_core::typed_call!(
        crate::env::FAMILY,
        0x0062_ab20,
        crate::env::shape::dynamic_mass(e, crate::word_as(body))
    ) as f32;
    e.with_stack(0x10, |e, world_centre| {
        e.vcall(
            body,
            VSLOT_GET_CENTER_OF_MASS_IN_WORLD,
            &args![world_centre],
        );
        let sum = to_float(e.mem.f32(total.addr()) as f64 + mass as f64);
        e.mem.set_f32(total.addr(), sum);
        let ratio = to_float(mass as f64 / sum as f64);
        let blend = splat(ratio);
        let old = load4(e, centre.addr());
        let new = load4(e, world_centre.addr());
        let mixed = add4(
            multiply(sub4(load4(e, BODY_ONES_VECTOR), blend), old),
            multiply(new, blend),
        );
        store4(e, centre.addr(), mixed);
    });
}

// Typed from 00c8e940
pub fn tree_mass_centre(e: &mut Engine, root: Ptr, out_centre: Ptr, out_total: Ptr) {
    let (centre, total) = e.with_stack(0x20, |e, scratch| {
        let centre = scratch.addr();
        let total = centre + 0x10;
        let zero = e.mem.u32(AABB_W_FILL);
        for lane in 0..4 {
            e.mem.set_u32(centre + 4 * lane, zero);
        }
        e.mem.set_f32(total, 0.0);
        typed_call!(crate::havok::FAMILY, 0x00c8_e800, crate::havok::ragdoll_motion::accumulate_mass_centre(e, root, Ptr::new(centre), Ptr::new(total)); inline);
        (load4(e, centre), e.mem.u32(total))
    });
    store4(e, out_centre.addr(), centre);
    e.mem.set_u32(out_total.addr(), x87_quiet_bits(total));
}

// Typed from 00c8ea30
pub fn load_binary(e: &mut Engine, this: Ptr<BhkRigidBody>, stream: u32) {
    engine_core::typed_call!(crate::havok::FAMILY, 0x00c9_d4f0, crate::havok::constraints_and_entities::bhkentity_group::bhk_entity_load_binary(e, crate::word_as(this), crate::word_as(stream)); words this, stream);
    let cinfo = e
        .with_stack(4, |e, flag| {
            e.vcall(this.addr(), VSLOT_CREATE_CINFO, &args![flag])
        })
        .u32();
    if e.mem.u8(stream + 0x1e5) != 1 {
        typed_call!(crate::havok::FAMILY, 0x00c8_ce70, crate::havok::ragdoll_motion::cinfo_endian(e, Ptr::new(cinfo)); inline);
    }
    if e.mem.f32(cinfo + 0xc8) as f64 > e.global::<f64>(MAX_LINEAR_VELOCITY_FLOOR) {
        copy_float(e, cinfo + 0xc8, DEFAULT_MAX_LINEAR_VELOCITY);
    }
    if e.mem.f32(cinfo + 0xb0) == 0.0
        && engine_core::typed_call!(
            crate::env::FAMILY,
            0x0062_ab20,
            crate::env::shape::dynamic_mass(e, crate::word_as(this))
        ) as f32
            == 0.0
    {
        let layer = e.mem.u32(cinfo) & 0x7f;
        if layer != 2 && layer != 0x1c {
            e.mem.set_u8(cinfo + 0xd4, 5);
        }
        if layer == 0xe {
            e.mem.set_u8(cinfo + 0xd4, 4);
        }
    }
    typed_call!(
        crate::nimain::FAMILY,
        0x00a6_4670,
        crate::nimain::stream::read_multiple_link_ids(e, Ptr::new(stream))
    );
    let input = e.mem.u32(stream + 0x24c);
    let read = e.mem.u32(input + 8);
    let flags = this.addr() + BhkRigidBody::iFlags.off;
    let count = e.with_stack(4, |e, four| {
        e.mem.set_u32(four.addr(), 4);
        e.call(read, &args![input, flags, 4u32, four, 1u32]).u32()
    });
    let position = e.mem.u32(input + 4);
    e.mem.set_u32(input + 4, position.wrapping_add(count));
}

// Typed from 00c8eb20
pub fn un_fix(e: &mut Engine, this: Ptr<BhkRigidBody>, add_to_world: bool) {
    let (word, saved) = body_enter_scope(e);
    if (e.get(this, BhkRigidBody::iFlags) >> 2) & 1 != 0 {
        let world = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c8_7a40,
            crate::havok::bodies::world_of(e, crate::word_as(this))
        );
        let world_field = if world == 0 {
            0
        } else {
            e.mem.u32(world + 0x350)
        };
        if world_field != 0 {
            let mut node = this.at(BhkRigidBody::ActionConstraint);
            loop {
                let item = e.get(node, BSSimpleList::m_item);
                if item == 0 {
                    break;
                }
                if !is_kind_of(e, item, CONSTRAINT_RTTI) {
                    panic!("00c8eb20 loops forever on a list item that is not a bhkConstraint");
                }
                if engine_core::typed_call!(
                    crate::havok::FAMILY,
                    0x00c8_9a00,
                    crate::havok::bhk_constraint::bhk_constraint_gethk_world(
                        e,
                        crate::word_as(item)
                    )
                ) != 0
                {
                    e.vcall(item, VSLOT_REMOVE, &args![]);
                    engine_core::typed_call!(
                        crate::havok::FAMILY,
                        0x00c8_8990,
                        crate::havok::inertia_vectors::weaponobject_update_interlocked_increment(
                            e,
                            crate::word_as(this.at(BhkRigidBody::ActionConstraint))
                        )
                    );
                } else {
                    node = Ptr::new(e.get(node, BSSimpleList::m_pkNext));
                    if add_to_world {
                        e.vcall(item, VSLOT_ADD, &args![world_field]);
                    }
                }
                if node.is_null() {
                    break;
                }
            }
            let flags = e.get(this, BhkRigidBody::iFlags);
            e.set(this, BhkRigidBody::iFlags, flags & 0xffff_fffb);
        }
    }
    e.mem.set_u32(word, saved);
}

// Typed from 00c8ec60
pub fn clear_world_items(e: &mut Engine, this: Ptr<BhkRigidBody>) {
    let head = this.at(BhkRigidBody::ActionConstraint);
    loop {
        let item = e.get(head, BSSimpleList::m_item);
        if item == 0 {
            return;
        }
        let in_world = match item_kind(e, item) {
            (true, _) => {
                engine_core::typed_call!(
                    crate::havok::FAMILY,
                    0x00c8_9a00,
                    crate::havok::bhk_constraint::bhk_constraint_gethk_world(
                        e,
                        crate::word_as(item)
                    )
                ) != 0
            }
            (false, true) => {
                engine_core::typed_call!(
                    crate::havok::FAMILY,
                    0x00c8_7a40,
                    crate::havok::bodies::world_of(e, crate::word_as(item))
                ) != 0
            }
            (false, false) => false,
        };
        if in_world {
            e.vcall(item, VSLOT_REMOVE, &args![]);
        }
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c8_8990,
            crate::havok::inertia_vectors::weaponobject_update_interlocked_increment(
                e,
                crate::word_as(head)
            )
        );
    }
}

// Typed from 00c8ecf0
pub fn clear_tree_items(e: &mut Engine, node: Ptr) {
    if node.is_null() {
        return;
    }
    let collision = e.mem.u32(node.addr() + 0x1c);
    if collision != 0 {
        let cast = engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0065_3290,
            crate::dispatch::scene::cast(
                e,
                crate::word_as(collision),
                crate::word_as(COLLISION_OBJECT_KEY)
            )
        )
        .addr();
        if cast != 0 {
            let body = e.mem.u32(cast + 0x10);
            if body != 0 {
                typed_call!(crate::havok::FAMILY, 0x00c8_ec60, crate::havok::ragdoll_motion::clear_world_items(e, Ptr::new(body)); inline);
            }
        }
    }
    let as_node = e.vcall(node.addr(), VSLOT_IS_NODE, &args![]).u32();
    if as_node != 0 && e.mem.u16(as_node + 0xa6) != 0 {
        let mut index = 0u32;
        loop {
            let array = e.mem.u32(as_node + 0xa0);
            let child = e.mem.u32(array + 4 * index);
            typed_call!(crate::havok::FAMILY, 0x00c8_ecf0, crate::havok::ragdoll_motion::clear_tree_items(e, Ptr::new(child)); inline);
            index += 1;
            if index >= u32::from(e.mem.u16(as_node + 0xa6)) {
                break;
            }
        }
    }
}

// Typed from 00c8ef80
pub fn add_act_con(e: &mut Engine, this: Ptr<BhkRigidBody>, item: u32) {
    let (word, saved) = body_enter_scope(e);
    if item != 0 {
        let (constraint, action) = item_kind(e, item);
        if constraint || action {
            e.call(BODY_INTERLOCKED_INCREMENT, &args![item + 4]);
            e.with_stack(4, |e, held| {
                e.mem.set_u32(held.addr(), item);
                let arg0 = this.at(BhkRigidBody::ActionConstraint);
                engine_core::typed_call!(crate::havok::FAMILY, 0x00c8_0a30, crate::havok::world_queries::bs_simple_list_ni_pointer_bhk_serializable_add_head(e, crate::word_as(arg0), crate::word_as(held)); registers arg0, held);
            });
            if e.call(BODY_INTERLOCKED_DECREMENT, &args![item + 4]).u32() == 0 {
                e.vcall(item, 4, &args![]);
            }
        }
    }
    e.mem.set_u32(word, saved);
}

// Typed from 00c8f080
pub fn fix(e: &mut Engine, this: Ptr<BhkRigidBody>) {
    let (word, saved) = body_enter_scope(e);
    if (e.get(this, BhkRigidBody::iFlags) >> 2) & 1 == 0 {
        let world = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c8_7a40,
            crate::havok::bodies::world_of(e, crate::word_as(this))
        );
        let world_field = if world == 0 {
            0
        } else {
            e.mem.u32(world + 0x350)
        };
        if world_field != 0 {
            let mut node = this.at(BhkRigidBody::ActionConstraint);
            loop {
                let item = e.get(node, BSSimpleList::m_item);
                if item == 0 {
                    break;
                }
                let next = e.get(node, BSSimpleList::m_pkNext);
                if is_kind_of(e, item, CONSTRAINT_RTTI) {
                    let body = e.get(this, BhkRigidBody::phkObject);
                    let filter = if body.is_null() {
                        0
                    } else {
                        e.mem.u32(body.addr() + 0x2c)
                    };
                    let mut strength = 1.0f32.to_bits();
                    let layer = filter & 0x7f;
                    if layer == 8 || layer == 0x1d {
                        let group = (filter >> 8) & 0x1f;
                        if group == 0x11 || group.wrapping_sub(0x15) <= 1 {
                            strength = x87_quiet_bits(e.mem.u32(FIXED_CONSTRAINT_STRENGTH));
                        }
                    }
                    let fixed = engine_core::typed_call!(crate::havok::FAMILY, 0x00cc_81c0, crate::havok::constraints_and_entities::bhkfixedconstraint_object::bhk_fixed_constraint_fix_constraint(e,crate::word_as(item),crate::word_as(strength)); registers item, strength).u32();
                    if fixed != 0 {
                        typed_call!(crate::havok::FAMILY, 0x00c8_ef80, crate::havok::ragdoll_motion::add_act_con(e, this, fixed); inline);
                        e.vcall(item, VSLOT_REMOVE, &args![]);
                        e.vcall(fixed, VSLOT_ADD, &args![world_field]);
                    }
                }
                node = Ptr::new(next);
                if node.is_null() {
                    break;
                }
            }
            let flags = e.get(this, BhkRigidBody::iFlags);
            e.set(this, BhkRigidBody::iFlags, flags | 4);
        }
    }
    e.mem.set_u32(word, saved);
}

// Typed from 00c8f210
pub fn set_fixed(e: &mut Engine, node: Ptr, fix: bool, extra: u32) {
    if node.is_null() {
        return;
    }
    engine_core::typed_call!(
        crate::culling::FAMILY,
        0x00a6_8bf0,
        crate::culling::update::update_world_transform(e, crate::word_as(node))
    );
    let collision = e.mem.u32(node.addr() + 0x1c);
    if collision != 0 {
        let cast = engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0065_3290,
            crate::dispatch::scene::cast(
                e,
                crate::word_as(collision),
                crate::word_as(COLLISION_OBJECT_KEY)
            )
        )
        .addr();
        if cast != 0 {
            let body = e.mem.u32(cast + 0x10);
            if body != 0 {
                if fix {
                    typed_call!(crate::havok::FAMILY, 0x00c8_f080, crate::havok::ragdoll_motion::fix(e, Ptr::new(body)); inline);
                } else {
                    typed_call!(crate::havok::FAMILY, 0x00c8_eb20, crate::havok::ragdoll_motion::un_fix(e, Ptr::new(body), extra & 0xff != 0); inline);
                }
            }
        }
    }
    let as_node = e.vcall(node.addr(), VSLOT_IS_NODE, &args![]).u32();
    if as_node != 0 && e.mem.u16(as_node + 0xa6) != 0 {
        let mut index = 0u32;
        loop {
            let array = e.mem.u32(as_node + 0xa0);
            let child = e.mem.u32(array + 4 * index);
            typed_call!(crate::havok::FAMILY, 0x00c8_f210, crate::havok::ragdoll_motion::set_fixed(e, Ptr::new(child), fix, extra); inline);
            index += 1;
            if index >= u32::from(e.mem.u16(as_node + 0xa6)) {
                break;
            }
        }
    }
}

// Typed from 00c8f2a0
pub fn copy_members(
    e: &mut Engine,
    this: Ptr<BhkRigidBody>,
    destination: Ptr<BhkRigidBody>,
    arg: Ptr,
) {
    let cinfo = e
        .with_stack(4, |e, flag| {
            e.vcall(this.addr(), VSLOT_CREATE_CINFO, &args![flag])
        })
        .u32();
    if (e.get(this, BhkRigidBody::iFlags) >> 9) & 1 != 0 {
        e.mem.set_u8(cinfo + 0xd4, 1);
    }
    let scale = f32::from_bits(x87_quiet_bits(e.mem.u32(arg.addr() + 0x10)));
    if scale != 1.0 {
        {
            let parameters = args![Ptr::<()>::new(cinfo), scale];
            e.inline_helper().call(0x00c8_cdf0, &parameters);
        };
    }
    let body = e.get(this, BhkRigidBody::phkObject);
    let frame_link = e.mem.u32(body.addr() + 0x210);
    e.mem.set_u32(cinfo + 0x28, frame_link);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5900,
        crate::havok::world_object::copy_members(
            e,
            crate::word_as(this),
            crate::word_as(destination),
            crate::word_as(arg)
        )
    );
    let merged = (e.get(destination, BhkRigidBody::iFlags) | e.get(this, BhkRigidBody::iFlags))
        & 0xffff_fc07;
    e.set(destination, BhkRigidBody::iFlags, merged);
    let body = hk_body(e, this);
    let filter = if body == 0 { 0 } else { e.mem.u32(body + 0x2c) };
    if (filter >> 13) & 1 != 0 || 1.0f32 != e.mem.f32(arg.addr() + 0x10) {
        let target = hk_body(e, destination);
        let filter = if target == 0 {
            0
        } else {
            e.mem.u32(target + 0x2c)
        };
        if target != 0 {
            lock(e, destination);
            lock(e, destination);
            e.mem.set_u32(target + 0x2c, filter | 0x2000);
        }
        e.vcall(destination.addr(), VSLOT_UPDATE_COLLISION_FILTER, &args![]);
    }
    let mut node = this.at(BhkRigidBody::ActionConstraint);
    loop {
        let item = e.get(node, BSSimpleList::m_item);
        if item == 0 {
            break;
        }
        let clone = e.vcall(item, VSLOT_CREATE_CLONE, &args![arg]).u32();
        typed_call!(crate::havok::FAMILY, 0x00c8_ef80, crate::havok::ragdoll_motion::add_act_con(e, destination, clone); inline);
        node = Ptr::new(e.get(node, BSSimpleList::m_pkNext));
        if node.is_null() {
            break;
        }
    }
}

// Typed from 00c8f5a0
pub fn create_cinfo(
    e: &mut Engine,
    this: Ptr<BhkRigidBody>,
    created: Ptr,
) -> Ptr<BhkRigidBodyCinfo> {
    let (word, saved) = body_enter_scope(e);
    let missing = e.get(this, BhkRigidBody::pInfo).is_null();
    e.mem.set_u8(created.addr(), u8::from(missing));
    if missing {
        let block = e
            .call(
                MEMORY_MANAGER_ALLOCATE,
                &args![BODY_MEMORY_MANAGER, 0xf0u32],
            )
            .u32();
        let shift = 0x10 - (block & 0xf) as u8;
        let cinfo = block + u32::from(shift);
        e.mem.set_u8(cinfo - 1, shift);
        let cinfo = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c8_f510,
            crate::havok::components::bhk_rigid_body_cinfo_construct(
                e,
                crate::word_as(Ptr::<()>::new(cinfo))
            )
        ))
        .ptr();
        e.set(this, BhkRigidBody::pInfo, cinfo.cast());
        if !e.get(this, BhkRigidBody::phkObject).is_null() {
            typed_call!(crate::havok::FAMILY, 0x00c8_cfd0, crate::havok::ragdoll_motion::copy_cinfo(e, this, cinfo); inline);
        }
    }
    let info = e.get(this, BhkRigidBody::pInfo);
    e.mem.set_u32(word, saved);
    info.cast()
}

// Typed from 00c8f6e0
pub fn load_cinfo(e: &mut Engine, this: Ptr<BhkRigidBody>, stream: u32) -> u32 {
    let size = e.vcall(this.addr(), VSLOT_QUERY_CINFO_SIZE, &args![]).u32();
    let cinfo = e
        .with_stack(4, |e, flag| {
            e.vcall(this.addr(), VSLOT_CREATE_CINFO, &args![flag])
        })
        .u32();
    if e.mem.u32(stream + 4) >= 0x23 {
        engine_core::typed_call!(crate::havok::FAMILY, 0x00c8_7710, crate::havok::rigid_body_serialization::bhkserializable_dispatch::bhk_serializable_load_c_info(e,crate::word_as(this),crate::word_as(stream)));
        return size;
    }
    e.with_stack(0x1e0, |e, area| {
        let old = area.addr();
        let text = old + 0xe0;
        e.mem.set_u8(old + 8, 1);
        e.mem.set_u8(old + 0x18, 1);
        e.mem.set_u32(old + 0xc, 0);
        e.mem.set_u32(old + 0x10, 0);
        e.mem.set_u32(old + 0x14, 0x8000_0000);
        e.mem.set_u32(old, 0);
        e.mem.set_u32(old + 4, 0);
        e.mem.set_u16(old + 0x1a, 0xffff);
        let input = e.mem.u32(stream + 0x24c);
        let read = e.mem.u32(input + 8);
        let count = e.call(read, &args![input, old, 0xe0u32, 0u32, 0u32]).u32();
        let position = e.mem.u32(input + 4);
        e.mem.set_u32(input + 4, position.wrapping_add(count));
        {
            let parameters = args![Ptr::<()>::new(cinfo), Ptr::<()>::new(old)];
            e.inline_helper().call(0x00c8_d510, &parameters);
        };
        release_property_array(e, old);
        e.call(
            FORMAT_TEXT,
            &args![text, 0x100u32, OLD_CINFO_MESSAGE, stream + 0xe0],
        );
        let reporter = e.mem.u32(HAVOK_ERROR_OBJECT);
        e.vcall(
            reporter,
            HAVOK_ERROR_SLOT_MESSAGE,
            &args![0u32, 0x234f_2250u32, text, HAVOK_SOURCE_FILE, 0x220u32],
        );
    });
    size
}

// Typed from 00c8f870
pub fn get_viewer_strings(e: &mut Engine, this: Ptr<BhkRigidBody>, strings: Ptr) {
    let (word, saved) = body_enter_scope(e);
    let array = strings.addr();
    engine_core::typed_call!(crate::havok::FAMILY, 0x00c9_d6b0, crate::havok::constraints_and_entities::bhkentity_group::bhk_entity_get_viewer_strings(e, crate::word_as(this), crate::word_as(strings)); words this, strings);
    let class_name = e.global::<u32>(RIGID_BODY_CLASS_NAME);
    let text = engine_core::typed_call!(crate::nimain::FAMILY, 0x00a7_d330, crate::nimain::viewer_strings::class_name(e, crate::word_as(class_name)); registers class_name).u32();
    push_viewer_string(e, array, text);
    e.with_stack(0x200, |e, area| {
        let cinfo = area.addr();
        let point = cinfo + 0xe0;
        let quaternion = cinfo + 0xf0;
        let diagonal = cinfo + 0x100;
        let buffer = cinfo + 0x110;
        engine_core::typed_call!(crate::havok::FAMILY, 0x00c8_f510, crate::havok::components::bhk_rigid_body_cinfo_construct(e, crate::word_as(Ptr::<()>::new(cinfo))));
        typed_call!(crate::havok::FAMILY, 0x00c8_cfd0, crate::havok::ragdoll_motion::copy_cinfo(e, this, Ptr::new(cinfo)); inline);
        engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0045_8620, crate::cell_refs::tes_p2::fn_00458620(e, crate::word_as(point), crate::word_as(cinfo + 0x30)));
        let text = e
            .call(NI_POINT3_GET_VIEWER_STRING, &args![point, POSITION_NAME])
            .u32();
        push_viewer_string(e, array, text);
        for (lane, from) in (0u32..).zip([0x4cu32, 0x40, 0x44, 0x48]) {
            copy_float(e, quaternion + 4 * lane, cinfo + from);
        }
        let text = e
            .call(
                NI_QUATERNION_GET_VIEWER_STRING,
                &args![quaternion, ROTATION_NAME],
            )
            .u32();
        push_viewer_string(e, array, text);
        engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0045_8620, crate::cell_refs::tes_p2::fn_00458620(e, crate::word_as(point), crate::word_as(cinfo + 0xa0)));
        let text = e
            .call(
                NI_POINT3_GET_VIEWER_STRING,
                &args![point, CENTER_OF_MASS_NAME],
            )
            .u32();
        push_viewer_string(e, array, text);
        let float_string = |e: &mut Engine, name: u32, offset: u32| {
            let bits = x87_quiet_bits(e.mem.u32(cinfo + offset));
            engine_core::typed_call!(crate::nimain::FAMILY, 0x00a7_d550, crate::nimain::viewer_strings::f32_value(e, crate::word_as(name), crate::word_as(bits)); registers name, bits).u32()
        };
        for (name, offset) in [
            (MASS_NAME, 0xb0),
            (LINEAR_DAMPING_NAME, 0xb4),
            (ANGULAR_DAMPING_NAME, 0xb8),
            (FRICTION_NAME, 0xc0),
            (RESTITUTION_NAME, 0xc4),
        ] {
            let text = float_string(e, name, offset);
            push_viewer_string(e, array, text);
        }
        let motion = i32::from(e.mem.i8(cinfo + 0xd4));
        engine_core::typed_call!(crate::havok::FAMILY, 0x00c8_ee20, crate::havok::rigid_body_updates::bhkrigidbody_dispatch::bhk_rigid_body_add_motion_type(e, strings, motion));
        for (name, offset) in [
            (MAX_LINEAR_VELOCITY_NAME, 0xc8),
            (MAX_ANGULAR_VELOCITY_NAME, 0xcc),
        ] {
            let text = float_string(e, name, offset);
            push_viewer_string(e, array, text);
        }
        for (name, offset) in [
            (LINEAR_VELOCITY_NAME, 0x50u32),
            (ANGULAR_VELOCITY_NAME, 0x60),
        ] {
            engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0045_8620, crate::cell_refs::tes_p2::fn_00458620(e, crate::word_as(point), crate::word_as(cinfo + offset)));
            let text = e
                .call(NI_POINT3_GET_VIEWER_STRING, &args![point, name])
                .u32();
            push_viewer_string(e, array, text);
        }
        for (lane, from) in (0u32..).zip([0x70u32, 0x84, 0x98]) {
            copy_float(e, diagonal + 4 * lane, cinfo + from);
        }
        let text = e
            .call(
                NI_POINT3_GET_VIEWER_STRING,
                &args![diagonal, INERTIA_TENSOR_NAME],
            )
            .u32();
        push_viewer_string(e, array, text);
        let text = float_string(e, PENETRATION_DEPTH_NAME, 0xd0);
        push_viewer_string(e, array, text);
        let quality = engine_core::typed_call!(crate::havok::FAMILY, 0x00c8_d4a0, crate::havok::rigid_body_updates::bhkrigidbody_query::bhk_rigid_body_cinfo_get_quality_type_string(e, Ptr::new(cinfo)));
        let text = e
            .call(
                NI_GET_VIEWER_STRING_TEXT,
                &args![QUALITY_TYPE_NAME, quality],
            )
            .u32();
        push_viewer_string(e, array, text);
        let count = {let parameters=args![this]; e.inline_helper().call(0x00c8_d0d0,&parameters).u32()};
        let text = e
            .call(NI_GET_VIEWER_STRING_INT, &args![ACTION_COUNT_NAME, count])
            .u32();
        push_viewer_string(e, array, text);
        let mut node = this.at(BhkRigidBody::ActionConstraint);
        loop {
            let item = e.get(node, BSSimpleList::m_item);
            if item == 0 {
                break;
            }
            let rtti = e.vcall(item, VSLOT_GET_RTTI, &args![]).u32();
            let name = e.mem.u32(rtti);
            e.call(
                FORMAT_TEXT,
                &args![buffer, 0x80u32, ITEM_FORMAT, name, item],
            );
            let text = e
                .call(NI_GET_VIEWER_STRING_TEXT, &args![ACTION_ITEM_NAME, buffer])
                .u32();
            set_viewer_string_counted(e, array, text);
            node = Ptr::new(e.get(node, BSSimpleList::m_pkNext));
            if node.is_null() {
                break;
            }
        }
        release_property_array(e, cinfo);
    });
    e.mem.set_u32(word, saved);
}

pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00c7_49f0, move_elements(u32, u32, u32)),
        entry!(0x00c7_4b70, multiply_quaternions(Ptr, Ptr, Ptr)),
        entry!(0x00c7_4dd0, ni2hk_ov2(Ptr, Ptr) -> Ptr),
        entry!(0x00c7_4ea0, align_storage(u32) -> u32),
        entry!(0x00c7_4fb0, records_differ(Ptr, Ptr) -> bool),
        entry!(0x00c7_5180, get_capsule_bone_shape_info(u32) -> u32),
        entry!(0x00c7_51f0, do_grab_ik(Ptr, u32)),
        entry!(0x00c7_5460, init_grab_ik(Ptr) -> u8),
        entry!(0x00c7_5580, enable_target(Ptr, u8)),
        entry!(0x00c7_55e0, update_quaternion_target(Ptr, u32, Ptr) -> f32),
        entry!(0x00c7_5850, is_powered_ragdoll(Ptr) -> bool),
        entry!(0x00c7_5910, scale_drive(Ptr)),
        entry!(0x00c7_59f0, copy_scaled_drive(Ptr)),
        entry!(0x00c7_5b40, convert_bone_transforms(Ptr)),
        entry!(0x00c7_6350, do_foot_ik(Ptr, u32)),
        entry!(0x00c7_8090, find_enabled_bone(Ptr) -> bool),
        entry!(0x00c7_8160, adjust_current_target(Ptr)),
        entry!(0x00c7_8610, solve_bone_axis(Ptr, u32, u32) -> bool),
        entry!(0x00c7_9340, init_bone_params(Ptr, u32, u32, u32) -> bool),
        entry!(0x00c7_9680, get_sg_pose_local_space(Ptr)),
        entry!(0x00c7_9a50, set_sg_pose_local_space(Ptr)),
        entry!(0x00c7_9d60, notify_flags(Ptr, u8, u8, u8)),
        entry!(0x00c7_9e20, check_mappers_for_warnings(Ptr) -> bool),
        entry!(0x00c7_a2d0, start_motors(u32)),
        entry!(0x00c7_a380, stop_motors(u32)),
        entry!(0x00c7_a410, drive_to_pose(u32, u32)),
        entry!(0x00c7_a990, collect_typed_items(u32, u32, u32)),
        entry!(0x00c7_b140, collect_cast_nodes(u32, u32, u32)),
        entry!(0x00c7_b1f0, init_pose_matching(Ptr, u32, u16, u16, u16)),
        entry!(0x00c7_b4f0, collect_collision_nodes(Ptr, u32, u32, u32)),
        entry!(0x00c7_b6a0, set_ragdoll_feedback_active(Ptr, u8)),
        entry!(0x00c7_ba50, do_pose_matching(Ptr, u32, u32, u32)),
        entry!(0x00c7_bcb0, copy_pose_to_3d_rec(u32, u32, Ptr)),
        entry!(0x00c7_beb0, release_item(u32, u32)),
        entry!(0x00c7_c150, disable_ragdoll_anim(Ptr, u8)),
        entry!(0x00c7_c3a0, init_foot_ik(Ptr, u32)),
        entry!(0x00c7_c870, do_ragdoll_feedback(Ptr)),
        entry!(0x00c7_cb50, update_debug_lines(Ptr, u32)),
        entry!(0x00c7_d030, update_ragdoll_rigid_bodies(Ptr, u32)),
        entry!(0x00c7_d3b0, copy_pose_to_3d(u32, u32, Ptr, u32, u32)),
        entry!(0x00c7_d630, do_ragdoll_anim(Ptr, u32)),
        entry!(0x00c7_d900, destroy_controller_members(Ptr)),
        entry!(0x00c7_de60, init_look_ik(Ptr, u32)),
        entry!(0x00c7_e3b0, create_skeleton_pose(Ptr)),
        entry!(0x00c7_e9a0, initialize_controller(Ptr, u32, u32)),
        entry!(0x00c8_ce70, cinfo_endian(Ptr<BhkRigidBodyCinfo>)),
        entry!(
            0x00c8_cfd0,
            copy_cinfo(Ptr<BhkRigidBody>, Ptr<BhkRigidBodyCinfo>)
        ),
        entry!(0x00c8_d390, get_aabb_local(Ptr<BhkRigidBody>, Ptr)),
        entry!(
            0x00c8_d650,
            initialize_rigid_body(Ptr<BhkRigidBody>, Ptr<BhkRigidBodyCinfo>)
        ),
        entry!(0x00c8_d960, save_binary(Ptr<BhkRigidBody>, u32)),
        entry!(0x00c8_dac0, add_act_con_to_world(Ptr<BhkRigidBody>, u32)),
        entry!(0x00c8_db50, add(Ptr<BhkRigidBody>, u32) -> bool),
        entry!(0x00c8_e670, get_aabb(Ptr<BhkRigidBody>, Ptr)),
        entry!(
            0x00c8_e770,
            remove_action_constraints_from_world(Ptr<BhkRigidBody>)
        ),
        entry!(0x00c8_e800, accumulate_mass_centre(Ptr, Ptr, Ptr)),
        entry!(0x00c8_e940, tree_mass_centre(Ptr, Ptr, Ptr)),
        entry!(0x00c8_ea30, load_binary(Ptr<BhkRigidBody>, u32)),
        entry!(0x00c8_eb20, un_fix(Ptr<BhkRigidBody>, bool)),
        entry!(0x00c8_ec60, clear_world_items(Ptr<BhkRigidBody>)),
        entry!(0x00c8_ecf0, clear_tree_items(Ptr)),
        entry!(0x00c8_ef80, add_act_con(Ptr<BhkRigidBody>, u32)),
        entry!(0x00c8_f080, fix(Ptr<BhkRigidBody>)),
        entry!(0x00c8_f210, set_fixed(Ptr, bool, u32)),
        entry!(
            0x00c8_f2a0,
            copy_members(Ptr<BhkRigidBody>, Ptr<BhkRigidBody>, Ptr)
        ),
        entry!(
            0x00c8_f5a0,
            create_cinfo(Ptr<BhkRigidBody>, Ptr) -> Ptr<BhkRigidBodyCinfo>
        ),
        entry!(0x00c8_f6e0, load_cinfo(Ptr<BhkRigidBody>, u32) -> u32),
        entry!(0x00c8_f870, get_viewer_strings(Ptr<BhkRigidBody>, Ptr)),
    ]
}
