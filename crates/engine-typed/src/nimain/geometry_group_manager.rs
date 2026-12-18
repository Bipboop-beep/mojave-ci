//! `NiGeometryGroupManager`: scalar deleting destructor (`00a7f840`).

use super::helpers::ni_sized_delete;
use engine_core::ptr::Ptr;
use engine_core::{entry, AbiFn, Engine};

/// `NiGeometryGroupManager` vtable, size and global singleton pointer.
const GEOMETRY_GROUP_MANAGER_VTABLE: u32 = 0x0109_df2c;
const GEOMETRY_GROUP_MANAGER_SIZE: u32 = 4;
const MANAGER_SINGLETON: u32 = 0x011f_4ab4;

// Typed from 00a7f840
pub fn scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.mem.set_u32(this.addr(), GEOMETRY_GROUP_MANAGER_VTABLE);
    e.mem.set_u32(MANAGER_SINGLETON, 0);
    if flags & 1 != 0 {
        ni_sized_delete(e, this.addr(), GEOMETRY_GROUP_MANAGER_SIZE);
    }
    this
}

/// This unit's functions, by exe address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![entry!(
        0x00a7_f840,
        scalar_deleting_destructor(Ptr, u32) -> Ptr
    )]
}
