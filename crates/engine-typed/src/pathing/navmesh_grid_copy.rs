//! The copy of a navmesh's search grid into another (`0069dd50`).

use engine_core::prelude::*;
use engine_core::{args, entry, typed_call, AbiFn};

/// `__ehvec_ctor` (`00ec782f`, CRT): constructs an array of elements.
const VECTOR_CONSTRUCT: u32 = 0x00ec_782f;
/// The cell constructor and destructor `0069dd50` passes to it.
const CELL_CONSTRUCT: u32 = 0x0069_17d0;
const CELL_DESTRUCT: u32 = 0x0069_1800;

// Typed from 0069dd50
/// Copies the grid over `dest`, whose old cells go first; the floats pass through the x87.
pub fn fn_0069dd50(e: &mut Engine, this: Ptr, dest: Ptr) {
    let (t, d) = (this.addr(), dest.addr());
    typed_call!(
        crate::pathing::FAMILY,
        0x0069_d2d0,
        crate::pathing::element_array::grid_reset(e, crate::word_as(dest))
    );
    let size = e.mem.u32(t);
    e.mem.set_u32(d, size);
    let first = x87_quiet_bits(e.mem.u32(t + 4));
    e.mem.set_u32(d + 4, first);
    let second = x87_quiet_bits(e.mem.u32(t + 8));
    e.mem.set_u32(d + 8, second);
    for offset in [0xc, 0x10, 0x14, 0x18, 0x1c, 0x20] {
        let word = e.mem.u32(t + offset);
        e.mem.set_u32(d + offset, word);
    }
    let count = e.mem.u32(d).wrapping_mul(e.mem.u32(d));
    let bytes = count.saturating_mul(0x10);
    let bytes = bytes.saturating_add(4);
    let block = typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, crate::word_as(bytes))
    )
    .into_ret()
    .u32();
    let cells = if block != 0 {
        e.mem.set_u32(block, count);
        e.call(
            VECTOR_CONSTRUCT,
            &args![block + 4, 0x10u32, count, CELL_CONSTRUCT, CELL_DESTRUCT],
        );
        block + 4
    } else {
        0
    };
    e.mem.set_u32(d + 0x24, cells);
    let mut index = 0u32;
    while index < count {
        let target = (index << 4).wrapping_add(e.mem.u32(d + 0x24));
        let source = (index << 4).wrapping_add(e.mem.u32(t + 0x24));
        typed_call!(
            crate::pathing::FAMILY,
            0x0069_4f80,
            crate::pathing::navmesh_loadsave::copy_unsigned_shorts(
                e,
                crate::word_as(source),
                crate::word_as(target)
            )
        );
        index += 1;
    }
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![entry!(0x0069_dd50, fn_0069dd50(Ptr, Ptr))]
}
