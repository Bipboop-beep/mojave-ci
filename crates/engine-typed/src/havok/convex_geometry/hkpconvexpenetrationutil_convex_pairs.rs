use crate::havok::box_contacts::hkpboxboxagent_collection::rounded;
use crate::havok::constraint_tools::hkpconstraintutils_dispatch::store_lanes;
use crate::havok::data_objects::lanes_op;
use crate::havok::data_objects::load_lanes;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
type Lanes = [u32; 4];

const MULTI_RADIUS: u32 = 0x0101_41cc;

const MULTI_RADIUS_SQUARED: u32 = 0x010d_bb58;

const RECORD_SIZE: u32 = 0x3000;

const SIGN_MASK: u32 = 0x010c_44d0;

fn add_lanes(a: f32, b: f32) -> f32 {
    a + b
}

fn broadcast(lanes: Lanes, lane: usize) -> Lanes {
    [lanes[lane]; 4]
}

fn mul(a: f32, b: f32) -> f32 {
    a * b
}

// Typed from 00dfaba0
pub fn hk_calc_multi_penetration_depth(
    e: &mut Engine,
    matrix: Ptr,
    reference: Ptr,
    shapes: Ptr,
    count: i32,
    transform: Ptr,
    outputs: Ptr,
) -> u32 {
    e.with_stack(0xa0, |e, frame| {
        let frame = frame.addr();
        let (matrix, reference, shapes, transform, outputs) = (
            matrix.addr(),
            reference.addr(),
            shapes.addr(),
            transform.addr(),
            outputs.addr(),
        );
        let mut count = count;
        let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        let base = e.mem.u32(router);
        let area = (count.wrapping_mul(RECORD_SIZE as i32).wrapping_add(0x7f) as u32) & 0xffff_ff80;
        e.mem.set_u32(router, area.wrapping_add(base));
        let restore = |e: &mut Engine| {
            let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
            e.mem.set_u32(router, base);
        };
        if count > 0 {
            let radius = engine_core::x87::x87_quiet_bits(e.mem.u32(MULTI_RADIUS));
            let radius_squared = engine_core::x87::x87_quiet_bits(e.mem.u32(MULTI_RADIUS_SQUARED));
            let output_offset = outputs.wrapping_sub(shapes);
            let mut record = base;
            let mut shape_cursor = shapes;
            let mut index = 0;
            loop {
                let shape = e.mem.u32(shape_cursor);
                e.mem.set_u32(record + 0x130, shape);
                let output = e.mem.u32(shape_cursor.wrapping_add(output_offset));
                e.mem.set_u32(record + 0x134, output);
                for row in 0..4 {
                    let lanes = load_lanes(e, transform + 0x10 * row);
                    store_lanes(e, record + 0x10 * row, lanes);
                }
                e.mem.set_u32(record + 0x50, radius_squared);
                e.mem.set_u32(record + 0x58, shape);
                e.mem.set_u32(record + 0x54, reference);
                e.mem.set_u32(record + 0x60, record + 0x70);
                e.mem.set_u32(record + 0x5c, 0);
                e.mem.set_u32(record + 0x6c, 0);
                e.mem.set_u32(record + 0x64, record + 0xb0);
                e.mem.set_u32(record + 0x68, record + 0xf0);
                store_lanes(e, record + 0x40, [radius; 4]);
                let settled = engine_core::typed_call!(crate::havok::FAMILY, 0x00df_9fe0, crate::havok::sweep_record_helpers::support_102_more_than_four_points_end_the_round_with_status_three_link::more_than_four_points_end_the_round_with_status_three(e,crate::word_as(Ptr::<()>::new(record)),crate::word_as(Ptr::<()>::new(frame + 0x70)),crate::word_as(Ptr::<()>::new(frame + 0x28))))
                    .bool();
                if settled {
                    count -= 1;
                } else {
                    engine_core::typed_call!(crate::havok::FAMILY, 0x00df_af80, crate::havok::sweep_record_helpers::support_102_fill_copies_the_columns_to_their_slots_object::fill_copies_the_columns_to_their_slots(e,crate::word_as(Ptr::<()>::new(record + 0x140)),crate::word_as(Ptr::<()>::new(record + 0x70)),crate::word_as(Ptr::<()>::new(record + 0xb0)),crate::word_as(Ptr::<()>::new(record + 0xf0))));
                    record += RECORD_SIZE;
                }
                index += 1;
                shape_cursor = shape_cursor.wrapping_add(4);
                if index >= count {
                    break;
                }
            }
        }
        if count > 2 {
            count = 2;
        } else if count < 2 {
            restore(e);
            return 1;
        }
        e.mem.set_u32(frame + 0x28, 0);
        e.mem.set_u32(frame + 0x2c, 0);
        loop {
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00e2_d6c0,
                crate::havok::mesh_support::face_pair::closest_pair(
                    e,
                    crate::word_as(base + 0x140),
                    crate::word_as(base + 0x140 + RECORD_SIZE),
                    crate::word_as(frame + 0x40),
                    crate::word_as(base + 0x2ff0),
                    crate::word_as(base + 0x2ff0 + RECORD_SIZE)
                )
            );
            let mut undecided = false;
            let mut outcome = frame + 0x28;
            let mut header_count = base + 0x148;
            for _ in 0..count {
                let vertices = e.mem.i32(header_count);
                if e.mem.i32(outcome) != 2 && vertices >= 0x37 {
                    let state = header_count - 0x148;
                    let header = header_count - 8;
                    let vertex = header + 0x20 + ((vertices as u32) << 6);
                    e.mem.set_i32(header_count, vertices.wrapping_add(1));
                    e.mem.set_u32(vertex + 0x30, 0);
                    let direction = e.mem.u32(header_count + 0x2ea8);
                    engine_core::typed_call!(crate::havok::FAMILY, 0x00df_9b50, crate::havok::sweep_record_helpers::support_102_the_support_point_of_the_difference_uses_both_shapes_vector::the_support_point_of_the_difference_uses_both_shapes(e,crate::word_as(Ptr::<()>::new(state)),crate::word_as(Ptr::<()>::new(direction)),crate::word_as(Ptr::<()>::new(vertex))));
                    let direction = e.mem.u32(header_count + 0x2ea8);
                    let decided = typed_call!(
                        FAMILY,
                        0x00df_9c90,
                        crate::havok::geometry_vectors::update_subtract_wrapper(
                            e,
                            Ptr::new(state),
                            Ptr::new(header),
                            Ptr::new(direction),
                            Ptr::new(vertex),
                            Ptr::new(outcome)
                        )
                    );
                    if decided == 1 {
                        if e.mem.i32(outcome) == 3 {
                            restore(e);
                            return 1;
                        }
                    } else {
                        undecided = true;
                    }
                }
                outcome += 4;
                header_count += RECORD_SIZE;
            }
            if !undecided {
                break;
            }
        }
        // The pair search's result vector, negated, rotated into every result record.
        let depth = engine_core::x87::x87_quiet_bits(e.mem.u32(frame + 0x4c)) ^ 0x8000_0000;
        let mask = load_lanes(e, SIGN_MASK);
        let found = load_lanes(e, frame + 0x40);
        let vector: Lanes = std::array::from_fn(|lane| found[lane] ^ mask[lane]);
        let reference_float = engine_core::x87::x87_quiet_bits(e.mem.u32(reference + 0x10));
        if count <= 0 {
            restore(e);
            return 0;
        }
        let offset = rounded(x87_load32(depth) - x87_load32(reference_float));
        e.mem.set_f64(frame + 0x28, offset);
        let mut state_cursor = base + 0x134;
        for _ in 0..count {
            let state = state_cursor - 0x134;
            let direction = e.mem.u32(state_cursor + 0x2ebc);
            engine_core::typed_call!(crate::havok::FAMILY, 0x00df_9d90, crate::havok::sweep_record_helpers::support_102_the_completion_adds_one_and_releases_the_semaphore_group_257_sdk::the_closest_face_is_found_without_walking(e,crate::word_as(Ptr::<()>::new(state)),crate::word_as(Ptr::<()>::new(state_cursor + 0xc)),crate::word_as(Ptr::<()>::new(direction)),crate::word_as(Ptr::<()>::new(frame + 0x70))));
            let rows = [0, 0x10, 0x20, 0x30].map(|row| load_lanes(e, matrix + row));
            let output = e.mem.u32(state_cursor);
            let turned = lanes_op(
                lanes_op(
                    lanes_op(broadcast(vector, 1), rows[1], mul),
                    lanes_op(rows[0], broadcast(vector, 0), mul),
                    add_lanes,
                ),
                lanes_op(broadcast(vector, 2), rows[2], mul),
                add_lanes,
            );
            store_lanes(e, output + 0x10, turned);
            let contact = load_lanes(e, frame + 0x80);
            let shape = e.mem.u32(state_cursor - 4);
            let shape_float = engine_core::x87::x87_quiet_bits(e.mem.u32(shape + 0x10));
            let lowered = rounded(e.mem.f64(frame + 0x28) - x87_load32(shape_float));
            let sideways = lanes_op(
                lanes_op(broadcast(contact, 1), rows[1], mul),
                lanes_op(broadcast(contact, 0), rows[0], mul),
                add_lanes,
            );
            let forward = lanes_op(
                lanes_op(broadcast(contact, 2), rows[2], mul),
                rows[3],
                add_lanes,
            );
            let point = lanes_op(sideways, forward, add_lanes);
            store_lanes(e, output, point);
            let output = e.mem.u32(state_cursor);
            e.mem
                .set_u32(output + 0x1c, crate::native::to_float(lowered).to_bits());
            state_cursor += RECORD_SIZE;
        }
        restore(e);
        0
    })
}
