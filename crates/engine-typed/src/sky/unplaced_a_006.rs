//! Native conversions for `unplaced-a-006`'s sky constructors (`Atmosphere` at `00633080` and
//! `SkyTask` at `0063fa10`).
//!
//! **Threads.** Main-thread sky setup ([`super::SKY`], `Threads::Main`); no float arithmetic.

use super::{pointer_make, pointer_set, skyobject, FAMILY};
use crate::lockfree;
use engine_core::{entry, typed_call, AbiFn, Engine, Ptr};

const ATMOSPHERE_VTABLE: u32 = 0x0104_eb68;
const SKY_TASK_VTABLE: u32 = 0x0104_f118;

// Typed from 00633080
/// Constructs an `Atmosphere`: `SkyObject` base, vtable `0104eb68`, four `NiPointer`s at `+8..+0x14`, and `+0x18 = 1`.
pub fn atmosphere_construct(e: &mut Engine, this: Ptr) -> Ptr {
    typed_call!(
        FAMILY,
        0x0063_f830,
        skyobject::sky_object_construct(e, this)
    );
    e.mem.set_u32(this.addr(), ATMOSPHERE_VTABLE);
    for offset in [0x8u32, 0xc, 0x10, 0x14] {
        pointer_make(e, this.addr().wrapping_add(offset));
    }
    for offset in [0x8u32, 0x14, 0x10, 0xc] {
        pointer_set(e, this.addr().wrapping_add(offset), 0);
    }
    e.mem.set_u8(this.addr().wrapping_add(0x18), 1);
    this
}

// Typed from 0063fa10
/// Constructs a `SkyTask`: `QueuedFile` base (kind 3), vtable `0104f118`, `owner` at `+0x30`, file name and archive lookup.
pub fn sky_task_construct(e: &mut Engine, this: Ptr, owner: u32, name: u32) -> Ptr {
    typed_call!(
        lockfree::FAMILY,
        0x00c3_ce60,
        lockfree::queued_files::construct_entry(e, this.addr(), 3)
    );
    e.mem.set_u32(this.addr(), SKY_TASK_VTABLE);
    e.mem.set_u32(this.addr().wrapping_add(0x30), owner);
    typed_call!(
        lockfree::FAMILY,
        0x00c3_cee0,
        lockfree::queued_files::set_name(e, this.addr(), name)
    );
    typed_call!(
        lockfree::FAMILY,
        0x00c3_cf60,
        lockfree::queued_files::find_entry(e, this.addr(), 1)
    );
    this
}

/// The 2 `unplaced-a-006` functions registered in the `sky` family.
#[rustfmt::skip]
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0063_3080, atmosphere_construct(Ptr) -> Ptr),
        entry!(0x0063_fa10, sky_task_construct(Ptr, u32, u32) -> Ptr),
    ]
}
