//! Native fallbacks for calls that built-in hooks can intercept.
//! Both game threads can use these integer and pointer operations.
//!
//! The host can redirect file reads, xNVSE can observe cell state and diagnostics,
//! and JIP can intercept the muzzle-flash lookup. Callers dispatch by address so
//! installing one of these hooks leaves the other families' direct calls intact.

use engine_core::typed::{Family, FamilyId, Threads};
use engine_core::{entry, AbiFn, Engine, Ptr};

pub const FAMILY: FamilyId = FamilyId::new(42);

pub static WRAPPED: Family = Family {
    name: "wrapped",
    id: FAMILY,
    past_gate: true,
    threads: Threads::Both,
    stage2: false,
    funcs,
};

// Typed from 0043c3b0
pub fn file_entry_offset(e: &mut Engine, this: Ptr) -> u32 {
    const FIELD: u32 = 0xc;
    const MASK: u32 = 0x7fff_ffff;
    e.mem.u32(this.addr().wrapping_add(FIELD)) & MASK
}

// Typed from 004512a0
pub fn set_cell_state(e: &mut Engine, cell: Ptr, state: u8) {
    const FIELD: u32 = 0x26;
    e.mem.set_u8(cell.addr().wrapping_add(FIELD), state);
}

// Typed from 005b5e40
pub fn debug_print(_e: &mut Engine) -> u32 {
    0
}

// Typed from 008d9300
pub fn high_process_get_current_muzzle_flash(e: &mut Engine, this: Ptr) -> Ptr {
    const FIELD: u32 = 0x3d4;
    Ptr::new(e.mem.u32(this.addr().wrapping_add(FIELD)))
}

fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0043_c3b0, file_entry_offset(Ptr) -> u32),
        entry!(0x0045_12a0, set_cell_state(Ptr, u8)),
        entry!(0x005b_5e40, debug_print() -> u32),
        entry!(0x008d_9300, high_process_get_current_muzzle_flash(Ptr) -> Ptr),
    ]
}
