//! BSShader: tree pass.
use super::FAMILY;
use engine_core::prelude::*;

const LAST_RENDER_PASS_STATE: u32 = 0x38;

const RENDER_PASS_LIST: u32 = 0x3c;

const FADE_START_011F9470: u32 = 0x011f_9470;

const FADE_END_011F9474: u32 = 0x011f_9474;

const FADE_LIMIT_011F9478: u32 = 0x011f_9478;

const CAMERA_011F91C8: u32 = 0x011f_91c8;

const DEFAULT_BOUND_011F4288: u32 = 0x011f_4288;

// Typed from 00bb41e0
pub fn update(
    e: &mut Engine,
    this: Ptr,
    geometry: u32,
    key: u32,
    _unused_2: u32,
    high: u32,
    _unused_4: u32,
    _unused_5: u32,
) -> u32 {
    let base = this.addr();
    if high == 7 {
        return 0;
    }
    let camera = e.global::<u32>(CAMERA_011F91C8);
    let old = x87_load32(x87_quiet_bits(e.mem.u32(base + 0x34)));
    let eye = [
        e.mem.u32(camera + 0x1f0),
        e.mem.u32(camera + 0x1f4),
        e.mem.u32(camera + 0x1f8),
    ];
    let mut keep = true;
    let mut bound = e.mem.u32(geometry + 0x20);
    if bound == 0 {
        bound = DEFAULT_BOUND_011F4288;
    }
    let centre = [e.mem.u32(bound), e.mem.u32(bound + 4), e.mem.u32(bound + 8)];
    let radius = e.mem.u32(bound + 0xc);
    let delta: Vec<f64> = (0..3)
        .map(|i| x87_load32(x87_store32(x87_sub(x87_load32(centre[i]), x87_m32(eye[i])))))
        .collect();
    let squares = x87_add(x87_mul(delta[1], delta[1]), x87_mul(delta[0], delta[0]));
    let total = x87_store32(x87_add(squares, x87_mul(delta[2], delta[2])));
    let root = typed_call!(
        crate::crt::FAMILY,
        0x00ec_6040,
        crate::crt::math::ci_sqrt(e, x87_load32(total))
    );
    let length = x87_load32(x87_store32(root));
    let distance_bits = x87_store32(x87_sub(length, x87_m32(radius)));
    let distance = x87_load32(distance_bits);
    e.mem.set_u32(base + 0x34, distance_bits);
    let limit = x87_load32(x87_quiet_bits(e.global::<u32>(FADE_LIMIT_011F9478)));

    if old != distance {
        let crossed = if limit > distance {
            limit <= old
        } else if limit <= distance {
            limit > old
        } else {
            false
        };
        if crossed {
            e.mem.set_u32(base + LAST_RENDER_PASS_STATE, 0);
        }
    }
    if geometry.wrapping_add(0x9c) != 0 {
        let property = e.mem.u32(geometry + 0xa4);
        let mut alpha = 1.0f32.to_bits();
        if property != 0 {
            alpha = x87_quiet_bits(e.mem.u32(property + 0x3c));
            let start = x87_load32(x87_quiet_bits(e.global::<u32>(FADE_START_011F9470)));
            let end = x87_load32(x87_quiet_bits(e.global::<u32>(FADE_END_011F9474)));
            if start != 0.0 && start <= distance {
                keep = false;
            } else if end != 0.0 && limit != 0.0 && end <= distance && distance < limit {
                let value = f64::from(typed_call!(
                    crate::scene::FAMILY,
                    0x004b_3ab0,
                    crate::scene::maths::lerp(
                        e,
                        crate::word_as(0.0f32.to_bits()),
                        crate::word_as(1.0f32.to_bits()),
                        crate::word_as(x87_store32(limit)),
                        crate::word_as(x87_store32(end)),
                        crate::word_as(distance_bits)
                    )
                ));
                alpha = x87_store32(value);
            }
        }
        typed_call!(
            FAMILY,
            0x00ba_8ab0,
            crate::shader::accumulator::set_alpha(e, crate::word_as(base), crate::word_as(alpha))
        );
    }
    if e.mem.u32(base + LAST_RENDER_PASS_STATE) != key {
        typed_call!(
            FAMILY,
            0x00ba_95e0,
            crate::shader::accumulator::check_create_pass_array(
                e,
                crate::word_as(base),
                crate::word_as(1u32)
            )
        );
        let array = e.mem.u32(base + RENDER_PASS_LIST);
        e.mem.set_u32(array + 0x10, 0);
        if !keep {
            return 0;
        }
        let pass = if e.mem.u32(geometry + 0xbc) == 0 {
            0x24cu32
        } else {
            0x24d
        };
        let array = e.mem.u32(base + RENDER_PASS_LIST);
        typed_call!(
            FAMILY,
            0x00ba_9ee0,
            crate::shader::pass_list::add(
                e,
                crate::word_as(array),
                crate::word_as(geometry),
                crate::word_as(pass),
                1,
                0,
                0,
                0,
                0,
                0
            )
        );
        e.mem
            .set_u32(base + LAST_RENDER_PASS_STATE, (high << 8) | key);
    }
    e.mem.u32(base + RENDER_PASS_LIST)
}
