//! Removing arrows attached to a reference through its process and the two mobile object ranges.
use engine_core::typed::leaf;
use engine_core::{args, entry, typed_call, AbiFn, Engine, Ptr};

fn process_array(e: &mut Engine) -> Ptr {
    engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        engine_core::typed::shared::FAMILY,
        0x0071_7e50,
        engine_core::typed::shared::address_plus_4(e, crate::word_as(0x011e_0e80u32))
    ))
    .ptr()
}

/// The cast can adjust the pointer. The first flag test belongs to the original
/// reference and the final one belongs to the arrow, even if it wasn't attached.
fn detach(e: &mut Engine, target: Ptr, reference: u32, arrow: Ptr, by_slot: bool) {
    let owner = typed_call!(
        crate::forms::FAMILY,
        0x0085_f810,
        crate::forms::methods::tessaveloadgame_get_offset(e, arrow)
    );
    if owner == target.addr() {
        typed_call!(
            super::FAMILY,
            0x008d_0240,
            super::run_008cfbc0::clear_collidee(e, arrow)
        );
        if !typed_call!(leaf::FAMILY, 0x0044_0d80, leaf::form_flag_20(e, reference)) {
            if by_slot {
                e.vcall(arrow.addr(), 0xc4, &args![1u32]);
            } else {
                typed_call!(
                    super::FAMILY,
                    0x008c_c6d0,
                    super::run_008caa70::set_word_8c(e, arrow, 3u32)
                );
            }
        }
    }
    if typed_call!(leaf::FAMILY, 0x0044_0d80, leaf::form_flag_20(e, arrow)) {
        e.vcall(arrow.addr(), 0x1cc, &args![0u32, 1u32]);
    }
}

fn scan(e: &mut Engine, target: Ptr, level: u32, by_slot: bool) {
    let mut index = if level == 0 {
        0
    } else {
        let array = process_array(e);
        typed_call!(
            crate::process::FAMILY,
            0x005d_e0f0,
            crate::process::array::level_head(e, array, level)
        )
    };
    loop {
        // Removal may change both the array and the end of the range.
        let array = process_array(e);
        let end = typed_call!(
            crate::process::FAMILY,
            0x005b_e5c0,
            crate::process::array::level_tail(e, array, level)
        );
        if index >= end {
            break;
        }
        let array = process_array(e);
        let reference = typed_call!(
            crate::dispatch::FAMILY,
            0x0096_8670,
            crate::dispatch::refs::array_item(e, array, index)
        );
        if e.vcall(reference, 0x224, &[]).bool() {
            let arrow = typed_call!(
                crate::crt::FAMILY,
                0x00ec_43fb,
                crate::crt::rtti::rt_dyn_cast(
                    e,
                    reference,
                    0u32,
                    0x0118_4920u32,
                    0x011a_28e0u32,
                    0u32
                )
            );
            if arrow != 0 {
                detach(e, target, reference, Ptr::new(arrow), by_slot);
            }
        }
        index = index.wrapping_add(1);
    }
}

// Typed from 008cddd0
/// Drain the actor's arrow list before scanning the ranges selected by its process level.
pub fn delete_attached(e: &mut Engine, target: Ptr, by_slot: bool) {
    if target.is_null() || e.vcall(target.addr(), 0x224, &[]).bool() {
        return;
    }
    let mut levels = [true, true];
    if e.vcall(target.addr(), 0x100, &[]).bool() {
        let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, target));
        if process != 0 {
            if e.vcall(process, 0x6b0, &[]).u32() != 0 {
                let mut node = e.vcall(process, 0x6b0, &[]).u32();
                while node != 0
                    && !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node))
                {
                    let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
                    let arrow = e.mem.u32(slot);
                    if arrow != 0 {
                        detach(e, target, arrow, Ptr::new(arrow), by_slot);
                    }
                    node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
                }
                let list = e.vcall(process, 0x6b0, &[]).ptr();
                typed_call!(
                    crate::scene::FAMILY,
                    0x0047_0470,
                    crate::scene::containers::list_clear(e, list)
                );
            }
            if typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, process)) == 0 {
                levels[1] = false;
            } else if typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, process)) == 1 {
                levels[0] = false;
            }
        }
    }
    if levels[0] {
        scan(e, target, 0, by_slot);
    }
    if levels[1] {
        scan(e, target, 1, true);
    }
}
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![entry!(0x008c_ddd0, delete_attached(Ptr, bool))]
}
