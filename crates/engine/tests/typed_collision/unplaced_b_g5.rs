//! Differential tests for the 2 `NiPick` functions in `engine_typed::collision::unplaced_b_g5`.

use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::collision::{self, unplaced_b_g5 as u};
use std::cell::Cell;
use std::rc::Rc;

fn ret(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}

fn make_ref_obj(e: &mut Engine, ref_count: u32, delete_fn: u32) -> u32 {
    let vt = e.mem.alloc(0x10);
    e.mem.set_u32(vt + 4, delete_fn);
    let obj = e.mem.alloc(0x10);
    e.mem.set_u32(obj, vt);
    e.mem.set_u32(obj + 4, ref_count);
    obj
}

#[test]
fn unplaced_b_g5_pick_record_and_results() {
    // 00e98aa0: pick_record_set_primary (same object, replace non-null with non-null triggering delete, replace with null, clear second)
    let del_calls = Rc::new(Cell::new(0usize));
    let dc = del_calls.clone();
    Diff::new(entry!(0x00e9_8aa0, u::pick_record_set_primary(Ptr, u32)))
        .family(&collision::COLLISION)
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(move |e, case| {
            e.register(0x00fd_f1c0, |e, a| {
                let v = e.mem.u32(a[0]).wrapping_add(1);
                e.mem.set_u32(a[0], v);
                ret(v)
            });
            e.register(0x00fd_f1c4, |e, a| {
                let v = e.mem.u32(a[0]).wrapping_sub(1);
                e.mem.set_u32(a[0], v);
                ret(v)
            });
            let dc1 = dc.clone();
            e.register_double(0x00ff_9000, move |e, a| {
                dc1.set(dc1.get() + 1);
                e.mem.set_u32(a[0] + 8, 0xdead_0001);
                ret(0)
            });
            let obj_a = make_ref_obj(e, 1, 0x00ff_9000);
            let obj_b = make_ref_obj(e, 2, 0x00ff_9000);
            let obj_c = make_ref_obj(e, 1, 0x00ff_9000);
            let this = e.mem.alloc(0x10);
            e.mem.write(this, &[0x6b; 0x10]);
            e.mem.set_u32(this, obj_a);
            e.mem
                .set_u32(this + 4, if case.word(0) == 3 { 0 } else { obj_c });
            let next = match case.word(0) {
                0 => obj_a, // same object
                1 => obj_b, // replace + release old (deletes obj_a) + inc obj_b
                2 => 0,     // replace with null
                _ => obj_b, // second already null
            };
            vec![this, next]
        })
        .run()
        .assert_same();
    assert!(del_calls.get() > 0);

    // 00e98cb0: pick_results_clear (clear=0 early exit; clear=1 with 3 entries, non-null + null ptrs, dealloc count)
    let dealloc_calls = Rc::new(Cell::new(0usize));
    let fc = dealloc_calls.clone();
    Diff::new(entry!(0x00e9_8cb0, u::pick_results_clear(Ptr, u8)))
        .family(&collision::COLLISION)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
        .setup(move |e, case| {
            e.register(0x00fd_f1c4, |e, a| {
                let v = e.mem.u32(a[0]).wrapping_sub(1);
                e.mem.set_u32(a[0], v);
                ret(v)
            });
            let slots = e.mem.alloc(12);
            let mode = case.word(0);
            let replacement = e.mem.alloc(8);
            for offset in [0, 4] {
                let object = make_ref_obj(e, 1, 0x00ff_9004);
                e.mem.set_u32(replacement + offset, object);
            }
            // The first release can replace or erase the current entry.
            // Releasing either replacement object must not repopulate the slot.
            e.register_double(0x00ff_9004, move |e, a| {
                e.mem.set_u32(a[0] + 8, 0xbeef_0002);
                if e.mem.u32(a[0] + 0xc) == 1 {
                    e.mem
                        .set_u32(slots, if mode == 3 { replacement } else { 0 });
                }
                ret(0)
            });
            let fc1 = fc.clone();
            e.register_double(0x00aa_4060, move |e, a| {
                fc1.set(fc1.get() + 1);
                e.mem.set_u32(a[1], 0xfdfe_4060);
                ret(0)
            });
            let this = e.mem.alloc(0x20);
            e.mem.write(this, &[0x6b; 0x20]);
            for i in 0..3u32 {
                let entry = e.mem.alloc(8);
                let o0 = make_ref_obj(e, if i == 0 { 1 } else { 2 }, 0x00ff_9004);
                let o1 = if i == 2 {
                    0
                } else {
                    make_ref_obj(e, 1, 0x00ff_9004)
                };
                e.mem.set_u32(entry, o0);
                e.mem.set_u32(entry + 4, o1);
                e.mem.set_u32(slots + 4 * i, entry);
            }
            e.mem.set_u32(this + 4, slots);
            if matches!(mode, 3 | 4) {
                let primary = e.mem.u32(e.mem.u32(slots));
                e.mem.set_u32(primary + 0xc, 1);
            }
            e.mem.set_u16(this + 0xa, if mode == 2 { 0 } else { 3 });
            e.mem.set_u16(this + 0xc, 3);
            e.mem.set_u32(this + 0x10, 0x5555_1234);
            vec![this, case.word(0)]
        })
        .run()
        .assert_same();
    // 3 entries freed on clear=1 across at least 2 engines (translation + typed)
    assert!(dealloc_calls.get() >= 6);
}
