use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const IDENTITY_TRANSFORM: u32 = 0x0126_8370;

const TOLERANCE: u32 = 0x0101_7d00;

use crate::havok::mesh_geometry::append_child_shapes;

use crate::havok::mesh_geometry::init_shapes_subpart;

fn translation_differs(e: &Engine, vector: u32) -> bool {
    let tolerance = e.mem.f32(TOLERANCE);
    (0..3).any(|lane| {
        let difference = e.mem.f32(vector + 4 * lane) - e.mem.f32(ZERO_TRANSLATION + 4 * lane);
        let magnitude = f32::from_bits(difference.to_bits() & e.mem.u32(ABS_MASK + 4 * lane));
        !matches!(
            magnitude.partial_cmp(&tolerance),
            Some(std::cmp::Ordering::Less | std::cmp::Ordering::Equal)
        )
    })
}

const ABS_MASK: u32 = 0x0101_7d10;

const ZERO_TRANSLATION: u32 = 0x0126_7e30;

// Typed from 00d56660
pub fn shapes_subpart_construct(
    e: &mut Engine,
    this: Ptr,
    shapes: u32,
    count: i32,
    transform: u32,
) -> Ptr {
    let me = this.addr();
    init_shapes_subpart(e, me);
    typed_call!(
        FAMILY,
        0x00cb_26e0,
        crate::havok::operations::hk_quaternion_set(e, Ptr::new(me + 0x20), Ptr::new(transform))
    );
    for lane in 0..4 {
        let word = e.mem.u32(transform + 0x30 + 4 * lane);
        e.mem.set_u32(me + 0x30 + 4 * lane, word);
    }
    append_child_shapes(e, me, shapes, count);
    let differs = u32::from(translation_differs(e, me + 0x30));
    let tolerance = x87_quiet_bits(e.mem.u32(TOLERANCE));
    let rotation_is_identity = e.with_stack(4, |e, result| {
        let answered = typed_call!(
            FAMILY,
            0x00cd_4e00,
            crate::havok::maths::matrix_approximately_equal(
                e,
                Ptr::new(transform),
                result,
                Ptr::new(IDENTITY_TRANSFORM),
                f32::from_bits(tolerance)
            )
        )
        .addr();
        e.mem.u8(answered) != 0
    });
    let rotated = if rotation_is_identity { 0 } else { 2 };
    e.mem.set_u32(me + 0x3c, differs | rotated | 0x3f00_0000);
    this
}
