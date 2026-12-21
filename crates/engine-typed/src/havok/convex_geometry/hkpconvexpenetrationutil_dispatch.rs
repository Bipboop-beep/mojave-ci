use super::PenetrationState;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const ATTEMPT_LIMIT: i32 = 0x14;

const PERTURBATION_OFFSET: u32 = 0x0103_2980;

const PERTURBATION_SCALE: u32 = 0x010d_bb40;

const VERTEX_LIMIT: i32 = 0x37;

fn vertex_at(frame: u32, index: i32) -> u32 {
    frame + 0x40 + 0x40 * index as u32
}

// Typed from 00dfa940
pub fn a_decided_step_other_than_three_is_the_answer(
    e: &mut Engine,
    this: Ptr<PenetrationState>,
    shapes: u32,
) -> i32 {
    e.with_stack(0x2ec4, |e, frame| {
        let frame = frame.addr();
        let outcome = frame + 0xc;
        let simplex = frame + 0x20;
        let vertex_count = frame + 0x28;
        loop {
            e.mem.set_i32(outcome, 0);
            let decided = engine_core::typed_call!(crate::havok::FAMILY, 0x00df_9fe0, crate::havok::sweep_record_helpers::support_102_more_than_four_points_end_the_round_with_status_three_link::more_than_four_points_end_the_round_with_status_three(e,crate::word_as(this),crate::word_as(shapes),crate::word_as(outcome)); registers this, shapes, outcome).u32();
            if decided == 1 {
                let result = e.mem.i32(outcome);
                if result != 3 {
                    return result;
                }
            } else {
                let first = e.get(this, PenetrationState::m_field60);
                let second = e.get(this, PenetrationState::m_field64);
                let third = e.get(this, PenetrationState::m_field68);
                engine_core::typed_call!(crate::havok::FAMILY, 0x00df_af80, crate::havok::sweep_record_helpers::support_102_fill_copies_the_columns_to_their_slots_object::fill_copies_the_columns_to_their_slots(e,crate::word_as(Ptr::<()>::new(simplex)),crate::word_as(Ptr::<()>::new(first)),crate::word_as(Ptr::<()>::new(second)),crate::word_as(Ptr::<()>::new(third))));
                let direction = loop {
                    let direction = typed_call!(
                        FAMILY,
                        0x00df_b0b0,
                        crate::havok::allocator_tables::get_offset_3(e, Ptr::new(simplex))
                    )
                    .addr();
                    let index = e.mem.i32(vertex_count);
                    let vertex = vertex_at(frame, index);
                    e.mem.set_i32(vertex_count, index.wrapping_add(1));
                    e.mem.set_u32(vertex + 0x30, 0);
                    engine_core::typed_call!(crate::havok::FAMILY, 0x00df_9b50, crate::havok::sweep_record_helpers::support_102_the_support_point_of_the_difference_uses_both_shapes_vector::the_support_point_of_the_difference_uses_both_shapes(e,crate::word_as(this.cast::<()>()),crate::word_as(Ptr::<()>::new(direction)),crate::word_as(Ptr::<()>::new(vertex))));
                    let decided = typed_call!(
                        FAMILY,
                        0x00df_9c90,
                        crate::havok::geometry_vectors::update_subtract_wrapper(
                            e,
                            this.cast(),
                            Ptr::new(simplex),
                            Ptr::new(direction),
                            Ptr::new(vertex),
                            Ptr::new(outcome)
                        )
                    );
                    if decided == 1 {
                        break direction;
                    }
                    if e.mem.i32(vertex_count) >= VERTEX_LIMIT {
                        engine_core::typed_call!(crate::havok::FAMILY, 0x00df_9d90, crate::havok::sweep_record_helpers::support_102_the_completion_adds_one_and_releases_the_semaphore_group_257_sdk::the_closest_face_is_found_without_walking(e,crate::word_as(this.cast::<()>()),crate::word_as(Ptr::<()>::new(simplex)),crate::word_as(Ptr::<()>::new(direction)),crate::word_as(Ptr::<()>::new(shapes))));
                        return 2;
                    }
                };
                let result = e.mem.i32(outcome);
                if result != 3 {
                    engine_core::typed_call!(crate::havok::FAMILY, 0x00df_9d90, crate::havok::sweep_record_helpers::support_102_the_completion_adds_one_and_releases_the_semaphore_group_257_sdk::the_closest_face_is_found_without_walking(e,crate::word_as(this.cast::<()>()),crate::word_as(Ptr::<()>::new(simplex)),crate::word_as(Ptr::<()>::new(direction)),crate::word_as(Ptr::<()>::new(shapes))));
                    return result;
                }
            }
            // Outcome 3: try again, perturbed, up to the limit.
            let attempts = e.get(this, PenetrationState::m_attempts).wrapping_add(1);
            e.set(this, PenetrationState::m_attempts, attempts);
            if attempts == 1 {
                e.set(this, PenetrationState::m_firstAttempt, 1);
                continue;
            }
            if attempts >= ATTEMPT_LIMIT {
                return 3;
            }
            e.set(this, PenetrationState::m_firstAttempt, 0);
            // 00dfaa55: `00df9ae0` takes its seed in EAX, here the attempt count (loaded at
            // 00dfaa3a).
            let random = x87_load32(
                typed_call!(
                    FAMILY,
                    0x00df_9ae0,
                    crate::havok::allocator_tables::get_f32(e, attempts as u32)
                )
                .to_bits(),
            );
            let offset = f64::from_bits(e.global::<u64>(PERTURBATION_OFFSET));
            let scale = f64::from_bits(e.global::<u64>(PERTURBATION_SCALE));
            let step = x87_quiet_bits(x87_store32(x87_mul(x87_sub(random, offset), scale)));
            let scratch = frame + 0x10;
            for lane in 0..3 {
                e.mem.set_u32(scratch + 4 * lane, step);
            }
            for lane in 0..4 {
                let at = this.addr() + 0x30 + 4 * lane;
                let sum = e.mem.f32(at) + e.mem.f32(scratch + 4 * lane);
                e.mem.set_f32(scratch + 4 * lane, sum);
                e.mem.set_f32(at, sum);
            }
        }
    })
}

// Typed from 00dfb1e0
#[allow(clippy::too_many_arguments)]
pub fn state_is_built_from_the_arguments(
    e: &mut Engine,
    this: Ptr<PenetrationState>,
    field_54: u32,
    field_58: u32,
    transform: Ptr,
    radius: f32,
    field_60: u32,
    field_64: u32,
    field_68: u32,
    field_6c: u32,
) {
    let matrix = e.mem.bytes(transform.addr(), 0x40);
    e.mem.write(this.addr(), &matrix);
    let quiet = x87_load32(radius.to_bits());
    e.set(
        this,
        PenetrationState::m_radiusSquared,
        f32::from_bits(x87_store32(x87_mul(quiet, quiet))),
    );
    e.set(this, PenetrationState::m_field54, field_54);
    e.set(this, PenetrationState::m_field58, field_58);
    for lane in 0..4 {
        e.mem
            .set_u32(this.addr() + 0x40 + 4 * lane, radius.to_bits());
    }
    e.set(this, PenetrationState::m_attempts, 0);
    e.set(this, PenetrationState::m_field60, field_60);
    e.set(this, PenetrationState::m_field64, field_64);
    e.set(this, PenetrationState::m_field68, field_68);
    e.set(this, PenetrationState::m_firstAttempt, field_6c);
}
