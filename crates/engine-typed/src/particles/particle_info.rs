//! `NiParticleInfo` stream load and equality checks (`00c31e90`, `00c31f10`).

use super::shared::{copy_global_point3, stream_read};
use engine_core::ptr::Ptr;
use engine_core::x87::x87_load32;
use engine_core::{typed_call, Engine};

/// `NiParticleInfo` field offsets (`m_kVelocity` at +0x00) and `NiPoint3::ZERO`.
const POINT_ZERO: u32 = 0x011f_426c;
const AGE: u32 = 0x0c;
const LIFE_SPAN: u32 = 0x10;
const LAST_UPDATE: u32 = 0x14;
const GENERATION: u32 = 0x18;
const CODE: u32 = 0x1a;

/// `NiStream` file version (+0xd8); streams before `0a030005` hold a discarded point.
const STREAM_VERSION: u32 = 0xd8;
const EXTRA_POINT_VERSION: u32 = 0x0a03_0005;

// Typed from 00c31e50
pub fn construct(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    copy_global_point3(e, base, POINT_ZERO);
    let zero = 0.0f32.to_bits();
    e.mem.set_u32(base.wrapping_add(AGE), zero);
    e.mem.set_u32(base.wrapping_add(LIFE_SPAN), zero);
    e.mem.set_u32(base.wrapping_add(LAST_UPDATE), zero);
    e.mem.set_u16(base.wrapping_add(GENERATION), 0);
    e.mem.set_u16(base.wrapping_add(CODE), 0);
    this
}

// Typed from 00c31e90
pub fn is_equal(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    let (mine, theirs) = (this.addr(), other.addr());
    for offset in [0u32, 4, 8, AGE, LIFE_SPAN, LAST_UPDATE] {
        let left = x87_load32(e.mem.u32(mine.wrapping_add(offset)));
        let right = x87_load32(e.mem.u32(theirs.wrapping_add(offset)));
        if right != left {
            return false;
        }
    }
    e.mem.u16(mine.wrapping_add(GENERATION)) == e.mem.u16(theirs.wrapping_add(GENERATION))
        && e.mem.u16(mine.wrapping_add(CODE)) == e.mem.u16(theirs.wrapping_add(CODE))
}

// Typed from 00c31f10
pub fn load_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    let (base, stream_addr) = (this.addr(), stream.addr());
    typed_call!(
        crate::nimain::FAMILY,
        0x00a5_9be0,
        crate::nimain::color::color_load_binary(e, this, stream)
    );
    e.with_stack(0x10, |e, frame| {
        let (point, argument) = (frame.addr(), frame.addr() + 0x0c);
        e.mem.set_u32(argument, stream_addr);
        if e.mem.u32(stream_addr.wrapping_add(STREAM_VERSION)) < EXTRA_POINT_VERSION {
            typed_call!(
                crate::nimain::FAMILY,
                0x00a5_9be0,
                crate::nimain::color::color_load_binary(e, Ptr::new(point), stream)
            );
        }
        for (offset, count) in [
            (AGE, 4u32),
            (LIFE_SPAN, 4),
            (LAST_UPDATE, 4),
            (GENERATION, 2),
            (CODE, 2),
        ] {
            stream_read(
                e,
                stream_addr,
                base.wrapping_add(offset),
                count,
                count,
                argument,
            );
        }
    });
}
