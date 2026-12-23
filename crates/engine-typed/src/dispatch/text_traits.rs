//! Resolve trait names and numeric suffixes in the text table.
use engine_core::prelude::*;

const TEXT_TABLE: u32 = 0x011f_32f4;

pub(crate) const TRAIT_NONE: i32 = i32::MIN;
fn lock(e: &mut Engine) {
    typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_44f0,
        crate::dispatch::tile::lock(e)
    );
}

fn unlock(e: &mut Engine) {
    typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_4500,
        crate::dispatch::tile::unlock(e)
    );
}

// Typed from 00a01860
pub fn lookup(e: &mut Engine, name: Ptr) -> i32 {
    lock(e);
    let id = e.with_stack(4, |e, out| {
        e.mem.set_i32(out.addr(), TRAIT_NONE);
        typed_call!(
            crate::dispatch::FAMILY,
            0x00a1_e380,
            crate::dispatch::refs::map_lookup(
                e,
                crate::word_as(TEXT_TABLE),
                crate::word_as(name),
                crate::word_as(out)
            )
        );
        e.mem.i32(out.addr())
    });
    unlock(e);
    id
}

// Typed from 00a01a20
pub fn suffix(e: &mut Engine, name: Ptr) -> i32 {
    let underscore: Ptr = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_6e30,
        crate::crt::unplaced_b_g5::strrchr(e, crate::word_as(name), crate::word_as(0x5fu32))
    );
    if underscore.is_null() {
        0
    } else if e.mem.i8(underscore.addr() + 1) == 0 {
        -1
    } else {
        typed_call!(
            crate::crt::FAMILY,
            0x00ec_a6d3,
            crate::crt::str2::atol(e, crate::word_as(underscore.byte_add(1)))
        )
    }
}
