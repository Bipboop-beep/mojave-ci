use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const ALIGNMENTS: u32 = 0x010e_b3b8;

const DECODERS: u32 = 0x011b_e4b8;

const ELEMENT_SIZES: u32 = 0x010e_b3d0;

fn table_word(e: &Engine, table: u32, index: u32) -> u32 {
    e.mem.u32(table.wrapping_add(index.wrapping_mul(4)))
}

const DEGREE_FUNCTIONS: u32 = 0x011b_e4d0;

fn copy_vector(e: &mut Engine, from: u32, to: u32) {
    let bits = load_bits(e, from);
    store_bits(e, to, bits);
}

const IDENTITY_QUATERNION: u32 = 0x010c_71b0;

// Typed from 00e33960
#[allow(clippy::too_many_arguments)] // Preserve the upstream calling convention.
pub fn reads_an_animated_curve_a_static_element_or_the_identity(
    e: &mut Engine,
    cursor: u32,
    key: u32,
    scale: f32,
    time: f32,
    mask: u8,
    kind: u32,
    out: u32,
) {
    if mask & 0xf0 != 0 {
        // Locals: the degree, the count, the knots (24 bytes) and the points (64 bytes).
        e.with_stack(0x60, |e, frame| {
            let frame = frame.addr();
            let (degree_at, count_at, knots_at, points_at) =
                (frame, frame + 4, frame + 8, frame + 0x20);
            let span = typed_call!(
                FAMILY,
                0x00e3_2f10,
                crate::havok::allocator_tables::hkasplinecompressedanimation_update_knot_search(
                    e,
                    cursor,
                    count_at,
                    degree_at,
                    key,
                    x87_quiet(scale),
                    knots_at
                )
            );
            let degree = e.mem.u32(degree_at);
            let count = e.mem.u32(count_at);
            typed_call!(
                FAMILY,
                0x00e3_3030,
                crate::havok::animation_tracks::decode_control_points(
                    e,
                    cursor,
                    kind,
                    count,
                    degree as i32,
                    span,
                    points_at
                )
            );
            let function = table_word(e, DEGREE_FUNCTIONS, degree);
            e.call(
                function,
                &args![x87_quiet(time), degree, knots_at, points_at, out],
            );
        });
    } else if mask & 0xf != 0 {
        let alignment = table_word(e, ALIGNMENTS, kind);
        let at = e.mem.u32(cursor);
        let aligned = at.wrapping_add(alignment).wrapping_sub(1) & !alignment.wrapping_sub(1);
        e.mem.set_u32(cursor, aligned);
        let decoder = table_word(e, DECODERS, kind);
        e.call(decoder, &args![aligned, out]);
        let size = table_word(e, ELEMENT_SIZES, kind);
        let at = e.mem.u32(cursor);
        e.mem.set_u32(cursor, at.wrapping_add(size));
    } else {
        copy_vector(e, IDENTITY_QUATERNION, out);
    }
}

fn load_bits(e: &Engine, addr: u32) -> [u32; 4] {
    std::array::from_fn(|lane| {
        e.mem
            .u32(addr + 4 * u32::try_from(lane).expect("four lanes"))
    })
}

fn store_bits(e: &mut Engine, addr: u32, v: [u32; 4]) {
    for (lane, value) in v.into_iter().enumerate() {
        e.mem
            .set_u32(addr + 4 * u32::try_from(lane).expect("four lanes"), value);
    }
}
