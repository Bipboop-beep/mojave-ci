use engine_core::prelude::*;

#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

// Typed from 004a0370
/// Enters the decal manager's lock.
pub fn fn_004a0370(e: &mut Engine, this: Ptr) {
    typed_call!(
        crate::main_unit::FAMILY,
        0x0082_f1b0,
        crate::main_unit::lifecycle::invoke_enter_critical_section(
            e,
            crate::word_as(this.byte_add(0x80))
        )
    );
    if typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_03a0,
        crate::cell_refs::methods::bgsdecalmanager_address_of_offset(e, crate::word_as(this))
    )
    .into_ret()
    .u32()
        == 1
    {
        typed_call!(
            crate::dispatch::FAMILY,
            0x0048_3710,
            crate::dispatch::refs::nothing_1(e, crate::word_as(this))
        );
    }
}

// Typed from 004a03c0
/// Leaves the lock that [`fn_004a0370`] entered.
pub fn fn_004a03c0(e: &mut Engine, this: Ptr) {
    if typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_03a0,
        crate::cell_refs::methods::bgsdecalmanager_address_of_offset(e, crate::word_as(this))
    )
    .into_ret()
    .u32()
        == 1
    {
        typed_call!(
            crate::dispatch::FAMILY,
            0x0048_3710,
            crate::dispatch::refs::nothing_1(e, crate::word_as(this))
        );
    }
    typed_call!(
        crate::main_unit::FAMILY,
        0x0082_f1f0,
        crate::main_unit::lifecycle::invoke_leave_critical_section(
            e,
            crate::word_as(this.byte_add(0x80))
        )
    );
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x004a_0370, fn_004a0370(Ptr)),
        entry!(0x004a_03c0, fn_004a03c0(Ptr)),
    ]
}
