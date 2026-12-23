use crate::havok::world_utilities::hkreferencedobject_dispatch::adjust_count;
use engine_core::prelude::*;

// Typed from 00c903b0
pub fn remove_reference_lock_unchecked(e: &mut Engine, this: Ptr) {
    if e.mem.u16(this.addr() + 4) == 0 {
        return;
    }
    adjust_count(e, this, 0xffff);
    if e.mem.u16(this.addr() + 6) == 0 {
        e.vcall(this.addr(), 0, &args![1u32]);
    }
}
