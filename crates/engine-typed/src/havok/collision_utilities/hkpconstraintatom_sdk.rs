use super::hkpconstraintatom_contact::load_lanes;
use super::hkpconstraintatom_contact::store_lanes;
use crate::havok::box_contacts::hkpboxboxagent_collection::rounded;
use engine_core::prelude::*;

fn x87_mul_bits(first: u32, second: u32) -> u32 {
    store_float(rounded(x87_load32(first) * x87_load32(second)))
}

const SAVED_VECTORS_A: u32 = 0x0126_89a0;

const SAVED_VECTORS_B: u32 = 0x0126_89c0;

// Typed from 00d21e00
pub fn hkp_mass_changer_modifier_constraint_atom_collision_response_begin_callback(
    e: &mut Engine,
    this: Ptr,
    _unused_0: u32,
    body_a: Ptr,
    _unused_2: u32,
    body_b: Ptr,
    _unused_4: u32,
) {
    let mut factor_at = this.addr() + 0x20;
    for body in [body_a.addr(), body_b.addr()] {
        let words: [u32; 4] = std::array::from_fn(|lane| {
            e.mem
                .u32(factor_at + 4 * u32::try_from(lane).expect("index fits in a game word"))
        });
        let factor = words.map(f32::from_bits);
        let scaled = load_lanes(e, body + 0x40);
        store_lanes(
            e,
            body + 0x40,
            std::array::from_fn(|lane| scaled[lane] * factor[lane]),
        );
        let basis = body + 0x10;
        if factor[1] == factor[0] && factor[2] == factor[1] {
            e.with_stack(0x10, |e, copy| {
                for (lane, word) in words.into_iter().enumerate() {
                    e.mem.set_u32(
                        copy.addr() + 4 * u32::try_from(lane).expect("index fits in a game word"),
                        word,
                    );
                }
                engine_core::typed_call!(crate::havok::FAMILY, 0x00cd_4c70, crate::havok::matrix_and_memory_ops::hkmatrix3_sdk::columns_scaled_by_lane_zero_of_a_vector(e,crate::word_as(Ptr::<()>::new(basis)),crate::word_as(copy)));
            });
        } else {
            let matrix_source = e.mem.u32(body + 0x50);
            e.with_stack(0x60, |e, frame| {
                let first = frame.addr();
                let second = frame.addr() + 0x30;
                engine_core::typed_call!(crate::havok::FAMILY, 0x00cd_4bf0, crate::havok::matrix_and_memory_ops::hkmatrix3_vector::matrix_transpose_times_matrix(e,crate::word_as(second),crate::word_as(matrix_source),crate::word_as(basis)));
                engine_core::typed_call!(crate::havok::FAMILY, 0x00cd_55b0, crate::havok::matrix_and_memory_ops::hkmatrix3_dispatch::hk_matrix3_set_mul_ov2(e,crate::word_as(first),crate::word_as(second),crate::word_as(matrix_source)));
                for (offset, word) in [(0u32, words[0]), (0x14, words[1]), (0x28, words[2])] {
                    let diagonal = e.mem.u32(first + offset);
                    e.mem.set_u32(first + offset, x87_mul_bits(diagonal, word));
                }
                engine_core::typed_call!(
                    crate::havok::FAMILY,
                    0x00cd_5610,
                    crate::havok::entity_simulation::hk_matrix3_set_mul_inverse(
                        e,
                        crate::word_as(second),
                        crate::word_as(first),
                        crate::word_as(matrix_source)
                    )
                );
                engine_core::typed_call!(crate::havok::FAMILY, 0x00cd_55b0, crate::havok::matrix_and_memory_ops::hkmatrix3_dispatch::hk_matrix3_set_mul_ov2(e,crate::word_as(basis),crate::word_as(matrix_source),crate::word_as(second)));
            });
        }
        factor_at = this.addr() + 0x30;
    }
}

// Typed from 00d21f10
pub fn soft_contact_saves_the_vectors_and_blends_with_them(
    e: &mut Engine,
    _this: Ptr,
    _unused_0: u32,
    _unused_1: u32,
    source_a: Ptr,
    _unused_3: u32,
    source_b: Ptr,
) {
    for (to, from) in [
        (SAVED_VECTORS_A, source_a.addr()),
        (SAVED_VECTORS_A + 0x10, source_a.addr() + 0x10),
        (SAVED_VECTORS_B, source_b.addr()),
        (SAVED_VECTORS_B + 0x10, source_b.addr() + 0x10),
    ] {
        for word in 0..4 {
            let value = e.mem.u32(from + 4 * word);
            e.mem.set_u32(to + 4 * word, value);
        }
    }
}

fn store_float(v: f64) -> u32 {
    crate::native::to_float(v).to_bits()
}
