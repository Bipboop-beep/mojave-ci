//! `fallout shared/havok/foislandactivationlistener`'s `hkpIslandActivationListener` scalar
//! deleting destructor: the destructor body (a vtable store) and, with bit 0 of the flags, the
//! object's free.
//!
//! **Threads.** Main: `Threads::Main`. **Floats.** None.

use engine_core::ptr::Ptr;
use engine_core::Engine;

/// The class's destructor body (`00624210`): stores the vtable `0104de10` at +0 of `this`.

// Typed from 006241e0
pub fn island_activation_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(crate::havok::FAMILY, 0x0062_4210, crate::havok::unplaced_a_006::island_activation_listener_destruct(e, crate::word_as(this)); registers this);
    if flags & 1 != 0 {
        engine_core::typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, this.cast())
        );
    }
    this
}
