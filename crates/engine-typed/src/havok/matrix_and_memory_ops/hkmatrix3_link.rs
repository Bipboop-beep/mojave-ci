use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
fn store_lanes(e: &mut Engine, addr: u32, v: Lanes) {
    for (lane, value) in v.iter().enumerate() {
        e.mem.set_f32(
            addr + 4 * u32::try_from(lane).expect("index fits in a game word"),
            *value,
        );
    }
}

type Lanes = [f32; 4];

fn load_lanes(e: &Engine, addr: u32) -> Lanes {
    std::array::from_fn(|lane| {
        e.mem
            .f32(addr + 4 * u32::try_from(lane).expect("index fits in a game word"))
    })
}

// Typed from 00cd56c0
pub fn diagonalising_a_symmetric_matrix(
    e: &mut Engine,
    this: Ptr,
    eigenvectors: Ptr,
    eigenvalues: Ptr,
    max_iterations: i32,
    epsilon: f32,
) -> u32 {
    if !typed_call!(
        FAMILY,
        0x00cd_4e90,
        crate::havok::constraint_context::hkmatrix3_test_frame_bytes(e, this, epsilon)
    ) {
        return 1;
    }
    e.with_stack(0xd0, |e, frame| {
        // The exe's frame: +0x10 and +0x18 receive the indices of the largest element, +0x20 is
        // the working matrix, +0x58 the threshold as a double, +0x60 the rotation matrix,
        // +0x90 the rotation record and +0xa0 the transposed rotation matrix.
        let (cells_column, cells_row) = (frame.addr() + 0x10, frame.addr() + 0x18);
        let (work, threshold_double) = (frame.addr() + 0x20, frame.addr() + 0x58);
        let (rotation, record, transposed) = (
            frame.addr() + 0x60,
            frame.addr() + 0x90,
            frame.addr() + 0xa0,
        );
        for offset in (0..0x30).step_by(0x10) {
            let columns = load_lanes(e, this.addr() + offset);
            store_lanes(e, work + offset, columns);
        }
        for column in 0..3u32 {
            store_lanes(e, eigenvectors.addr() + 0x10 * column, [0.0; 4]);
        }
        for offset in [0, 0x14, 0x28] {
            e.mem
                .set_u32(eigenvectors.addr() + offset, 1.0f32.to_bits());
        }
        let norm = typed_call!(
            FAMILY,
            0x00cd_5340,
            crate::havok::constraint_context::hkmatrix3_query_x87_sqrt(e, this)
        );
        let threshold_bits = store_float(rounded(norm * x87_m32(epsilon.to_bits())));
        let off_diagonal = typed_call!(
            FAMILY,
            0x00cd_53a0,
            crate::havok::constraint_context::hkmatrix3_query_x87_sqrt_2(
                e,
                Ptr::new(work)
            )
        );
        let mut off = x87_load32(store_float(off_diagonal));
        let threshold = x87_load32(threshold_bits);
        e.mem.set_f64(threshold_double, threshold);
        let mut iterations = 0i32;
        let mut converged = off < threshold;
        while !converged {
            if iterations >= max_iterations {
                break;
            }
            e.mem.set_u32(cells_row, 0);
            e.mem.set_u32(cells_column, 0);
            engine_core::typed_call!(crate::havok::FAMILY, 0x00cd_5400, crate::havok::matrix_and_memory_ops::hkmatrix3_numeric::largest_element_above_the_diagonal(e,crate::word_as(work),crate::word_as(cells_column),crate::word_as(cells_row)));
            let row = e.mem.u32(cells_row);
            let column = e.mem.u32(cells_column);
            typed_call!(
                FAMILY,
                0x00cd_5270,
                crate::havok::matrix_and_memory_ops::hkmatrix3_dispatch::jacobi_rotation_of_a_nonzero_element(
                    e,
                    column,
                    row,
                    Ptr::new(work),
                    Ptr::new(record)
                )
            );
            typed_call!(
                FAMILY,
                0x00cd_54d0,
                crate::havok::matrix_and_memory_ops::hkmatrix3_dispatch::rotation_matrix_from_a_record(
                    e,
                    Ptr::new(record),
                    Ptr::new(rotation)
                )
            );
            for offset in (0..0x30).step_by(0x10) {
                let columns = load_lanes(e, rotation + offset);
                store_lanes(e, transposed + offset, columns);
            }
            typed_call!(
                FAMILY,
                0x00cd_4b60,
                crate::havok::constraint_context::hk_matrix3_transpose(
                    e,
                    Ptr::new(transposed)
                )
            );
            typed_call!(
                FAMILY,
                0x00cd_5680,
                crate::havok::constraint_context::hk_matrix3_mul(
                    e,
                    Ptr::new(work),
                    Ptr::new(rotation)
                )
            );
            typed_call!(
                FAMILY,
                0x00cd_55b0,
                crate::havok::matrix_and_memory_ops::hkmatrix3_dispatch::hk_matrix3_set_mul_ov2(
                    e,
                    Ptr::new(work),
                    Ptr::new(transposed),
                    Ptr::new(work)
                )
            );
            typed_call!(
                FAMILY,
                0x00cd_5680,
                crate::havok::constraint_context::hk_matrix3_mul(
                    e,
                    eigenvectors,
                    Ptr::new(rotation)
                )
            );
            iterations += 1;
            off = x87_load32(store_float(typed_call!(
                FAMILY,
                0x00cd_53a0,
                crate::havok::constraint_context::hkmatrix3_query_x87_sqrt_2(
                    e,
                    Ptr::new(work)
                )
            )));
            converged = off < e.mem.f64(threshold_double);
        }
        let diagonal = |e: &Engine, offset: u32| e.mem.u32(work + offset);
        let values = [diagonal(e, 0), diagonal(e, 0x14), diagonal(e, 0x28), 0];
        for (lane, bits) in values.into_iter().enumerate() {
            e.mem.set_u32(
                eigenvalues.addr() + 4 * u32::try_from(lane).expect("index fits in a game word"),
                bits,
            );
        }
        u32::from(x87_load32(threshold_bits) < off)
    })
}

fn rounded(v: f64) -> f64 {
    if crate::native::float_precision() {
        crate::native::round_to_24_bits(v)
    } else {
        v
    }
}

fn store_float(v: f64) -> u32 {
    crate::native::to_float(v).to_bits()
}
