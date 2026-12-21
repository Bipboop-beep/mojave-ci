//! Agent dispatch, swept contact tests and transformed collision shapes.
use super::agents::{copy_float, profile_record, swept_offset};
use super::bv_tree_agent3::{zip_with, zip_with as transform_zip_with};
use super::capsule_triangle_agent::copy_vec;
use super::contacts::shufps;
use super::height_field_bv_tree::allocator as router_allocator;
use super::sdk::{load4, store4, Lanes as Vec4};
use super::wind_listener::with_aligned_frame;
use engine_core::prelude::*;
use engine_core::x87::{
    x87_add, x87_load32, x87_m32, x87_mul, x87_quiet, x87_quiet_bits, x87_store32, x87_sub,
};
layout! {

    pub struct HkpCollisionDispatcher: 0x1e50 {

        0x00 vtable: u32,

        0x04 m_memSizeAndFlags: u16,

        0x06 m_referenceCount: i16,

        0x08 m_defaultCollisionAgent: u32,

        0x190 m_numAgent2Types: i32,

        0xEA0 m_numAgent3Types: i32,

        0x1E20 m_collisionAgentRegistered: bool,

        0x1E21 m_agent3Registered: bool,

        0x1E22 m_midphaseAgent3Registered: bool,

        0x1E23 m_checkEnabled: bool,

        0x1E24 m_shapeInheritanceData: u32,

        0x1E28 m_shapeInheritanceSize: i32,

        0x1E2C m_shapeInheritanceCapacityAndFlags: u32,

        0x1E30 m_debugAgent2Table: u32,

        0x1E34 m_debugAgent2TablePred: u32,

        0x1E38 m_debugAgent3Table: u32,

        0x1E3C m_debugAgent3TablePred: u32,

        0x1E40 m_expectedMaxLinearVelocity: f32,

        0x1E44 m_expectedMinPsiDeltaTime: f32,
    }
}
layout! {

    pub struct HkpConvexTranslateShape: 0x30 {

        0x00 vtable: u32,

        0x18 m_childShape: u32,

    }
}
layout! {

    pub struct HkpConvexTransformShape: 0x60 {

        0x00 vtable: u32,

        0x18 m_childShape: u32,

    }
}
const ADD_REFERENCE: u32 = 0x00c9_0510;
const AGENT2_FUNC: u32 = 0x9a0;
const AGENT2_FUNCS_SIZE: u32 = 0x14;
const AGENT2_TYPES: u32 = 0x1a0;
const AGENT2_TYPES_PRED: u32 = 0x5a0;
const AGENT3_FUNC: u32 = 0x16b0;
const AGENT3_FUNCS_SIZE: u32 = 0x50;
const AGENT3_TYPES: u32 = 0xeb0;
const AGENT3_TYPES_PRED: u32 = 0x12b0;
const AGENTS: u32 = 0x0c;
const ANY_TYPE: i32 = -1;
const CD_MOTION: u32 = 0x08;
const CD_PARENT: u32 = 0x0c;
const CD_SHAPE: u32 = 0x00;
const CD_SHAPE_KEY: u32 = 0x04;
const COLLISION_QUALITY_INFO: u32 = 0x1c20;
const COLLISION_QUALITY_PAIRS: [(u32, u8); 81] = [
    (0, 0),
    (1, 0),
    (9, 3),
    (2, 1),
    (3, 2),
    (4, 4),
    (5, 5),
    (6, 4),
    (8, 6),
    (10, 0),
    (11, 0),
    (19, 3),
    (12, 1),
    (13, 1),
    (14, 3),
    (15, 3),
    (16, 3),
    (18, 3),
    // Row 9, 00cfb9b5..00cfb9e5: 99, 96 and 98 are 3 too.
    (90, 3),
    (91, 3),
    (99, 3),
    (92, 1),
    (93, 1),
    (94, 3),
    (95, 3),
    (96, 3),
    (98, 3),
    (20, 1),
    (21, 1),
    (29, 1),
    (22, 1),
    (23, 1),
    (24, 1),
    (25, 1),
    (26, 3),
    (28, 1),
    (30, 2),
    (31, 1),
    (39, 1),
    (32, 1),
    (33, 1),
    (34, 1),
    (35, 1),
    (36, 3),
    (38, 1),
    (40, 4),
    (41, 3),
    (49, 3),
    (42, 1),
    (43, 1),
    (44, 1),
    (45, 3),
    (46, 3),
    (48, 3),
    (50, 5),
    (51, 3),
    (59, 3),
    (52, 1),
    (53, 1),
    (54, 3),
    (55, 3),
    (56, 3),
    (58, 3),
    (60, 4),
    (82, 1),
    (83, 1),
    (61, 3),
    (69, 3),
    (62, 3),
    (63, 3),
    (64, 3),
    (65, 3),
    (66, 3),
    (68, 3),
    (80, 6),
    (81, 3),
    (89, 3),
    (84, 3),
    (85, 3),
    (86, 3),
    (88, 3),
];
const COLLISION_QUALITY_TABLE: u32 = 0x1bb0;
const CONTACT_MGR_FACTORY_COUNT: u32 = 64;
const CONTACT_MGR_FACTORY_NAME: u32 = 0x010c_c790;
const DEFAULT_AGENT2_FUNCS: [u32; 4] = [0x00d1_0790, 0x00d1_0770, 0x00d1_0760, 0x00d1_0780];
const DEFAULT_AGENT3_FIRST: u32 = 0x00cf_b050;
const DEFAULT_AGENT3_SECOND: u32 = 0x00cf_b060;
const DEFAULT_AGENT3_THIRD: u32 = 0x00cf_b070;
const DISPATCHER_VTABLE: u32 = 0x010c_c7c0;
const ENTRY_SIZE: u32 = 0x80;
const FIVE_DOUBLE: u32 = 0x0102_0998;
const FIVE_THOUSANDTHS_DOUBLE: u32 = 0x0102_3b88;
const FLIPPED_CAST_VTABLE: u32 = 0x010c_e80c;
const FRAME_SIZE: u32 = 0x100;
const FUNCTIONS: u32 = 0x9a0;
const GET_ALLOCATED_SIZE: u32 = 0x00d0_6f80;
const HALF_DOUBLE: u32 = 0x0101_1588;
const HAS_ALTERNATE_TYPE: u32 = 0x110;
const KEEP_CONTACT_FLOAT_A: u32 = 0x010c_c78c;
const KEEP_CONTACT_FLOAT_B: u32 = 0x010c_c788;
const LARGE_FLOAT: u32 = 0x0104_da48;
const MAX_FLOAT: u32 = 0x0104_da48;
const MINIMUM_TIME_LABEL: u32 = 0x010c_c9d0;
const MINUS_FORTY_TWO_HUNDREDTHS_DOUBLE: u32 = 0x010c_c760;
const MINUS_HALF_DOUBLE: u32 = 0x0101_1598;
const MINUS_HALF_FLOAT: u32 = 0x0102_295c;
const MINUS_HUGE_DOUBLE: u32 = 0x010c_c780;
const MINUS_ONE_DOUBLE: u32 = 0x0101_a6b0;
const MINUS_ONE_FIFTH_FLOAT: u32 = 0x0104_f52c;
const MINUS_QUARTER_FLOAT: u32 = 0x0104_fd68;
const MINUS_SIX_TENTHS_DOUBLE: u32 = 0x010c_c768;
const MINUS_THIRTY_FIVE_HUNDREDTHS_DOUBLE: u32 = 0x010c_c770;
const MINUS_THREE_TENTHS_DOUBLE: u32 = 0x010c_c778;
const MINUS_TWO_DOUBLE: u32 = 0x0106_d4c8;
const MINUS_TWO_FIFTHS_FLOAT: u32 = 0x0104_fd30;
const MONITOR_SLOT: u32 = 0x0126_835c;
const MOTION: u32 = 0x30;
const NO_BEST_TIME: u32 = 0x0104_da48;
const ONE_TWENTY_EIGHT: u32 = 0x0102_e430;
const OPTIMIZE_CAPACITY: u32 = 0x00d9_2740;
const OUT_SHAPE_KEYS: u32 = 0x20;
const OUT_SHAPE_KEY_INDEX: u32 = 0x40;
const OVERRIDE_WARNING_FORMAT: u32 = 0x010c_c698;
const OWNER_COUNTER_FIRST: u32 = 0xc;
const OWNER_COUNTER_SECOND: u32 = 0x10;
const OWNER_COUNTER_THIRD: u32 = 0x14;
const PATH_SIGN_MASK: u32 = 0x010c_44d0;
const PROFILE_BEGIN_CAST_RAY: u32 = 0x010d_1074;
const PROFILE_BEGIN_CAST_RAY_WITH_COLLECTOR: u32 = 0x010d_1084;
const PROFILE_END: u32 = 0x010c_41f8;
const QUALITY_INFO_SIZE: u32 = 0x40;
const REFERENCED_OBJECT_VTABLE: u32 = 0x0102_e388;
const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
const SECTOR_SIZE: u32 = 0x200;
const SHAPE_INHERITANCE_NAME: u32 = 0x010c_c7a4;
const SIGN_MASK: u32 = 0x010c_4c00;
const SKIP_CREATE: u32 = 0x0126_9200;
const SLOT_AABB: u32 = 0x1c;
const SLOT_CALC_SIZE_FOR_SPU: u32 = 0x18;
const SLOT_CAST_RAY: u32 = 0x20;
const SLOT_CAST_RAY_WITH_COLLECTOR: u32 = 0x24;
const SLOT_CENTRE: u32 = 0x44;
const SLOT_COLLISION_SPHERES: u32 = 0x30;
const SLOT_CONVERT_VERTEX_IDS: u32 = 0x3c;
const SLOT_FIRST_VERTEX: u32 = 0x34;
const SLOT_GET_CLOSEST_POINTS: u32 = 0x08;
const SLOT_GET_PENETRATIONS: u32 = 0x04;
const SLOT_LINEAR_CAST: u32 = 0x0c;
const SLOT_MAXIMUM_PROJECTION: u32 = 0x0c;
const SLOT_NUM_COLLISION_SPHERES: u32 = 0x2c;
const SLOT_SUPPORTING_VERTEX: u32 = 0x38;
const SPHERE: u32 = 0x10;
const SPHERE_RADIUS: u32 = 0x10;
const SPHERE_TYPE: u32 = 0x0c;
const STRING_SNPRINTF: u32 = 0x00cb_0f60;
const TABLE_AGENT: u32 = 0x1a0;
const TLS_GET_VALUE: u32 = 0x00fd_f044;
const TRANSFORM: u32 = 0x20;
const TRANSFORM_OUT_SHAPE_KEYS: u32 = 0x20;
const TRANSFORM_OUT_SHAPE_KEY_INDEX: u32 = 0x40;
const TRANSFORM_PROFILE_BEGIN_CAST_RAY: u32 = 0x010d_1074;
const TRANSFORM_PROFILE_END: u32 = 0x010c_41f8;
const TRANSFORM_SLOT_CALC_SIZE_FOR_SPU: u32 = 0x18;
const TRANSFORM_SLOT_CAST_RAY: u32 = 0x20;
const TRANSFORM_SLOT_CAST_RAY_WITH_COLLECTOR: u32 = 0x24;
const TRANSFORM_SLOT_CENTRE: u32 = 0x44;
const TRANSFORM_SLOT_COLLISION_SPHERES: u32 = 0x30;
const TRANSFORM_SLOT_CONVERT_VERTEX_IDS: u32 = 0x3c;
const TRANSFORM_SLOT_FIRST_VERTEX: u32 = 0x34;
const TRANSFORM_SLOT_MAXIMUM_PROJECTION: u32 = 0x0c;
const TRANSFORM_SLOT_NUM_COLLISION_SPHERES: u32 = 0x2c;
const TRANSFORM_SLOT_SUPPORTING_VERTEX: u32 = 0x38;
const TRANSLATION: u32 = 0x20;
const TYPE_COUNT: u32 = 32;
const UNSET_DISTANCE: u32 = 0x0104_e148;
const UNSET_PRIORITY: u8 = 100;
const WARP_MISMATCH_TIME: u32 = 0x0101_2054;

struct Placement {
    columns: [Vec4; 3],
    translation: Vec4,
}
impl Placement {
    fn load(e: &Engine, this: Ptr<HkpConvexTransformShape>) -> Self {
        let base = this.addr() + TRANSFORM;
        Placement {
            columns: [0, 0x10, 0x20].map(|offset| load4(e, base + offset)),
            translation: load4(e, base + 0x30),
        }
    }

    fn to_world(&self, v: Vec4) -> Vec4 {
        std::array::from_fn(|lane| {
            (v[1] * self.columns[1][lane] + v[0] * self.columns[0][lane])
                + (v[2] * self.columns[2][lane] + self.translation[lane])
        })
    }

    fn rotate_in(&self, v: Vec4) -> Vec4 {
        inverse_rotate(self.columns, v)
    }

    fn point_in(&self, p: Vec4) -> Vec4 {
        self.rotate_in(transform_zip_with(p, self.translation, |a, b| a - b))
    }
}
fn add_to_entry_list(e: &mut Engine, collidable: u32) -> u32 {
    let allocator = router_allocator(e);
    let array = collidable + 0x50;
    let capacity = e.mem.u32(array + 8) & 0x3fff_ffff;
    if e.mem.u32(array + 4) == capacity {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c9_0940,
            crate::havok::world::reserve_more(
                e,
                crate::word_as(allocator),
                crate::word_as(array),
                crate::word_as(8u32)
            )
        );
    }
    let size = e.mem.u32(array + 4);
    let slot = e.mem.u32(array).wrapping_add(size.wrapping_mul(8));
    e.mem.set_u32(array + 4, size.wrapping_add(1));
    slot
}

fn add_translation(e: &mut Engine, this: Ptr<HkpConvexTranslateShape>, address: u32) {
    let moved = zip_with(translation(e, this), load4(e, address), |p, q| p + q);
    store4(e, address, moved);
}

pub(in crate::havok) fn agent_function(
    e: &Engine,
    dispatcher: u32,
    table: u32,
    own_type: u32,
    other_type: u32,
    slot: u32,
) -> u32 {
    let kind = e.mem.u8(dispatcher
        .wrapping_add(table)
        .wrapping_add(own_type << 5)
        .wrapping_add(other_type));
    e.mem.u32(
        dispatcher
            .wrapping_add(u32::from(kind) * 0x14)
            .wrapping_add(FUNCTIONS + slot),
    )
}

fn build_locals(e: &mut Engine, frame: u32, body_a: u32) {
    let motion = e.mem.u32(body_a + 8);
    engine_core::typed_call!(crate::havok::FAMILY, 0x00d4_31b0, crate::havok::transform_and_triangle::hkptransformagent_dispatch::hkp_motion_state_copy_constructor(e,crate::word_as(frame + MOTION),crate::word_as(motion)));
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cd_8160,
        crate::havok::methods::hkp_sphere_shape_construct(
            e,
            crate::word_as(frame + SPHERE),
            0.0f32
        )
    );
    e.mem.set_u32(frame + CD_MOTION, frame + MOTION);
    e.mem.set_u32(frame + CD_PARENT, body_a);
}

fn copy_entry(e: &mut Engine, from: u32, to: u32) {
    for word in 0..ENTRY_SIZE / 4 {
        let value = e.mem.u32(from + 4 * word);
        e.mem.set_u32(to + 4 * word, value);
    }
}

fn copy_quality_info(e: &mut Engine, from: u32, to: u32) {
    for word in 0..QUALITY_INFO_SIZE / 4 {
        let value = e.mem.u32(from + 4 * word);
        e.mem.set_u32(to + 4 * word, value);
    }
}

fn dispatcher_address(this: Ptr<HkpCollisionDispatcher>, offset: u32) -> u32 {
    this.addr().wrapping_add(offset)
}

pub(super) fn dispatcher_function(e: &Engine, entry: u32, dispatcher: u32, table: u32) -> u32 {
    let record = u32::from(e.mem.u8(entry + 1)) * 0x50;
    e.mem
        .u32(dispatcher.wrapping_add(record).wrapping_add(table))
}

fn drop_last_entry_slot(e: &mut Engine, track: u32) {
    let used = e.mem.u32(track).wrapping_sub(ENTRY_SIZE);
    e.mem.set_u32(track, used);
    let sectors = track + 4;
    if used == 0 {
        let last = last_sector(e, track);
        let size = e.mem.i32(sectors + 4);
        e.mem.set_i32(sectors + 4, size.wrapping_sub(1));
        router_free(e, last, SECTOR_SIZE);
        e.mem.set_u32(track, SECTOR_SIZE);
    }
    let capacity = e.mem.u32(sectors + 8);
    if (capacity as i32) < 0 {
        return;
    }
    let wanted = rounded_capacity(e.mem.i32(sectors + 4));
    if wanted < 1 {
        let allocator = router_allocator(e);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c9_09d0,
            crate::havok::animation_and_ragdoll::hkarrayutil_group::hk_array_util_reduce(
                e,
                crate::word_as(allocator),
                crate::word_as(sectors),
                crate::word_as(4u32),
                crate::word_as(sectors + 0xc),
                crate::word_as(1u32)
            )
        );
    } else if wanted < (capacity & 0x3fff_ffff) as i32 {
        let allocator = router_allocator(e);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c9_09d0,
            crate::havok::animation_and_ragdoll::hkarrayutil_group::hk_array_util_reduce(
                e,
                crate::word_as(allocator),
                crate::word_as(sectors),
                crate::word_as(4u32),
                crate::word_as(0u32),
                crate::word_as(wanted as u32)
            )
        );
    }
}

fn entry_dot(e: &Engine, vec: u32, vector: u32) -> f32 {
    let a = load4(e, vec);
    let v = load4(e, vector);
    (a[2] * v[2] + v[3]) + (a[1] * v[1] + a[0] * v[0])
}

fn fill_agent_input(e: &mut Engine, base: u32, first: u32, second: u32, ctx: u32, entry: u32) {
    e.mem.set_u32(base, first);
    e.mem.set_u32(base + 4, second);
    e.mem.set_u32(base + 8, 0);
    e.mem.set_u32(base + 0xc, ctx);
    let word = e.mem.u32(entry + 8);
    e.mem.set_u32(base + 0x10, word);
}

fn fill_forced_time_of_impact_entry(e: &mut Engine, slot: u32, info: u32) {
    let velocity = e.mem.f32(info + 0xc) as f64;
    let n = e.mem.f32(info + 0x1c) as f64;
    let one = 1.0f64;
    let (minus_six_tenths, minus_forty_two, minus_three_tenths): (f64, f64, f64) = (
        e.global(MINUS_SIX_TENTHS_DOUBLE),
        e.global(MINUS_FORTY_TWO_HUNDREDTHS_DOUBLE),
        e.global(MINUS_THREE_TENTHS_DOUBLE),
    );
    let (five, thousandth, minus_one): (f64, f64, f64) = (
        e.global(FIVE_DOUBLE),
        e.global(FIVE_THOUSANDTHS_DOUBLE),
        e.global(MINUS_ONE_DOUBLE),
    );
    e.mem.set_f32(
        slot + 0x18,
        x87_quiet(e.global::<f32>(MINUS_TWO_FIFTHS_FLOAT)),
    );
    let g = f32::from_bits(x87_store32(x87_div(minus_six_tenths, x87_sub(n, one))));
    e.mem.set_f32(slot + 0x1c, g);
    e.mem.set_f32(
        slot + 0x28,
        x87_quiet(e.global::<f32>(MINUS_ONE_FIFTH_FLOAT)),
    );
    let h = f32::from_bits(x87_store32(x87_div(minus_forty_two, x87_sub(n, one))));
    e.mem.set_f32(slot + 0x2c, h);
    e.mem.set_u32(
        slot + 0x30,
        x87_store32(x87_mul(minus_three_tenths, h as f64)),
    );
    let minus_g = x87_mul(minus_one, g as f64);
    e.mem.set_u32(slot + 0x34, x87_store32(minus_g));
    e.mem
        .set_u32(slot + 0x20, x87_store32(x87_div(five, velocity)));
    e.mem
        .set_u32(slot + 0x24, x87_store32(x87_div(thousandth, velocity)));
    e.mem
        .set_u32(slot + 0x38, x87_store32(x87_div(minus_g, velocity)));
    let priority = e.mem.u16(info + 0x26);
    e.mem.set_u16(slot + 0x3c, priority);
    e.mem.set_u32(slot + 0x10, 1);
}

fn fill_time_of_impact_entry(
    e: &mut Engine,
    slot: u32,
    info: u32,
    float_at: u32,
    priority_at: u32,
    sets_flag_byte: bool,
) {
    let velocity = e.mem.f32(info + 0xc) as f64;
    let n = e.mem.f32(info + float_at) as f64;
    let one = 1.0f64;
    let (minus_half, minus_thirty_five, minus_three_tenths): (f64, f64, f64) = (
        e.global(MINUS_HALF_DOUBLE),
        e.global(MINUS_THIRTY_FIVE_HUNDREDTHS_DOUBLE),
        e.global(MINUS_THREE_TENTHS_DOUBLE),
    );
    let (five, thousandth, minus_two, minus_one): (f64, f64, f64, f64) = (
        e.global(FIVE_DOUBLE),
        e.global(FIVE_THOUSANDTHS_DOUBLE),
        e.global(MINUS_TWO_DOUBLE),
        e.global(MINUS_ONE_DOUBLE),
    );
    e.mem
        .set_f32(slot + 0x18, x87_quiet(e.global::<f32>(MINUS_HALF_FLOAT)));
    let g = f32::from_bits(x87_store32(x87_div(minus_half, x87_sub(n, one))));
    e.mem.set_f32(slot + 0x1c, g);
    e.mem
        .set_f32(slot + 0x28, x87_quiet(e.global::<f32>(MINUS_QUARTER_FLOAT)));
    let h = f32::from_bits(x87_store32(x87_div(minus_thirty_five, x87_sub(n, one))));
    e.mem.set_f32(slot + 0x2c, h);
    e.mem.set_u32(
        slot + 0x30,
        x87_store32(x87_mul(h as f64, minus_three_tenths)),
    );
    e.mem
        .set_u32(slot + 0x34, x87_store32(x87_mul(g as f64, minus_one)));
    e.mem
        .set_u32(slot + 0x20, x87_store32(x87_div(five, velocity)));
    e.mem
        .set_u32(slot + 0x24, x87_store32(x87_div(thousandth, velocity)));
    e.mem.set_u32(
        slot + 0x38,
        x87_store32(x87_div(x87_mul(g as f64, minus_two), velocity)),
    );
    let priority = e.mem.u16(info + priority_at);
    e.mem.set_u16(slot + 0x3c, priority);
    e.mem.set_u32(slot + 0x10, 1);
    if sets_flag_byte {
        e.mem.set_u8(slot + 0x14, 1);
    }
}

fn fill_time_of_impact_entry_third(e: &mut Engine, slot: u32, info: u32) {
    let velocity = e.mem.f32(info + 0xc) as f64;
    let n = e.mem.f32(info + 0x18) as f64;
    let one = 1.0f64;
    let (minus_half, minus_thirty_five, minus_three_tenths): (f64, f64, f64) = (
        e.global(MINUS_HALF_DOUBLE),
        e.global(MINUS_THIRTY_FIVE_HUNDREDTHS_DOUBLE),
        e.global(MINUS_THREE_TENTHS_DOUBLE),
    );
    let (five, thousandth, minus_one): (f64, f64, f64) = (
        e.global(FIVE_DOUBLE),
        e.global(FIVE_THOUSANDTHS_DOUBLE),
        e.global(MINUS_ONE_DOUBLE),
    );
    e.mem
        .set_f32(slot + 0x18, x87_quiet(e.global::<f32>(MINUS_HALF_FLOAT)));
    let g = f32::from_bits(x87_store32(x87_div(minus_half, x87_sub(n, one))));
    e.mem.set_f32(slot + 0x1c, g);
    e.mem
        .set_f32(slot + 0x28, x87_quiet(e.global::<f32>(MINUS_QUARTER_FLOAT)));
    let h = f32::from_bits(x87_store32(x87_div(minus_thirty_five, x87_sub(n, one))));
    e.mem.set_f32(slot + 0x2c, h);
    e.mem.set_u32(
        slot + 0x30,
        x87_store32(x87_mul(h as f64, minus_three_tenths)),
    );
    let minus_g = x87_mul(g as f64, minus_one);
    e.mem.set_u32(slot + 0x34, x87_store32(minus_g));
    e.mem
        .set_u32(slot + 0x20, x87_store32(x87_div(five, velocity)));
    e.mem
        .set_u32(slot + 0x24, x87_store32(x87_div(thousandth, velocity)));
    e.mem
        .set_u32(slot + 0x38, x87_store32(x87_div(minus_g, velocity)));
    let priority = e.mem.u16(info + 0x24);
    e.mem.set_u16(slot + 0x3c, priority);
    e.mem.set_u32(slot + 0x10, 1);
}

fn flip_cast_records(
    e: &mut Engine,
    frame: u32,
    input: u32,
    output: u32,
    early_out: u32,
) -> (u32, u32, u32) {
    let copy = frame;
    let first = frame + 0x70;
    let second = frame + 0xa0;
    let max = x87_quiet_bits(e.mem.u32(MAX_FLOAT));
    let bytes = e.mem.bytes(input, 0x70);
    e.mem.write(copy, &bytes);
    for lane in 0..4 {
        let path = e.mem.u32(input + 0x50 + 4 * lane);
        let mask = e.mem.u32(PATH_SIGN_MASK + 4 * lane);
        e.mem.set_u32(copy + 0x50 + 4 * lane, path ^ mask);
        e.mem.set_u32(first + 0x10 + 4 * lane, path);
    }
    e.mem.set_u32(first, FLIPPED_CAST_VTABLE);
    e.mem.set_u32(first + 4, max);
    e.mem.set_u32(first + 0x20, output);
    if early_out == 0 {
        return (copy, first, 0);
    }
    e.mem.set_u32(second, FLIPPED_CAST_VTABLE);
    e.mem.set_u32(second + 4, max);
    for lane in 0..4 {
        let path = e.mem.u32(input + 0x50 + 4 * lane);
        e.mem.set_u32(second + 0x10 + 4 * lane, path);
    }
    e.mem.set_u32(second + 0x20, early_out);
    (copy, first, second)
}

pub(crate) fn flip_contacts(e: &mut Engine, result: u32, first_point: u32, saved: f32) {
    let mut point = first_point;
    while point < e.mem.u32(result) {
        let normal = load4(e, point + 0x10);
        let position = load4(e, point);
        let scale = normal[3];
        store4(
            e,
            point,
            std::array::from_fn(|lane| scale * normal[lane] + position[lane]),
        );
        for lane in 0..4 {
            let bits = e.mem.u32(point + 0x10 + 4 * lane);
            let mask = e.mem.u32(SIGN_MASK + 4 * lane);
            e.mem.set_u32(point + 0x10 + 4 * lane, bits ^ mask);
        }
        point += 0x30;
    }
    if e.mem.f32(result + 0x3030) != saved {
        for lane in 0..4 {
            let bits = e.mem.u32(result + 0x3020 + 4 * lane);
            let mask = e.mem.u32(SIGN_MASK + 4 * lane);
            e.mem.set_u32(result + 0x3020 + 4 * lane, bits ^ mask);
        }
        let third = e.mem.u8(result + 0x304a);
        let rotated = (third >> 4) | ((third & 0xf) << 4);
        let second = e.mem.u8(result + 0x3049);
        e.mem.set_u8(result + 0x304a, rotated);
        let first = e.mem.u8(result + 0x3048);
        e.mem.set_u8(result + 0x3049, first);
        e.mem.set_u8(result + 0x3048, second);
        let head = e.mem.u16(result + 0x3040);
        let other = u32::from(second)
            .wrapping_add(u32::from(first))
            .wrapping_sub(1);
        let other_at = (result + 0x3040).wrapping_add(other.wrapping_mul(2));
        let moved = e.mem.u16(other_at);
        e.mem.set_u16(result + 0x3040, moved);
        e.mem.set_u16(other_at, head);
        if e.mem.u8(result + 0x3048) & e.mem.u8(result + 0x3049) == 2 {
            let low = e.mem.u16(result + 0x3042);
            let high = e.mem.u16(result + 0x3044);
            e.mem.set_u16(result + 0x3042, high);
            e.mem.set_u16(result + 0x3044, low);
        }
    }
}

fn format_override_warning(e: &mut Engine, entry: u32, type_a: i32, type_b: i32) {
    let registered_a = e.mem.i8(entry) as i32;
    let registered_b = e.mem.i8(entry + 1) as i32;
    let name_registered_a = engine_core::typed_call!(crate::havok::FAMILY, 0x00d4_64f0, crate::havok::simple_contacts::scalar_havok::hk_get_shape_type_name(e,crate::word_as(registered_a)); registers registered_a).u32();
    let name_registered_b = engine_core::typed_call!(crate::havok::FAMILY, 0x00d4_64f0, crate::havok::simple_contacts::scalar_havok::hk_get_shape_type_name(e,crate::word_as(registered_b)); registers registered_b).u32();
    let name_a = engine_core::typed_call!(crate::havok::FAMILY, 0x00d4_64f0, crate::havok::simple_contacts::scalar_havok::hk_get_shape_type_name(e,crate::word_as(type_a)); registers type_a).u32();
    let name_b = engine_core::typed_call!(crate::havok::FAMILY, 0x00d4_64f0, crate::havok::simple_contacts::scalar_havok::hk_get_shape_type_name(e,crate::word_as(type_b)); registers type_b).u32();
    e.with_stack(0x400, |e, buffer| {
        e.call(
            STRING_SNPRINTF,
            &args![
                buffer,
                1000u32,
                OVERRIDE_WARNING_FORMAT,
                name_a,
                name_b,
                name_registered_a,
                name_registered_b
            ],
        );
    });
}

fn keep_w(moved: Vec4, original: Vec4) -> Vec4 {
    [moved[0], moved[1], moved[2], original[3]]
}

fn last_sector(e: &Engine, track: u32) -> u32 {
    let size = e.mem.u32(track + 8);
    let data = e.mem.u32(track + 4);
    e.mem
        .u32(data.wrapping_add(size.wrapping_mul(4)).wrapping_sub(4))
}

fn local_ray(e: &mut Engine, placement: &Placement, input: u32, local: u32) {
    for word in 0..12 {
        let value = e.mem.u32(input + 4 * word);
        e.mem.set_u32(local + 4 * word, value);
    }
    for point in [0, 0x10] {
        let moved = placement.point_in(load4(e, input + point));
        store4(e, local + point, moved);
    }
}

fn moved_ray(e: &mut Engine, this: Ptr<HkpConvexTranslateShape>, input: u32, local: u32) {
    for word in 0..12 {
        let value = e.mem.u32(input + 4 * word);
        e.mem.set_u32(local + 4 * word, value);
    }
    let t = translation(e, this);
    for point in [0, 0x10] {
        let moved = zip_with(load4(e, input + point), t, |p, q| p - q);
        store4(e, local + point, moved);
    }
}

fn place_sphere(e: &mut Engine, frame: u32, body_a: u32, sphere: u32, outputs: &[u32]) {
    let rotated = rotate(e, frame + MOTION, load4(e, sphere));
    let motion = e.mem.u32(body_a + 8);
    for &offset in outputs {
        let base = load4(e, motion + offset);
        store4(
            e,
            frame + MOTION + offset,
            std::array::from_fn(|lane| base[lane] + rotated[lane]),
        );
    }
    let radius = x87_quiet_bits(e.mem.u32(sphere + 0xc));
    e.mem.set_u32(frame + SPHERE + SPHERE_RADIUS, radius);
    e.mem.set_u32(frame + CD_SHAPE, frame + SPHERE);
}

fn prepare_at_time(e: &mut Engine, base: u32, entry: u32, ctx: u32) {
    let first = e.mem.u32(base);
    e.mem.set_u32(base + 0x128, 0);
    let motion_a = e.mem.u32(first + 8) + 0x40;
    let time = x87_quiet_bits(e.mem.u32(ctx + 0x50));
    engine_core::typed_call!(crate::havok::FAMILY, 0x00cf_1510, crate::havok::strings_and_transforms::hkswepttransformutil_link::hk_swept_transform_util_lerp2(e,crate::word_as(motion_a),crate::word_as(time),crate::word_as(base + 0xa0)));
    let second = e.mem.u32(base + 4);
    let motion_b = e.mem.u32(second + 8) + 0x40;
    let time = x87_quiet_bits(e.mem.u32(e.mem.u32(base + 0xc) + 0x50));
    engine_core::typed_call!(crate::havok::FAMILY, 0x00cf_1510, crate::havok::strings_and_transforms::hkswepttransformutil_link::hk_swept_transform_util_lerp2(e,crate::word_as(motion_b),crate::word_as(time),crate::word_as(base + 0xe0)));
    let word = e.mem.u32(base + 0x10);
    e.mem.set_u32(base + 0x130, word);
    let (first_words, second_words) = (
        [e.mem.u32(first), e.mem.u32(first + 4)],
        [e.mem.u32(second), e.mem.u32(second + 4)],
    );
    e.mem.set_u32(base + 0x120, base + 0x80);
    let word = e.mem.u32(base + 0xc);
    e.mem.set_u32(base + 0x12c, word);
    e.mem.set_u32(base + 0x124, base + 0x90);
    e.mem.set_u32(base + 0x84, first_words[1]);
    e.mem.set_u32(base + 0x80, first_words[0]);
    e.mem.set_u32(base + 0x9c, second);
    e.mem.set_u32(base + 0x94, second_words[1]);
    e.mem.set_u32(base + 0x98, base + 0xe0);
    e.mem.set_u32(base + 0x8c, first);
    e.mem.set_u32(base + 0x88, base + 0xa0);
    e.mem.set_u32(base + 0x90, second_words[0]);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cb_22f0,
        crate::havok::maths::set_mul_inverse_mul(
            e,
            crate::word_as(base + 0x140),
            crate::word_as(base + 0xa0),
            crate::word_as(base + 0xe0)
        )
    );
    let dispatcher = e.mem.u32(ctx);
    let function = dispatcher_function(e, entry, dispatcher, 0x16d8);
    e.call(
        function,
        &args![base + 0x120, entry, entry + 0x30, entry + 0x20],
    );
}

fn process_entry(
    e: &mut Engine,
    base: u32,
    entry: u32,
    ctx: u32,
    third: u32,
    counter: Option<u32>,
) {
    let mut kind = u32::from(e.mem.u8(entry));
    let mut first = e.mem.u32(entry + 0x10);
    let mut second = e.mem.u32(entry + 0x14);
    if kind.wrapping_sub(2) > 0xc {
        return;
    }
    loop {
        match kind {
            2 => {
                fill_agent_input(e, base, first, second, ctx, entry);
                let (motion_a, motion_b) = (e.mem.u32(first + 8), e.mem.u32(second + 8));
                let step = x87_quiet(e.mem.f32(ctx + 0x58));
                let vector = swept_offset(e, motion_a, motion_b, step);
                store4(e, base + 0x70, vector);
                engine_core::typed_call!(
                    crate::havok::FAMILY,
                    0x00cb_22f0,
                    crate::havok::maths::set_mul_inverse_mul(
                        e,
                        crate::word_as(base + 0x20),
                        crate::word_as(motion_a),
                        crate::word_as(motion_b)
                    )
                );
                let dispatcher = e.mem.u32(ctx);
                let function = dispatcher_function(e, entry, dispatcher, 0x16dc);
                e.call(function, &args![base, entry, entry + 0x20, 0u32, third]);
                return;
            }
            4 => {
                sweep_entry(e, base, entry, ctx, third, (first, second), counter);
                return;
            }
            6 => {
                let object = e.mem.u32(entry + 0x20);
                e.vcall(object, 0x18, &args![first, second, ctx, third]);
                return;
            }
            10 | 12 | 14 => {
                let changed = base - 9;
                first = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                    crate::havok::FAMILY,
                    0x00cf_e1d0,
                    crate::havok::collision_manifolds::hk_agent_machine_process_transformed_shapes(
                        e,
                        crate::word_as(first),
                        crate::word_as(base + 0x180),
                        crate::word_as(base + 0x200),
                        crate::word_as(4u32),
                        crate::word_as(changed)
                    )
                ))
                .u32();
                second = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                    crate::havok::FAMILY,
                    0x00cf_e1d0,
                    crate::havok::collision_manifolds::hk_agent_machine_process_transformed_shapes(
                        e,
                        crate::word_as(second),
                        crate::word_as(base + 0x1c0),
                        crate::word_as(base + 0x4c0),
                        crate::word_as(4u32),
                        crate::word_as(changed)
                    )
                ))
                .u32();
                kind &= 0xf7;
                if kind.wrapping_sub(2) > 0xc {
                    return;
                }
            }
            _ => return,
        }
    }
}

fn quality_slot(this: Ptr<HkpCollisionDispatcher>, index: u32) -> u32 {
    dispatcher_address(this, COLLISION_QUALITY_INFO + QUALITY_INFO_SIZE * index)
}

fn relink_entry(e: &mut Engine, entry: u32) {
    let first_index = u32::from(e.mem.u16(entry + 4));
    let second_index = u32::from(e.mem.u16(entry + 6));
    let first_collidable = e.mem.u32(entry + 0x10);
    let first_entries = e.mem.u32(first_collidable + 0x50);
    e.mem.set_u32(first_entries + first_index * 8, entry);
    let second_collidable = e.mem.u32(entry + 0x14);
    let second_entries = e.mem.u32(second_collidable + 0x50);
    e.mem.set_u32(second_entries + second_index * 8, entry);
}

fn rotate(e: &Engine, motion: u32, v: Vec4) -> Vec4 {
    let column0 = load4(e, motion);
    let column1 = load4(e, motion + 0x10);
    let column2 = load4(e, motion + 0x20);
    std::array::from_fn(|lane| (v[1] * column1[lane] + v[0] * column0[lane]) + v[2] * column2[lane])
}

fn rounded_capacity(size: i32) -> i32 {
    let mut value = (size as u32).wrapping_add(3);
    value |= value >> 16;
    value |= value >> 8;
    value |= value >> 4;
    value |= value >> 2;
    ((value >> 1) | value).wrapping_add(1) as i32
}

pub(super) fn router_free(e: &mut Engine, block: u32, size: u32) {
    let allocator = router_allocator(e);
    e.vcall(allocator, 8, &args![block, size]);
}

fn shape_inheritance_entry(
    e: &Engine,
    this: Ptr<HkpCollisionDispatcher>,
    index: i32,
) -> (u32, u32) {
    let data = e.get(this, HkpCollisionDispatcher::m_shapeInheritanceData);
    let entry = data.wrapping_add((index as u32).wrapping_mul(8));
    (e.mem.u32(entry), e.mem.u32(entry + 4))
}

pub(in crate::havok) fn shape_type(e: &Engine, body: u32) -> u32 {
    let shape = e.mem.u32(body);
    e.mem.u32(shape + 0xc)
}

fn store_agent2_funcs(e: &mut Engine, this: Ptr<HkpCollisionDispatcher>, funcs: Ptr) {
    let index = e.get(this, HkpCollisionDispatcher::m_numAgent2Types) as u32;
    let entry = dispatcher_address(
        this,
        AGENT2_FUNC.wrapping_add(index.wrapping_mul(AGENT2_FUNCS_SIZE)),
    );
    for word in 0..5 {
        let value = e.mem.u32(funcs.addr() + 4 * word);
        e.mem.set_u32(entry + 4 * word, value);
    }
}

fn store_agent3_funcs(
    e: &mut Engine,
    this: Ptr<HkpCollisionDispatcher>,
    index: u32,
    words: &[u32; 16],
    symmetric: u32,
) {
    let entry = dispatcher_address(
        this,
        AGENT3_FUNC.wrapping_add(index.wrapping_mul(AGENT3_FUNCS_SIZE)),
    );
    for (word, value) in (0u32..).zip(words) {
        e.mem.set_u32(entry + 4 * word, *value);
    }
    e.mem.set_u32(entry + 0x40, symmetric);
}

use crate::havok::maths::sum3;

fn sweep_entry(
    e: &mut Engine,
    base: u32,
    entry: u32,
    ctx: u32,
    third: u32,
    bodies: (u32, u32),
    counter: Option<u32>,
) {
    let (first, second) = bodies;
    fill_agent_input(e, base, first, second, ctx, entry);
    let (motion_a, motion_b) = (e.mem.u32(first + 8), e.mem.u32(second + 8));
    let step = x87_quiet(e.mem.f32(ctx + 0x58));
    let vector = swept_offset(e, motion_a, motion_b, step);
    store4(e, base + 0x70, vector);
    let mut pending: Option<f32> = None;
    let mut update = false;
    if e.mem.f32(entry + 0x18) == e.mem.f32(ctx + 0x50) {
        update = true;
    } else {
        let object = e.mem.u32(ctx + 0x60);
        if e.mem.u32(object + 0x10) == 0 {
            copy_float(e, ctx + 0x54, entry + 0x18);
            for word in 0..4 {
                e.mem.set_u32(entry + 0x20 + 4 * word, 0);
            }
            let restarted = x87_quiet(e.mem.f32(UNSET_DISTANCE));
            e.mem.set_f32(entry + 0x2c, restarted);
            pending = Some(restarted);
        } else {
            prepare_at_time(e, base, entry, ctx);
            update = true;
        }
    }
    if update {
        copy_float(e, ctx + 0x54, entry + 0x18);
        let dot = entry_dot(e, entry + 0x20, base + 0x70);
        let remaining = f32::from_bits(x87_store32(x87_sub(
            x87_m32(e.mem.u32(entry + 0x2c)),
            f64::from(dot),
        )));
        if e.mem.f32(ctx + 8) <= remaining {
            e.mem.set_f32(entry + 0x2c, remaining);
            if e.mem.u8(entry + 2) != 0 {
                let dispatcher = e.mem.u32(ctx);
                let function = dispatcher_function(e, entry, dispatcher, 0x16b8);
                let word = e.mem.u32(base + 0x10);
                let passed = e.mem.u32(third + 4);
                e.call(function, &args![entry, entry + 0x30, word, passed]);
            }
            if let Some(counter) = counter {
                let count = e.mem.u32(counter).wrapping_add(1);
                e.mem.set_u32(counter, count);
            }
            return;
        }
        pending = Some(remaining);
    }
    let Some(distance) = pending else { return };
    e.mem.set_f32(base + 0x60, distance);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cb_22f0,
        crate::havok::maths::set_mul_inverse_mul(
            e,
            crate::word_as(base + 0x20),
            crate::word_as(motion_a),
            crate::word_as(motion_b)
        )
    );
    let dispatcher = e.mem.u32(ctx);
    let function = dispatcher_function(e, entry, dispatcher, 0x16dc);
    e.call(
        function,
        &args![base, entry, entry + 0x30, entry + 0x20, third],
    );
}

fn transform_sum3(v: Vec4) -> f32 {
    v[2] + (v[1] + v[0])
}

fn translation(e: &Engine, this: Ptr<HkpConvexTranslateShape>) -> Vec4 {
    load4(e, this.addr() + TRANSLATION)
}

// Typed from 00cfb080
pub fn reset_dispatch_tables(e: &mut Engine, this: Ptr<HkpCollisionDispatcher>) {
    e.set(this, HkpCollisionDispatcher::m_numAgent2Types, 1);
    e.set(this, HkpCollisionDispatcher::m_numAgent3Types, 1);
    for index in 0..TYPE_COUNT * TYPE_COUNT {
        if e.get(this, HkpCollisionDispatcher::m_debugAgent2Table) != 0 {
            for table in [
                HkpCollisionDispatcher::m_debugAgent2Table,
                HkpCollisionDispatcher::m_debugAgent2TablePred,
                HkpCollisionDispatcher::m_debugAgent3Table,
                HkpCollisionDispatcher::m_debugAgent3TablePred,
            ] {
                let base = e.get(this, table);
                e.mem
                    .set_u8(base.wrapping_add(3 * index + 2), UNSET_PRIORITY);
            }
        }
        for table in [
            AGENT2_TYPES,
            AGENT3_TYPES,
            AGENT2_TYPES_PRED,
            AGENT3_TYPES_PRED,
        ] {
            e.mem.set_u8(dispatcher_address(this, table + index), 0);
        }
    }
    for (slot, function) in (0u32..).zip(DEFAULT_AGENT2_FUNCS) {
        e.mem
            .set_u32(dispatcher_address(this, AGENT2_FUNC + 4 * slot), function);
    }

    e.mem
        .set_u8(dispatcher_address(this, AGENT2_FUNC + 0x10), 0);
    e.mem
        .set_u8(dispatcher_address(this, AGENT2_FUNC + 0x11), 1);
    e.mem
        .set_u32(dispatcher_address(this, AGENT3_FUNC), DEFAULT_AGENT3_FIRST);
    e.mem.set_u32(
        dispatcher_address(this, AGENT3_FUNC + 4),
        DEFAULT_AGENT3_SECOND,
    );
    for offset in [0x8, 0xc, 0x10, 0x14, 0x18, 0x1c, 0x28, 0x20, 0x24] {
        e.mem
            .set_u32(dispatcher_address(this, AGENT3_FUNC + offset), 0);
    }
    e.mem.set_u32(
        dispatcher_address(this, AGENT3_FUNC + 0x2c),
        DEFAULT_AGENT3_THIRD,
    );
    e.mem
        .set_u32(dispatcher_address(this, AGENT3_FUNC + 0x40), 0);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d9_23b0,
        crate::havok::data_containers::hkp_collision_dispatcher_update_register_agent3(
            e,
            crate::word_as(this)
        )
    );
    e.set(
        this,
        HkpCollisionDispatcher::m_collisionAgentRegistered,
        false,
    );
    if e.get(this, HkpCollisionDispatcher::m_debugAgent3Table) != 0 {
        for index in 0..TYPE_COUNT * TYPE_COUNT {
            for table in [
                HkpCollisionDispatcher::m_debugAgent3Table,
                HkpCollisionDispatcher::m_debugAgent3TablePred,
            ] {
                let base = e.get(this, table);
                e.mem
                    .set_u8(base.wrapping_add(3 * index + 2), UNSET_PRIORITY);
            }
        }
    }
}

// Typed from 00cfb2a0
#[allow(clippy::too_many_arguments)]
pub fn hkp_collision_dispatcher_internal_register_collision_agent(
    e: &mut Engine,
    this: Ptr<HkpCollisionDispatcher>,
    table: u32,
    value: u32,
    type_a: i32,
    type_b: i32,
    original_a: u32,
    original_b: u32,
    debug_table: u32,
    depth: i32,
) {
    e.set(
        this,
        HkpCollisionDispatcher::m_collisionAgentRegistered,
        true,
    );
    let mut index = 0;
    while index < e.get(this, HkpCollisionDispatcher::m_shapeInheritanceSize) {
        let (primary, alternate) = shape_inheritance_entry(e, this, index);
        if alternate == type_a as u32 {
            typed_call!(crate::havok::FAMILY, 0x00cf_b2a0, crate::havok::collision_manifolds::hkp_collision_dispatcher_internal_register_collision_agent(e,
                this,
                table,
                value,
                primary as i32,
                type_b,
                original_a,
                original_b,
                debug_table,
                depth + 1));
        }
        if alternate == type_b as u32 {
            typed_call!(crate::havok::FAMILY, 0x00cf_b2a0, crate::havok::collision_manifolds::hkp_collision_dispatcher_internal_register_collision_agent(e,
                this,
                table,
                value,
                type_a,
                primary as i32,
                original_a,
                original_b,
                debug_table,
                depth + 1));
        }
        index += 1;
    }

    let (mut first_a, mut end_a) = (type_a, type_a.wrapping_add(1));
    let (mut first_b, mut end_b) = (type_b, type_b.wrapping_add(1));
    let mut total_depth = depth;
    if type_a == ANY_TYPE {
        total_depth += 1;
        first_a = 1;
        end_a = TYPE_COUNT as i32;
    }
    if type_b == ANY_TYPE {
        total_depth += 1;
        first_b = 1;
        end_b = TYPE_COUNT as i32;
    }
    for a in first_a..end_a {
        for b in first_b..end_b {
            let pair = (a as u32).wrapping_mul(TYPE_COUNT).wrapping_add(b as u32);
            e.mem
                .set_u8(table.wrapping_add(pair), value.to_le_bytes()[0]);
            if debug_table == 0 {
                continue;
            }
            let entry = debug_table.wrapping_add(pair.wrapping_mul(3));
            let existing = e.mem.i8(entry + 2) as i32;
            if e.get(this, HkpCollisionDispatcher::m_checkEnabled) && total_depth > existing {
                format_override_warning(e, entry, type_a, type_b);
            }
            e.mem.set_u8(entry, original_a.to_le_bytes()[0]);
            e.mem.set_u8(entry + 1, original_b.to_le_bytes()[0]);
            e.mem.set_u8(entry + 2, total_depth.to_le_bytes()[0]);
        }
    }
}

// Typed from 00cfb510
pub fn merge_alternate_types(
    e: &mut Engine,
    this: Ptr<HkpCollisionDispatcher>,
    target: u32,
    source: u32,
    depth: u32,
) {
    let source_flags = e
        .mem
        .u32(dispatcher_address(this, HAS_ALTERNATE_TYPE + 4 * source));
    let target_word = dispatcher_address(this, HAS_ALTERNATE_TYPE + 4 * target);
    let merged = e.mem.u32(target_word) | source_flags;
    e.mem.set_u32(target_word, merged);
    let mut index = 0;
    while index < e.get(this, HkpCollisionDispatcher::m_shapeInheritanceSize) {
        let (primary, alternate) = shape_inheritance_entry(e, this, index);
        if alternate == target {
            typed_call!(
                crate::havok::FAMILY,
                0x00cf_b510,
                crate::havok::collision_manifolds::merge_alternate_types(
                    e,
                    this,
                    primary,
                    alternate,
                    depth + 1
                )
            );
        }
        index += 1;
    }
}

// Typed from 00cfb570
pub fn initialize_quality_info(e: &mut Engine, this: Ptr<HkpCollisionDispatcher>, info: Ptr) {
    let i = info.addr();
    let input = |e: &Engine, offset: u32| e.mem.f32(i + offset);
    let min_delta_time = x87_quiet(input(e, 8));
    e.set(
        this,
        HkpCollisionDispatcher::m_expectedMinPsiDeltaTime,
        min_delta_time,
    );
    let max_linear_velocity = x87_quiet(input(e, 0xc));
    e.set(
        this,
        HkpCollisionDispatcher::m_expectedMaxLinearVelocity,
        max_linear_velocity,
    );

    let tolerance = x87_quiet(input(e, 4));
    let half: f64 = e.global(HALF_DOUBLE);

    let fall = f32::from_bits(x87_store32(x87_mul(
        x87_mul(
            x87_mul(x87_m32(e.mem.u32(i)), half),
            x87_m32(e.mem.u32(i + 8)),
        ),
        x87_m32(e.mem.u32(i + 8)),
    )));
    let first = quality_slot(this, 1);
    e.mem.set_u8(first + 0x3e, e.mem.u8(i + 0x2b));
    for offset in [0u32, 4, 0xc] {
        e.mem.set_f32(first + offset, tolerance);
    }
    if e.mem.u8(i + 0x29) != 0 {
        let minus_two: f64 = e.global(MINUS_TWO_DOUBLE);
        e.mem
            .set_u32(first + 0xc, x87_store32(x87_mul(minus_two, fall as f64)));
    }
    e.mem.set_f32(first + 8, tolerance);
    if e.mem.u8(i + 0x2a) != 0 {
        let minus_one: f64 = e.global(MINUS_ONE_DOUBLE);
        e.mem
            .set_u32(first + 8, x87_store32(x87_mul(minus_one, fall as f64)));
    }
    let large = x87_quiet(e.global::<f32>(LARGE_FLOAT));
    e.mem.set_f32(first + 0x34, large);
    e.mem.set_u32(first + 0x10, 0);
    e.mem.set_u8(first + 0x14, 0);
    let priority = e.mem.u16(i + 0x20);
    e.mem.set_u16(first + 0x3c, priority);
    let floor = x87_quiet(e.global::<f32>(KEEP_CONTACT_FLOAT_A));
    e.mem.set_f32(first + 0x18, floor);
    e.mem.set_f32(first + 0x1c, floor);
    let ceiling = x87_quiet(e.global::<f32>(KEEP_CONTACT_FLOAT_B));
    e.mem.set_f32(first + 0x28, ceiling);
    e.mem.set_f32(first + 0x2c, ceiling);
    let huge: f64 = e.global(MINUS_HUGE_DOUBLE);
    e.mem.set_u32(first + 0x30, x87_store32(huge.abs()));
    for offset in [0x20u32, 0x24, 0x38] {
        e.mem.set_f32(first + offset, 1.0);
    }

    for index in [7, 2, 3, 4, 5] {
        copy_quality_info(e, first, quality_slot(this, index));
    }
    let seventh = quality_slot(this, 7);
    for offset in [0xcu32, 4, 8] {
        e.mem.set_f32(seventh + offset, tolerance);
    }

    let wants_continuous = e.mem.u8(i + 0x28) != 0;
    if wants_continuous {
        fill_time_of_impact_entry(e, quality_slot(this, 2), i, 0x10, 0x22, true);
        fill_time_of_impact_entry(e, quality_slot(this, 3), i, 0x14, 0x22, false);
        fill_time_of_impact_entry_third(e, quality_slot(this, 4), i);
    }

    let fifth = quality_slot(this, 5);
    e.mem.set_f32(fifth, tolerance);
    if wants_continuous {
        fill_forced_time_of_impact_entry(e, fifth, i);
    }
    let sixth = quality_slot(this, 6);
    copy_quality_info(e, fifth, sixth);
    e.mem.set_f32(sixth + 0xc, tolerance);
    e.mem.set_f32(sixth + 8, tolerance);

    let table = dispatcher_address(this, COLLISION_QUALITY_TABLE);
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_61c0,
        crate::crt::mem::memset(e, crate::word_as(table), 1u32, 100u32)
    );
    for (offset, quality) in COLLISION_QUALITY_PAIRS {
        e.mem.set_u8(table + offset, quality);
    }
}

// Typed from 00cfbb40
pub fn free_debug_tables(e: &mut Engine, this: Ptr<HkpCollisionDispatcher>) {
    if e.get(this, HkpCollisionDispatcher::m_debugAgent2Table) == 0 {
        return;
    }
    for table in [
        HkpCollisionDispatcher::m_debugAgent2Table,
        HkpCollisionDispatcher::m_debugAgent2TablePred,
        HkpCollisionDispatcher::m_debugAgent3Table,
        HkpCollisionDispatcher::m_debugAgent3TablePred,
    ] {
        let block = e.get(this, table);
        let router = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c8_5750,
            crate::havok::agents::memory_router(e)
        );
        let allocator = e.mem.u32(router + 0x14);
        e.vcall(allocator, 8, &args![block, 0xc00u32]);
    }
    for table in [
        HkpCollisionDispatcher::m_debugAgent2Table,
        HkpCollisionDispatcher::m_debugAgent2TablePred,
        HkpCollisionDispatcher::m_debugAgent3Table,
        HkpCollisionDispatcher::m_debugAgent3TablePred,
    ] {
        e.set(this, table, 0);
    }
}

// Typed from 00cfbbe0
pub fn register_collision_agents(
    e: &mut Engine,
    this: Ptr<HkpCollisionDispatcher>,
    funcs: Ptr,
    type_a: i32,
    type_b: i32,
) {
    store_agent2_funcs(e, this, funcs);
    let debug = e.get(this, HkpCollisionDispatcher::m_debugAgent3Table);
    typed_call!(
        crate::havok::FAMILY,
        0x00cf_b2a0,
        hkp_collision_dispatcher_internal_register_collision_agent(
            e,
            this,
            dispatcher_address(this, AGENT3_TYPES),
            1,
            type_a,
            type_b,
            type_a as u32,
            type_b as u32,
            debug,
            0,
        )
    );
    let index = e.get(this, HkpCollisionDispatcher::m_numAgent2Types) as u32;
    let debug = e.get(this, HkpCollisionDispatcher::m_debugAgent2Table);
    typed_call!(
        crate::havok::FAMILY,
        0x00cf_b2a0,
        hkp_collision_dispatcher_internal_register_collision_agent(
            e,
            this,
            dispatcher_address(this, AGENT2_TYPES),
            index,
            type_a,
            type_b,
            type_a as u32,
            type_b as u32,
            debug,
            0,
        )
    );
    if e.mem.u8(funcs.addr() + 0x11) != 0 {
        let debug = e.get(this, HkpCollisionDispatcher::m_debugAgent3TablePred);
        typed_call!(
            crate::havok::FAMILY,
            0x00cf_b2a0,
            hkp_collision_dispatcher_internal_register_collision_agent(
                e,
                this,
                dispatcher_address(this, AGENT3_TYPES_PRED),
                1,
                type_a,
                type_b,
                type_a as u32,
                type_b as u32,
                debug,
                0,
            )
        );
        let index = e.get(this, HkpCollisionDispatcher::m_numAgent2Types) as u32;
        let debug = e.get(this, HkpCollisionDispatcher::m_debugAgent2TablePred);
        typed_call!(
            crate::havok::FAMILY,
            0x00cf_b2a0,
            hkp_collision_dispatcher_internal_register_collision_agent(
                e,
                this,
                dispatcher_address(this, AGENT2_TYPES_PRED),
                index,
                type_a,
                type_b,
                type_a as u32,
                type_b as u32,
                debug,
                0,
            )
        );
    }
    let count = e.get(this, HkpCollisionDispatcher::m_numAgent2Types);
    e.set(
        this,
        HkpCollisionDispatcher::m_numAgent2Types,
        count.wrapping_add(1),
    );
}

// Typed from 00cfbcc0
pub fn register_agent_pair(
    e: &mut Engine,
    this: Ptr<HkpCollisionDispatcher>,
    funcs: Ptr,
    type_a: i32,
    type_b: i32,
) {
    store_agent2_funcs(e, this, funcs);
    let index = e.get(this, HkpCollisionDispatcher::m_numAgent2Types) as u32;
    let debug = e.get(this, HkpCollisionDispatcher::m_debugAgent2Table);
    typed_call!(
        crate::havok::FAMILY,
        0x00cf_b2a0,
        hkp_collision_dispatcher_internal_register_collision_agent(
            e,
            this,
            dispatcher_address(this, AGENT2_TYPES),
            index,
            type_a,
            type_b,
            type_a as u32,
            type_b as u32,
            debug,
            0,
        )
    );
    if e.mem.u8(funcs.addr() + 0x11) != 0 {
        let index = e.get(this, HkpCollisionDispatcher::m_numAgent2Types) as u32;
        let debug = e.get(this, HkpCollisionDispatcher::m_debugAgent2TablePred);
        typed_call!(
            crate::havok::FAMILY,
            0x00cf_b2a0,
            hkp_collision_dispatcher_internal_register_collision_agent(
                e,
                this,
                dispatcher_address(this, AGENT2_TYPES_PRED),
                index,
                type_a,
                type_b,
                type_a as u32,
                type_b as u32,
                debug,
                0,
            )
        );
    }
    let count = e.get(this, HkpCollisionDispatcher::m_numAgent2Types);
    e.set(
        this,
        HkpCollisionDispatcher::m_numAgent2Types,
        count.wrapping_add(1),
    );
}

// Typed from 00cfbd60
pub fn register_symmetric_agent(
    e: &mut Engine,
    this: Ptr<HkpCollisionDispatcher>,
    funcs: Ptr,
    type_a: i32,
    type_b: i32,
) -> u32 {
    e.set(this, HkpCollisionDispatcher::m_agent3Registered, true);
    let words: [u32; 16] =
        std::array::from_fn(|word| e.mem.u32(funcs.addr() + 4 * u32::try_from(word).unwrap()));
    let predictive = words[0xc] & 0xff != 0;
    let ignore_symmetric = words[0xc] & 0xff00 != 0;
    let reuse_previous = words[0xc] & 0xff0000 != 0;
    let mut symmetric = 0u32;
    if type_a != type_b && !ignore_symmetric {
        symmetric = 2;
        let index = e.get(this, HkpCollisionDispatcher::m_numAgent3Types) as u32;
        store_agent3_funcs(e, this, index, &words, symmetric);
        let debug = e.get(this, HkpCollisionDispatcher::m_debugAgent3Table);
        typed_call!(
            crate::havok::FAMILY,
            0x00cf_b2a0,
            hkp_collision_dispatcher_internal_register_collision_agent(
                e,
                this,
                dispatcher_address(this, AGENT3_TYPES),
                index,
                type_b,
                type_a,
                type_b as u32,
                type_a as u32,
                debug,
                0,
            )
        );
        if predictive {
            let index = e.get(this, HkpCollisionDispatcher::m_numAgent3Types) as u32;
            let debug = e.get(this, HkpCollisionDispatcher::m_debugAgent3TablePred);
            typed_call!(
                crate::havok::FAMILY,
                0x00cf_b2a0,
                hkp_collision_dispatcher_internal_register_collision_agent(
                    e,
                    this,
                    dispatcher_address(this, AGENT3_TYPES_PRED),
                    index,
                    type_b,
                    type_a,
                    type_b as u32,
                    type_a as u32,
                    debug,
                    0,
                )
            );
        }
        let count = e.get(this, HkpCollisionDispatcher::m_numAgent3Types);
        e.set(
            this,
            HkpCollisionDispatcher::m_numAgent3Types,
            count.wrapping_add(1),
        );
        symmetric = 1;
    }
    let mut index = e.get(this, HkpCollisionDispatcher::m_numAgent3Types) as u32;
    if !reuse_previous {
        e.set(
            this,
            HkpCollisionDispatcher::m_numAgent3Types,
            (index as i32).wrapping_add(1),
        );
        store_agent3_funcs(e, this, index, &words, symmetric);
    } else {
        index = index.wrapping_sub(1);
    }
    let debug = e.get(this, HkpCollisionDispatcher::m_debugAgent3Table);
    typed_call!(
        crate::havok::FAMILY,
        0x00cf_b2a0,
        hkp_collision_dispatcher_internal_register_collision_agent(
            e,
            this,
            dispatcher_address(this, AGENT3_TYPES),
            index,
            type_a,
            type_b,
            type_a as u32,
            type_b as u32,
            debug,
            0,
        )
    );
    if predictive {
        let debug = e.get(this, HkpCollisionDispatcher::m_debugAgent3TablePred);
        typed_call!(
            crate::havok::FAMILY,
            0x00cf_b2a0,
            hkp_collision_dispatcher_internal_register_collision_agent(
                e,
                this,
                dispatcher_address(this, AGENT3_TYPES_PRED),
                index,
                type_a,
                type_b,
                type_a as u32,
                type_b as u32,
                debug,
                0,
            )
        );
    }
    index
}

// Typed from 00cfbed0
pub fn hkp_collision_dispatcher_calc_content_statistics(
    e: &mut Engine,
    this: Ptr<HkpCollisionDispatcher>,
    collector: u32,
    _unused_1: u32,
) {
    let capacity_and_flags = e.get(
        this,
        HkpCollisionDispatcher::m_shapeInheritanceCapacityAndFlags,
    );
    if (capacity_and_flags as i32) >= 0 || e.mem.u8(collector + 0x10) != 0 {
        let data = e.get(this, HkpCollisionDispatcher::m_shapeInheritanceData);
        let size = e.get(this, HkpCollisionDispatcher::m_shapeInheritanceSize);
        let capacity_bytes = (capacity_and_flags & 0x3fff_ffff).wrapping_mul(8);
        let allocated = e
            .call(GET_ALLOCATED_SIZE, &args![data, capacity_bytes])
            .u32();
        e.vcall(
            collector,
            0x14,
            &args![
                3u32,
                SHAPE_INHERITANCE_NAME,
                data,
                (size as u32).wrapping_mul(8),
                allocated
            ],
        );
    }
    for index in 0..CONTACT_MGR_FACTORY_COUNT {
        let factory = e.mem.u32(dispatcher_address(this, 0xc + 4 * index));
        e.vcall(
            collector,
            0xc,
            &args![CONTACT_MGR_FACTORY_NAME, factory, 0u32],
        );
    }
}

// Typed from 00cfbf60
pub fn register_alternate_shape(
    e: &mut Engine,
    this: Ptr<HkpCollisionDispatcher>,
    primary: u32,
    alternate: u32,
) {
    let mut index = 0;
    while index < e.get(this, HkpCollisionDispatcher::m_shapeInheritanceSize) {
        let (entry_primary, entry_alternate) = shape_inheritance_entry(e, this, index);
        if entry_primary == primary && entry_alternate == alternate {
            let size = e.get(this, HkpCollisionDispatcher::m_shapeInheritanceSize) - 1;
            e.set(this, HkpCollisionDispatcher::m_shapeInheritanceSize, size);
            let data = e.get(this, HkpCollisionDispatcher::m_shapeInheritanceData);
            for entry in index..size {
                let from = data.wrapping_add((entry as u32 + 1).wrapping_mul(8));
                let to = data.wrapping_add((entry as u32).wrapping_mul(8));
                let (first, second) = (e.mem.u32(from), e.mem.u32(from + 4));
                e.mem.set_u32(to, first);
                e.mem.set_u32(to + 4, second);
            }
        } else {
            index += 1;
        }
    }
    typed_call!(
        crate::havok::FAMILY,
        0x00cf_b510,
        crate::havok::collision_manifolds::merge_alternate_types(e, this, primary, alternate, 0)
    );
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let capacity_and_flags = e.get(
        this,
        HkpCollisionDispatcher::m_shapeInheritanceCapacityAndFlags,
    );
    if e.get(this, HkpCollisionDispatcher::m_shapeInheritanceSize)
        == (capacity_and_flags & 0x3fff_ffff) as i32
    {
        let allocator = e.mem.u32(router + 0x10);
        let array = dispatcher_address(this, 0x1e24);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c9_0940,
            crate::havok::world::reserve_more(
                e,
                crate::word_as(allocator),
                crate::word_as(array),
                crate::word_as(8u32)
            )
        );
    }
    let size = e.get(this, HkpCollisionDispatcher::m_shapeInheritanceSize);
    let data = e.get(this, HkpCollisionDispatcher::m_shapeInheritanceData);
    let entry = data.wrapping_add((size as u32).wrapping_mul(8));
    e.mem.set_u32(entry, primary);
    e.mem.set_u32(entry + 4, alternate);
    e.set(
        this,
        HkpCollisionDispatcher::m_shapeInheritanceSize,
        size.wrapping_add(1),
    );
}

// Typed from 00cfc030
pub fn construct_dispatcher(
    e: &mut Engine,
    this: Ptr<HkpCollisionDispatcher>,
    default_agent: u32,
    contact_mgr_factory: u32,
) -> Ptr<HkpCollisionDispatcher> {
    e.set(
        this,
        HkpCollisionDispatcher::m_defaultCollisionAgent,
        default_agent,
    );
    e.set(this, HkpCollisionDispatcher::m_referenceCount, 1);
    e.set(this, HkpCollisionDispatcher::vtable, DISPATCHER_VTABLE);
    for index in 0..64 {
        let entry = dispatcher_address(this, AGENT2_FUNC + 0x10 + index * AGENT2_FUNCS_SIZE);
        e.mem.set_u8(entry, 0);
        e.mem.set_u8(entry + 1, 0);
    }
    for index in 0..16 {
        let entry = dispatcher_address(this, AGENT3_FUNC + index * AGENT3_FUNCS_SIZE);
        e.mem.set_u8(entry + 0x30, 0);
        e.mem.set_u8(entry + 0x31, 0);
        e.mem.set_u8(entry + 0x32, 0);
        for offset in [0x18, 0x1c, 0x20, 0x24, 0x28] {
            e.mem.set_u32(entry + offset, 0);
        }
    }
    e.set(this, HkpCollisionDispatcher::m_shapeInheritanceData, 0);
    e.set(this, HkpCollisionDispatcher::m_shapeInheritanceSize, 0);
    e.set(
        this,
        HkpCollisionDispatcher::m_shapeInheritanceCapacityAndFlags,
        0x8000_0000,
    );
    e.set(this, HkpCollisionDispatcher::m_debugAgent2Table, 0);
    e.set(this, HkpCollisionDispatcher::m_debugAgent2TablePred, 0);
    e.set(this, HkpCollisionDispatcher::m_debugAgent3Table, 0);
    e.set(this, HkpCollisionDispatcher::m_debugAgent3TablePred, 0);
    e.set(
        this,
        HkpCollisionDispatcher::m_collisionAgentRegistered,
        false,
    );
    e.set(this, HkpCollisionDispatcher::m_checkEnabled, true);
    e.set(this, HkpCollisionDispatcher::m_numAgent3Types, 0);
    e.set(
        this,
        HkpCollisionDispatcher::m_midphaseAgent3Registered,
        false,
    );
    for index in 0..CONTACT_MGR_FACTORY_COUNT {
        e.mem.set_u32(
            dispatcher_address(this, 0xc + 4 * index),
            contact_mgr_factory,
        );
        if contact_mgr_factory != 0 {
            e.call(ADD_REFERENCE, &args![contact_mgr_factory]);
        }
    }
    for index in 0..TYPE_COUNT {
        e.mem.set_u32(
            dispatcher_address(this, HAS_ALTERNATE_TYPE + 4 * index),
            1 << index,
        );
    }
    typed_call!(
        crate::havok::FAMILY,
        0x00cf_b080,
        crate::havok::collision_manifolds::reset_dispatch_tables(e, this)
    );
    e.set(this, HkpCollisionDispatcher::m_agent3Registered, false);
    this
}

// Typed from 00cfc140
pub fn destroy_dispatcher(e: &mut Engine, this: Ptr<HkpCollisionDispatcher>) {
    e.set(this, HkpCollisionDispatcher::vtable, DISPATCHER_VTABLE);
    typed_call!(
        crate::havok::FAMILY,
        0x00cf_bb40,
        crate::havok::collision_manifolds::free_debug_tables(e, this)
    );
    for index in 0..CONTACT_MGR_FACTORY_COUNT {
        let factory = e.mem.u32(dispatcher_address(this, 0xc + 4 * index));
        if factory != 0 {
            e.call(REMOVE_REFERENCE, &args![factory]);
        }
    }
    let router = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let allocator = e.mem.u32(router + 0x10);
    e.set(this, HkpCollisionDispatcher::m_shapeInheritanceSize, 0);
    let capacity_and_flags = e.get(
        this,
        HkpCollisionDispatcher::m_shapeInheritanceCapacityAndFlags,
    );
    if (capacity_and_flags as i32) >= 0 {
        let data = e.get(this, HkpCollisionDispatcher::m_shapeInheritanceData);
        e.vcall(
            allocator,
            0x10,
            &args![data, (capacity_and_flags & 0x3fff_ffff).wrapping_mul(8)],
        );
    }
    e.set(this, HkpCollisionDispatcher::m_shapeInheritanceData, 0);
    e.set(
        this,
        HkpCollisionDispatcher::m_shapeInheritanceCapacityAndFlags,
        0x8000_0000,
    );
    e.set(
        this,
        HkpCollisionDispatcher::vtable,
        REFERENCED_OBJECT_VTABLE,
    );
}

// Typed from 00cfcc70
pub fn hkp_simple_constraint_contact_mgr_reserve_contact_points_impl(
    e: &mut Engine,
    this: Ptr,
    count: u32,
) -> u32 {
    let base = this.addr();
    let atom = e.mem.u32(base + 0x3c);
    let used = u32::from(e.mem.u16(atom + 4)).wrapping_add(count);
    let reserved = u32::from(e.mem.u16(base + 0x10));
    let total = reserved.wrapping_add(used);
    let limit = u32::from(e.mem.u16(atom + 0xc)).wrapping_sub(2);
    if (total as i32) > (limit as i32) {
        return 1;
    }
    let sum = e.mem.u8(base + 0x10).wrapping_add(count.to_le_bytes()[0]);
    e.mem.set_u16(base + 0x10, u16::from(sum));
    0
}

// Typed from 00cfd200
pub fn hkp_simple_contact_constraint_data_free_contact_point(
    e: &mut Engine,
    this: Ptr,
    owner: Ptr,
    id: u16,
) -> i32 {
    let (data, owner) = (this.addr(), owner.addr());
    let table = e.mem.u32(data + 0xc);
    let index = u32::from(e.mem.u8(table.wrapping_add(u32::from(id))));
    let atom = e.mem.u32(data + 0x28);
    e.mem.set_u8(table.wrapping_add(u32::from(id)), 0xff);
    let old_atom = e.mem.u32(data + 0x28);
    let count = u32::from(e.mem.u16(atom + 4));
    let (mut second, mut third) = (0u32, 0u32);
    let mut size = 0u32;
    if count == 2 {
        size = count + 0x1e;
        second = 1;
        third = 1;
    }
    second += 1;
    if count & 1 != 0 {
        size += 0x30;
    } else {
        size += 0x40;
    }
    third += 1;
    typed_call!(crate::havok::FAMILY, 0x00cf_d950, crate::havok::collision_manifolds::hkp_simple_contact_constraint_atom_util_remove_at_and_copy(e, Ptr::new(atom), index as i32));
    let stride = u32::from(e.mem.u8(atom + 0xa));
    let slot = stride
        .wrapping_mul(i32::from(crate::word_as::<i16>(index)) as u32)
        .wrapping_add(atom)
        .wrapping_add(u32::from(e.mem.u16(atom + 6)) << 5)
        .wrapping_add(0x3f);
    let flags = e.mem.u8(slot);
    e.mem.set_u8(slot, flags & 0xfd);

    let new_atom = e.with_stack(0x34, |e, frame| {
        let frame = frame.addr();
        e.mem.set_u32(frame + 0x2c, owner);
        e.mem.set_u32(frame + 0x30, u32::from(id));
        let flag_byte = frame + 0x30;
        e.mem.set_u8(flag_byte, 0);
        let current = e.mem.u32(data + 0x28);
        let new_atom = e
            .call(OPTIMIZE_CAPACITY, &args![current, 1u32, flag_byte])
            .u32();
        e.mem.set_u32(data + 0x28, new_atom);
        typed_call!(
            crate::havok::FAMILY,
            0x00cf_d7d0,
            crate::havok::collision_manifolds::rebase_contact_ids(
                e,
                Ptr::new(data + 0xc),
                index as i32
            )
        );
        let constraint = e.mem.u32(data + 0x24);
        let block = e.mem.u32(constraint + 0x30);
        if block != 0 {
            let first_counter = e.mem.u32(owner + OWNER_COUNTER_FIRST).wrapping_sub(size);
            e.mem.set_u32(owner + OWNER_COUNTER_FIRST, first_counter);
            let second_counter = e.mem.u32(owner + OWNER_COUNTER_SECOND).wrapping_sub(second);
            e.mem.set_u32(owner + OWNER_COUNTER_SECOND, second_counter);
            let third_counter = e.mem.u32(owner + OWNER_COUNTER_THIRD).wrapping_sub(third);
            e.mem.set_u32(owner + OWNER_COUNTER_THIRD, third_counter);
            let block = e.mem.u32(constraint + 0x30);
            for (offset, share) in [(0x16u32, second), (0x18, third), (0x14, size)] {
                let value = e
                    .mem
                    .u16(block + offset)
                    .wrapping_sub(crate::word_as(share));
                e.mem.set_u16(block + offset, value);
            }
        }
        if e.mem.u8(flag_byte) != 0 {
            let current = e.mem.u32(data + 0x28);
            let atom_size = u32::from(e.mem.u16(current + 2));
            let constraint = e.mem.u32(data + 0x24);
            engine_core::typed_call!(crate::havok::FAMILY, 0x00d2_75a0, crate::havok::world_utilities::hkpworldconstraintutil_sdk::hkp_world_constraint_util_update_father_of_moved_atom(e,crate::word_as(constraint),crate::word_as(old_atom),crate::word_as(current),crate::word_as(atom_size)));
            let current = e.mem.u32(data + 0x28);
            e.mem
                .set_u32(data + 0x2c, u32::from(e.mem.u16(current + 2)));
        }
        new_atom
    });
    let flags = e.mem.u16(new_atom + 0x10);
    e.mem.set_u16(new_atom + 0x10, flags | 5);
    count.wrapping_sub(1) as i32
}

// Typed from 00cfd670
pub fn construct_contact_manager(
    e: &mut Engine,
    this: Ptr,
    world: u32,
    body_a: u32,
    body_b: u32,
) -> Ptr {
    let base = this.addr();
    e.mem.set_u16(base + 6, 1);
    e.mem.set_u32(base + 8, 0);
    e.mem.set_u32(base, 0x010c_c984);
    engine_core::typed_call!(crate::havok::FAMILY, 0x00d9_2f20, crate::havok::simple_contacts::hkpsimplecontactconstraintdata_sdk::the_constructor_allocates_the_atom_and_sizes_it_from_the_bodies(e,crate::word_as(base + 0x14),crate::word_as(base + 0x44),crate::word_as(body_a),crate::word_as(body_b)));
    engine_core::typed_call!(crate::havok::FAMILY, 0x00cf_3f40, crate::havok::lifecycle::construct_empty_instance(e, crate::word_as(base + 0x44), 1u8); words base + 0x44, 1u32);
    e.mem.set_u32(base + 0x58, body_a);
    e.mem.set_u16(base + 0x12, 0);
    e.mem.set_u16(base + 0x10, 0);
    e.mem.set_u16(base + 0x18, 0);
    e.mem.set_u16(base + 0x48, 0);
    e.mem.set_u32(base + 0x50, base + 0x14);
    e.mem.set_u32(base + 0x5c, body_b);
    e.mem.set_u32(base + 0x78, 0xffff_ffff);
    e.mem.set_u32(base + 0xc, world);
    let type_a = e.mem.i8(body_a + 0x2a) as u32;
    let type_b = e.mem.i8(body_b + 0x2a) as u32;
    let tables = e.mem.u32(world + 0x80);
    let row = type_a.wrapping_mul(5);
    let slot = type_b
        .wrapping_add(tables)
        .wrapping_add(row.wrapping_mul(2))
        .wrapping_add(0x1bb0);
    let index = (e.mem.i8(slot) as u32) << 6;
    let priority = u32::from(e.mem.u16(index.wrapping_add(tables).wrapping_add(0x1c5c)));
    engine_core::typed_call!(crate::havok::FAMILY, 0x00cf_3070, crate::havok::methods::set_priority(e, crate::word_as(base + 0x44), crate::word_as(priority)); words base + 0x44, priority);
    this
}

// Typed from 00cfd7d0
pub fn rebase_contact_ids(e: &mut Engine, this: Ptr, threshold: i32) {
    let base = this.addr();
    let mut index = e.mem.i32(base + 4).wrapping_sub(1);
    if index < 0 {
        return;
    }
    loop {
        let data = e.mem.u32(base);
        let slot = data.wrapping_add(index as u32);
        let value = e.mem.u8(slot);
        if value != 0xff && i32::from(value) > threshold {
            e.mem.set_u8(slot, value.wrapping_sub(1));
        }
        index = index.wrapping_sub(1);
        if index < 0 {
            break;
        }
    }
}

// Typed from 00cfd800
pub fn hkp_simple_constraint_contact_mgr_set_contact_point_properties(
    e: &mut Engine,
    this: Ptr,
    first: u32,
    second: u32,
    limit: i32,
    properties: Ptr,
) -> u32 {
    let (this, properties) = (this.addr(), properties.addr());
    let body_a = e.mem.u32(this + 0x58);
    let body_b = e.mem.u32(this + 0x5c);
    let product = x87_store32(x87_mul(
        x87_load32(e.mem.u32(body_b + 0x90)),
        x87_m32(e.mem.u32(body_a + 0x90)),
    ));
    let root = x87_store32(engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_6040,
        crate::crt::math::ci_sqrt(e, x87_load32(product))
    ));
    let value = x87_quiet_bits(root);

    e.with_stack(0x14, |e, frame| {
        let value_at = frame.addr() + 0x10;
        e.mem.set_u32(value_at, value);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00ca_9360,
            crate::havok::binary_serialization::hkbasetypes_geometry::hk_ufloat8_operator_assign(
                e,
                crate::word_as(properties + 0xc),
                crate::word_as(value_at)
            )
        );
    });
    let product = x87_store32(x87_mul(
        x87_load32(e.mem.u32(body_b + 0x94)),
        x87_m32(e.mem.u32(body_a + 0x94)),
    ));
    let root = x87_store32(engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_6040,
        crate::crt::math::ci_sqrt(e, x87_load32(product))
    ));
    let scale: f64 = e.global(ONE_TWENTY_EIGHT);
    let scaled = x87_store32(x87_mul(x87_load32(root), scale));
    let byte = engine_core::x87::fistp(x87_load32(scaled)).to_le_bytes()[0];
    e.mem.set_u8(properties + 0xd, byte);
    e.mem.set_u8(properties + 0xe, 0);
    let mut end = first;
    let mut next = e.mem.u32(first + 0xc);
    while next != 0 {
        end = next;
        next = e.mem.u32(end + 0xc);
    }
    let adjust = i32::from(e.mem.i8(end + 0x10)) as u32;
    let mut result = end.wrapping_add(adjust);
    let atom = e.mem.u32(this + 0x3c);
    let second_count = i32::from(e.mem.u8(atom + 9));
    let first_count = i32::from(e.mem.u8(atom + 8));
    if second_count + first_count != 0 {
        let (mut near, mut far) = if result == body_a {
            (first, second)
        } else {
            result = body_b;
            (second, first)
        };
        let first_limit = first_count.min(limit);
        let second_limit = second_count.min(limit.wrapping_sub(first_limit));
        let tail = properties + 0x14 + 4 * first_limit as u32;
        if e.mem.i32(near + 4) == -1 && e.mem.u32(near + 0xc) != 0 {
            near = e.mem.u32(near + 0xc);
        }
        let mut index = 0;
        while near != 0 && index < first_limit {
            let id = e.mem.u32(near + 4);
            e.mem.set_u32(properties + 0x14 + 4 * index as u32, id);
            near = e.mem.u32(near + 0xc);
            index += 1;
        }
        if e.mem.i32(far + 4) == -1 && e.mem.u32(far + 0xc) != 0 {
            far = e.mem.u32(far + 0xc);
        }
        let mut index = 0;
        while far != 0 && index < second_limit {
            let id = e.mem.u32(far + 4);
            e.mem.set_u32(tail + 4 * index as u32, id);
            far = e.mem.u32(far + 0xc);
            index += 1;
        }
    }
    result
}

// Typed from 00cfd950
pub fn hkp_simple_contact_constraint_atom_util_remove_at_and_copy(
    e: &mut Engine,
    atom: Ptr,
    index: i32,
) {
    let base = atom.addr();
    let count = i32::from(e.mem.u16(base + 4));
    let stride = u32::from(e.mem.u8(base + 10));
    let scaled = stride.wrapping_mul(i32::from(crate::word_as::<i16>(index)) as u32);
    let header = u32::from(e.mem.u16(base + 6)) << 5;
    let last = count.wrapping_sub(1);
    e.mem.set_u16(base + 4, crate::word_as(last));
    let mut point = (index as u32)
        .wrapping_shl(5)
        .wrapping_add(base)
        .wrapping_add(0x30);
    let mut properties = header
        .wrapping_add(scaled.wrapping_add(base))
        .wrapping_add(0x30);
    if index >= last {
        return;
    }
    let words = stride >> 2;
    let mut remaining = last.wrapping_sub(index);
    loop {
        for offset in (0..0x20).step_by(4) {
            let word = e.mem.u32(point + 0x20 + offset);
            e.mem.set_u32(point + offset, word);
        }
        let next = properties.wrapping_add(stride);
        for word_index in 0..words {
            let word = e.mem.u32(next.wrapping_add(4 * word_index));
            e.mem.set_u32(properties.wrapping_add(4 * word_index), word);
        }
        point = point.wrapping_add(0x20);
        remaining = remaining.wrapping_sub(1);
        properties = next;
        if remaining == 0 {
            break;
        }
    }
}

// Typed from 00cfdbe0
pub fn hk_agent_nn_machine_invalidate_tim_in_agent(e: &mut Engine, entry: Ptr, input: Ptr) {
    let me = entry.addr();
    let agent_data = match e.mem.u8(me) {
        2 | 6 | 10 | 14 => me + 0x20,
        4 | 12 => {
            let time = x87_quiet(e.mem.f32(WARP_MISMATCH_TIME));
            e.mem.set_f32(me + 0x18, time);
            for word in 0..4 {
                e.mem.set_u32(me + 0x20 + 4 * word, 0);
            }
            me + 0x30
        }
        _ => return,
    };
    let dispatcher = e.mem.u32(input.addr());
    let function = dispatcher_function(e, me, dispatcher, 0x16d0);
    if function != 0 {
        e.call(function, &args![me, agent_data, input]);
    }
}

// Typed from 00cfdc90
pub fn hk_agent_nn_machine_warp_time_in_agent(
    e: &mut Engine,
    entry: Ptr,
    time_a: f32,
    time_b: f32,
    input: Ptr,
) {
    let me = entry.addr();
    let agent_data = match e.mem.u8(me) {
        2 | 6 | 10 | 14 => me + 0x20,
        4 | 12 => {
            let stored = e.mem.f32(me + 0x18);
            let new_time = if time_a == stored {
                x87_quiet(time_b)
            } else {
                x87_quiet(e.mem.f32(WARP_MISMATCH_TIME))
            };
            e.mem.set_f32(me + 0x18, new_time);
            me + 0x30
        }
        _ => return,
    };
    let dispatcher = e.mem.u32(input.addr());
    let function = dispatcher_function(e, me, dispatcher, 0x16d4);
    if function != 0 {
        e.call(
            function,
            &args![
                me,
                agent_data,
                x87_quiet_bits(time_a.to_bits()),
                x87_quiet_bits(time_b.to_bits()),
                input
            ],
        );
    }
}

// Typed from 00cfdd70
pub fn hk_agent_nn_machine_find_agent(e: &mut Engine, first: Ptr, second: Ptr) -> Ptr {
    let (searched, wanted) = if e.mem.i32(first.addr() + 0x54) > e.mem.i32(second.addr() + 0x54) {
        (second.addr(), first.addr())
    } else {
        (first.addr(), second.addr())
    };
    let count = e.mem.i32(searched + 0x54);
    if count > 0 {
        let data = e.mem.u32(searched + 0x50);
        for index in 0..count as u32 {
            if e.mem.u32(data + index * 8 + 4) == wanted {
                return Ptr::new(e.mem.u32(data + index * 8));
            }
        }
    }
    Ptr::NULL
}

// Typed from 00cfdf60
pub fn hk_agent_nn_machine_get_agent_type(
    e: &mut Engine,
    first: Ptr,
    second: Ptr,
    input: Ptr,
    agent_type: Ptr,
    swapped: Ptr,
) {
    let dispatcher = e.mem.u32(input.addr());
    let type_a = e.mem.u32(e.mem.u32(first.addr()) + 0xc);
    let type_b = e.mem.u32(e.mem.u32(second.addr()) + 0xc);
    let index = (type_a << 5).wrapping_add(type_b);
    let table = if e.mem.u32(input.addr() + 0x14) == 0 {
        0xeb0
    } else {
        0x12b0
    };
    let found = u32::from(e.mem.u8(dispatcher.wrapping_add(index).wrapping_add(table)));
    let mut flag = e.mem.u32(
        dispatcher
            .wrapping_add(found.wrapping_mul(0x50))
            .wrapping_add(0x16f0),
    ) == 2;
    if found == 1 {
        let selector = u32::from(
            e.mem.u8(dispatcher
                .wrapping_add(type_a.wrapping_add(0xd) << 5)
                .wrapping_add(type_b)),
        );
        flag = e
            .mem
            .u8(dispatcher.wrapping_add(selector.wrapping_add(0x7c).wrapping_mul(0x14)))
            != 0;
    }
    e.mem.set_u32(swapped.addr(), u32::from(flag));
    if flag {
        let reversed = (type_b << 5).wrapping_add(type_a);
        let reversed_type = e
            .mem
            .u8(dispatcher.wrapping_add(reversed).wrapping_add(table));
        e.mem.set_u32(agent_type.addr(), u32::from(reversed_type));
    } else {
        e.mem.set_u32(agent_type.addr(), found);
    }
}

// Typed from 00cfe020
pub fn hk_agent_nn_machine_internal_deallocate_entry(e: &mut Engine, track: Ptr, entry: Ptr) {
    let me = track.addr();
    let used = e.mem.u32(me);
    let last = last_sector(e, me)
        .wrapping_add(used)
        .wrapping_sub(ENTRY_SIZE);
    if entry.addr() != last {
        copy_entry(e, last, entry.addr());
        relink_entry(e, entry.addr());
    }
    drop_last_entry_slot(e, me);
}

// Typed from 00cfe1d0
pub fn hk_agent_machine_process_transformed_shapes(
    e: &mut Engine,
    body: Ptr,
    bodies: Ptr,
    transforms: Ptr,
    _unused_4: u32,
    changed: Ptr,
) -> Ptr {
    let mut body = body.addr();
    let mut bodies = bodies.addr();
    let mut transforms = transforms.addr();
    let mut shape = e.mem.u32(body);
    while e.mem.u32(shape + 0xc) == 0xf {
        let record = e.mem.u32(body + 8);
        let rotation = [
            load4(e, record),
            load4(e, record + 0x10),
            load4(e, record + 0x20),
        ];

        for column in 0..4u32 {
            let source = load4(e, shape + 0x30 + 0x10 * column);
            let product: Vec4 = std::array::from_fn(|lane| {
                (source[1] * rotation[1][lane] + source[0] * rotation[0][lane])
                    + source[2] * rotation[2][lane]
            });
            store4(e, transforms + 0x10 * column, product);
        }
        let record_translation = load4(e, record + 0x30);
        let moved = load4(e, transforms + 0x30);
        let translation: Vec4 = std::array::from_fn(|lane| record_translation[lane] + moved[lane]);
        store4(e, transforms + 0x30, translation);
        copy_vec(e, record + 0x40, transforms + 0x40);
        copy_vec(e, record + 0x50, transforms + 0x50);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c6_6320,
            crate::havok::maths::quaternion_set_mul(
                e,
                crate::word_as(transforms + 0x60),
                crate::word_as(record + 0x60),
                crate::word_as(shape + 0x20)
            )
        );
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c6_6320,
            crate::havok::maths::quaternion_set_mul(
                e,
                crate::word_as(transforms + 0x70),
                crate::word_as(record + 0x70),
                crate::word_as(shape + 0x20)
            )
        );

        let offset_source = load4(e, record + 0x80);
        let shape_translation = load4(e, shape + 0x60);
        let offset: Vec4 =
            std::array::from_fn(|lane| offset_source[lane] - shape_translation[lane]);
        let first = load4(e, shape + 0x30);
        let second = load4(e, shape + 0x40);
        let third = load4(e, shape + 0x50);
        let x_rows = [first[0], second[0], third[0], third[1]];
        let y_rows = [first[1], second[1], third[1], third[3]];
        let z_rows = [first[2], second[2], third[2], third[3]];
        let local: Vec4 = std::array::from_fn(|lane| {
            (offset[1] * y_rows[lane] + offset[0] * x_rows[lane]) + offset[2] * z_rows[lane]
        });
        store4(e, transforms + 0x80, local);
        copy_vec(e, record + 0x90, transforms + 0x90);
        let extra = x87_quiet(e.mem.f32(record + 0xa0));
        e.mem.set_f32(transforms + 0xa0, extra);
        if bodies != 0 {
            e.mem.set_u32(bodies + 0xc, body);
            e.mem.set_u32(bodies + 8, transforms);
        }
        let child = e.mem.u32(shape + 0x14);
        transforms = transforms.wrapping_add(0xb0);
        e.mem.set_u32(bodies, child);
        e.mem.set_u32(bodies + 4, 0);
        body = bodies;
        shape = child;
        bodies = bodies.wrapping_add(0x10);
        e.mem.set_u8(changed.addr(), 8);
    }
    Ptr::new(body)
}

// Typed from 00cfe370
pub fn hk_agent_nn_machine_inline_process_agent(
    e: &mut Engine,
    entry: Ptr,
    ctx: Ptr,
    counter: Ptr,
    third: Ptr,
) {
    e.with_stack(0x7c0, |e, frame| {
        process_entry(
            e,
            frame.addr() + 0x20,
            entry.addr(),
            ctx.addr(),
            third.addr(),
            Some(counter.addr()),
        );
    });
}

// Typed from 00cfe820
pub fn hk_agent_nn_machine_allocate_entry(e: &mut Engine, track: Ptr) -> Ptr {
    let me = track.addr();
    let used = e.mem.u32(me);
    if used < SECTOR_SIZE {
        let sector = last_sector(e, me);
        e.mem.set_u32(me, used + ENTRY_SIZE);
        return Ptr::new(sector.wrapping_add(used));
    }
    let allocator = router_allocator(e);
    let sector = e.vcall(allocator, 4, &args![SECTOR_SIZE]).u32();
    let allocator = router_allocator(e);
    let sectors = me + 4;
    if e.mem.u32(sectors + 4) == e.mem.u32(sectors + 8) & 0x3fff_ffff {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00c9_0940,
            crate::havok::world::reserve_more(
                e,
                crate::word_as(allocator),
                crate::word_as(sectors),
                crate::word_as(4u32)
            )
        );
    }
    let size = e.mem.u32(sectors + 4);
    let data = e.mem.u32(sectors);
    e.mem
        .set_u32(data.wrapping_add(size.wrapping_mul(4)), sector);
    e.mem.set_u32(sectors + 4, size.wrapping_add(1));
    e.mem.set_u32(me, ENTRY_SIZE);
    Ptr::new(sector)
}

// Typed from 00cfe8a0
#[allow(clippy::too_many_arguments)]
pub fn hk_agent_nn_machine_create_agent(
    e: &mut Engine,
    track: Ptr,
    collidable_a: Ptr,
    record_a: Ptr,
    collidable_b: Ptr,
    record_b: Ptr,
    flags: u32,
    agent_type: u32,
    ctx: Ptr,
    word: u32,
) -> Ptr {
    let (collidable_a, collidable_b) = (collidable_a.addr(), collidable_b.addr());
    let ctx = ctx.addr();
    let dispatcher = e.mem.u32(ctx);
    let entry = typed_call!(
        crate::havok::FAMILY,
        0x00cf_e820,
        crate::havok::collision_manifolds::hk_agent_nn_machine_allocate_entry(e, track)
    )
    .addr();
    e.mem.set_u32(entry + 0x10, collidable_a);
    e.mem.set_u32(entry + 8, word);
    e.mem.set_u32(entry + 0x14, collidable_b);
    let count = e.mem.u16(collidable_a + 0x54);
    e.mem.set_u16(entry + 4, count);
    let count = e.mem.u16(collidable_b + 0x54);
    e.mem.set_u16(entry + 6, count);
    let slot_a = add_to_entry_list(e, collidable_a);
    let slot_b = add_to_entry_list(e, collidable_b);
    e.mem.set_u32(slot_a, entry);
    e.mem.set_u32(slot_b, entry);
    e.mem.set_u32(slot_a + 4, collidable_b);
    e.mem.set_u32(slot_b + 4, collidable_a);
    let (record_a, record_b) = (record_a.addr(), record_b.addr());
    e.with_stack(0x80, |e, frame| {
        let base = frame.addr();
        e.mem.set_u32(base, record_a);
        e.mem.set_u32(base + 4, record_b);
        e.mem.set_u32(base + 8, 0);
        e.mem.set_u32(base + 0xc, ctx);
        let entry_word = e.mem.u32(entry + 8);
        e.mem.set_u32(base + 0x10, entry_word);
        let (motion_a, motion_b) = (e.mem.u32(record_a + 8), e.mem.u32(record_b + 8));
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cb_22f0,
            crate::havok::maths::set_mul_inverse_mul(
                e,
                crate::word_as(base + 0x20),
                crate::word_as(motion_a),
                crate::word_as(motion_b)
            )
        );

        let cell = i32::from(e.mem.u8(collidable_b + 0x1a) as i8)
            + 10 * i32::from(e.mem.u8(collidable_a + 0x1a) as i8);
        let table = e.mem.u32(ctx);
        let value = e
            .mem
            .u8(table.wrapping_add(cell as u32).wrapping_add(0x1bb0));
        e.mem.set_u8(entry + 0xc, value);
        let table = e.mem.u32(ctx);
        let pointer = table
            .wrapping_add((i32::from(value as i8) << 6) as u32)
            .wrapping_add(0x1c20);
        e.mem.set_u32(ctx + 0x60, pointer);
        e.mem.set_u8(entry + 1, agent_type.to_le_bytes()[0]);
        let record = dispatcher.wrapping_add(agent_type.wrapping_mul(0x50));
        let data = if e.mem.u32(record + 0x16d8) == 0 {
            e.mem.set_u8(entry, flags.to_le_bytes()[0] | 2);
            entry + 0x20
        } else {
            e.mem.set_u8(entry, flags.to_le_bytes()[0] | 4);
            copy_float(e, WARP_MISMATCH_TIME, entry + 0x18);
            for word in 0..4 {
                e.mem.set_u32(entry + 0x20 + 4 * word, 0);
            }
            entry + 0x30
        };
        let record = dispatcher.wrapping_add((agent_type & 0xff).wrapping_mul(0x50));
        let function = e.mem.u32(record + 0x16b0);
        e.call(function, &args![base, entry, data]);
    });
    e.mem.set_u8(entry + 3, 0x80);
    Ptr::new(entry)
}

// Typed from 00cfea30
pub fn hk_agent_nn_machine_destroy_agent(
    e: &mut Engine,
    track: Ptr,
    entry: Ptr,
    dispatcher: Ptr,
    context: u32,
) {
    let me = entry.addr();
    let agent_data = match e.mem.u8(me) {
        2 | 6 | 10 | 14 => Some(me + 0x20),
        4 | 12 => Some(me + 0x30),
        _ => None,
    };
    if let Some(agent_data) = agent_data {
        let function = dispatcher_function(e, me, dispatcher.addr(), 0x16b4);
        let partner_data = e.mem.u32(me + 8);
        e.call(
            function,
            &args![me, agent_data, partner_data, context, dispatcher],
        );
    }
    for side in 0..2u32 {
        let collidable = e.mem.u32(me + 0x10 + 4 * side);
        let index = u32::from(e.mem.u16(me + 4 + 2 * side));
        let size = e.mem.i32(collidable + 0x54).wrapping_sub(1);
        e.mem.set_i32(collidable + 0x54, size);
        let array = collidable + 0x50;
        if size as u32 != index {
            let data = e.mem.u32(array);
            for word in 0..2 {
                let value = e.mem.u32(data + (size as u32) * 8 + 4 * word);
                e.mem.set_u32(data + index * 8 + 4 * word, value);
            }
        }
        if (index as i32) < size {
            let data = e.mem.u32(array);
            let moved = e.mem.u32(data + index * 8);
            let side_of_moved = u32::from(e.mem.u32(moved + 0x10) != collidable);
            e.mem
                .set_u16(moved + 4 + side_of_moved * 2, crate::word_as(index));
        }
        let allocator = router_allocator(e);
        let wanted = rounded_capacity(e.mem.i32(array + 4));
        if wanted < (e.mem.u32(array + 8) & 0x3fff_ffff) as i32 {
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00c9_09d0,
                crate::havok::animation_and_ragdoll::hkarrayutil_group::hk_array_util_reduce(
                    e,
                    crate::word_as(allocator),
                    crate::word_as(array),
                    crate::word_as(8u32),
                    crate::word_as(0u32),
                    crate::word_as(wanted as u32)
                )
            );
        }
    }
    typed_call!(
        crate::havok::FAMILY,
        0x00cf_e020,
        crate::havok::collision_manifolds::hk_agent_nn_machine_internal_deallocate_entry(
            e, track, entry
        )
    );
}

// Typed from 00cfeba0
pub fn hk_agent_nn_machine_update_shape_collection_filter(
    e: &mut Engine,
    entry: Ptr,
    input: Ptr,
    argument: u32,
) {
    with_aligned_frame(e, 0x620, |e, frame| {
        let me = entry.addr();
        let mut kind = u32::from(e.mem.u8(me));
        let mut first = e.mem.u32(me + 0x10);
        let mut second = e.mem.u32(me + 0x14);
        let agent_data = loop {
            match kind {
                2 | 6 => break me + 0x20,
                4 => break me + 0x30,
                10 | 12 | 14 => {
                    let first_bodies = frame + 0x20;
                    let first_transforms = frame + 0xa0;
                    let second_bodies = frame + 0x60;
                    let second_transforms = frame + 0x360;
                    let changed = frame + 0x1b;
                    first = typed_call!(crate::havok::FAMILY, 0x00cf_e1d0, crate::havok::collision_manifolds::hk_agent_machine_process_transformed_shapes(e,
                        Ptr::new(first),
                        Ptr::new(first_bodies),
                        Ptr::new(first_transforms),
                        4,
                        Ptr::new(changed)))
                    .addr();
                    second = typed_call!(crate::havok::FAMILY, 0x00cf_e1d0, crate::havok::collision_manifolds::hk_agent_machine_process_transformed_shapes(e,
                        Ptr::new(second),
                        Ptr::new(second_bodies),
                        Ptr::new(second_transforms),
                        4,
                        Ptr::new(changed)))
                    .addr();
                    kind &= 0xf7;
                }
                _ => {
                    return;
                }
            }
        };
        let dispatcher = e.mem.u32(input.addr());
        let function = dispatcher_function(e, me, dispatcher, 0x16c8);
        if function != 0 {
            let partner_data = e.mem.u32(me + 8);
            e.call(
                function,
                &args![me, agent_data, first, second, input, partner_data, argument],
            );
        }
    })
}

// Typed from 00cfeca0
pub fn hk_agent_nn_machine_copy_and_relink_agent_entry(
    e: &mut Engine,
    track: Ptr,
    source: Ptr,
) -> Ptr {
    let entry = typed_call!(
        crate::havok::FAMILY,
        0x00cf_e820,
        crate::havok::collision_manifolds::hk_agent_nn_machine_allocate_entry(e, track)
    );
    copy_entry(e, source.addr(), entry.addr());
    relink_entry(e, entry.addr());
    entry
}

// Typed from 00cff290
pub fn hk_agent_nn_machine_append_track(e: &mut Engine, target: Ptr, source: Ptr) {
    let to = target.addr();
    let from = source.addr();
    while e.mem.u32(to) != SECTOR_SIZE && e.mem.u32(from + 8) != 0 {
        let used = e.mem.u32(from);
        let last = last_sector(e, from)
            .wrapping_add(used)
            .wrapping_sub(ENTRY_SIZE);
        typed_call!(
            crate::havok::FAMILY,
            0x00cf_eca0,
            crate::havok::collision_manifolds::hk_agent_nn_machine_copy_and_relink_agent_entry(
                e,
                target,
                Ptr::new(last)
            )
        );
        drop_last_entry_slot(e, from);
    }
    let remaining = e.mem.u32(from + 8);
    if remaining != 0 {
        let sectors = e.mem.u32(from + 4);
        let target_count = e.mem.u32(to + 8);
        let allocator = router_allocator(e);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cd_1e20,
            crate::havok::operations::hkvisualdebugger_invoke(
                e,
                crate::word_as(to + 4),
                crate::word_as(allocator),
                crate::word_as(target_count),
                crate::word_as(sectors),
                crate::word_as(remaining)
            )
        );
        let used = e.mem.u32(from);
        e.mem.set_u32(to, used);
        e.mem.set_u32(from + 8, 0);
        e.mem.set_u32(from, SECTOR_SIZE);
    }
}

// Typed from 00cff3c0
pub fn hk_agent_nn_machine_process_track(e: &mut Engine, passed_on: u32, track: Ptr, ctx: Ptr) {
    let (track, ctx) = (track.addr(), ctx.addr());
    e.with_stack(0x3860, |e, frame| {
        let g = frame.addr();
        let (third, buffer) = (g + 0x7c0, g + 0x7d0);
        let counter = g + 0x24;
        copy_float(e, NO_BEST_TIME, third + 0x3030);
        e.mem.set_u32(third + 4, passed_on);
        e.mem.set_f32(third + 0x3050, 0.0);
        e.mem.set_f32(third + 0x3054, 0.0);
        e.mem.set_u32(counter, 0);
        let mut index = 0;
        while index < e.mem.i32(track + 8) {
            let sector = e.mem.u32(e.mem.u32(track + 4).wrapping_add(4 * index as u32));
            index += 1;
            let limit = if index == e.mem.i32(track + 8) {
                e.mem.u32(track).wrapping_add(sector)
            } else {
                sector.wrapping_add(0x200)
            };
            let mut entry = sector;
            while entry < limit {
                let first = e.mem.u32(entry + 0x10);
                let second = e.mem.u32(entry + 0x14);
                copy_float(e, NO_BEST_TIME, third + 0x3030);
                e.mem.set_u32(third + 0x3080, 0);
                e.mem.set_u32(third, buffer);
                process_entry(e, g + 0x40, entry, ctx, third, Some(counter));
                if e.mem.u32(SKIP_CREATE) == 1 {
                    return;
                }
                if e.mem.u32(third) != buffer {
                    let object = e.mem.u32(entry + 8);
                    e.vcall(object, 0x18, &args![first, second, ctx, third]);
                }
                let size = u32::from(e.mem.u8(entry + 3));
                assert!(
                    size != 0,
                    "hkAgentNnMachine_ProcessTrack (00cff3c0): an entry of size 0 would loop forever"
                );
                entry = entry.wrapping_add(size);
            }
        }
        let count = e.mem.i32(counter);
        let index: u32 = e.global(MONITOR_SLOT);
        let stream = e.call(TLS_GET_VALUE, &args![index]).u32();
        let cursor = e.mem.u32(stream + 4);
        if cursor < e.mem.u32(stream + 0xc) {
            e.mem.set_u32(cursor, MINIMUM_TIME_LABEL);
            e.mem.set_f32(cursor + 4, crate::native::to_float(f64::from(count)));
            e.mem.set_u32(stream + 4, cursor + 8);
        }
    });
}

// Typed from 00d443a0
pub fn hkp_multi_sphere_agent_cleanup(e: &mut Engine, this: Ptr, owner: u32) {
    let me = this.addr();
    let mut index = 0u32;
    while (index as i32) < e.mem.i32(me + AGENTS + 4) {
        let data = e.mem.u32(me + AGENTS);
        let agent = e.mem.u32(data + index * 8 + 4);
        e.vcall(agent, 0x1c, &args![owner]);
        index += 1;
    }
    e.vcall(me, 0, &args![1u32]);
}

// Typed from 00d443e0
pub fn hkp_multi_sphere_agent_process_collision(
    e: &mut Engine,
    this: Ptr,
    body_a: u32,
    body_b: u32,
    input: u32,
    output: u32,
) {
    let me = this.addr();
    let shape = e.mem.u32(body_a);
    e.with_stack(FRAME_SIZE, |e, frame| {
        let frame = frame.addr();
        build_locals(e, frame, body_a);
        let mut entry = e.mem.u32(me + AGENTS);
        let mut key = e.mem.i32(me + AGENTS + 4) - 1;
        while key >= 0 {
            let sphere = shape.wrapping_add(e.mem.u32(entry).wrapping_add(2) << 4);
            place_sphere(e, frame, body_a, sphere, &[0x30, 0x40, 0x50]);
            e.mem.set_u32(frame + CD_SHAPE_KEY, key as u32);
            let agent = e.mem.u32(entry + 4);
            e.vcall(agent, 0x18, &args![frame, body_b, input, output]);
            entry += 8;
            key -= 1;
        }
    });
}

// Typed from 00d444f0
pub fn hkp_multi_sphere_agent_get_closest_points(
    e: &mut Engine,
    this: Ptr,
    body_a: u32,
    body_b: u32,
    input: u32,
    output: u32,
) {
    let me = this.addr();
    let shape = e.mem.u32(body_a);
    e.with_stack(FRAME_SIZE, |e, frame| {
        let frame = frame.addr();
        build_locals(e, frame, body_a);
        let mut entry = e.mem.u32(me + AGENTS);
        let mut key = e.mem.i32(me + AGENTS + 4) - 1;
        while key >= 0 {
            let sphere = shape.wrapping_add(e.mem.u32(entry).wrapping_add(2) << 4);
            place_sphere(e, frame, body_a, sphere, &[0x30]);
            e.mem.set_u32(frame + CD_SHAPE_KEY, key as u32);
            let agent = e.mem.u32(entry + 4);
            e.vcall(agent, 0x10, &args![frame, body_b, input, output]);
            entry += 8;
            key -= 1;
        }
    });
}

// Typed from 00d445e0
pub fn sphere_closest_points(e: &mut Engine, body_a: u32, body_b: u32, input: u32, output: u32) {
    let shape = e.mem.u32(body_a);
    e.with_stack(FRAME_SIZE, |e, frame| {
        let frame = frame.addr();
        build_locals(e, frame, body_a);
        let other_type = shape_type(e, body_b);
        let mut index = 0i32;
        while index < e.mem.i32(shape + 0x10) {
            let sphere = shape + 0x20 + 0x10 * index as u32;
            place_sphere(e, frame, body_a, sphere, &[0x30]);
            e.mem.set_u32(frame + CD_SHAPE_KEY, index as u32);
            let dispatcher = e.mem.u32(input);
            let own_type = e.mem.u32(frame + SPHERE + SPHERE_TYPE);
            let function = agent_function(
                e,
                dispatcher,
                TABLE_AGENT,
                own_type,
                other_type,
                SLOT_GET_CLOSEST_POINTS,
            );
            e.call(function, &args![frame, body_b, input, output]);
            index += 1;
        }
    });
}

// Typed from 00d446f0
pub fn hkp_multi_sphere_agent_linear_cast(
    e: &mut Engine,
    this: Ptr,
    body_a: u32,
    body_b: u32,
    input: u32,
    output: u32,
    early_out: u32,
) {
    let me = this.addr();
    let shape = e.mem.u32(body_a);
    e.with_stack(FRAME_SIZE, |e, frame| {
        let frame = frame.addr();
        build_locals(e, frame, body_a);
        let data = e.mem.u32(me + AGENTS);
        let mut index = e.mem.i32(me + AGENTS + 4) - 1;
        while index >= 0 {
            let sphere = shape.wrapping_add((index as u32).wrapping_add(2) << 4);
            place_sphere(e, frame, body_a, sphere, &[0x30]);
            e.mem.set_u32(frame + CD_SHAPE_KEY, index as u32);
            let agent = e.mem.u32(data + 4);
            e.vcall(agent, 0x14, &args![frame, body_b, input, output, early_out]);
            index -= 1;
        }
    });
}

// Typed from 00d447f0
pub fn sphere_linear_cast(
    e: &mut Engine,
    body_a: u32,
    body_b: u32,
    input: u32,
    output: u32,
    early_out: u32,
) {
    let shape = e.mem.u32(body_a);
    e.with_stack(FRAME_SIZE, |e, frame| {
        let frame = frame.addr();
        build_locals(e, frame, body_a);
        let other_type = shape_type(e, body_b);
        let mut index = 0i32;
        while index < e.mem.i32(shape + 0x10) {
            let sphere = shape + 0x20 + 0x10 * index as u32;
            place_sphere(e, frame, body_a, sphere, &[0x30]);
            e.mem.set_u32(frame + CD_SHAPE_KEY, index as u32);
            let dispatcher = e.mem.u32(input);
            let own_type = e.mem.u32(frame + SPHERE + SPHERE_TYPE);
            let function = agent_function(
                e,
                dispatcher,
                TABLE_AGENT,
                own_type,
                other_type,
                SLOT_LINEAR_CAST,
            );
            e.call(function, &args![frame, body_b, input, output, early_out]);
            index += 1;
        }
    });
}

// Typed from 00d44900
pub fn hkp_multi_sphere_agent_get_penetrations(
    e: &mut Engine,
    this: Ptr,
    body_a: u32,
    body_b: u32,
    input: u32,
    collector: u32,
) {
    let me = this.addr();
    let shape = e.mem.u32(body_a);
    e.with_stack(FRAME_SIZE, |e, frame| {
        let frame = frame.addr();
        build_locals(e, frame, body_a);
        let mut entry = e.mem.u32(me + AGENTS);
        let mut key = e.mem.i32(me + AGENTS + 4) - 1;
        while key >= 0 {
            let sphere = shape.wrapping_add(e.mem.u32(entry).wrapping_add(2) << 4);
            place_sphere(e, frame, body_a, sphere, &[0x30]);
            e.mem.set_u32(frame + CD_SHAPE_KEY, key as u32);
            let agent = e.mem.u32(entry + 4);
            e.vcall(agent, 0xc, &args![frame, body_b, input, collector]);
            if e.mem.u8(collector + 4) != 0 {
                break;
            }
            entry += 8;
            key -= 1;
        }
    });
}

// Typed from 00d449f0
pub fn sphere_penetrations(e: &mut Engine, body_a: u32, body_b: u32, input: u32, collector: u32) {
    let shape = e.mem.u32(body_a);
    e.with_stack(FRAME_SIZE, |e, frame| {
        let frame = frame.addr();
        build_locals(e, frame, body_a);
        let other_type = shape_type(e, body_b);
        let mut index = 0i32;
        while index < e.mem.i32(shape + 0x10) {
            let sphere = shape + 0x20 + 0x10 * index as u32;
            place_sphere(e, frame, body_a, sphere, &[0x30]);
            e.mem.set_u32(frame + CD_SHAPE_KEY, index as u32);
            let dispatcher = e.mem.u32(input);
            let own_type = e.mem.u32(frame + SPHERE + SPHERE_TYPE);
            let function = agent_function(
                e,
                dispatcher,
                TABLE_AGENT,
                own_type,
                other_type,
                SLOT_GET_PENETRATIONS,
            );
            e.call(function, &args![frame, body_b, input, collector]);
            if e.mem.u8(collector + 4) != 0 {
                break;
            }
            index += 1;
        }
    });
}

// Typed from 00d44d50
pub fn register_sphere_agents(e: &mut Engine, dispatcher: u32) {
    for (functions, flipped, first, second) in [
        (
            [0x00d4_4d00u32, 0x00d4_4de0, 0x00d4_4e20, 0x00d4_4e60],
            1u8,
            u32::MAX,
            0x15u32,
        ),
        (
            [0x00d4_4cc0u32, 0x00d4_49f0, 0x00d4_45e0, 0x00d4_47f0],
            0u8,
            0x15u32,
            u32::MAX,
        ),
    ] {
        e.with_stack(0x14, |e, record| {
            let record = record.addr();
            for (slot, function) in (0u32..).zip(functions) {
                e.mem.set_u32(record + 4 * slot, function);
            }
            e.mem.set_u8(record + 0x10, flipped);
            e.mem.set_u8(record + 0x11, 1);
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00cf_bbe0,
                crate::havok::collision_manifolds::register_collision_agents(
                    e,
                    crate::word_as(dispatcher),
                    crate::word_as(record),
                    crate::word_as(first),
                    crate::word_as(second)
                )
            );
        });
    }
}

// Typed from 00d44e60
pub fn linear_cast_flipped(
    e: &mut Engine,
    body_a: u32,
    body_b: u32,
    input: u32,
    output: u32,
    early_out: u32,
) {
    e.with_stack(0xd0, |e, frame| {
        let (copy, first, second) = flip_cast_records(e, frame.addr(), input, output, early_out);
        typed_call!(
            crate::havok::FAMILY,
            0x00d4_47f0,
            crate::havok::collision_manifolds::sphere_linear_cast(
                e, body_b, body_a, copy, first, second
            )
        );
    });
}

// Typed from 00d44fd0
pub fn hkp_symmetric_agent_linear_cast_multi_sphere_process_collision(
    e: &mut Engine,
    this: Ptr,
    body_a: u32,
    body_b: u32,
    input: u32,
    result: u32,
) {
    let saved = e.mem.f32(result + 0x3030);
    let first_point = e.mem.u32(result);
    typed_call!(
        crate::havok::FAMILY,
        0x00d4_43e0,
        crate::havok::collision_manifolds::hkp_multi_sphere_agent_process_collision(
            e, this, body_b, body_a, input, result
        )
    );
    flip_contacts(e, result, first_point, saved);
}

// Typed from 00d45160
pub fn hkp_symmetric_agent_multi_sphere_linear_cast(
    e: &mut Engine,
    this: Ptr,
    body_a: u32,
    body_b: u32,
    input: u32,
    output: u32,
    early_out: u32,
) {
    e.with_stack(0xd0, |e, frame| {
        let (copy, first, second) = flip_cast_records(e, frame.addr(), input, output, early_out);
        typed_call!(
            crate::havok::FAMILY,
            0x00d4_46f0,
            crate::havok::collision_manifolds::hkp_multi_sphere_agent_linear_cast(
                e, this, body_b, body_a, copy, first, second
            )
        );
    });
}

// Typed from 00d5d840
pub fn hkp_convex_transform_shape_get_maximum_projection(
    e: &mut Engine,
    this: Ptr<HkpConvexTransformShape>,
    direction: Ptr,
) -> f32 {
    let child = e.get(this, HkpConvexTransformShape::m_childShape);
    let placement = Placement::load(e, this);
    let direction_value = load4(e, direction.addr());
    let local = placement.rotate_in(direction_value);
    let projection = e.with_stack(0x10, |e, scratch| {
        store4(e, scratch.addr(), local);
        e.vcall(child, TRANSFORM_SLOT_MAXIMUM_PROJECTION, &args![scratch])
            .f32()
    });
    let scaled = local.map(|lane| projection * lane);
    let placed = placement.to_world(scaled);
    x87_quiet(transform_sum3(transform_zip_with(
        placed,
        direction_value,
        |p, q| p * q,
    )))
}

// Typed from 00d5d940
pub fn hkp_convex_transform_shape_cast_ray_impl(
    e: &mut Engine,
    this: Ptr<HkpConvexTransformShape>,
    result: Ptr,
    input: Ptr,
    output: Ptr,
) -> Ptr {
    profile_record(e, TRANSFORM_PROFILE_BEGIN_CAST_RAY);
    let child = e.get(this, HkpConvexTransformShape::m_childShape);
    let placement = Placement::load(e, this);
    let out = output.addr();
    e.with_stack(0x40, |e, block| {
        let (local, temporary) = (block.addr(), block.addr() + 0x30);
        local_ray(e, &placement, input.addr(), local);
        let depth = e.mem.u32(out + TRANSFORM_OUT_SHAPE_KEY_INDEX);
        e.mem
            .set_u32(out + TRANSFORM_OUT_SHAPE_KEY_INDEX, depth.wrapping_add(1));
        e.vcall(
            child,
            TRANSFORM_SLOT_CAST_RAY,
            &args![result, local, output],
        );
        let depth = e
            .mem
            .u32(out + TRANSFORM_OUT_SHAPE_KEY_INDEX)
            .wrapping_sub(1);
        e.mem.set_u32(out + TRANSFORM_OUT_SHAPE_KEY_INDEX, depth);
        if e.mem.u8(result.addr()) != 0 {
            copy_vec(e, out, temporary);
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00c7_f700,
                crate::havok::maths::set_rotated_dir(
                    e,
                    crate::word_as(output),
                    crate::word_as(this.addr() + TRANSFORM),
                    crate::word_as(temporary)
                )
            );
            let depth = e.mem.u32(out + TRANSFORM_OUT_SHAPE_KEY_INDEX);
            e.mem.set_u32(
                out.wrapping_add(depth.wrapping_mul(4))
                    .wrapping_add(TRANSFORM_OUT_SHAPE_KEYS),
                0,
            );
        }
    });
    profile_record(e, TRANSFORM_PROFILE_END);
    result
}

// Typed from 00d5dae0
pub fn hkp_convex_transform_shape_cast_ray_with_collector_impl(
    e: &mut Engine,
    this: Ptr<HkpConvexTransformShape>,
    input: Ptr,
    cd_body: Ptr,
    collector: Ptr,
) {
    profile_record(e, PROFILE_BEGIN_CAST_RAY_WITH_COLLECTOR);
    let child = e.get(this, HkpConvexTransformShape::m_childShape);
    let placement = Placement::load(e, this);

    e.with_stack(0x80, |e, block| {
        let base = block.addr();
        let (local_input, local_world, child_body) = (base, base + 0x30, base + 0x70);
        local_ray(e, &placement, input.addr(), local_input);
        let motion = e.mem.u32(cd_body.addr() + 8);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cb_2240,
            crate::havok::maths::set_mul(
                e,
                crate::word_as(local_world),
                crate::word_as(motion),
                crate::word_as(this.addr() + TRANSFORM)
            )
        );
        e.mem.set_u32(child_body, child);
        e.mem.set_u32(child_body + 4, 0);
        e.mem.set_u32(child_body + 8, local_world);
        e.mem.set_u32(child_body + 0xc, cd_body.addr());
        e.vcall(
            child,
            TRANSFORM_SLOT_CAST_RAY_WITH_COLLECTOR,
            &args![local_input, child_body, collector],
        );
    });
    profile_record(e, TRANSFORM_PROFILE_END);
}

// Typed from 00d5dc70
pub fn hkp_convex_transform_shape_get_supporting_vertex_impl(
    e: &mut Engine,
    this: Ptr<HkpConvexTransformShape>,
    direction: Ptr,
    out: Ptr,
) {
    let child = e.get(this, HkpConvexTransformShape::m_childShape);
    let placement = Placement::load(e, this);
    let local = placement.rotate_in(load4(e, direction.addr()));
    let vertex = e.with_stack(0x20, |e, scratch| {
        store4(e, scratch.addr(), local);
        e.vcall(
            child,
            TRANSFORM_SLOT_SUPPORTING_VERTEX,
            &args![scratch, scratch.addr() + 0x10],
        );
        load4(e, scratch.addr() + 0x10)
    });
    store4(e, out.addr(), keep_w(placement.to_world(vertex), vertex));
}

// Typed from 00d5dd40
pub fn hkp_convex_transform_shape_convert_vertex_ids_to_vertices_impl(
    e: &mut Engine,
    this: Ptr<HkpConvexTransformShape>,
    ids: Ptr,
    count: i32,
    out: Ptr,
) {
    let child = e.get(this, HkpConvexTransformShape::m_childShape);
    e.vcall(
        child,
        TRANSFORM_SLOT_CONVERT_VERTEX_IDS,
        &args![ids, count, out],
    );
    let placement = Placement::load(e, this);
    let mut index = count.wrapping_sub(1);
    loop {
        let address = out.addr().wrapping_add((index as u32) << 4);
        let vertex = load4(e, address);
        store4(e, address, keep_w(placement.to_world(vertex), vertex));
        index = index.wrapping_sub(1);
        if index < 0 {
            break;
        }
    }
}

// Typed from 00d5de40
pub fn hkp_convex_transform_shape_get_centre_impl(
    e: &mut Engine,
    this: Ptr<HkpConvexTransformShape>,
    out: Ptr,
) {
    let child = e.get(this, HkpConvexTransformShape::m_childShape);
    e.vcall(child, TRANSFORM_SLOT_CENTRE, &args![out]);
    let placement = Placement::load(e, this);
    let centre = load4(e, out.addr());
    store4(e, out.addr(), placement.to_world(centre));
}

// Typed from 00d5dea0
pub fn hkp_convex_transform_shape_get_first_vertex(
    e: &mut Engine,
    this: Ptr<HkpConvexTransformShape>,
    out: Ptr,
) {
    let child = e.get(this, HkpConvexTransformShape::m_childShape);
    let vertex = e.with_stack(0x10, |e, scratch| {
        e.vcall(child, TRANSFORM_SLOT_FIRST_VERTEX, &args![scratch]);
        load4(e, scratch.addr())
    });
    let placement = Placement::load(e, this);
    store4(e, out.addr(), placement.to_world(vertex));
}

// Typed from 00d5df10
pub fn hkp_convex_transform_shape_get_collision_spheres_impl(
    e: &mut Engine,
    this: Ptr<HkpConvexTransformShape>,
    out: Ptr,
) -> Ptr {
    let child = e.get(this, HkpConvexTransformShape::m_childShape);
    let spheres = e
        .vcall(child, TRANSFORM_SLOT_COLLISION_SPHERES, &args![out])
        .u32();
    let count = e
        .vcall(child, TRANSFORM_SLOT_NUM_COLLISION_SPHERES, &args![])
        .i32();
    let placement = Placement::load(e, this);
    let mut index = count.wrapping_sub(1);
    loop {
        let offset = (index as u32) << 4;
        let sphere = load4(e, spheres.wrapping_add(offset));
        store4(
            e,
            out.addr().wrapping_add(offset),
            keep_w(placement.to_world(sphere), sphere),
        );
        index = index.wrapping_sub(1);
        if index < 0 {
            break;
        }
    }
    out
}

// Typed from 00d5e020
pub fn hkp_convex_transform_shape_calc_size_for_spu(
    e: &mut Engine,
    this: Ptr<HkpConvexTransformShape>,
    first: u32,
    limit: i32,
) -> i32 {
    let child = e.get(this, HkpConvexTransformShape::m_childShape);
    let room = limit.wrapping_sub(0x60);
    let size = e
        .vcall(child, TRANSFORM_SLOT_CALC_SIZE_FOR_SPU, &args![first, room])
        .i32();
    if !(0..=room).contains(&size) {
        return -1;
    }
    if child == this.addr() + 0x60 {
        e.mem.set_u32(this.addr() + 0x1c, 0);
        size.wrapping_add(0x60)
    } else {
        e.mem.set_u32(this.addr() + 0x1c, size as u32);
        0x60
    }
}

// Typed from 00dd5e10
pub fn hkp_convex_translate_shape_calc_size_for_spu(
    e: &mut Engine,
    this: Ptr<HkpConvexTranslateShape>,
    first: u32,
    limit: i32,
) -> i32 {
    let child = e.get(this, HkpConvexTranslateShape::m_childShape);
    let room = limit.wrapping_sub(0x30);
    let size = e
        .vcall(child, SLOT_CALC_SIZE_FOR_SPU, &args![first, room])
        .i32();
    if !(0..=room).contains(&size) {
        return -1;
    }
    if child == this.addr() + 0x30 {
        e.mem.set_u32(this.addr() + 0x1c, 0);
        size.wrapping_add(0x30)
    } else {
        e.mem.set_u32(this.addr() + 0x1c, size as u32);
        0x30
    }
}

// Typed from 00dd5eb0
pub fn hkp_convex_translate_shape_get_maximum_projection(
    e: &mut Engine,
    this: Ptr<HkpConvexTranslateShape>,
    direction: Ptr,
) -> f32 {
    let child = e.get(this, HkpConvexTranslateShape::m_childShape);
    let projection = x87_quiet(
        e.vcall(child, SLOT_MAXIMUM_PROJECTION, &args![direction])
            .f32(),
    );
    let offset = sum3(zip_with(
        translation(e, this),
        load4(e, direction.addr()),
        |p, q| p * q,
    ));
    f32::from_bits(x87_store32(x87_add(offset as f64, projection as f64)))
}

// Typed from 00dd5f10
pub fn hkp_convex_translate_shape_get_supporting_vertex_impl(
    e: &mut Engine,
    this: Ptr<HkpConvexTranslateShape>,
    direction: Ptr,
    out: Ptr,
) {
    let child = e.get(this, HkpConvexTranslateShape::m_childShape);
    e.vcall(child, SLOT_SUPPORTING_VERTEX, &args![direction, out]);
    add_translation(e, this, out.addr());
}

// Typed from 00dd5f50
pub fn hkp_convex_translate_shape_convert_vertex_ids_to_vertices_impl(
    e: &mut Engine,
    this: Ptr<HkpConvexTranslateShape>,
    ids: Ptr,
    count: i32,
    out: Ptr,
) {
    let child = e.get(this, HkpConvexTranslateShape::m_childShape);
    e.vcall(child, SLOT_CONVERT_VERTEX_IDS, &args![ids, count, out]);
    for index in 0..count.max(0) as u32 {
        add_translation(e, this, out.addr() + 0x10 * index);
    }
}

// Typed from 00dd5fa0
pub fn hkp_convex_translate_shape_get_centre_impl(
    e: &mut Engine,
    this: Ptr<HkpConvexTranslateShape>,
    out: Ptr,
) {
    let child = e.get(this, HkpConvexTranslateShape::m_childShape);
    e.vcall(child, SLOT_CENTRE, &args![out]);
    add_translation(e, this, out.addr());
}

// Typed from 00dd5fd0
pub fn hkp_convex_translate_shape_get_first_vertex(
    e: &mut Engine,
    this: Ptr<HkpConvexTranslateShape>,
    out: Ptr,
) {
    let child = e.get(this, HkpConvexTranslateShape::m_childShape);
    e.vcall(child, SLOT_FIRST_VERTEX, &args![out]);
    add_translation(e, this, out.addr());
}

// Typed from 00dd6000
pub fn hkp_convex_translate_shape_get_collision_spheres_impl(
    e: &mut Engine,
    this: Ptr<HkpConvexTranslateShape>,
    out: Ptr,
) -> Ptr {
    let child = e.get(this, HkpConvexTranslateShape::m_childShape);
    let spheres = e.vcall(child, SLOT_COLLISION_SPHERES, &args![out]).u32();
    let count = e.vcall(child, SLOT_NUM_COLLISION_SPHERES, &args![]).i32();
    let moved = translation(e, this);
    for index in 0..count.max(0) as u32 {
        let sphere = load4(e, spheres + 0x10 * index);
        store4(
            e,
            out.addr() + 0x10 * index,
            zip_with(sphere, moved, |p, q| p + q),
        );
    }
    out
}

// Typed from 00dd6060
pub fn hkp_convex_translate_shape_get_aabb_impl(
    e: &mut Engine,
    this: Ptr<HkpConvexTranslateShape>,
    transform: Ptr,
    tolerance: f32,
    out: Ptr,
) {
    let child = e.get(this, HkpConvexTranslateShape::m_childShape);
    e.vcall(
        child,
        SLOT_AABB,
        &args![transform, x87_quiet(tolerance), out],
    );
    let t = translation(e, this);
    let columns = [0, 0x10, 0x20].map(|offset| load4(e, transform.addr() + offset));
    let world: Vec4 = std::array::from_fn(|lane| {
        (t[1] * columns[1][lane] + t[0] * columns[0][lane]) + t[2] * columns[2][lane]
    });
    for corner in 0..2 {
        let address = out.addr() + 0x10 * corner;
        let moved = zip_with(load4(e, address), world, |p, q| p + q);
        store4(e, address, moved);
    }
}

// Typed from 00dd60e0
pub fn hkp_convex_translate_shape_cast_ray_impl(
    e: &mut Engine,
    this: Ptr<HkpConvexTranslateShape>,
    result: Ptr,
    input: Ptr,
    output: Ptr,
) -> Ptr {
    profile_record(e, PROFILE_BEGIN_CAST_RAY);
    let child = e.get(this, HkpConvexTranslateShape::m_childShape);
    let out = output.addr();
    e.with_stack(0x30, |e, local| {
        moved_ray(e, this, input.addr(), local.addr());
        let depth = e.mem.u32(out + OUT_SHAPE_KEY_INDEX);
        e.mem
            .set_u32(out + OUT_SHAPE_KEY_INDEX, depth.wrapping_add(1));
        e.vcall(child, SLOT_CAST_RAY, &args![result, local, output]);
        let depth = e.mem.u32(out + OUT_SHAPE_KEY_INDEX).wrapping_sub(1);
        e.mem.set_u32(out + OUT_SHAPE_KEY_INDEX, depth);
        if e.mem.u8(result.addr()) != 0 {
            e.mem.set_u32(
                out.wrapping_add(depth.wrapping_mul(4))
                    .wrapping_add(OUT_SHAPE_KEYS),
                0,
            );
        }
    });
    profile_record(e, PROFILE_END);
    result
}

// Typed from 00dd61b0
pub fn hkp_convex_translate_shape_cast_ray_with_collector_impl(
    e: &mut Engine,
    this: Ptr<HkpConvexTranslateShape>,
    input: Ptr,
    cd_body: Ptr,
    collector: Ptr,
) {
    let child = e.get(this, HkpConvexTranslateShape::m_childShape);
    let t = translation(e, this);

    e.with_stack(0xc0, |e, block| {
        let base = block.addr();
        let (local_input, local_transform, local_world, child_body) =
            (base, base + 0x30, base + 0x70, base + 0xb0);
        moved_ray(e, this, input.addr(), local_input);
        let identity: [Vec4; 3] = [
            [1.0, 0.0, 0.0, 0.0],
            [0.0, 1.0, 0.0, 0.0],
            [0.0, 0.0, 1.0, 0.0],
        ];
        for (index, column) in (0u32..).zip(identity) {
            store4(e, local_transform + 0x10 * index, column);
        }
        store4(e, local_transform + 0x30, t);
        let motion = e.mem.u32(cd_body.addr() + 8);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cb_2240,
            crate::havok::maths::set_mul(
                e,
                crate::word_as(local_world),
                crate::word_as(motion),
                crate::word_as(local_transform)
            )
        );
        e.mem.set_u32(child_body, child);
        e.mem.set_u32(child_body + 4, 0);
        e.mem.set_u32(child_body + 8, local_world);
        e.mem.set_u32(child_body + 0xc, cd_body.addr());
        e.vcall(
            child,
            SLOT_CAST_RAY_WITH_COLLECTOR,
            &args![local_input, child_body, collector],
        );
    });
}

pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(
            0x00cf_b080,
            reset_dispatch_tables(Ptr<HkpCollisionDispatcher>)
        ),
        entry!(
            0x00cf_b2a0,
            hkp_collision_dispatcher_internal_register_collision_agent(
                Ptr<HkpCollisionDispatcher>,
                u32,
                u32,
                i32,
                i32,
                u32,
                u32,
                u32,
                i32,
            )
        ),
        entry!(
            0x00cf_b510,
            merge_alternate_types(Ptr<HkpCollisionDispatcher>, u32, u32, u32)
        ),
        entry!(
            0x00cf_b570,
            initialize_quality_info(Ptr<HkpCollisionDispatcher>, Ptr)
        ),
        entry!(0x00cf_bb40, free_debug_tables(Ptr<HkpCollisionDispatcher>)),
        entry!(
            0x00cf_bbe0,
            register_collision_agents(Ptr<HkpCollisionDispatcher>, Ptr, i32, i32)
        ),
        entry!(
            0x00cf_bcc0,
            register_agent_pair(Ptr<HkpCollisionDispatcher>, Ptr, i32, i32)
        ),
        entry!(
            0x00cf_bd60,
            register_symmetric_agent(Ptr<HkpCollisionDispatcher>, Ptr, i32, i32) -> u32
        ),
        entry!(
            0x00cf_bed0,
            hkp_collision_dispatcher_calc_content_statistics(Ptr<HkpCollisionDispatcher>, u32, u32)
        ),
        entry!(
            0x00cf_bf60,
            register_alternate_shape(Ptr<HkpCollisionDispatcher>, u32, u32)
        ),
        entry!(
            0x00cf_c030,
            construct_dispatcher(
                Ptr<HkpCollisionDispatcher>,
                u32,
                u32,
            ) -> Ptr<HkpCollisionDispatcher>
        ),
        entry!(0x00cf_c140, destroy_dispatcher(Ptr<HkpCollisionDispatcher>)),
        entry!(0x00cf_cc70, hkp_simple_constraint_contact_mgr_reserve_contact_points_impl(Ptr, u32) -> u32),
        entry!(0x00cf_d200, hkp_simple_contact_constraint_data_free_contact_point(Ptr, Ptr, u16) -> i32),
        entry!(0x00cf_d670, construct_contact_manager(Ptr, u32, u32, u32) -> Ptr),
        entry!(0x00cf_d7d0, rebase_contact_ids(Ptr, i32)),
        entry!(0x00cf_d800, hkp_simple_constraint_contact_mgr_set_contact_point_properties(Ptr, u32, u32, i32, Ptr) -> u32),
        entry!(
            0x00cf_d950,
            hkp_simple_contact_constraint_atom_util_remove_at_and_copy(Ptr, i32)
        ),
        entry!(
            0x00cf_dbe0,
            hk_agent_nn_machine_invalidate_tim_in_agent(Ptr, Ptr)
        ),
        entry!(
            0x00cf_dc90,
            hk_agent_nn_machine_warp_time_in_agent(Ptr, f32, f32, Ptr)
        ),
        entry!(0x00cf_dd70, hk_agent_nn_machine_find_agent(Ptr, Ptr) -> Ptr),
        entry!(
            0x00cf_df60,
            hk_agent_nn_machine_get_agent_type(Ptr, Ptr, Ptr, Ptr, Ptr)
        ),
        entry!(
            0x00cf_e020,
            hk_agent_nn_machine_internal_deallocate_entry(Ptr, Ptr)
        ),
        entry!(0x00cf_e1d0, hk_agent_machine_process_transformed_shapes(Ptr, Ptr, Ptr, u32, Ptr) -> Ptr),
        entry!(
            0x00cf_e370,
            hk_agent_nn_machine_inline_process_agent(Ptr, Ptr, Ptr, Ptr)
        ),
        entry!(0x00cf_e820, hk_agent_nn_machine_allocate_entry(Ptr) -> Ptr),
        entry!(0x00cf_e8a0, hk_agent_nn_machine_create_agent(Ptr, Ptr, Ptr, Ptr, Ptr, u32, u32, Ptr, u32) -> Ptr),
        entry!(
            0x00cf_ea30,
            hk_agent_nn_machine_destroy_agent(Ptr, Ptr, Ptr, u32)
        ),
        entry!(
            0x00cf_eba0,
            hk_agent_nn_machine_update_shape_collection_filter(Ptr, Ptr, u32)
        ),
        entry!(0x00cf_eca0, hk_agent_nn_machine_copy_and_relink_agent_entry(Ptr, Ptr) -> Ptr),
        entry!(0x00cf_f290, hk_agent_nn_machine_append_track(Ptr, Ptr)),
        entry!(
            0x00cf_f3c0,
            hk_agent_nn_machine_process_track(u32, Ptr, Ptr)
        ),
        entry!(0x00d4_43a0, hkp_multi_sphere_agent_cleanup(Ptr, u32)),
        entry!(
            0x00d4_43e0,
            hkp_multi_sphere_agent_process_collision(Ptr, u32, u32, u32, u32)
        ),
        entry!(
            0x00d4_44f0,
            hkp_multi_sphere_agent_get_closest_points(Ptr, u32, u32, u32, u32)
        ),
        entry!(0x00d4_45e0, sphere_closest_points(u32, u32, u32, u32)),
        entry!(
            0x00d4_46f0,
            hkp_multi_sphere_agent_linear_cast(Ptr, u32, u32, u32, u32, u32)
        ),
        entry!(0x00d4_47f0, sphere_linear_cast(u32, u32, u32, u32, u32)),
        entry!(
            0x00d4_4900,
            hkp_multi_sphere_agent_get_penetrations(Ptr, u32, u32, u32, u32)
        ),
        entry!(0x00d4_49f0, sphere_penetrations(u32, u32, u32, u32)),
        entry!(0x00d4_4d50, register_sphere_agents(u32)),
        entry!(0x00d4_4e60, linear_cast_flipped(u32, u32, u32, u32, u32)),
        entry!(
            0x00d4_4fd0,
            hkp_symmetric_agent_linear_cast_multi_sphere_process_collision(Ptr, u32, u32, u32, u32)
        ),
        entry!(
            0x00d4_5160,
            hkp_symmetric_agent_multi_sphere_linear_cast(Ptr, u32, u32, u32, u32, u32)
        ),
        entry!(
            0x00d5_d840,
            hkp_convex_transform_shape_get_maximum_projection(
                Ptr<HkpConvexTransformShape>,
                Ptr,
            ) -> f32
        ),
        entry!(
            0x00d5_d940,
            hkp_convex_transform_shape_cast_ray_impl(
                Ptr<HkpConvexTransformShape>,
                Ptr,
                Ptr,
                Ptr,
            ) -> Ptr
        ),
        entry!(
            0x00d5_dae0,
            hkp_convex_transform_shape_cast_ray_with_collector_impl(
                Ptr<HkpConvexTransformShape>,
                Ptr,
                Ptr,
                Ptr,
            )
        ),
        entry!(
            0x00d5_dc70,
            hkp_convex_transform_shape_get_supporting_vertex_impl(
                Ptr<HkpConvexTransformShape>,
                Ptr,
                Ptr,
            )
        ),
        entry!(
            0x00d5_dd40,
            hkp_convex_transform_shape_convert_vertex_ids_to_vertices_impl(
                Ptr<HkpConvexTransformShape>,
                Ptr,
                i32,
                Ptr,
            )
        ),
        entry!(
            0x00d5_de40,
            hkp_convex_transform_shape_get_centre_impl(Ptr<HkpConvexTransformShape>, Ptr)
        ),
        entry!(
            0x00d5_dea0,
            hkp_convex_transform_shape_get_first_vertex(Ptr<HkpConvexTransformShape>, Ptr)
        ),
        entry!(
            0x00d5_df10,
            hkp_convex_transform_shape_get_collision_spheres_impl(
                Ptr<HkpConvexTransformShape>,
                Ptr,
            ) -> Ptr
        ),
        entry!(
            0x00d5_e020,
            hkp_convex_transform_shape_calc_size_for_spu(
                Ptr<HkpConvexTransformShape>,
                u32,
                i32,
            ) -> i32
        ),
        entry!(
            0x00dd_5e10,
            hkp_convex_translate_shape_calc_size_for_spu(
                Ptr<HkpConvexTranslateShape>,
                u32,
                i32,
            ) -> i32
        ),
        entry!(
            0x00dd_5eb0,
            hkp_convex_translate_shape_get_maximum_projection(
                Ptr<HkpConvexTranslateShape>,
                Ptr,
            ) -> f32
        ),
        entry!(
            0x00dd_5f10,
            hkp_convex_translate_shape_get_supporting_vertex_impl(
                Ptr<HkpConvexTranslateShape>,
                Ptr,
                Ptr,
            )
        ),
        entry!(
            0x00dd_5f50,
            hkp_convex_translate_shape_convert_vertex_ids_to_vertices_impl(
                Ptr<HkpConvexTranslateShape>,
                Ptr,
                i32,
                Ptr,
            )
        ),
        entry!(
            0x00dd_5fa0,
            hkp_convex_translate_shape_get_centre_impl(Ptr<HkpConvexTranslateShape>, Ptr)
        ),
        entry!(
            0x00dd_5fd0,
            hkp_convex_translate_shape_get_first_vertex(Ptr<HkpConvexTranslateShape>, Ptr)
        ),
        entry!(
            0x00dd_6000,
            hkp_convex_translate_shape_get_collision_spheres_impl(
                Ptr<HkpConvexTranslateShape>,
                Ptr,
            ) -> Ptr
        ),
        entry!(
            0x00dd_6060,
            hkp_convex_translate_shape_get_aabb_impl(Ptr<HkpConvexTranslateShape>, Ptr, f32, Ptr)
        ),
        entry!(
            0x00dd_60e0,
            hkp_convex_translate_shape_cast_ray_impl(
                Ptr<HkpConvexTranslateShape>,
                Ptr,
                Ptr,
                Ptr,
            ) -> Ptr
        ),
        entry!(
            0x00dd_61b0,
            hkp_convex_translate_shape_cast_ray_with_collector_impl(
                Ptr<HkpConvexTranslateShape>,
                Ptr,
                Ptr,
                Ptr,
            )
        ),
    ]
}

pub(in crate::havok) fn inverse_rotate(columns: [Vec4; 3], v: Vec4) -> Vec4 {
    let lower = unpcklps(columns[0], columns[1]);
    let upper = unpckhps(columns[0], columns[1]);
    let x_table = movlhps(lower, columns[2]);
    let y_table = shufps(movhlps(x_table, lower), columns[2], 0xd4);
    let z_table = shufps(upper, columns[2], 0xe4);
    std::array::from_fn(|lane| (v[1] * y_table[lane] + v[0] * x_table[lane]) + v[2] * z_table[lane])
}
fn movhlps(a: Vec4, b: Vec4) -> Vec4 {
    [b[2], b[3], a[2], a[3]]
}
fn movlhps(a: Vec4, b: Vec4) -> Vec4 {
    [a[0], a[1], b[0], b[1]]
}
fn unpckhps(a: Vec4, b: Vec4) -> Vec4 {
    [a[2], b[2], a[3], b[3]]
}
fn unpcklps(a: Vec4, b: Vec4) -> Vec4 {
    [a[0], b[0], a[1], b[1]]
}
