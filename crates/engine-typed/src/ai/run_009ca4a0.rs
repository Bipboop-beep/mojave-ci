//! `fallout/ai/run_009ca4a0`: the 0x28-byte VATS command (the Xbox PDB's `VATS_COMMAND`): its
//! constructor (`009ca4a0`), its field initializer (`009ca500`) and its destructor (`009ca4c0`).
//!
//! **Native.** The constructor runs the field initializer as this family's typed call; the
//! hit data's allocation, its constructor and the free are other addresses' calls.
//!
//! **Threads and floats.** The floats are stored zero word by word (no x87 step); main and the
//! AI threads run it alike.

use super::FAMILY;
use engine_core::ptr::Ptr;
use engine_core::{typed_call, Engine};

/// `HitData::HitData` (`009b4d90`, Xbox PDB): `ECX` only.

// Typed from 009ca4a0
/// Unnamed in the engine map (`ECX` only): the constructor; initializes the fields
/// (`009ca500`) and returns `this`.
pub fn construct(e: &mut Engine, this: Ptr) -> Ptr {
    typed_call!(FAMILY, 0x009c_a500, initialize(e, this));
    this
}

// Typed from 009ca4c0
pub fn destruct(e: &mut Engine, this: Ptr) {
    let hit_data = e.mem.u32(this.addr().wrapping_add(0x14));
    if hit_data != 0 {
        typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, crate::word_as(hit_data))
        );
        e.mem.set_u32(this.addr().wrapping_add(0x14), 0);
    }
}

// Typed from 009ca500
pub fn initialize(e: &mut Engine, this: Ptr) {
    let p = this.addr();
    e.mem.set_u32(p, 0x16);
    for offset in 4..=9 {
        e.mem.set_u8(p.wrapping_add(offset), 0);
    }
    e.mem.set_u32(p.wrapping_add(0xc), 0);
    e.mem.set_u32(p.wrapping_add(0x10), 0x4d);
    let block = typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, 0x64u32)
    )
    .addr();
    let hit_data = if block != 0 {
        typed_call!(
            super::FAMILY,
            0x009b_4d90,
            super::operations::hit_data_constructor(e, crate::word_as(block))
        )
        .addr()
    } else {
        0
    };
    e.mem.set_u32(p.wrapping_add(0x14), hit_data);
    e.mem.set_u32(p.wrapping_add(0x18), 0.0f32.to_bits());
    e.mem.set_u32(p.wrapping_add(0x20), 0.0f32.to_bits());
    e.mem.set_u32(p.wrapping_add(0x1c), 0.0f32.to_bits());
    e.mem.set_u8(p.wrapping_add(0x24), 0);
}
