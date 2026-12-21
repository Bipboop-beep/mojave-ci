//! Native implementations of 2 `NiPick` result-slot and array-clearing functions from
//! `unplaced-b` Group B5.

use engine_core::prelude::*;

// Overridable deallocator (must stay `e.call`, never `typed_call!`).
const MEMORY_DEALLOCATE: u32 = 0x00aa_4060;
const MEMORY_MANAGER: u32 = 0x011f_6238;

// Win32 import slots.
const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;

fn release_ni_object(e: &mut Engine, object: u32) {
    if object != 0
        && e.call(INTERLOCKED_DECREMENT, &args![object.wrapping_add(4)])
            .u32()
            == 0
    {
        e.vcall(object, 0x4, &args![]);
    }
}

// Typed from 00e98aa0
/// Assigns `object` to the refcounted pointer at `+0` (retaining/releasing as needed) and clears `+4`.
pub fn pick_record_set_primary(e: &mut Engine, this: Ptr, object: u32) {
    let this = this.addr();
    let old = e.mem.u32(this);
    if old != object {
        release_ni_object(e, old);
        e.mem.set_u32(this, object);
        if object != 0 {
            e.call(INTERLOCKED_INCREMENT, &args![object.wrapping_add(4)]);
        }
    }
    let second = e.mem.u32(this.wrapping_add(4));
    if second != 0 {
        release_ni_object(e, second);
        e.mem.set_u32(this.wrapping_add(4), 0);
    }
}

// Typed from 00e98cb0
/// Clears `NiPick::Results`: zeroes `+0x10` and, when `clear != 0`, releases, frees, and zeroes all entries.
pub fn pick_results_clear(e: &mut Engine, this: Ptr, clear: u8) {
    let this = this.addr();
    e.mem.set_u32(this.wrapping_add(0x10), 0);
    if clear == 0 {
        return;
    }
    if e.mem.u16(this.wrapping_add(0xa)) != 0 {
        let mut index = 0i32;
        loop {
            let entry_at = |e: &Engine, i: i32| {
                let base = e.mem.u32(this.wrapping_add(4));
                e.mem.u32(base.wrapping_add((i as u32).wrapping_mul(4)))
            };
            let entry = entry_at(e, index);
            for slot in [0u32, 4] {
                let object = e.mem.u32(entry.wrapping_add(slot));
                if object != 0 {
                    release_ni_object(e, object);
                    e.mem.set_u32(entry.wrapping_add(slot), 0);
                }
            }
            let entry = entry_at(e, index);
            if entry != 0 {
                for slot in [4u32, 0] {
                    let object = e.mem.u32(entry.wrapping_add(slot));
                    if object != 0 {
                        release_ni_object(e, object);
                    }
                }
                e.call(MEMORY_DEALLOCATE, &args![MEMORY_MANAGER, entry]);
            }
            index += 1;
            if index >= i32::from(e.mem.u16(this.wrapping_add(0xa))) {
                break;
            }
        }
    }
    let mut slot: u16 = 0;
    while slot < e.mem.u16(this.wrapping_add(0xa)) {
        let base = e.mem.u32(this.wrapping_add(4));
        e.mem.set_u32(base.wrapping_add(u32::from(slot) * 4), 0);
        slot = slot.wrapping_add(1);
    }
    e.mem.set_u16(this.wrapping_add(0xa), 0);
    e.mem.set_u16(this.wrapping_add(0xc), 0);
}

/// Collision functions from `unplaced-b` Group B5, by exe address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00e9_8aa0, pick_record_set_primary(Ptr, u32)),
        entry!(0x00e9_8cb0, pick_results_clear(Ptr, u8)),
    ]
}
