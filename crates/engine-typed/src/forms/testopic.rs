use engine_core::prelude::*;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

/// `005d8a70` (`ECX` = topic): `this + 0x2c` (the list of the topic's
/// per-quest info lists).
const TOPIC_QUEST_LIST: u32 = 0x005d_8a70;
/// `00717e50` (`ECX` = object): `this + 4` (in a per-quest entry, its info
/// array).
const PLUS_FOUR: u32 = 0x0071_7e50;
/// `00619f20` (cdecl: per-quest entry, index): the info at that index.
const ENTRY_INFO: u32 = 0x0061_9f20;

// Typed from 00619e10
/// The topic info with form id `id` in the topic's per-quest info lists.
pub fn fn_00619e10(e: &mut Engine, this: Ptr, id: u32, last_first: u8) -> Ptr {
    let mut node = typed_call!(
        crate::forms::FAMILY,
        0x005d_8a70,
        crate::forms::script_functions_p7::fn_005d8a70(e, crate::word_as(this))
    )
    .into_ret()
    .u32();
    loop {
        if node == 0 {
            return Ptr::NULL;
        }
        let item = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        if e.mem.u32(item) == 0 {
            return Ptr::NULL;
        }
        let item = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        let entry = e.mem.u32(item);
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
        let infos = typed_call!(
            crate::ai::FAMILY,
            0x0071_7e50,
            crate::ai::baseprocess::fn_00717e50(e, crate::word_as(entry))
        )
        .into_ret()
        .u32();
        let count = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, infos));
        if count == 0 {
            continue;
        }
        if last_first != 0 {
            let mut index = count.wrapping_sub(1) as i32;
            while index >= 0 {
                let info = e.call(ENTRY_INFO, &args![entry, index]).u32();
                if info != 0
                    && typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, info)) == id
                {
                    return Ptr::new(info);
                }
                index -= 1;
            }
        } else {
            let mut index = 0u32;
            while index < count {
                let info = e.call(ENTRY_INFO, &args![entry, index]).u32();
                if info != 0
                    && typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, info)) == id
                {
                    return Ptr::new(info);
                }
                index += 1;
            }
        }
    }
}

// Typed from 0061a450
/// `cdecl`: whether topic `a` sorts before topic `b`; false when either is null.
pub fn fn_0061a450(e: &mut Engine, a: Ptr, b: Ptr, by_priority: u8) -> bool {
    if a.is_null() || b.is_null() {
        return false;
    }
    let name_a = e.vcall(a.addr(), 0x130, &[]).u32();
    let name_b = e.vcall(b.addr(), 0x130, &[]).u32();
    if by_priority != 0 {
        let priority_b = e.call(0x0052_6ae0, &args![b]).f64();
        let priority_a = e.call(0x0052_6ae0, &args![a]).f64();
        let difference = x87_store32(x87_sub(priority_b, priority_a));
        let limit: f64 = e.global(0x0103_0f28);
        let d = x87_load32(difference);
        // FCOMP, then `TEST AH,0x41` (C0 or C3): below, equal or unordered
        // go on.
        if d > limit {
            return true;
        }
        let epsilon = x87_quiet_bits(e.global::<u32>(0x0101_7d00));
        if !typed_call!(
            crate::forms::FAMILY,
            0x0040_eb10,
            crate::forms::run_0040ea20::fn_0040eb10(
                e,
                crate::word_as(difference),
                crate::word_as(0u32),
                crate::word_as(epsilon)
            )
        )
        .into_ret()
        .bool()
        {
            return false;
        }
    }
    let first_a = i32::from(e.mem.i8(name_a));
    let first_b = i32::from(e.mem.i8(name_b));
    if first_a < first_b {
        return true;
    }
    let name_b = e.vcall(b.addr(), 0x130, &[]).u32();
    let name_a = e.vcall(a.addr(), 0x130, &[]).u32();
    e.call(0x0040_4dc0, &args![name_a, name_b]).i32() > 0
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0061_9e10, fn_00619e10(Ptr, u32, u8) -> Ptr),
        entry!(0x0061_a450, fn_0061a450(Ptr, Ptr, u8) -> bool),
    ]
}
