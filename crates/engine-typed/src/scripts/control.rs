//! Script commands, coordinate blocks and floating-point helpers.

use engine_core::{entry, AbiFn, Engine, Ptr};

// Typed from 005cedf0
pub fn open_race_sex_menu(e: &mut Engine) -> bool {
    const PLAYER: u32 = 0x011d_ea3c;
    if e.mem.u32(PLAYER) != 0 {
        let mode = if super::commands::echo_enabled(e) {
            0u32
        } else {
            1u32
        };
        engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0070_5870,
            crate::interface::interface_cpp::interface_create_race_sex_menu(
                e,
                crate::word_as(mode)
            )
        );
    }
    true
}

// Typed from 005d9ff0
pub fn delete_coordinate_blocks(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const FREE_STORAGE: u32 = 1;
    const ARRAY: u32 = 2;
    const COUNT_BYTES: u32 = 4;
    const BLOCK_SIZE: u32 = 0x20;
    const COORD_BLOCK_DESTRUCT: u32 = 0x0044_9680;
    if (flags & ARRAY) != 0 {
        let count = e.mem.u32(this.addr() - COUNT_BYTES);
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00ec_5fce,
            crate::crt::runtime::eh_vector_destructor_iterator(
                e,
                crate::word_as(this),
                crate::word_as(BLOCK_SIZE),
                crate::word_as(count),
                crate::word_as(COORD_BLOCK_DESTRUCT)
            )
        );
        if (flags & FREE_STORAGE) != 0 {
            engine_core::typed_call!(
                crate::draw_f::FAMILY,
                0x0040_1030,
                crate::draw_f::memory::operator_delete(
                    e,
                    crate::word_as(this.addr() - COUNT_BYTES)
                )
            );
        }
        Ptr::<()>::new(this.addr() - COUNT_BYTES)
    } else {
        engine_core::typed_call!(
            crate::facegen::FAMILY,
            0x0044_9680,
            crate::facegen::matrix::matrix_drop(e, crate::word_as(this))
        );
        if (flags & FREE_STORAGE) != 0 {
            engine_core::typed_call!(
                crate::draw_f::FAMILY,
                0x0040_1030,
                crate::draw_f::memory::operator_delete(e, crate::word_as(this))
            );
        }
        this
    }
}

// Typed from 005dbf70
pub fn interpolate_vectors(e: &mut Engine, output: Ptr, a: Ptr, b: Ptr, weight: Ptr) {
    const FRAME_BYTES: u32 = LANES * LANE_BYTES;
    const LANES: u32 = 4;
    const VECTOR_ONES: u32 = 0x010e_c7f0;
    const LANE_BYTES: u32 = 4;
    e.with_stack(FRAME_BYTES, |e, t| {
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_1240,
            crate::cell_refs::reference_lifecycle::splat_first_lane(
                e,
                crate::word_as(weight),
                crate::word_as(t)
            )
        )
        .cast::<()>();
        for lane in 0..LANES {
            let ones = e.mem.f32(VECTOR_ONES + LANE_BYTES * lane);
            let t_lane = e.mem.f32(t.addr() + LANE_BYTES * lane);
            let b_lane = e.mem.f32(b.addr() + LANE_BYTES * lane);
            let a_lane = e.mem.f32(a.addr() + LANE_BYTES * lane);
            let scaled_b = t_lane * b_lane;
            let scaled_a = (ones - t_lane) * a_lane;
            e.mem
                .set_f32(output.addr() + LANE_BYTES * lane, scaled_a + scaled_b);
        }
    });
}

// Typed from 005dc460
pub fn log_f32(e: &mut Engine, x: f32) -> f32 {
    let wide = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_a920,
        crate::crt::math_a::log(e, f64::from(x))
    );
    crate::native::to_float(wide)
}

pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x005c_edf0, open_race_sex_menu() -> bool),
        entry!(0x005d_9ff0, delete_coordinate_blocks(Ptr, u32) -> Ptr),
        entry!(0x005d_bf70, interpolate_vectors(Ptr, Ptr, Ptr, Ptr)),
        entry!(0x005d_c460, log_f32(f32) -> f32),
    ]
}
