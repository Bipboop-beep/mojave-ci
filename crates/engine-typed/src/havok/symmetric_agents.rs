use engine_core::prelude::*;

const WORD: u32 = 4;
const VECTOR: u32 = 4 * WORD;
const LARGE_FLOAT: u32 = 0x0104_da48;
const BODY_TABLE: u32 = 0x010c_e81c;
const POINT_TABLE: u32 = 0x010c_e7fc;
const CAST_TABLE: u32 = 0x010c_e80c;
const NEGATE_ALL: u32 = 0x010c_44d0;
const NEGATE_XYZ: u32 = 0x010c_4c00;
const RECORD_SIZE: u32 = 3 * WORD;
const LIMIT: u32 = WORD;
const DESTINATION: u32 = 2 * WORD;

fn with_flip_body_collector(
    e: &mut Engine,
    output: u32,
    run_flipped: impl FnOnce(&mut Engine, u32),
) {
    e.with_stack(RECORD_SIZE, |e, buf| {
        let record = buf.addr();
        e.mem.set_u32(record, BODY_TABLE);
        e.mem.set_u8(record + LIMIT, 0);
        e.mem.set_u32(record + DESTINATION, output);
        run_flipped(e, record);
    });
}

fn with_flip_collector(e: &mut Engine, output: u32, run_flipped: impl FnOnce(&mut Engine, u32)) {
    e.with_stack(RECORD_SIZE, |e, buf| {
        let record = buf.addr();
        e.mem.set_u32(record, POINT_TABLE);
        let limit = x87_quiet_bits(e.global::<u32>(LARGE_FLOAT));
        e.mem.set_u32(record + LIMIT, limit);
        e.mem.set_u32(record + DESTINATION, output);
        run_flipped(e, record);
    });
}

// The multi-sphere specializations publish their vtable last.
fn with_flipped_record(
    e: &mut Engine,
    table: u32,
    closest: bool,
    output: u32,
    run_flipped: impl FnOnce(&mut Engine, u32),
) {
    e.with_stack(RECORD_SIZE, |e, buf| {
        let record = buf.addr();
        e.mem.set_u32(record + DESTINATION, output);
        if closest {
            let limit = x87_quiet_bits(e.mem.u32(LARGE_FLOAT));
            e.mem.set_u32(record + LIMIT, limit);
        } else {
            e.mem.set_u8(record + LIMIT, 0);
        }
        e.mem.set_u32(record, table);
        run_flipped(e, record);
    });
}

const PATH: u32 = 0x50;
const CAST_INPUT: u32 = 0x70;
const CAST_RECORD: u32 = 0x28;
const ORIGINAL_PATH: u32 = VECTOR;
const CAST_DESTINATION: u32 = 2 * VECTOR;

fn put_cast_record(e: &mut Engine, base: u32, path: u32, limit: u32, output: u32) {
    e.mem.set_u32(base, CAST_TABLE);
    e.mem.set_u32(base + LIMIT, limit);
    for lane in 0..4 {
        let value = e.mem.u32(path + WORD * lane);
        e.mem.set_u32(base + ORIGINAL_PATH + WORD * lane, value);
    }
    e.mem.set_u32(base + CAST_DESTINATION, output);
}

fn symmetric_linear_cast(
    e: &mut Engine,
    input: Ptr,
    collector: u32,
    start: u32,
    run_flipped: impl FnOnce(&mut Engine, u32, u32, u32),
) {
    const FRAME: u32 = CAST_INPUT + 2 * CAST_RECORD;
    e.with_stack(FRAME, |e, frame| {
        let copy = frame.addr();
        let first = copy + CAST_INPUT;
        let second = first + CAST_RECORD;
        let limit = x87_quiet_bits(e.global::<u32>(LARGE_FLOAT));
        let path = input.byte_add(PATH).addr();
        let bytes = e.mem.bytes(input.addr(), CAST_INPUT);
        e.mem.write(copy, &bytes);
        for lane in 0..4 {
            let mask = e.mem.u32(NEGATE_ALL + WORD * lane);
            let value = e.mem.u32(path + WORD * lane) ^ mask;
            e.mem.set_u32(copy + PATH + WORD * lane, value);
        }
        put_cast_record(e, first, path, limit, collector);
        let start_record = if start != 0 {
            put_cast_record(e, second, path, limit, start);
            second
        } else {
            0
        };
        run_flipped(e, copy, first, start_record);
    });
}

fn reverse_normal(e: &mut Engine, normal: u32) {
    for lane in 0..4 {
        let offset = lane * WORD;
        let mask = e.mem.u32(NEGATE_XYZ + offset);
        let bits = e.mem.u32(normal + offset);
        e.mem.set_u32(normal + offset, bits ^ mask);
    }
}

fn swap_contact_features(e: &mut Engine, base: u32) {
    const SIZE_A: u32 = 8;
    const SIZE_B: u32 = 9;
    const PACKED: u32 = 10;
    const HALFWORD: u32 = 2;
    let packed = e.mem.u8(base + PACKED);
    let b = e.mem.u8(base + SIZE_B);
    e.mem.set_u8(base + PACKED, packed.rotate_left(4));
    let a = e.mem.u8(base + SIZE_A);
    e.mem.set_u8(base + SIZE_B, a);
    e.mem.set_u8(base + SIZE_A, b);
    let last = u32::from(b).wrapping_add(u32::from(a)).wrapping_sub(1);
    let tail = base.wrapping_add(last.wrapping_mul(HALFWORD));
    let first = e.mem.u16(base);
    let other = e.mem.u16(tail);
    e.mem.set_u16(base, other);
    e.mem.set_u16(tail, first);
    if e.mem.u8(base + SIZE_A) & e.mem.u8(base + SIZE_B) == 2 {
        let left = e.mem.u16(base + HALFWORD);
        let right = e.mem.u16(base + 2 * HALFWORD);
        e.mem.set_u16(base + HALFWORD, right);
        e.mem.set_u16(base + 2 * HALFWORD, left);
    }
}

fn symmetric_process_collision(e: &mut Engine, output: u32, run_flipped: impl FnOnce(&mut Engine)) {
    const CONTACT_SIZE: u32 = 3 * VECTOR;
    const IMPACT_NORMAL: u32 = 0x3020;
    const IMPACT_TIME: u32 = 0x3030;
    const FEATURES: u32 = 0x3040;
    const LANES: [u32; 4] = [0, WORD, 2 * WORD, 3 * WORD];
    let mut point = e.mem.u32(output);
    let old_time = e.mem.f32(output + IMPACT_TIME);
    run_flipped(e);
    while point < e.mem.u32(output) {
        let normal = LANES.map(|offset| e.mem.f32(point + VECTOR + offset));
        let position = LANES.map(|offset| e.mem.f32(point + offset));
        for (lane, offset) in LANES.into_iter().enumerate() {
            e.mem
                .set_f32(point + offset, normal[3] * normal[lane] + position[lane]);
        }
        reverse_normal(e, point + VECTOR);
        point += CONTACT_SIZE;
    }
    if old_time != e.mem.f32(output + IMPACT_TIME) {
        reverse_normal(e, output + IMPACT_NORMAL);
        swap_contact_features(e, output + FEATURES);
    }
}

// Typed from 00d2e970
pub fn bv_tree_stream_static_penetrations(
    e: &mut Engine,
    body_a: Ptr,
    body_b: Ptr,
    input: Ptr,
    output: u32,
) {
    with_flip_body_collector(e, output, |e, flip| {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00d3_12f0,
            crate::havok::bv_tree_agent::static_get_penetrations(
                e,
                crate::word_as(body_b),
                crate::word_as(body_a),
                crate::word_as(input),
                crate::word_as(flip)
            )
        );
    });
}

// Typed from 00d2e9b0
pub fn bv_tree_stream_static_closest_points(
    e: &mut Engine,
    body_a: Ptr,
    body_b: Ptr,
    input: Ptr,
    output: u32,
) {
    with_flip_collector(e, output, |e, flip| {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00d3_1110,
            crate::havok::bv_tree_agent::static_get_closest_points(
                e,
                crate::word_as(body_b),
                crate::word_as(body_a),
                crate::word_as(input),
                crate::word_as(flip)
            )
        );
    });
}

// Typed from 00d2e9f0
pub fn bv_tree_stream_static_linear_cast(
    e: &mut Engine,
    body_a: Ptr,
    body_b: Ptr,
    input: Ptr,
    cast_collector: u32,
    start_collector: u32,
) {
    symmetric_linear_cast(
        e,
        input,
        cast_collector,
        start_collector,
        |e, copy, first, second| {
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00d3_0f50,
                crate::havok::bv_tree_agent::static_linear_cast(
                    e,
                    crate::word_as(body_b),
                    crate::word_as(body_a),
                    crate::word_as(copy),
                    crate::word_as(first),
                    crate::word_as(second)
                )
            );
        },
    );
}

// Typed from 00d2ebb0
pub fn bv_tree_stream_penetrations(
    e: &mut Engine,
    _unused_this: Ptr,
    body_a: Ptr,
    body_b: Ptr,
    input: Ptr,
    output: u32,
) {
    with_flip_body_collector(e, output, |e, flip| {
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00d2_dd30,
            crate::dispatch::forward::hkp_bv_tree_stream_agent_get_penetrations(
                e,
                crate::word_as(_unused_this),
                crate::word_as(body_b),
                crate::word_as(body_a),
                crate::word_as(input),
                crate::word_as(Ptr::<()>::new(flip))
            )
        );
    });
}

// Typed from 00d2ebf0
pub fn bv_tree_stream_closest_points(
    e: &mut Engine,
    _unused_this: Ptr,
    body_a: Ptr,
    body_b: Ptr,
    input: Ptr,
    output: u32,
) {
    with_flip_collector(e, output, |e, flip| {
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00d2_dd50,
            crate::dispatch::forward::hkp_bv_tree_stream_agent_get_closest_points(
                e,
                crate::word_as(_unused_this),
                crate::word_as(body_b),
                crate::word_as(body_a),
                crate::word_as(input),
                crate::word_as(Ptr::<()>::new(flip))
            )
        );
    });
}

// Typed from 00d2ec50
pub fn bv_tree_stream_process_collision(
    e: &mut Engine,
    this: Ptr,
    body_a: Ptr,
    body_b: Ptr,
    input: Ptr,
    output: Ptr,
) {
    symmetric_process_collision(e, output.addr(), |e| {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00d2_df90,
            crate::havok::hkpbvtreestreamagent::hkp_bv_tree_stream_agent_process_collision(
                e, this, body_b, body_a, input, output
            )
        );
    });
}

// Typed from 00d2ed90
pub fn shape_collection_penetrations(
    e: &mut Engine,
    this: Ptr,
    body_a: Ptr,
    body_b: Ptr,
    input: Ptr,
    output: u32,
) {
    with_flip_body_collector(e, output, |e, flip| {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00d4_3cd0,
            crate::havok::simulation_operations::hkp_shape_collection_agent_get_penetrations(
                e,
                crate::word_as(this),
                crate::word_as(body_b),
                crate::word_as(body_a),
                crate::word_as(input),
                crate::word_as(flip)
            )
        );
    });
}

// Typed from 00d2edd0
pub fn shape_collection_closest_points(
    e: &mut Engine,
    this: Ptr,
    body_a: Ptr,
    body_b: Ptr,
    input: Ptr,
    output: u32,
) {
    with_flip_collector(e, output, |e, flip| {
        engine_core::typed_call!(crate::havok::FAMILY, 0x00d4_3880, crate::havok::contact_storage::hkpshapecollectionagent_collection::hkp_shape_collection_agent_get_closest_points(e,crate::word_as(this),crate::word_as(body_b),crate::word_as(body_a),crate::word_as(input),crate::word_as(flip)));
    });
}

// Typed from 00d2ee10
pub fn shape_collection_process_collision(
    e: &mut Engine,
    this: Ptr,
    body_a: Ptr,
    body_b: Ptr,
    input: Ptr,
    output: Ptr,
) {
    symmetric_process_collision(e, output.addr(), |e| {
        engine_core::typed_call!(crate::havok::FAMILY, 0x00d4_37a0, crate::havok::contact_storage::hkpshapecollectionagent_collection::hkp_shape_collection_agent_process_collision(e,crate::word_as(this),crate::word_as(body_b),crate::word_as(body_a),crate::word_as(input),crate::word_as(output)));
    });
}

// Typed from 00d2ef30
pub fn bv_tree_stream_linear_cast(
    e: &mut Engine,
    this: Ptr,
    body_a: Ptr,
    body_b: Ptr,
    input: Ptr,
    cast_collector: u32,
    start_collector: u32,
) {
    symmetric_linear_cast(
        e,
        input,
        cast_collector,
        start_collector,
        |e, copy, first, second| {
            engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x00d2_dd70,
                crate::dispatch::forward::hkp_bv_tree_stream_agent_linear_cast(
                    e,
                    crate::word_as(this),
                    crate::word_as(body_b),
                    crate::word_as(body_a),
                    crate::word_as(Ptr::<()>::new(copy)),
                    crate::word_as(first),
                    crate::word_as(second)
                )
            );
        },
    );
}

// Typed from 00d2f000
pub fn shape_collection_linear_cast(
    e: &mut Engine,
    this: Ptr,
    body_a: Ptr,
    body_b: Ptr,
    input: Ptr,
    cast_collector: u32,
    start_collector: u32,
) {
    symmetric_linear_cast(
        e,
        input,
        cast_collector,
        start_collector,
        |e, copy, first, second| {
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00d4_3aa0,
                crate::havok::simulation_operations::hkp_shape_collection_agent_linear_cast(
                    e,
                    crate::word_as(this),
                    crate::word_as(body_b),
                    crate::word_as(body_a),
                    crate::word_as(copy),
                    crate::word_as(first),
                    crate::word_as(second)
                )
            );
        },
    );
}

// Typed from 00d32370
pub fn height_field_static_penetrations(
    e: &mut Engine,
    body_a: Ptr,
    body_b: Ptr,
    input: Ptr,
    collector: u32,
) {
    with_flip_body_collector(e, collector, |e, flip| {
        engine_core::typed_call!(crate::havok::FAMILY,0x00d3_17d0,crate::havok::gsk_contacts::hkpheightfieldagent_conversion::hkp_height_field_agent_static_get_penetrations(e,body_b,body_a,input,Ptr::new(flip)));
    });
}

// Typed from 00d323b0
pub fn height_field_static_closest_points(
    e: &mut Engine,
    body_a: Ptr,
    body_b: Ptr,
    input: Ptr,
    collector: u32,
) {
    with_flip_collector(e, collector, |e, flip| {
        engine_core::typed_call!(crate::havok::FAMILY,0x00d3_19e0,crate::havok::gsk_contacts::hkpheightfieldagent_conversion::hkp_height_field_agent_static_get_closest_points(e,body_b,body_a,input,Ptr::new(flip)));
    });
}

// Typed from 00d323f0
pub fn height_field_static_linear_cast(
    e: &mut Engine,
    body_a: Ptr,
    body_b: Ptr,
    input: Ptr,
    cast_collector: u32,
    start_collector: u32,
) {
    symmetric_linear_cast(
        e,
        input,
        cast_collector,
        start_collector,
        |e, copy, first, second| {
            engine_core::typed_call!(crate::havok::FAMILY,0x00d3_1d30,crate::havok::gsk_contacts::hkpheightfieldagent_conversion::hkp_height_field_agent_static_linear_cast(e,body_b,body_a,Ptr::new(copy),first,second));
        },
    );
}

// Typed from 00d32850
pub fn height_field_process_collision(
    e: &mut Engine,
    this: Ptr,
    body_a: Ptr,
    body_b: Ptr,
    input: Ptr,
    output: Ptr,
) {
    let output_at = output.addr();
    symmetric_process_collision(e, output_at, |e| {
        engine_core::typed_call!(crate::havok::FAMILY,0x00d3_24e0,crate::havok::gsk_contacts::hkpheightfieldagent_agent::hkp_height_field_agent_process_collision(e,this,body_b,body_a,input,output));
    });
}

// Typed from 00d32970
pub fn height_field_penetrations(
    e: &mut Engine,
    this: Ptr,
    body_a: Ptr,
    body_b: Ptr,
    input: Ptr,
    collector: u32,
) {
    with_flip_body_collector(e, collector, |e, flip| {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00d3_2150,
            crate::havok::operations::hkp_height_field_agent_get_penetrations(
                e,
                crate::word_as(this),
                crate::word_as(body_b),
                crate::word_as(body_a),
                crate::word_as(input),
                crate::word_as(Ptr::<()>::new(flip))
            )
        );
    });
}

// Typed from 00d329b0
pub fn height_field_closest_points(
    e: &mut Engine,
    this: Ptr,
    body_a: Ptr,
    body_b: Ptr,
    input: Ptr,
    collector: u32,
) {
    with_flip_collector(e, collector, |e, flip| {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00d3_2170,
            crate::havok::operations::hkp_height_field_agent_get_closest_points(
                e,
                crate::word_as(this),
                crate::word_as(body_b),
                crate::word_as(body_a),
                crate::word_as(input),
                crate::word_as(Ptr::<()>::new(flip))
            )
        );
    });
}

// Typed from 00d329f0
pub fn height_field_linear_cast(
    e: &mut Engine,
    this: Ptr,
    body_a: Ptr,
    body_b: Ptr,
    input: Ptr,
    cast_collector: u32,
    start_collector: u32,
) {
    symmetric_linear_cast(
        e,
        input,
        cast_collector,
        start_collector,
        |e, copy, first, second| {
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00d3_2030,
                crate::havok::operations::hkp_height_field_agent_linear_cast(
                    e,
                    crate::word_as(this),
                    crate::word_as(body_b),
                    crate::word_as(body_a),
                    crate::word_as(Ptr::<()>::new(copy)),
                    crate::word_as(first),
                    crate::word_as(second)
                )
            );
        },
    );
}

// Typed from 00d38a80
pub fn multi_sphere_triangle_penetrations(
    e: &mut Engine,
    this: Ptr,
    body_a: u32,
    body_b: u32,
    input: u32,
    collector: u32,
) {
    with_flipped_record(e, BODY_TABLE, false, collector, |e, record| {
        engine_core::typed_call!(crate::havok::FAMILY, 0x00d3_7ed0, crate::havok::multi_shape::hkpmultispheretriangleagent_scene::hkp_multi_sphere_triangle_agent_get_penetrations(e, this, body_b, body_a, input, record));
    });
}

// Typed from 00d38ac0
pub fn multi_sphere_triangle_static_penetrations(
    e: &mut Engine,
    body_a: u32,
    body_b: u32,
    input: u32,
    collector: u32,
) {
    with_flipped_record(e, BODY_TABLE, false, collector, |e, record| {
        engine_core::typed_call!(crate::havok::FAMILY, 0x00d3_8130, crate::havok::multi_shape::hkpmultispheretriangleagent_scene::static_get_penetrations_builds_its_own_cache(e, body_b, body_a, input, record));
    });
}

// Typed from 00d38e90
pub fn multi_sphere_triangle_closest_points(
    e: &mut Engine,
    this: Ptr,
    body_a: u32,
    body_b: u32,
    input: u32,
    collector: u32,
) {
    with_flipped_record(e, POINT_TABLE, true, collector, |e, record| {
        engine_core::typed_call!(crate::havok::FAMILY, 0x00d3_8390, crate::havok::multi_shape::hkpmultispheretriangleagent_traversal::hkp_multi_sphere_triangle_agent_get_closest_points(e, this, body_b, body_a, input, record));
    });
}

// Typed from 00d38ed0
pub fn multi_sphere_triangle_static_closest_points(
    e: &mut Engine,
    body_a: u32,
    body_b: u32,
    input: u32,
    collector: u32,
) {
    with_flipped_record(e, POINT_TABLE, true, collector, |e, record| {
        engine_core::typed_call!(crate::havok::FAMILY, 0x00d3_86c0, crate::havok::multi_shape::hkpmultispheretriangleagent_traversal::static_get_closest_points_does_the_same_with_its_own_cache(e, body_b, body_a, input, record));
    });
}

// Typed from 00d3dd10
pub fn sphere_triangle_penetrations(
    e: &mut Engine,
    this: Ptr,
    body_a: Ptr,
    body_b: Ptr,
    input: Ptr,
    output: u32,
) {
    with_flip_body_collector(e, output, |e, flip| {
        engine_core::typed_call!(crate::havok::FAMILY,0x00d3_d2a0,crate::havok::springs_and_storage::hkpspheretriangleagent_request::hkp_sphere_triangle_agent_get_penetrations(e,crate::word_as(this),crate::word_as(body_b),crate::word_as(body_a),crate::word_as(input.addr()),crate::word_as(flip)));
    });
}

// Typed from 00d3dd50
pub fn sphere_triangle_static_penetrations(
    e: &mut Engine,
    body_a: Ptr,
    body_b: Ptr,
    input: Ptr,
    output: u32,
) {
    with_flip_body_collector(e, output, |e, flip| {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00d3_d3e0,
            crate::havok::springs_and_storage::hkpspheretriangleagent_request::check_penetration(
                e,
                crate::word_as(body_b),
                crate::word_as(body_a),
                crate::word_as(input.addr()),
                crate::word_as(flip)
            )
        );
    });
}

// Typed from 00d3e0d0
pub fn sphere_triangle_closest_points(
    e: &mut Engine,
    this: Ptr,
    body_a: Ptr,
    body_b: Ptr,
    input: Ptr,
    output: u32,
) {
    with_flip_collector(e, output, |e, flip| {
        engine_core::typed_call!(crate::havok::FAMILY,0x00d3_d6b0,crate::havok::springs_and_storage::hkpspheretriangleagent_request::hkp_sphere_triangle_agent_get_closest_points(e,crate::word_as(this),crate::word_as(body_b),crate::word_as(body_a),crate::word_as(input),crate::word_as(flip)));
    });
}

// Typed from 00d3e110
pub fn sphere_triangle_static_closest_points(
    e: &mut Engine,
    body_a: Ptr,
    body_b: Ptr,
    input: Ptr,
    output: u32,
) {
    with_flip_collector(e, output, |e, flip| {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00d3_d8c0,
            crate::havok::springs_and_storage::hkpspheretriangleagent_request::run_closest(
                e,
                crate::word_as(body_b),
                crate::word_as(body_a),
                crate::word_as(input),
                crate::word_as(flip)
            )
        );
    });
}

// Typed from 00d3e150
pub fn sphere_triangle_process_collision(
    e: &mut Engine,
    this: Ptr,
    body_a: Ptr,
    body_b: Ptr,
    input: Ptr,
    output: Ptr,
) {
    symmetric_process_collision(e, output.addr(), |e| {
        engine_core::typed_call!(crate::havok::FAMILY,0x00d3_dd90,crate::havok::springs_and_storage::hkpspheretriangleagent_request::hkp_sphere_triangle_agent_process_collision(e,crate::word_as(this),crate::word_as(body_b),crate::word_as(body_a),crate::word_as(input),crate::word_as(output)));
    });
}

// Typed from 00d3f000
pub fn sphere_capsule_penetrations(
    e: &mut Engine,
    this: Ptr,
    body_a: Ptr,
    body_b: Ptr,
    input: Ptr,
    output: u32,
) {
    with_flip_body_collector(e, output, |e, flip| {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00d3_e510,
            crate::havok::operations::hkp_sphere_capsule_agent_get_penetrations(
                e,
                crate::word_as(this),
                crate::word_as(body_b),
                crate::word_as(body_a),
                input.addr(),
                crate::word_as(Ptr::<()>::new(flip))
            )
        );
    });
}

// Typed from 00d3f040
pub fn sphere_capsule_static_penetrations(
    e: &mut Engine,
    body_a: Ptr,
    body_b: Ptr,
    input: Ptr,
    output: u32,
) {
    with_flip_body_collector(e, output, |e, flip| {
        engine_core::typed_call!(crate::havok::FAMILY,0x00d3_e330,crate::havok::island_solver::hkpspherecapsuleagent_request::hkp_sphere_capsule_agent_static_get_penetrations(e,crate::word_as(body_b),crate::word_as(body_a),crate::word_as(input.addr()),crate::word_as(flip)));
    });
}

// Typed from 00d3f480
pub fn sphere_capsule_closest_points(
    e: &mut Engine,
    this: Ptr,
    body_a: Ptr,
    body_b: Ptr,
    input: Ptr,
    output: u32,
) {
    with_flip_collector(e, output, |e, flip| {
        engine_core::typed_call!(crate::havok::FAMILY,0x00d3_e850,crate::havok::island_solver::hkpspherecapsuleagent_request::hkp_sphere_capsule_agent_get_closest_points(e,crate::word_as(this),crate::word_as(body_b),crate::word_as(body_a),crate::word_as(input),crate::word_as(flip)));
    });
}

// Typed from 00d3f4c0
pub fn sphere_capsule_static_closest_points(
    e: &mut Engine,
    body_a: Ptr,
    body_b: Ptr,
    input: Ptr,
    output: u32,
) {
    with_flip_collector(e, output, |e, flip| {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00d3_ebe0,
            crate::havok::island_solver::hkpspherecapsuleagent_request::check_closest_points(
                e,
                crate::word_as(body_b),
                crate::word_as(body_a),
                crate::word_as(input),
                crate::word_as(flip)
            )
        );
    });
}

// Typed from 00d3f500
pub fn sphere_capsule_process_collision(
    e: &mut Engine,
    this: Ptr,
    body_a: Ptr,
    body_b: Ptr,
    input: Ptr,
    output: Ptr,
) {
    symmetric_process_collision(e, output.addr(), |e| {
        engine_core::typed_call!(crate::havok::FAMILY,0x00d3_f080,crate::havok::island_solver::hkpspherecapsuleagent_request::hkp_sphere_capsule_agent_process_collision(e,crate::word_as(this),crate::word_as(body_b),crate::word_as(body_a),crate::word_as(input),crate::word_as(output)));
    });
}

// Typed from 00d432f0
pub fn transform_static_penetrations(
    e: &mut Engine,
    body_a: Ptr,
    body_b: Ptr,
    input: Ptr,
    output: u32,
) {
    with_flip_body_collector(e, output, |e, flip| {
        engine_core::typed_call!(crate::havok::FAMILY,0x00d4_2f40,crate::havok::transform_and_triangle::hkptransformagent_forward::static_queries_pick_the_table_word_by_the_types_1(e,crate::word_as(body_b),crate::word_as(body_a),crate::word_as(input),crate::word_as(flip)));
    });
}

// Typed from 00d43330
pub fn transform_static_closest_points(
    e: &mut Engine,
    body_a: Ptr,
    body_b: Ptr,
    input: Ptr,
    output: u32,
) {
    with_flip_collector(e, output, |e, flip| {
        engine_core::typed_call!(crate::havok::FAMILY,0x00d4_2e50,crate::havok::transform_and_triangle::hkptransformagent_forward::static_queries_pick_the_table_word_by_the_types_2(e,crate::word_as(body_b),crate::word_as(body_a),crate::word_as(input),crate::word_as(flip)));
    });
}

// Typed from 00d43370
pub fn transform_static_linear_cast(
    e: &mut Engine,
    body_a: Ptr,
    body_b: Ptr,
    input: Ptr,
    cast_collector: u32,
    start_collector: u32,
) {
    symmetric_linear_cast(
        e,
        input,
        cast_collector,
        start_collector,
        |e, copy, first, second| {
            engine_core::typed_call!(crate::havok::FAMILY,0x00d4_2d60,crate::havok::transform_and_triangle::hkptransformagent_agent::static_linear_cast_passes_both_collectors(e,crate::word_as(body_b),crate::word_as(body_a),crate::word_as(copy),crate::word_as(first),crate::word_as(second)));
        },
    );
}

// Typed from 00d43460
pub fn transform_penetrations(
    e: &mut Engine,
    this: Ptr,
    body_a: Ptr,
    body_b: Ptr,
    input: Ptr,
    output: u32,
) {
    with_flip_body_collector(e, output, |e, flip| {
        engine_core::typed_call!(crate::havok::FAMILY,0x00d4_2ed0,crate::havok::transform_and_triangle::hkptransformagent_forward::hkp_transform_agent_get_penetrations(e,crate::word_as(this),crate::word_as(body_b),crate::word_as(body_a),crate::word_as(input),crate::word_as(flip)));
    });
}

// Typed from 00d434a0
pub fn transform_closest_points(
    e: &mut Engine,
    this: Ptr,
    body_a: Ptr,
    body_b: Ptr,
    input: Ptr,
    output: u32,
) {
    with_flip_collector(e, output, |e, flip| {
        engine_core::typed_call!(crate::havok::FAMILY,0x00d4_2de0,crate::havok::transform_and_triangle::hkptransformagent_forward::hkp_transform_agent_get_closest_points(e,crate::word_as(this),crate::word_as(body_b),crate::word_as(body_a),crate::word_as(input),crate::word_as(flip)));
    });
}

// Typed from 00d434e0
pub fn transform_process_collision(
    e: &mut Engine,
    this: Ptr,
    body_a: Ptr,
    body_b: Ptr,
    input: Ptr,
    output: Ptr,
) {
    symmetric_process_collision(e, output.addr(), |e| {
        engine_core::typed_call!(crate::havok::FAMILY,0x00d4_2b50,crate::havok::transform_and_triangle::hkptransformagent_agent::hkp_transform_agent_process_collision(e,crate::word_as(this),crate::word_as(body_b),crate::word_as(body_a),crate::word_as(input),crate::word_as(output)));
    });
}

// Typed from 00d43620
pub fn transform_linear_cast(
    e: &mut Engine,
    this: Ptr,
    body_a: Ptr,
    body_b: Ptr,
    input: Ptr,
    cast_collector: u32,
    start_collector: u32,
) {
    symmetric_linear_cast(
        e,
        input,
        cast_collector,
        start_collector,
        |e, copy, first, second| {
            e.inline_helper().call(
                0x00d4_2cf0,
                &args![this, body_b, body_a.addr(), copy, first, second],
            );
        },
    );
}

// Typed from 00d44de0
pub fn multi_sphere_static_penetrations(
    e: &mut Engine,
    body_a: u32,
    body_b: u32,
    input: u32,
    collector: u32,
) {
    with_flipped_record(e, BODY_TABLE, false, collector, |e, record| {
        engine_core::typed_call!(crate::havok::FAMILY, 0x00d4_49f0, crate::havok::collision_manifolds::sphere_penetrations(e, crate::word_as(body_b), crate::word_as(body_a), crate::word_as(input), crate::word_as(record)); inline);
    });
}

// Typed from 00d44e20
pub fn multi_sphere_static_closest_points(
    e: &mut Engine,
    body_a: u32,
    body_b: u32,
    input: u32,
    output: u32,
) {
    with_flipped_record(e, POINT_TABLE, true, output, |e, record| {
        engine_core::typed_call!(crate::havok::FAMILY, 0x00d4_45e0, crate::havok::collision_manifolds::sphere_closest_points(e, crate::word_as(body_b), crate::word_as(body_a), crate::word_as(input), crate::word_as(record)); inline);
    });
}

// Typed from 00d44f50
pub fn multi_sphere_penetrations(
    e: &mut Engine,
    this: Ptr,
    body_a: u32,
    body_b: u32,
    input: u32,
    collector: u32,
) {
    with_flipped_record(e, BODY_TABLE, false, collector, |e, record| {
        engine_core::typed_call!(crate::havok::FAMILY, 0x00d4_4900, crate::havok::collision_manifolds::hkp_multi_sphere_agent_get_penetrations(e, crate::word_as(this), crate::word_as(body_b), crate::word_as(body_a), crate::word_as(input), crate::word_as(record)); inline);
    });
}

// Typed from 00d44f90
pub fn multi_sphere_closest_points(
    e: &mut Engine,
    this: Ptr,
    body_a: u32,
    body_b: u32,
    input: u32,
    output: u32,
) {
    with_flipped_record(e, POINT_TABLE, true, output, |e, record| {
        engine_core::typed_call!(crate::havok::FAMILY, 0x00d4_44f0, crate::havok::collision_manifolds::hkp_multi_sphere_agent_get_closest_points(e, crate::word_as(this), crate::word_as(body_b), crate::word_as(body_a), crate::word_as(input), crate::word_as(record)); inline);
    });
}

// Typed from 00d46010
pub fn bounding_volume_static_penetrations(
    e: &mut Engine,
    body_a: Ptr,
    body_b: Ptr,
    input: Ptr,
    output: u32,
) {
    with_flip_body_collector(e, output, |e, flip| {
        engine_core::typed_call!(crate::havok::FAMILY,0x00d4_5dd0,crate::havok::collision_builders::hkpbvagent_forward::static_point_queries_use_their_table_slots_2(e,crate::word_as(body_b),crate::word_as(body_a),crate::word_as(input),crate::word_as(flip)));
    });
}

// Typed from 00d46050
pub fn bounding_volume_static_closest_points(
    e: &mut Engine,
    body_a: Ptr,
    body_b: Ptr,
    input: Ptr,
    output: u32,
) {
    with_flip_collector(e, output, |e, flip| {
        engine_core::typed_call!(crate::havok::FAMILY,0x00d4_5af0,crate::havok::collision_builders::hkpbvagent_forward::static_point_queries_use_their_table_slots_1(e,crate::word_as(body_b),crate::word_as(body_a),crate::word_as(input),crate::word_as(flip)));
    });
}

// Typed from 00d46090
pub fn bounding_volume_static_linear_cast(
    e: &mut Engine,
    body_a: Ptr,
    body_b: Ptr,
    input: Ptr,
    cast_collector: u32,
    start_collector: u32,
) {
    symmetric_linear_cast(
        e,
        input,
        cast_collector,
        start_collector,
        |e, copy, first, second| {
            engine_core::typed_call!(crate::havok::FAMILY,0x00d4_5800,crate::havok::collision_builders::hkpbvagent_agent::static_linear_cast_goes_through_the_static_table(e,crate::word_as(body_b),crate::word_as(body_a),crate::word_as(copy),crate::word_as(first),crate::word_as(second)));
        },
    );
}

// Typed from 00d461a0
pub fn bounding_volume_penetrations(
    e: &mut Engine,
    this: Ptr,
    body_a: Ptr,
    body_b: Ptr,
    input: Ptr,
    output: u32,
) {
    with_flip_body_collector(e, output, |e, flip| {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00d4_5c50,
            crate::havok::collision_builders::hkpbvagent_forward::hkp_bv_agent_get_penetrations(
                e,
                crate::word_as(this),
                crate::word_as(body_b),
                crate::word_as(body_a),
                crate::word_as(input),
                crate::word_as(flip)
            )
        );
    });
}

// Typed from 00d461e0
pub fn bounding_volume_closest_points(
    e: &mut Engine,
    this: Ptr,
    body_a: Ptr,
    body_b: Ptr,
    input: Ptr,
    output: u32,
) {
    with_flip_collector(e, output, |e, flip| {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00d4_5970,
            crate::havok::collision_builders::hkpbvagent_forward::hkp_bv_agent_get_closest_points(
                e,
                crate::word_as(this),
                crate::word_as(body_b),
                crate::word_as(body_a),
                crate::word_as(input),
                crate::word_as(flip)
            )
        );
    });
}

// Typed from 00d46220
pub fn bounding_volume_process_collision(
    e: &mut Engine,
    this: Ptr,
    body_a: Ptr,
    body_b: Ptr,
    input: Ptr,
    output: Ptr,
) {
    let output = output.addr();
    symmetric_process_collision(e, output, |e| {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00d4_54c0,
            crate::havok::collision_builders::hkpbvagent_agent::hkp_bv_agent_process_collision(
                e,
                crate::word_as(this),
                crate::word_as(body_b),
                crate::word_as(body_a),
                crate::word_as(input),
                crate::word_as(output)
            )
        );
    });
}

// Typed from 00d46340
pub fn bounding_volume_linear_cast(
    e: &mut Engine,
    this: Ptr,
    body_a: Ptr,
    body_b: Ptr,
    input: Ptr,
    cast_collector: u32,
    start_collector: u32,
) {
    symmetric_linear_cast(
        e,
        input,
        cast_collector,
        start_collector,
        |e, copy, first, second| {
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00d4_5660,
                crate::havok::collision_builders::hkpbvagent_agent::hkp_bv_agent_linear_cast(
                    e,
                    crate::word_as(this),
                    crate::word_as(body_b),
                    crate::word_as(body_a),
                    crate::word_as(copy),
                    crate::word_as(first),
                    crate::word_as(second)
                )
            );
        },
    );
}

pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(
            0x00d2_e970,
            bv_tree_stream_static_penetrations(Ptr, Ptr, Ptr, u32)
        ),
        entry!(
            0x00d2_e9b0,
            bv_tree_stream_static_closest_points(Ptr, Ptr, Ptr, u32)
        ),
        entry!(
            0x00d2_e9f0,
            bv_tree_stream_static_linear_cast(Ptr, Ptr, Ptr, u32, u32)
        ),
        entry!(
            0x00d2_ebb0,
            bv_tree_stream_penetrations(Ptr, Ptr, Ptr, Ptr, u32)
        ),
        entry!(
            0x00d2_ebf0,
            bv_tree_stream_closest_points(Ptr, Ptr, Ptr, Ptr, u32)
        ),
        entry!(
            0x00d2_ec50,
            bv_tree_stream_process_collision(Ptr, Ptr, Ptr, Ptr, Ptr)
        ),
        entry!(
            0x00d2_ed90,
            shape_collection_penetrations(Ptr, Ptr, Ptr, Ptr, u32)
        ),
        entry!(
            0x00d2_edd0,
            shape_collection_closest_points(Ptr, Ptr, Ptr, Ptr, u32)
        ),
        entry!(
            0x00d2_ee10,
            shape_collection_process_collision(Ptr, Ptr, Ptr, Ptr, Ptr)
        ),
        entry!(
            0x00d2_ef30,
            bv_tree_stream_linear_cast(Ptr, Ptr, Ptr, Ptr, u32, u32)
        ),
        entry!(
            0x00d2_f000,
            shape_collection_linear_cast(Ptr, Ptr, Ptr, Ptr, u32, u32)
        ),
        entry!(
            0x00d3_2370,
            height_field_static_penetrations(Ptr, Ptr, Ptr, u32)
        ),
        entry!(
            0x00d3_23b0,
            height_field_static_closest_points(Ptr, Ptr, Ptr, u32)
        ),
        entry!(
            0x00d3_23f0,
            height_field_static_linear_cast(Ptr, Ptr, Ptr, u32, u32)
        ),
        entry!(
            0x00d3_2850,
            height_field_process_collision(Ptr, Ptr, Ptr, Ptr, Ptr)
        ),
        entry!(
            0x00d3_2970,
            height_field_penetrations(Ptr, Ptr, Ptr, Ptr, u32)
        ),
        entry!(
            0x00d3_29b0,
            height_field_closest_points(Ptr, Ptr, Ptr, Ptr, u32)
        ),
        entry!(
            0x00d3_29f0,
            height_field_linear_cast(Ptr, Ptr, Ptr, Ptr, u32, u32)
        ),
        entry!(
            0x00d3_8a80,
            multi_sphere_triangle_penetrations(Ptr, u32, u32, u32, u32)
        ),
        entry!(
            0x00d3_8ac0,
            multi_sphere_triangle_static_penetrations(u32, u32, u32, u32)
        ),
        entry!(
            0x00d3_8e90,
            multi_sphere_triangle_closest_points(Ptr, u32, u32, u32, u32)
        ),
        entry!(
            0x00d3_8ed0,
            multi_sphere_triangle_static_closest_points(u32, u32, u32, u32)
        ),
        entry!(
            0x00d3_dd10,
            sphere_triangle_penetrations(Ptr, Ptr, Ptr, Ptr, u32)
        ),
        entry!(
            0x00d3_dd50,
            sphere_triangle_static_penetrations(Ptr, Ptr, Ptr, u32)
        ),
        entry!(
            0x00d3_e0d0,
            sphere_triangle_closest_points(Ptr, Ptr, Ptr, Ptr, u32)
        ),
        entry!(
            0x00d3_e110,
            sphere_triangle_static_closest_points(Ptr, Ptr, Ptr, u32)
        ),
        entry!(
            0x00d3_e150,
            sphere_triangle_process_collision(Ptr, Ptr, Ptr, Ptr, Ptr)
        ),
        entry!(
            0x00d3_f000,
            sphere_capsule_penetrations(Ptr, Ptr, Ptr, Ptr, u32)
        ),
        entry!(
            0x00d3_f040,
            sphere_capsule_static_penetrations(Ptr, Ptr, Ptr, u32)
        ),
        entry!(
            0x00d3_f480,
            sphere_capsule_closest_points(Ptr, Ptr, Ptr, Ptr, u32)
        ),
        entry!(
            0x00d3_f4c0,
            sphere_capsule_static_closest_points(Ptr, Ptr, Ptr, u32)
        ),
        entry!(
            0x00d3_f500,
            sphere_capsule_process_collision(Ptr, Ptr, Ptr, Ptr, Ptr)
        ),
        entry!(
            0x00d4_32f0,
            transform_static_penetrations(Ptr, Ptr, Ptr, u32)
        ),
        entry!(
            0x00d4_3330,
            transform_static_closest_points(Ptr, Ptr, Ptr, u32)
        ),
        entry!(
            0x00d4_3370,
            transform_static_linear_cast(Ptr, Ptr, Ptr, u32, u32)
        ),
        entry!(0x00d4_3460, transform_penetrations(Ptr, Ptr, Ptr, Ptr, u32)),
        entry!(
            0x00d4_34a0,
            transform_closest_points(Ptr, Ptr, Ptr, Ptr, u32)
        ),
        entry!(
            0x00d4_34e0,
            transform_process_collision(Ptr, Ptr, Ptr, Ptr, Ptr)
        ),
        entry!(
            0x00d4_3620,
            transform_linear_cast(Ptr, Ptr, Ptr, Ptr, u32, u32)
        ),
        entry!(
            0x00d4_4de0,
            multi_sphere_static_penetrations(u32, u32, u32, u32)
        ),
        entry!(
            0x00d4_4e20,
            multi_sphere_static_closest_points(u32, u32, u32, u32)
        ),
        entry!(
            0x00d4_4f50,
            multi_sphere_penetrations(Ptr, u32, u32, u32, u32)
        ),
        entry!(
            0x00d4_4f90,
            multi_sphere_closest_points(Ptr, u32, u32, u32, u32)
        ),
        entry!(
            0x00d4_6010,
            bounding_volume_static_penetrations(Ptr, Ptr, Ptr, u32)
        ),
        entry!(
            0x00d4_6050,
            bounding_volume_static_closest_points(Ptr, Ptr, Ptr, u32)
        ),
        entry!(
            0x00d4_6090,
            bounding_volume_static_linear_cast(Ptr, Ptr, Ptr, u32, u32)
        ),
        entry!(
            0x00d4_61a0,
            bounding_volume_penetrations(Ptr, Ptr, Ptr, Ptr, u32)
        ),
        entry!(
            0x00d4_61e0,
            bounding_volume_closest_points(Ptr, Ptr, Ptr, Ptr, u32)
        ),
        entry!(
            0x00d4_6220,
            bounding_volume_process_collision(Ptr, Ptr, Ptr, Ptr, Ptr)
        ),
        entry!(
            0x00d4_6340,
            bounding_volume_linear_cast(Ptr, Ptr, Ptr, Ptr, u32, u32)
        ),
    ]
}
