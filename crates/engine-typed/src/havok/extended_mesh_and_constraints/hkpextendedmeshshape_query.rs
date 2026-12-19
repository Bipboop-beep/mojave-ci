use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const IDENTITY_TRANSFORM: u32 = 0x0126_8370;

const TOLERANCE: u32 = 0x0101_7d00;

fn append_child_shapes(e: &mut Engine, this: u32, shapes: u32, count: i32) {
    let array = this + 0x14;
    let allocator = router_allocator(e);
    let old_size = e.mem.i32(array + 4);
    reserve_for(e, allocator, array, old_size.wrapping_add(count), 4);
    let mut slot = e
        .mem
        .u32(array)
        .wrapping_add(e.mem.u32(array + 4).wrapping_mul(4));
    for _ in 0..count.max(0) {
        if slot != 0 {
            e.mem.set_u32(slot, 0);
        }
        slot = slot.wrapping_add(4);
    }
    let size = e.mem.i32(array + 4);
    e.mem.set_i32(array + 4, size.wrapping_add(count));
    let mut slot = e
        .mem
        .u32(array)
        .wrapping_add((old_size as u32).wrapping_mul(4));
    for index in 0..count.max(0) as u32 {
        let shape = e.mem.u32(shapes + 4 * index);
        if shape != 0 {
            e.call(REFERENCED_OBJECT_ADD, &args![shape]);
        }
        let old = e.mem.u32(slot);
        if old != 0 {
            e.call(REFERENCED_OBJECT_RELEASE, &args![old]);
        }
        e.mem.set_u32(slot, shape);
        slot = slot.wrapping_add(4);
    }
}

fn init_shapes_subpart(e: &mut Engine, this: u32) {
    e.mem.set_u8(this, 1);
    e.mem.set_u8(this + 1, 1);
    e.mem.set_u16(this + 8, 0);
    e.mem.set_u32(this + 0xc, 0);
    e.mem.set_u32(this + 4, 0);
    e.mem.set_u32(this + 0x10, 0);
    e.mem.set_u16(this + 2, 0);
    e.mem.set_u16(this + 0xa, 1);
    e.mem.set_u32(this + 0x14, 0);
    e.mem.set_u32(this + 0x18, 0);
    e.mem.set_u32(this + 0x1c, 0x8000_0000);
}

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

const REFERENCED_OBJECT_ADD: u32 = 0x00c9_0510;

const REFERENCED_OBJECT_RELEASE: u32 = 0x00c9_05b0;

const ZERO_TRANSLATION: u32 = 0x0126_7e30;

fn reserve_for(e: &mut Engine, allocator: u32, array: u32, wanted: i32, element_size: u32) {
    let capacity = (e.mem.u32(array + 8) & 0x3fff_ffff) as i32;
    if capacity < wanted {
        let doubled = capacity.wrapping_mul(2);
        let grown = if wanted < doubled { doubled } else { wanted };
        typed_call!(
            FAMILY,
            0x00c9_08c0,
            crate::havok::world::reserve(
                e,
                Ptr::new(allocator),
                Ptr::new(array),
                grown,
                element_size as i32
            )
        );
    }
}

fn router_allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x10)
}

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
