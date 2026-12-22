//! Differential tests for `engine_typed::dispatch::unplaced_b_g2` (62 native functions from
//! `unplaced-b-009` and `unplaced-b-010`).

use std::cell::Cell;
use std::rc::Rc;

use super::{ret, ret_f, thread_data};
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_core::typed::leaf;
use engine_core::types::NiTPointerList;
use engine_typed::dispatch::{unplaced_b_g2, DISPATCH};

const ROUNDING_BY_THREAD: &[u16] = &[0x007f, 0x027f, 0x047f, 0x087f, 0x0c7f];
const SENTINEL: u8 = 0x6b;

fn install_formatting(e: &mut Engine) {
    let thread = e.mem.alloc(0x214);
    thread_data(e, thread);
    super::printf_fixture::install_printf(e, thread);
}

fn alloc_sentinel(e: &mut Engine, size: u32) -> u32 {
    let base = e.mem.alloc(size);
    for i in 0..size {
        e.mem.set_u8(base + i, SENTINEL);
    }
    base
}

fn write_cstr(e: &mut Engine, at: u32, text: &[u8]) {
    for (i, &b) in text.iter().enumerate() {
        e.mem.set_u8(at + i as u32, b);
    }
    e.mem.set_u8(at + text.len() as u32, 0);
}

fn alloc_cstr(e: &mut Engine, text: &[u8]) -> u32 {
    let addr = e.mem.alloc(text.len() as u32 + 1);
    write_cstr(e, addr, text);
    addr
}

fn make_vtable_obj(e: &mut Engine, size: u32, slots: &[(u32, u32)]) -> u32 {
    let vt_size = slots
        .iter()
        .map(|(off, _)| off + 4)
        .max()
        .unwrap_or(4)
        .max(0x40);
    let vt = e.mem.alloc(vt_size);
    for &(off, target) in slots {
        e.mem.set_u32(vt + off, target);
    }
    let obj = alloc_sentinel(e, size.max(4));
    e.mem.set_u32(obj, vt);
    obj
}

// Keep the Ni allocator wrappers in the comparison. The virtual methods own
// the backing storage and expose the released block to the caller's fixture.
const FREE_SLOT: u32 = 0x0330_0804;
fn install_allocator(e: &mut Engine) {
    e.map(0x011f_6000, 0x1000);
    let object = make_vtable_obj(
        e,
        8,
        &[
            (4, 0x0330_0800),
            (8, FREE_SLOT),
            (0x10, 0x0330_0800),
            (0x14, FREE_SLOT),
            (0x18, 0x0330_0808),
        ],
    );
    let holder = e.mem.alloc(4);
    e.mem.set_u32(holder, object);
    e.mem.set_u32(0x011f_6080, holder);
    e.register(0x0330_0800, |e, a| {
        let size = e.mem.u32(a[1]);
        ret(alloc_sentinel(e, size.max(4)))
    });
    e.register(FREE_SLOT, |_, _| ret(0));
    e.register(0x0330_0808, |e, a| {
        // The fixed allocator grows its two eight-byte chunk descriptors.
        let size = e.mem.u32(a[2]);
        assert!(size >= 16);
        let block = alloc_sentinel(e, size);
        for offset in 0..16 {
            e.mem.set_u8(block + offset, e.mem.u8(a[1] + offset));
        }
        ret(block)
    });
}

fn write_transform(e: &mut Engine, at: u32, m: [f32; 9], t: [f32; 3], scale: f32) {
    for (i, v) in m.iter().enumerate() {
        e.mem.set_u32(at + (i as u32) * 4, v.to_bits());
    }
    for (i, v) in t.iter().enumerate() {
        e.mem.set_u32(at + 0x24 + (i as u32) * 4, v.to_bits());
    }
    e.mem.set_u32(at + 0x30, scale.to_bits());
}

#[test]
fn save_load_copy_done() {
    let callback_hits = Rc::new(Cell::new(0usize));
    let cb_hits = callback_hits.clone();
    Diff::new(entry!(
        0x0085_2740,
        unplaced_b_g2::save_load_copy_done(u32, u32)
    ))
    .family(&DISPATCH)
    .family_with_doubles(&engine_typed::save::SAVE)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(move |e, c| {
        e.map(0x011d_e000, 0x1000);
        let obj = alloc_sentinel(e, 0x30);
        e.mem.set_u32(0x011d_e134, obj);
        e.mem.set_u8(obj + 0x24, 0);
        let mode = c.word(0);
        let owned = if mode & 1 != 0 {
            alloc_sentinel(e, 0x10)
        } else {
            0
        };
        e.mem.set_u32(obj + 0x20, owned);
        let cb = if mode & 2 != 0 { 0x0330_0010 } else { 0 };
        e.mem.set_u32(obj + 0x28, cb);
        e.register(0x0085_0330, |_, a| ret(a[0]));
        let hits = cb_hits.clone();
        e.register_double(0x0330_0010, move |_, _| {
            hits.set(hits.get() + 1);
            ret(0)
        });
        vec![0x1122_3344, 0x5566_7788]
    })
    .run()
    .assert_same();
    assert!(callback_hits.get() > 0);
}

#[test]
fn map_delete_values_and_empty() {
    let delete_hits = Rc::new(Cell::new(0usize));
    let del_hits = delete_hits.clone();
    Diff::new(entry!(
        0x0085_28d0,
        unplaced_b_g2::map_delete_values_and_empty(Ptr)
    ))
    .family(&DISPATCH)
    .family(&engine_typed::scene::SCENE)
    .family(&engine_typed::pathing::PATHING)
    .inputs(&[Input::Of(&[0, 3])])
    .setup(move |e, c| {
        let map = make_vtable_obj(e, 0x10, &[(4, 0x0330_0024)]);
        let buckets = e.mem.alloc(0x10);
        for i in 0..4 {
            e.mem.set_u32(buckets + i * 4, 0);
        }
        e.mem.set_u32(map + 0x4, 4);
        e.mem.set_u32(map + 0x8, buckets);
        e.mem.set_u32(map + 0xc, c.word(0));
        if c.word(0) > 0 {
            let v1 = make_vtable_obj(e, 0x10, &[(0, 0x0330_0020)]);
            let v2 = make_vtable_obj(e, 0x10, &[(0, 0x0330_0020)]);
            let n3 = e.mem.alloc(0xc);
            e.mem.set_u32(n3, 0);
            e.mem.set_u32(n3 + 4, 24);
            e.mem.set_u32(n3 + 8, v2);
            let n2 = e.mem.alloc(0xc);
            e.mem.set_u32(n2, n3);
            e.mem.set_u32(n2 + 4, 20);
            e.mem.set_u32(n2 + 8, 0);
            let n1 = e.mem.alloc(0xc);
            e.mem.set_u32(n1, 0);
            e.mem.set_u32(n1 + 4, 10);
            e.mem.set_u32(n1 + 8, v1);
            e.mem.set_u32(buckets, n2);
            e.mem.set_u32(buckets + 8, n1);
        }
        e.register(0x0330_0024, |_, a| ret(a[1] % 4));
        let hits = del_hits.clone();
        e.register_double(0x0330_0020, move |_, _| {
            hits.set(hits.get() + 1);
            ret(0)
        });
        e.register(0x0043_8af0, |e, a| {
            e.mem.set_u32(a[0] + 0xc, 0);
            ret(0)
        });
        vec![map]
    })
    .goes_by_address(&[0x0043_8af0])
    .run()
    .assert_same();
    assert!(delete_hits.get() >= 2);
}

#[test]
fn large_array_set_size() {
    let free_hits = Rc::new(Cell::new(0usize));
    let fh = free_hits.clone();
    Diff::new(entry!(
        0x0086_4280,
        unplaced_b_g2::large_array_set_size(Ptr, u32)
    ))
    .family(&DISPATCH)
    .family(&engine_typed::forms::FORMS)
    .inputs(&[Input::Of(&[0, 2, 4, 6])])
    .setup(move |e, c| {
        let arr = alloc_sentinel(e, 0x18);
        let old = e.mem.alloc(16);
        e.mem.set_u32(old, 0x1111);
        e.mem.set_u32(old + 4, 0);
        e.mem.set_u32(old + 8, 0x3333);
        e.mem.set_u32(old + 12, 0x4444);
        e.mem.set_u32(arr + 4, old);
        e.mem.set_u32(arr + 8, 4);
        e.mem.set_u32(arr + 0xc, 4);
        e.mem.set_u32(arr + 0x10, 3);
        install_allocator(e);
        let hits = fh.clone();
        e.register_double(FREE_SLOT, move |_, _| {
            hits.set(hits.get() + 1);
            ret(0)
        });
        vec![arr, c.word(0)]
    })
    .run()
    .assert_same();
    assert!(free_hits.get() >= 3);
}

#[test]
fn vcall_slot_218() {
    Diff::new(entry!(0x008e_ea60, unplaced_b_g2::vcall_slot_218(Ptr) -> Ret))
        .family(&DISPATCH)
        .setup(|e, _| {
            let obj = make_vtable_obj(e, 0x20, &[(0x218, 0x0330_0030)]);
            e.register(0x0330_0030, |_, _| Ret {
                eax: 0x1234_5678,
                edx: 0x9abc_def0,
                st0: -3.75,
            });
            vec![obj]
        })
        .run()
        .assert_same();
}

#[test]
fn combat_controller_update() {
    let procedure_hits = Rc::new(Cell::new(0usize));
    let proc_hits = procedure_hits.clone();
    Diff::new(entry!(
        0x0097_e4b0,
        unplaced_b_g2::combat_controller_update(Ptr)
    ))
    .family(&DISPATCH)
    .family_with_doubles(&engine_typed::ai::AI)
    .family_with_doubles(&engine_typed::cell_refs::CELL_REFS)
    .family_with_doubles(&engine_typed::game_update::GAME_UPDATE)
    .family_with_doubles(&engine_typed::crt::CRT)
    .family_with_doubles(&engine_typed::facegen::FACEGEN)
    .family(&engine_typed::magic::MAGIC)
    .family(&engine_typed::extra_data::EXTRA_DATA)
    .family_with_doubles(&engine_typed::forms::FORMS)
    .family(&leaf::LEAVES)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11])])
    .setup(move |e, c| {
        for page in [
            0x0101_2000,
            0x0101_6000,
            0x0101_7000,
            0x011a_5000,
            0x011c_e000,
            0x011f_1000,
        ] {
            e.map(page, 0x1000);
        }
        // Real .rdata constants
        e.mem.set_u64(0x0101_2060, 0.0f64.to_bits());
        e.mem.set_u64(0x0101_7a40, 100.0f64.to_bits());
        e.mem.set_u32(0x0101_6970, 0x7f7f_ffff);
        e.mem.set_u32(0x011a_5654, 64.0f32.to_bits());
        e.mem.set_u32(0x011a_56b4, 10.0f32.to_bits());
        // Fractional setting at 011ce820 + 4 and byte setting at 011f1840 + 4
        let setting_f = alloc_sentinel(e, 8);
        e.mem.set_u32(setting_f, 11.375f32.to_bits());
        let setting_b = alloc_sentinel(e, 4);
        e.mem.set_u8(setting_b, 1);

        let scenario = c.word(0);
        let ctrl = alloc_sentinel(e, 0x160);
        let group = alloc_sentinel(e, 0x20);
        let actor = alloc_sentinel(e, 0x30);
        let target = alloc_sentinel(e, 0x20);
        let state_obj = alloc_sentinel(e, 0x200);
        let flee_controller = e.mem.alloc(0xd0);
        e.mem.set_u32(flee_controller + 0xbc, actor);
        e.mem.set_u32(flee_controller + 0xc0, 0);
        e.mem.set_u32(state_obj + 0x1c4, flee_controller);
        e.mem.set_u32(state_obj + 0xc4, 0);
        e.mem.set_u32(actor + 0x20, group);
        let p84 = make_vtable_obj(e, 0x20, &[(4, 0x0330_0100)]);
        let p88 = make_vtable_obj(e, 0x20, &[(4, 0x0330_0100)]);

        e.mem.set_u32(ctrl + 0x80, group);
        e.mem.set_u32(ctrl + 0x84, p84);
        e.mem.set_u32(ctrl + 0x88, p88);
        e.mem.set_u32(ctrl + 0x9c, state_obj);
        e.mem.set_u32(ctrl + 0xbc, actor);
        e.mem
            .set_u32(ctrl + 0xc0, if scenario == 1 { 0 } else { target });
        e.mem.set_u8(ctrl + 0xe4, u8::from(scenario != 0));
        e.mem.set_u32(
            ctrl + 0x144,
            if scenario == 2 { 1 } else { 99 }, // scenario 2 matches state 1
        );
        e.mem.set_u32(
            ctrl + 0x148,
            if scenario == 0 {
                (-0.375f32).to_bits()
            } else {
                0.75f32.to_bits()
            },
        );

        let hits = proc_hits.clone();
        e.register_double(0x0330_0100, move |_, _| {
            hits.set(hits.get() + 1);
            ret(0)
        });
        e.register(0x0097_d990, |_, _| ret(0));
        e.register(0x008d_7f40, |_, _| ret(0));
        e.register_double(0x0040_8d60, move |_, _| ret(setting_b));
        e.register_double(0x0040_3e20, move |_, _| ret(setting_f));
        e.register_double(0x0056_7d90, move |_, a| {
            ret(if a[0] == target { 0x10 } else { 0x20 })
        });
        e.register(0x0098_0830, |e, a| {
            e.mem.set_u32(a[0] + 0xc0, a[1]);
            ret(0)
        });
        e.register_double(0x008d_7f80, move |_, _| ret(u32::from(scenario != 11)));
        e.register_double(0x0098_0470, move |_, _| ret(u32::from(scenario == 0)));
        e.register(0x0097_e310, |_, _| ret(1));
        e.register(0x0097_f270, |_, _| ret(0));
        e.register_double(0x0098_04d0, move |_, _| ret(u32::from(scenario == 8)));
        e.register(0x0098_0250, |_, _| ret(0));
        e.register_double(0x0098_6c60, move |_, _| {
            ret(if scenario == 1 { 0 } else { target })
        });
        e.register(0x0099_7cb0, |_, _| ret(0));
        e.register(0x0057_5650, |e, a| {
            e.mem.set_u32(a[1], 1.25f32.to_bits());
            ret(0)
        });
        // State selector:
        // 0,2 -> state 1 (0097ee90=1, dist < setting^2)
        // 3 -> state 2 (0097ee90=1, dist >= setting^2, check_movement=1)
        // 4 -> state 3 (0097eee0=0, group_loc=1, check_movement=1, dist > 100.0)
        // 5 -> state 4 (0097eee0=1, get_offset_3=1)
        // 6 -> state 0 (0097eee0=1, get_offset_3=0)
        // 7 -> state 5 (confidence=1, dist < setting^2, flee=1, 0097be60=1)
        // 8 -> state 5 (confidence=1, cleared=1, flag_was_set=1)
        // 9 -> state 5 (confidence=1, dist < setting^2, flee=1, 0097be60=0)
        // 10 -> state 5 (confidence=1, dist >= setting^2)
        e.register_double(0x009a_1380, move |_, _| {
            ret(u32::from(matches!(scenario, 7..=10)))
        });
        e.register_double(0x0097_ee90, move |_, _| {
            ret(u32::from(matches!(scenario, 0 | 2 | 3)))
        });
        e.register_double(0x0097_eee0, move |_, _| ret(u32::from(scenario != 4)));
        e.register_double(0x0097_ef30, move |_, _| ret(u32::from(scenario == 5)));
        e.register_double(0x0052_7a40, move |_, _| {
            let d = match scenario {
                0 | 2 | 7 | 9 => 42.3125f64,
                3 | 4 | 10 => 195.6875f64,
                _ => 50.25f64,
            };
            ret_f(d)
        });
        e.register_double(0x0066_2a80, move |_, _| ret(u32::from(scenario == 8)));
        e.register(0x0097_ce70, |_, _| ret(0));
        e.register(0x0040_1000, |e, a| ret(alloc_sentinel(e, a[0].max(4))));
        e.register(0x009c_bad0, |_, a| ret(a[0]));
        e.register(0x0098_0110, |_, _| ret(0));
        e.register(0x0098_01b0, |_, _| ret(0));
        e.register(0x0097_ee20, |_, _| ret(0));
        e.register(0x0097_ede0, |_, _| ret(0));
        e.register(0x0099_7400, |_, _| ret(0));
        e.register(0x009a_02a0, |_, _| ret(1));
        e.register(0x009d_69f0, |_, a| ret(a[0]));
        let detected = e.mem.alloc(0x30);
        e.mem.set_f32(detected + 0x18, 2.125);
        e.mem.set_f32(detected + 0x1c, -1.375);
        e.mem.set_f32(detected + 0x20, 0.6875);
        e.mem.set_u32(detected + 0x24, group);
        e.register_double(0x0098_65d0, move |_, _| ret(detected));
        e.register(0x0097_ee60, |_, _| ret(0));
        e.register(0x009d_8b60, |_, a| ret(a[0]));
        e.register(0x0055_e200, |_, _| ret(0));
        e.register_double(0x0097_be60, move |_, _| ret(u32::from(scenario == 7)));
        e.register(0x009d_5ad0, |_, a| ret(a[0]));
        e.register_double(0x008b_3bd0, move |_, _| ret(u32::from(scenario % 2 == 0)));
        e.register(0x0043_5e00, |_, _| ret_f(f64::from(1.375f32)));
        e.register(0x0057_5770, |_, _| ret(0));
        vec![ctrl]
    })
    .run()
    .assert_same();
    assert!(procedure_hits.get() > 0);
}

#[test]
fn combat_state_check_movement_point() {
    Diff::new(entry!(
        0x009a_0260,
        unplaced_b_g2::combat_state_check_movement_point(Ptr, Ptr, u32, u8, u8) -> Ret
    ))
    .family(&DISPATCH)
    .family(&engine_typed::cell_refs::CELL_REFS)
    .family_with_doubles(&engine_typed::ai::AI)
    .inputs(&[Input::Flag, Input::Flag, Input::Flag])
    .setup(|e, c| {
        let this = alloc_sentinel(e, 0x20);
        let point = e.mem.alloc(0xc);
        e.mem.set_u32(point, 12.25f32.to_bits());
        e.mem.set_u32(point + 4, (-4.5f32).to_bits());
        e.mem.set_u32(point + 8, 9.75f32.to_bits());
        let ans = 0xa5a5_0000 | c.word(0);
        e.register_double(0x009a_02a0, move |_, _| ret(ans));
        vec![
            this,
            point,
            0x00ab_cdef,
            0x100 | c.word(1),
            0x200 | c.word(2),
        ]
    })
    .run()
    .assert_same();
}

#[test]
fn assign_pointer_b0() {
    Diff::new(entry!(
        0x009d_9ec0,
        unplaced_b_g2::assign_pointer_b0(Ptr, Ptr) -> Ret
    ))
    .family(&DISPATCH)
    .family(&engine_typed::ai::AI)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        let this = alloc_sentinel(e, 0xc0);
        let source = e.mem.alloc(4);
        let object = e.mem.alloc(8);
        e.mem.set_u32(object + 4, 3);
        e.mem
            .set_u32(this + 0xb0, if c.word(0) == 0 { 0 } else { object });
        e.mem
            .set_u32(source, if c.word(0) == 1 { 0 } else { object });
        e.register(0x00fd_f1c4, |e, a| {
            let count = e.mem.u32(a[0]) - 1;
            e.mem.set_u32(a[0], count);
            ret(count)
        });
        e.register(0x00fd_f1c0, |e, a| {
            let count = e.mem.u32(a[0]) + 1;
            e.mem.set_u32(a[0], count);
            ret(count)
        });
        vec![this, source]
    })
    .run()
    .assert_same();
}

#[test]
fn pointer_list_remove_pos() {
    Diff::new(entry!(
        0x00a1_1e10,
        unplaced_b_g2::pointer_list_remove_pos(Ptr<NiTPointerList>, Ptr) -> u32
    ))
    .family(&DISPATCH)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        let list = alloc_sentinel(e, 0x10);
        let n0 = alloc_sentinel(e, 0xc);
        let n1 = alloc_sentinel(e, 0xc);
        let n2 = alloc_sentinel(e, 0xc);
        e.mem.set_u32(n0, n1);
        e.mem.set_u32(n0 + 4, 0);
        e.mem.set_u32(n0 + 8, 0x1010);
        e.mem.set_u32(n1, n2);
        e.mem.set_u32(n1 + 4, n0);
        e.mem.set_u32(n1 + 8, 0x2020);
        e.mem.set_u32(n2, 0);
        e.mem.set_u32(n2 + 4, n1);
        e.mem.set_u32(n2 + 8, 0x3030);
        e.mem.set_u32(list + 4, n0);
        e.mem.set_u32(list + 8, n2);
        e.mem.set_u32(list + 0xc, 3);
        let pos = e.mem.alloc(4);
        let chosen = [n0, n1, n2][c.word(0) as usize];
        e.mem.set_u32(pos, chosen);
        e.register(0x00aa_4060, |_, _| ret(0));
        vec![list, pos]
    })
    .run()
    .assert_same();
}

#[test]
fn pointer_list_remove_tail() {
    Diff::new(entry!(
        0x00a1_1fa0,
        unplaced_b_g2::pointer_list_remove_tail(Ptr<NiTPointerList>) -> u32
    ))
    .family(&DISPATCH)
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        let list = alloc_sentinel(e, 0x10);
        let tail = alloc_sentinel(e, 0xc);
        e.mem.set_u32(tail, 0);
        e.mem.set_u32(tail + 8, 0x4545);
        if c.word(0) == 0 {
            e.mem.set_u32(tail + 4, 0);
            e.mem.set_u32(list + 4, tail);
            e.mem.set_u32(list + 8, tail);
            e.mem.set_u32(list + 0xc, 1);
        } else {
            let head = alloc_sentinel(e, 0xc);
            e.mem.set_u32(head, tail);
            e.mem.set_u32(head + 4, 0);
            e.mem.set_u32(head + 8, 0x1212);
            e.mem.set_u32(tail + 4, head);
            e.mem.set_u32(list + 4, head);
            e.mem.set_u32(list + 8, tail);
            e.mem.set_u32(list + 0xc, 2);
        }
        e.register(0x00aa_4060, |_, _| ret(0));
        vec![list]
    })
    .run()
    .assert_same();
}

#[test]
fn controls_construct() {
    Diff::new(entry!(
        0x00a2_2660,
        unplaced_b_g2::controls_construct(u32, u32) -> u32
    ))
    .family(&DISPATCH)
    .family(&engine_typed::crt::CRT)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7])])
    // The constructor uses both allocations unconditionally, including after device failure.
    .expect_stops(|c| matches!(c.word(0), 4 | 6 | 7))
    .setup(|e, c| {
        thread_data(e, 0);
        for page in [0x011f_3000, 0x0110_0000, 0x0109_5000] {
            e.map(page, 0x1000);
        }
        e.register(0x00fd_f060, |_, _| ret(1234));
        // The CRT parses the registry text using the initial single-byte locale.
        e.map(0x0126_f000, 0x1000);
        e.map(0x011c_2000, 0x1000);
        let info = e.mem.alloc(0x100);
        let classes = e.mem.alloc(0x200);
        e.mem.set_u32(0x011c_2400, info);
        e.mem.set_u32(info + 0xac, 1);
        e.mem.set_u32(info + 0xc8, classes);
        for digit in b'0'..=b'9' {
            e.mem.set_u16(classes + u32::from(digit) * 2, 0x84);
        }
        let mode = c.word(0);
        e.mem.set_u8(0x011f_35d4, u8::from(mode == 1));
        e.mem.set_u8(0x011f_35e0, u8::from(mode % 2 == 1));
        e.mem.set_u8(0x011f_35ec, u8::from(mode >= 2));

        let this = alloc_sentinel(e, 0x1c10);
        let di = make_vtable_obj(e, 0x20, &[(0x0c, 0x0330_0200), (0x10, 0x0330_0210)]);
        let kb = make_vtable_obj(
            e,
            0x20,
            &[
                (0x18, 0x0330_0220),
                (0x2c, 0x0330_0220),
                (0x34, 0x0330_0220),
            ],
        );
        let mouse = make_vtable_obj(
            e,
            0x20,
            &[
                (0x0c, 0x0330_0220),
                (0x2c, 0x0330_0220),
                (0x34, 0x0330_0230),
            ],
        );
        e.register_double(0x00fd_f02c, move |e, a| {
            e.mem.set_u32(a[3], di);
            ret(0)
        });
        e.register_double(0x0330_0200, move |e, a| {
            if matches!(mode, 4 | 5) {
                return ret(0x8000_4005);
            }
            let dev = if a[1] == 0x0110_0f84 { kb } else { mouse };
            e.mem.set_u32(a[2], dev);
            ret(0)
        });
        e.register(0x0330_0210, |_, _| ret(0));
        e.register(0x0330_0220, |_, _| ret(0));
        e.register_double(0x0330_0230, move |_, _| {
            ret(match mode {
                1 => 0x8007_0006,
                2 => 0x8007_0015,
                3 => 0x8007_0057,
                _ => 0,
            })
        });
        e.register(0x00fd_f2fc, |_, _| ret(0x00aa_0011));
        e.register_double(0x00fd_f00c, move |e, a| {
            if mode == 3 {
                return ret(2);
            }
            e.mem.set_u32(a[4], 0x7777);
            ret(0)
        });
        e.register_double(0x00fd_f008, move |e, a| {
            if mode == 2 {
                return ret(2);
            }
            write_cstr(e, a[4], b"12");
            ret(0)
        });
        e.register(0x00fd_f004, |_, _| ret(0));
        e.register(0x00fd_f2c4, |_, _| ret(1));
        e.register(0x00fd_f2c0, |_, _| ret(500));
        e.register_double(0x00aa_3e40, move |e, a| {
            if matches!((mode, a[1]), (4 | 6, 0x40) | (7, 0x24)) {
                return ret(0);
            }
            ret(alloc_sentinel(e, a[1]))
        });
        vec![this, 0x0040_0000]
    })
    .run()
    .assert_same();
}

#[test]
fn interface_language_index() {
    Diff::new(entry!(
        0x00a2_2cb0,
        unplaced_b_g2::interface_language_index() -> i32
    ))
    .family(&DISPATCH)
    .family(&engine_typed::crt::CRT)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6])])
    .setup(|e, c| {
        thread_data(e, 0);
        for page in [0x0101_8000, 0x0101_f000, 0x011a_7000, 0x011c_3000] {
            e.map(page, 0x1000);
        }
        write_cstr(e, 0x0101_8348, b"ENGLISH");
        write_cstr(e, 0x0101_fd00, b"FRENCH");
        write_cstr(e, 0x0101_fcf0, b"SPANISH");
        write_cstr(e, 0x0101_fd08, b"GERMAN");
        write_cstr(e, 0x0101_fcf8, b"ITALIAN");
        let mode = c.word(0);
        if mode == 6 {
            e.mem.set_u32(0x011a_7ed0, 3);
        } else {
            e.mem.set_u32(0x011a_7ed0, u32::MAX);
            let names: [&[u8]; 6] = [
                b"English", b"German", b"French", b"Italian", b"Spanish", b"Polish",
            ];
            let s = alloc_cstr(e, names[mode as usize]);
            e.mem.set_u32(0x011c_3cb8, s);
        }
        vec![]
    })
    .run()
    .assert_same();
}

#[test]
fn controls_save_bindings() {
    let save_writes = Rc::new(Cell::new(0usize));
    let sw = save_writes.clone();
    Diff::new(entry!(
        0x00a2_2e10,
        unplaced_b_g2::controls_save_bindings(u32)
    ))
    .family(&DISPATCH)
    .family(&engine_typed::crt::CRT)
    .setup(move |e, _| {
        install_formatting(e);
        for page in [0x0120_2000, 0x011a_2000, 0x011a_7000, 0x0105_e000] {
            e.map(page, 0x1000);
        }
        write_cstr(e, 0x0120_2fa0, b"C:\\Prefs\\");
        let fname = alloc_cstr(e, b"FalloutPrefs.ini");
        e.mem.set_u32(0x011a_2ff8, fname);
        for i in 0..0x1cu32 {
            let name = alloc_cstr(e, format!("Key{i}").as_bytes());
            e.mem.set_u32(0x011a_7e60 + i * 4, name);
        }
        let this = alloc_sentinel(e, 0x1c10);
        for i in 0..0x70u32 {
            e.mem.set_u8(this + 0x1b94 + i, (i as u8).wrapping_mul(3));
        }
        e.map(0x0109_5000, 0x1000);
        write_cstr(e, 0x0109_5894, b"%08X");
        let hits = sw.clone();
        e.register_double(0x00fd_f0bc, move |e, args| {
            let value = e.mem.cstr(args[2]);
            assert_eq!(value.len(), 8);
            assert!(value.iter().all(u8::is_ascii_hexdigit));
            hits.set(hits.get() + 1);
            ret(1)
        });
        vec![this]
    })
    .run()
    .assert_same();
    assert!(save_writes.get() >= 28 && save_writes.get() % 28 == 0);
}

#[test]
fn controls_load_bindings() {
    let load_reads = Rc::new(Cell::new(0usize));
    let lr = load_reads.clone();
    Diff::new(entry!(
        0x00a2_2ef0,
        unplaced_b_g2::controls_load_bindings(u32)
    ))
    .family(&DISPATCH)
    .family(&engine_typed::crt::CRT)
    .inputs(&[Input::Flag])
    .setup(move |e, case| {
        const THREAD: u32 = 0x0520_0000;
        crate::crt_fixture::c_locale(e, THREAD);
        let info = e.mem.u32(THREAD + 0x6c);
        // strtol uses the initial locale until the first locale change.
        let mbc = e.mem.u32(THREAD + 0x68);
        e.mem.set_u32(0x011c_2400, info);
        e.mem.set_u32(0x011c_2404, mbc);
        e.mem.set_u32(0x0126_fdf4, case.word(0));
        let table = e.mem.alloc(0x200);
        e.mem.set_u32(info + 0xac, 1);
        e.mem.set_u32(info + 0xc8, table);
        for ch in b'0'..=b'9' {
            e.mem.set_u16(table + u32::from(ch) * 2, 4);
        }
        for ch in b'A'..=b'F' {
            e.mem.set_u16(table + u32::from(ch) * 2, 1);
        }
        for page in [0x0120_2000, 0x011a_2000, 0x011a_7000, 0x0105_e000] {
            e.map(page, 0x1000);
        }
        write_cstr(e, 0x0120_2fa0, b"C:\\Prefs\\");
        let fname = alloc_cstr(e, b"FalloutPrefs.ini");
        e.mem.set_u32(0x011a_2ff8, fname);
        for i in 0..0x1cu32 {
            let name = alloc_cstr(e, format!("Key{i}").as_bytes());
            e.mem.set_u32(0x011a_7e60 + i * 4, name);
        }
        let this = alloc_sentinel(e, 0x1c10);
        let hits = lr.clone();
        let idx = Cell::new(0u32);
        e.register_double(0x00fd_f164, move |e, a| {
            let n = idx.get();
            idx.set(n + 1);
            hits.set(hits.get() + 1);
            if n % 2 == 0 {
                write_cstr(e, a[3], format!("{:08X}", 0x1122_3344u32 ^ n).as_bytes());
                ret(8)
            } else {
                ret(0)
            }
        });
        vec![this]
    })
    .run()
    .assert_same();
    assert!(load_reads.get() >= 28 && load_reads.get() % 28 == 0);
}

#[test]
fn joystick_object_mask_bit() {
    Diff::new(entry!(
        0x00a2_32d0,
        unplaced_b_g2::joystick_object_mask_bit(Ptr, i32, u32) -> u32
    ))
    .family(&DISPATCH)
    .inputs(&[Input::Of(&[0, 1, 2]), Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7])])
    .setup(|e, c| {
        let this = alloc_sentinel(e, 0x1900);
        e.mem.set_u32(this + 0x18b4, 0b0010_1011);
        e.mem.set_u32(this + 0x18bc, 0b0001_0100);
        e.mem.set_u32(this + 0x18c4, 0b0011_1111);
        vec![this, c.word(0), c.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn joystick_axis_mask_bit() {
    Diff::new(entry!(
        0x00a2_3490,
        unplaced_b_g2::joystick_axis_mask_bit(Ptr, i32, u32) -> u32
    ))
    .family(&DISPATCH)
    .inputs(&[Input::Of(&[0, 2]), Input::Of(&[0, 5, 31, 32, 37])])
    .setup(|e, c| {
        let this = alloc_sentinel(e, 0x1900);
        e.mem.set_u32(this + 0x18b8, 0x8000_0021);
        e.mem.set_u32(this + 0x18c8, 0x0000_0020);
        vec![this, c.word(0), c.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn joystick_bound_hat_key() {
    Diff::new(entry!(
        0x00a2_35f0,
        unplaced_b_g2::joystick_bound_hat_key(Ptr, i32, i32) -> i32
    ))
    .family(&DISPATCH)
    .inputs(&[
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1, 2, 3]),
        Input::Of(&[0xffff, 0x1234_ffff, 0, 4500, 9000, 27000, 31500]),
    ])
    .setup(|e, c| {
        let this = alloc_sentinel(e, 0x200);
        let joy = c.word(0);
        let slot = c.word(1);
        e.mem
            .set_u32(this + 0x34 + joy * 0xa0 + 0x20 + slot * 4, c.word(2));
        vec![this, joy, slot]
    })
    .run()
    .assert_same();
}

#[test]
fn joystick_set_range() {
    Diff::new(entry!(
        0x00a2_36f0,
        unplaced_b_g2::joystick_set_range(Ptr, i32, u32, u32) -> u32
    ))
    .family(&DISPATCH)
    .inputs(&[Input::Of(&[0, 2])])
    .setup(|e, c| {
        let this = alloc_sentinel(e, 0x40);
        let dev = make_vtable_obj(e, 0x10, &[(0x18, 0x0330_0300)]);
        e.mem.set_u32(this + 0x0c + c.word(0) * 4, dev);
        e.register(0x0330_0300, |e, a| {
            let min = e.mem.u32(a[2] + 0x10);
            let max = e.mem.u32(a[2] + 0x14);
            ret(min ^ max ^ e.mem.u32(a[2]))
        });
        vec![this, c.word(0), (-100i32) as u32, 100u32]
    })
    .run()
    .assert_same();
}

#[test]
fn controls_read_keyboard_event() {
    Diff::new(entry!(
        0x00a2_3820,
        unplaced_b_g2::controls_read_keyboard_event(Ptr, Ptr) -> u32
    ))
    .family(&DISPATCH)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, c| {
        let this = alloc_sentinel(e, 0x40);
        let out = alloc_sentinel(e, 4);
        let mode = c.word(0);
        if mode == 0 {
            e.mem.set_u32(this + 0x2c, 0);
        } else {
            let kb = make_vtable_obj(e, 0x10, &[(0x28, 0x0330_0310)]);
            e.mem.set_u32(this + 0x2c, kb);
            e.register_double(0x0330_0310, move |e, a| match mode {
                1 => ret(0x8007_001e),
                2 => {
                    e.mem.set_u32(a[3], 0);
                    ret(0)
                }
                3 => {
                    e.mem.set_u32(a[2], 0x1e);
                    e.mem.set_u32(a[2] + 4, 0x80);
                    e.mem.set_u32(a[3], 1);
                    ret(0)
                }
                _ => {
                    e.mem.set_u32(a[2], 0x2c);
                    e.mem.set_u32(a[2] + 4, 0x00);
                    e.mem.set_u32(a[3], 1);
                    ret(0)
                }
            });
        }
        vec![this, out]
    })
    .run()
    .assert_same();
}

#[test]
fn controls_translate_key_code() {
    Diff::new(entry!(
        0x00a2_38a0,
        unplaced_b_g2::controls_translate_key_code(u32, i32, i32) -> u32
    ))
    .family(&DISPATCH)
    .inputs(&[
        Input::Of(&[(-1i32) as u32, 0, 5, 255, 256]),
        Input::Of(&[0, 1, 0xff]),
        Input::Of(&[0, 1, 2, 3, 4, 5]),
    ])
    .setup(|e, c| {
        e.map(0x011a_7000, 0x1000);
        for (i, base) in [
            0x011a_7440u32,
            0x011a_7540,
            0x011a_7640,
            0x011a_7740,
            0x011a_7840,
            0x011a_7940,
            0x011a_7a40,
            0x011a_7b40,
            0x011a_7c40,
            0x011a_7d40,
        ]
        .iter()
        .enumerate()
        {
            for idx in [0u32, 5, 255] {
                e.mem
                    .set_u8(base + idx, ((i as u8 + 1) * 17).wrapping_add(idx as u8));
            }
        }
        let lang = c.word(2);
        e.mem.set_u32(0x011a_7ed0, lang);
        vec![0x1234_5678, c.word(0), c.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn controls_recreate_mouse() {
    Diff::new(entry!(
        0x00a2_3c00,
        unplaced_b_g2::controls_recreate_mouse(Ptr, u8)
    ))
    .family(&DISPATCH)
    .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Flag])
    .setup(|e, c| {
        let this = alloc_sentinel(e, 0x40);
        e.mem.set_u32(this + 0x04, 0x18);
        let mode = c.word(0);
        if mode == 0 {
            e.mem.set_u32(this + 0x30, 0);
            return vec![this, c.word(1)];
        }
        let old = make_vtable_obj(e, 0x10, &[(0x20, 0x0330_0320), (0x08, 0x0330_0324)]);
        let alt_old = make_vtable_obj(e, 0x10, &[(0x08, 0x0330_0324)]);
        let created = make_vtable_obj(e, 0x10, &[(0x34, 0x0330_0328), (0x2c, 0x0330_032c)]);
        let alt_new = make_vtable_obj(e, 0x10, &[(0x2c, 0x0330_032c)]);
        let di = make_vtable_obj(e, 0x10, &[(0x0c, 0x0330_0330)]);
        e.mem.set_u32(this + 0x08, di);
        e.mem.set_u32(this + 0x30, old);
        e.register_double(0x0330_0320, move |e, _| {
            if mode == 3 {
                e.mem.set_u32(this + 0x30, alt_old);
            }
            ret(0)
        });
        e.register(0x0330_0324, |_, _| ret(0));
        e.register_double(0x0330_0330, move |e, a| {
            if mode == 1 {
                return ret(0x8000_4005);
            }
            e.mem.set_u32(a[2], created);
            ret(0)
        });
        e.register(0x00fd_f2fc, |_, _| ret(0x0077_0088));
        e.register_double(0x0330_0328, move |e, _| {
            if mode == 3 {
                e.mem.set_u32(this + 0x04, 0x40);
                e.mem.set_u32(this + 0x30, alt_new);
            }
            ret(0)
        });
        e.register(0x0330_032c, |_, _| ret(0));
        vec![this, c.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn controls_enum_joystick_callback() {
    Diff::new(entry!(
        0x00a2_4830,
        unplaced_b_g2::controls_enum_joystick_callback(Ptr, Ptr) -> u32
    ))
    .family(&DISPATCH)
    .family(&engine_typed::crt::CRT)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c| {
        e.map(0x0101_e000, 0x1000);
        e.map(0x0102_f000, 0x1000);
        e.mem.set_u64(0x0102_f078, 10_000.0f64.to_bits());
        let mode = c.word(0);
        let dead_zone = match mode {
            1 => 0x3dcc_cccd, // 0.1f32 (real .rdata)
            2 => 0x3e0c_cccd, // 0.1375f32
            3 => 0x7f80_0013, // signaling NaN
            _ => 0x3dcc_cccd,
        };
        e.mem.set_u32(0x0101_e2bc, dead_zone);
        let info = alloc_sentinel(e, 0x244);
        e.mem.set_u32(
            info + 0x24,
            match mode {
                0 => 0x11,
                1 => 0x14,
                _ => 0x15,
            },
        );
        let this = alloc_sentinel(e, 0x1900);
        e.mem.set_u32(this + 0x18f4, if mode == 2 { 7 } else { 0 });
        let dev = make_vtable_obj(
            e,
            0x20,
            &[
                (0x0c, 0x0330_0340),
                (0x10, 0x0330_0340),
                (0x18, 0x0330_0340),
                (0x2c, 0x0330_0340),
                (0x34, 0x0330_0340),
            ],
        );
        let di = make_vtable_obj(e, 0x20, &[(0x0c, 0x0330_0344)]);
        e.mem.set_u32(this + 0x08, di);
        e.register(0x0330_0340, |_, _| ret(0));
        e.register_double(0x0330_0344, move |e, a| {
            e.mem.set_u32(a[2], dev);
            ret(0)
        });
        e.register(0x00fd_f2fc, |_, _| ret(0x9988));

        vec![info, this]
    })
    .run()
    .assert_same();
}

#[test]
fn controls_enum_object_callback() {
    Diff::new(entry!(
        0x00a2_4a30,
        unplaced_b_g2::controls_enum_object_callback(Ptr, Ptr) -> u32
    ))
    .family(&DISPATCH)
    .family(&engine_typed::crt::CRT)
    .inputs(&[
        Input::Of(&[0, 1, 2, 3, 4, 5, 6]),
        Input::Of(&[0x0000_0000, 0x0000_0304, 0x0000_1f08, 0x0000_250c]),
    ])
    .setup(|e, c| {
        e.map(0x0110_0000, 0x1000);
        let guids = [
            0x0110_0ee4u32,
            0x0110_0ef4,
            0x0110_0f04,
            0x0110_0f14,
            0x0110_0f24,
            0x0110_0f34,
        ];
        for (i, &g) in guids.iter().enumerate() {
            for w in 0..4u32 {
                e.mem.set_u32(g + w * 4, 0x1000 + (i as u32) * 16 + w);
            }
        }
        let obj = alloc_sentinel(e, 0x20);
        let which = c.word(0) as usize;
        for w in 0..4u32 {
            let val = if which < 6 {
                0x1000 + (which as u32) * 16 + w
            } else {
                0x9999 + w
            };
            e.mem.set_u32(obj + 4 + w * 4, val);
        }
        e.mem.set_u32(obj + 0x18, c.word(1));
        let masks = e.mem.alloc(8);
        e.mem.set_u32(masks, 0x0001_0000);
        e.mem.set_u32(masks + 4, 0x0000_0002);
        vec![obj, masks]
    })
    .run()
    .assert_same();
}

#[test]
fn controls_set_joysticks_enabled() {
    let release_hits = Rc::new(Cell::new(0usize));
    let rh = release_hits.clone();
    Diff::new(entry!(
        0x00a2_52d0,
        unplaced_b_g2::controls_set_joysticks_enabled(Ptr, u8)
    ))
    .family(&DISPATCH)
    .family(&engine_typed::crt::CRT)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(move |e, c| {
        let this = alloc_sentinel(e, 0x1900);
        let mode = c.word(0);
        let di = make_vtable_obj(e, 0x20, &[(0x10, 0x0330_0350)]);
        e.mem.set_u32(this + 0x08, di);
        e.mem
            .set_u32(this + 0x04, if mode == 0 { 0x11 } else { 0x10 });
        if mode == 0 {
            e.mem.set_u32(this + 0x18f4, 3);
            for i in 0..3u32 {
                let d = make_vtable_obj(e, 0x10, &[(0x20, 0x0330_0354), (0x08, 0x0330_0358)]);
                e.mem.set_u32(this + 0x0c + i * 4, d);
            }
        } else {
            e.mem.set_u32(this + 0x18f4, 0);
        }
        e.register_double(0x0330_0350, move |e, a| {
            if mode == 2 {
                e.mem.set_u32(a[3] + 0x18f4, 2);
            }
            ret(0)
        });
        e.register(0x0330_0354, |_, _| ret(0));
        let hits = rh.clone();
        e.register_double(0x0330_0358, move |_, _| {
            hits.set(hits.get() + 1);
            ret(0)
        });
        vec![this, u32::from(mode != 0)]
    })
    .run()
    .assert_same();
    assert!(release_hits.get() >= 3);
}

#[test]
fn controls_reset_bindings() {
    Diff::new(entry!(
        0x00a2_4b70,
        unplaced_b_g2::controls_reset_bindings(Ptr, i32)
    ))
    .family(&DISPATCH)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4]), Input::Flag])
    .setup(|e, c| {
        let this = alloc_sentinel(e, 0x1c10);
        e.mem.set_u32(this + 4, c.word(1));
        vec![this, c.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn controls_unbind_key() {
    Diff::new(entry!(
        0x00a2_4eb0,
        unplaced_b_g2::controls_unbind_key(Ptr, i32, u32)
    ))
    .family(&DISPATCH)
    .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Of(&[0x1e, 0x99])])
    .setup(|e, c| {
        let this = alloc_sentinel(e, 0x1c10);
        let dev = c.word(0);
        e.mem.set_u8(this + 0x1b94 + dev * 0x1c + 2, 0x1e);
        e.mem.set_u8(this + 0x1b94 + dev * 0x1c + 15, 0x1e);
        e.mem.set_u8(this + 0x1b94 + dev * 0x1c + 27, 0x1e);
        vec![this, dev, c.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn controls_swap_bind_key() {
    Diff::new(entry!(
        0x00a2_4fc0,
        unplaced_b_g2::controls_swap_bind_key(Ptr, i32, i32, u8) -> bool
    ))
    .family(&DISPATCH)
    .inputs(&[
        Input::Of(&[0, 1, 3]),
        Input::Of(&[1, 6, 7, 0x0a, 0x11, 0x12, 0x29, 0x2b, 0x3b, 0xb7, 0xc7]),
    ])
    .setup(|e, c| {
        let this = alloc_sentinel(e, 0x1c10);
        let dev = c.word(0);
        let key = c.word(1);
        e.mem.set_u8(this + 0x1b94 + dev * 0x1c + 4, 0x44);
        e.mem.set_u8(this + 0x1b94 + dev * 0x1c + 9, key as u8);
        vec![this, 4, dev, key]
    })
    .run()
    .assert_same();
}

#[test]
fn controls_assign_key() {
    Diff::new(entry!(
        0x00a2_5180,
        unplaced_b_g2::controls_assign_key(Ptr, i32, i32, u8)
    ))
    .family(&DISPATCH)
    .inputs(&[Input::Of(&[0, 1]), Input::Of(&[1, 0x1e, 0x29, 0xb7])])
    .setup(|e, c| {
        let this = alloc_sentinel(e, 0x1c10);
        let dev = c.word(0);
        let key = c.word(1);
        e.mem.set_u8(this + 0x1b94 + dev * 0x1c + 1, key as u8);
        vec![this, 5, dev, key]
    })
    .run()
    .assert_same();
}

#[test]
fn controls_poll_rebind() {
    Diff::new(entry!(
        0x00a2_51e0,
        unplaced_b_g2::controls_poll_rebind(Ptr, i32) -> bool
    ))
    .family(&DISPATCH)
    .family(&engine_typed::game_update::GAME_UPDATE)
    .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Of(&[(-1i32) as u32, 6])])
    .setup(|e, c| {
        let this = alloc_sentinel(e, 0x1c10);
        e.mem.set_u32(this + 0x1b8c, 3);
        e.mem.set_u32(this + 0x1b4c, 0);
        for i in 0..8u32 {
            e.mem.set_u8(this + 0x1b30 + i, 0);
            e.mem.set_u8(this + 0x1b44 + i, 0);
        }
        let mode = c.word(0);
        if mode == 1 {
            let kb = make_vtable_obj(e, 0x10, &[(0x28, 0x0330_0360)]);
            e.mem.set_u32(this + 0x2c, kb);
            e.register(0x0330_0360, |e, a| {
                e.mem.set_u32(a[2], 0x20);
                e.mem.set_u32(a[2] + 4, 0x80);
                e.mem.set_u32(a[3], 1);
                ret(0)
            });
        } else {
            e.mem.set_u32(this + 0x2c, 0);
            if mode == 2 {
                e.mem.set_u8(this + 0x1b30 + 2, 0x80);
            } else if mode == 3 {
                e.mem.set_u8(this + 0x1b30 + 3, 0x80);
            }
        }
        vec![this, c.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn bool_key_load_binary() {
    Diff::new(entry!(
        0x00a2_9580,
        unplaced_b_g2::bool_key_load_binary(Ptr, Ptr)
    ))
    .family(&DISPATCH)
    .inputs(&[Input::Of(&[0, 1, 0x5a])])
    .setup(|e, c| {
        let key = alloc_sentinel(e, 0x10);
        let stream = alloc_sentinel(e, 0x260);
        let input = alloc_sentinel(e, 0x10);
        e.mem.set_u32(input + 4, 100);
        e.mem.set_u32(input + 8, 0x0330_0400);
        e.mem.set_u32(stream + 0x24c, input);
        let flag_byte = c.word(0) as u8;
        e.register_double(0x0330_0400, move |e, a| {
            if a[2] == 4 {
                e.mem.set_u32(a[1], 1.75f32.to_bits());
                ret(4)
            } else {
                e.mem.set_u8(a[1], flag_byte);
                ret(1)
            }
        });
        vec![key, stream]
    })
    .run()
    .assert_same();
}

#[test]
fn bool_key_save_binary() {
    Diff::new(entry!(
        0x00a2_95f0,
        unplaced_b_g2::bool_key_save_binary(Ptr, Ptr)
    ))
    .family(&DISPATCH)
    .family(&engine_typed::anim_keys::ANIM_KEYS)
    .inputs(&[Input::Of(&[0, 1, 0x5a])])
    .setup(|e, c| {
        let key = alloc_sentinel(e, 0x10);
        e.mem.set_u32(key, 2.625f32.to_bits());
        e.mem.set_u8(key + 4, c.word(0) as u8);
        let stream = alloc_sentinel(e, 0x260);
        let output = alloc_sentinel(e, 0x10);
        e.mem.set_u32(output + 4, 40);
        e.mem.set_u32(output + 0xc, 0x0330_0410);
        e.mem.set_u32(stream + 0x250, output);
        e.register(0x0330_0410, |_, a| ret(a[2]));
        vec![stream, key]
    })
    .run()
    .assert_same();
}

#[test]
fn fixed_string_equals_cstr() {
    Diff::new(entry!(
        0x00a3_05e0,
        unplaced_b_g2::fixed_string_equals_cstr(Ptr, Ptr) -> bool
    ))
    .family(&DISPATCH)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6])])
    .setup(|e, c| {
        let holder = alloc_sentinel(e, 4);
        let a = alloc_cstr(e, b"Mojave");
        let b = alloc_cstr(e, b"Mojave");
        let d = alloc_cstr(e, b"MojaveX");
        let f = alloc_cstr(e, b"Mojaxe");
        let empty1 = alloc_cstr(e, b"");
        let empty2 = alloc_cstr(e, b"");
        let (own, other) = match c.word(0) {
            0 => (0, 0),
            1 => (a, a),
            2 => (0, b),
            3 => (a, 0),
            4 => (a, b),
            5 => (a, d),
            6 => (a, f),
            _ => (empty1, empty2),
        };
        e.mem.set_u32(holder, own);
        vec![holder, other]
    })
    .run()
    .assert_same();
}

#[test]
fn global_string_hash() {
    Diff::new(entry!(
        0x00a5_b270,
        unplaced_b_g2::global_string_hash(Ptr, u32) -> u32
    ))
    .family(&DISPATCH)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
    .setup(|e, c| {
        let samples: [&[u8]; 6] = [
            b"",
            b"A",
            b"abc",
            b"abcd",
            b"abcde",
            &[0x80, 0xff, 0x41, 0x7f, 0xfe, 0x01, 0x99, 0xaa, 0x55],
        ];
        let s = samples[c.word(0) as usize];
        let addr = alloc_cstr(e, s);
        vec![addr, s.len() as u32]
    })
    .run()
    .assert_same();
}

#[test]
fn global_string_table_find() {
    Diff::new(entry!(
        0x00a5_b300,
        unplaced_b_g2::global_string_table_find(Ptr, Ptr, u32) -> Ptr
    ))
    .family(&DISPATCH)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c| {
        let table = alloc_sentinel(e, 0x2100);
        for b in 0..0x201u32 {
            e.mem.set_u16(table + b * 0x10 + 0xa, 0);
        }
        e.register(0x00fd_f05c, |_, _| ret(0));
        e.register(0x00fd_f100, |_, _| ret(0));
        let query = alloc_cstr(e, b"Courier");
        let idx = unplaced_b_g2::global_string_hash(e, Ptr::new(query), 7);
        let bucket = table + idx * 0x10;
        let mode = c.word(0);
        if mode != 0 {
            let other_len_blk = e.mem.alloc(16);
            e.mem.set_u32(other_len_blk + 4, 5);
            write_cstr(e, other_len_blk + 8, b"Other");
            let other_txt_blk = e.mem.alloc(16);
            e.mem.set_u32(other_txt_blk + 4, 7);
            write_cstr(e, other_txt_blk + 8, b"CourieZ");
            let match_blk = e.mem.alloc(16);
            e.mem.set_u32(match_blk + 4, 7);
            write_cstr(e, match_blk + 8, b"Courier");
            let arr = e.mem.alloc(16);
            e.mem.set_u32(arr, 0);
            e.mem.set_u32(arr + 4, other_len_blk + 8);
            e.mem.set_u32(arr + 8, other_txt_blk + 8);
            e.mem.set_u32(
                arr + 12,
                match mode {
                    1 => query,
                    2 => match_blk + 8,
                    _ => 0,
                },
            );
            e.mem.set_u32(bucket + 4, arr);
            e.mem.set_u16(bucket + 0xa, 4);
        }
        vec![table, query, 7]
    })
    .run()
    .assert_same();
}

#[test]
fn global_string_table_free_unused() {
    let freed_count = Rc::new(Cell::new(0usize));
    let fc = freed_count.clone();
    Diff::new(entry!(
        0x00a5_b3c0,
        unplaced_b_g2::global_string_table_free_unused(Ptr)
    ))
    .family(&DISPATCH)
    .inputs(&[Input::Flag])
    .setup(move |e, c| {
        let table = alloc_sentinel(e, 0x2100);
        for b in 0..0x201u32 {
            e.mem.set_u16(table + b * 0x10 + 0xa, 0);
            e.mem.set_u16(table + b * 0x10 + 0xc, 0);
        }
        let b0 = table + 3 * 0x10;
        let arr = e.mem.alloc(16);
        let dead1 = e.mem.alloc(16);
        e.mem.set_u32(dead1, 0);
        let live = e.mem.alloc(16);
        e.mem.set_u32(live, 2);
        let dead2 = e.mem.alloc(16);
        e.mem.set_u32(dead2, 0);
        e.mem.set_u32(arr, 0);
        e.mem.set_u32(arr + 4, dead1 + 8);
        e.mem.set_u32(arr + 8, live + 8);
        e.mem.set_u32(arr + 12, dead2 + 8);
        e.mem.set_u32(b0 + 4, arr);
        e.mem.set_u16(b0 + 0xa, 4);
        e.mem.set_u16(b0 + 0xc, 3);
        e.register(0x00fd_f05c, |_, _| ret(0));
        e.register(0x00fd_f100, |_, _| ret(0));
        let shrink = c.word(0) != 0;
        let hits = fc.clone();
        install_allocator(e);
        e.register_double(FREE_SLOT, move |e, a| {
            hits.set(hits.get() + 1);
            if shrink && a[1] == dead2 {
                e.mem.set_u16(b0 + 0xa, 2);
            }
            ret(0)
        });
        vec![table]
    })
    .run()
    .assert_same();
    assert!(freed_count.get() >= 2);
}

#[test]
fn global_string_table_destruct() {
    let bucket_frees = Rc::new(Cell::new(0usize));
    let bf = bucket_frees.clone();
    Diff::new(entry!(
        0x00a5_b470,
        unplaced_b_g2::global_string_table_destruct(Ptr)
    ))
    .family(&DISPATCH)
    .setup(move |e, _| {
        let table = alloc_sentinel(e, 0x2100);
        for b in 0..0x201u32 {
            e.mem.set_u32(table + b * 0x10 + 4, 0x5000_0000 + b * 4);
        }
        e.register(0x00fd_f058, |_, _| ret(0));
        let hits = bf.clone();
        install_allocator(e);
        e.register_double(FREE_SLOT, move |_, _| {
            hits.set(hits.get() + 1);
            ret(0)
        });
        vec![table]
    })
    .run()
    .assert_same();
    assert!(bucket_frees.get() >= 0x201 && bucket_frees.get() % 0x201 == 0);
}

#[test]
fn global_string_table_construct() {
    Diff::new(entry!(
        0x00a5_b530,
        unplaced_b_g2::global_string_table_construct(Ptr) -> Ptr
    ))
    .family(&DISPATCH)
    .setup(|e, _| {
        let table = alloc_sentinel(e, 0x2100);
        e.register(0x00fd_f054, |_, _| ret(0));
        vec![table]
    })
    .run()
    .assert_same();
}

#[test]
fn texture_palette_clear_all() {
    let tex_clears = Rc::new(Cell::new(0usize));
    let tc = tex_clears.clone();
    Diff::new(entry!(
        0x00a6_2030,
        unplaced_b_g2::texture_palette_clear_all()
    ))
    .family(&DISPATCH)
    .family(&leaf::LEAVES)
    .family_with_doubles(&engine_typed::render::RENDER)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(move |e, c| {
        e.map(0x011f_4000, 0x1000);
        let mode = c.word(0);
        e.register(0x00fd_f1d0, |_, _| ret(0x777));
        e.register(0x00fd_f1bc, |e, a| {
            let old = e.mem.u32(a[0]);
            if old == a[2] {
                e.mem.set_u32(a[0], a[1]);
            }
            ret(old)
        });
        e.register(0x00a6_15c0, |_, _| ret(0));
        let hits = tc.clone();
        e.register_double(0x00a6_1ec0, move |_, _| {
            hits.set(hits.get() + 1);
            ret(0)
        });
        if mode == 0 {
            e.mem.set_u32(0x011f_4468, 0);
        } else {
            let entries = alloc_sentinel(e, 0x4e20);
            let obj = alloc_sentinel(e, 0x20);
            e.mem.set_u32(0x011f_4464, entries);
            e.mem.set_u32(0x011f_4468, obj);
            if mode == 1 {
                e.mem.set_u32(0x011f_4480, 0);
                e.mem.set_u32(0x011f_4484, 0);
            } else {
                e.mem.set_u32(0x011f_4480, 0x777);
                e.mem.set_u32(0x011f_4484, 1);
            }
        }
        vec![]
    })
    .run()
    .assert_same();
    assert!(tex_clears.get() >= 7 && tex_clears.get() % 7 == 0);
}

#[test]
fn ni_block_holder_scalar_delete() {
    Diff::new(entry!(
        0x00a6_4470,
        unplaced_b_g2::ni_block_holder_scalar_delete(Ptr, u32) -> Ptr
    ))
    .family(&DISPATCH)
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        let obj = alloc_sentinel(e, 0x10);
        e.mem.set_u32(obj + 4, 0x4444_5555);
        install_allocator(e);
        e.register(0x00aa_4060, |_, _| ret(0));
        vec![obj, c.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn fixed_string_array_free() {
    let dec_hits = Rc::new(Cell::new(0usize));
    let dh = dec_hits.clone();
    Diff::new(entry!(
        0x00a6_44a0,
        unplaced_b_g2::fixed_string_array_free(Ptr)
    ))
    .family(&DISPATCH)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(move |e, c| {
        e.map(0x0109_b000, 0x1000);
        let empty = 0x5555_0008;
        e.mem.set_u32(0x0109_b220, empty);
        let hits = dh.clone();
        e.register_double(0x00fd_f1c4, move |_, _| {
            hits.set(hits.get() + 1);
            ret(1)
        });
        e.register(0x00aa_4060, |_, _| ret(0));
        match c.word(0) {
            0 => vec![0],
            1 => {
                let blk = e.mem.alloc(4);
                e.mem.set_u32(blk, 0);
                vec![blk + 4]
            }
            _ => {
                let blk = e.mem.alloc(20);
                e.mem.set_u32(blk, 4);
                e.mem.set_u32(blk + 4, 0x6000_0010);
                e.mem.set_u32(blk + 8, empty);
                e.mem.set_u32(blk + 12, 0x6000_0020);
                e.mem.set_u32(blk + 16, 0x6000_0030);
                vec![blk + 4]
            }
        }
    })
    .run()
    .assert_same();
    assert!(dec_hits.get() >= 3);
}

#[test]
fn agd_stream_component_sizes() {
    Diff::new(entry!(
        0x00a7_2330,
        unplaced_b_g2::agd_stream_component_sizes(u32, u32, u32, u32)
    ))
    .family(&DISPATCH)
    .inputs(&[Input::Of(&[
        0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24,
        25, 26, 27, 28, 29, 30, 31, 32, 33,
    ])])
    .setup(|e, c| {
        let this = alloc_sentinel(e, 0x10);
        e.mem.set_u32(this + 4, c.word(0));
        let out = alloc_sentinel(e, 0x40);
        let index = e.mem.alloc(4);
        e.mem.set_u32(index, 2);
        vec![this, out, index, 0xdead_beef]
    })
    .run()
    .assert_same();
}

#[test]
fn agd_data_block_is_equal() {
    Diff::new(entry!(
        0x00a7_2440,
        unplaced_b_g2::agd_data_block_is_equal(u32, u32) -> bool
    ))
    .family(&DISPATCH)
    .inputs(&[
        Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 11]),
        Input::Of(&[0, 1, 2, 3, 4, 5]),
    ])
    .setup(|e, c| {
        let size = c.word(0);
        let mode = c.word(1);
        let a = alloc_sentinel(e, 0x10);
        let b = alloc_sentinel(e, 0x10);
        let buf_a = alloc_sentinel(e, size.max(16));
        let buf_b = alloc_sentinel(e, size.max(16));
        for i in 0..size {
            let v = (i as u8).wrapping_mul(13).wrapping_add(5);
            e.mem.set_u8(buf_a + i, v);
            e.mem.set_u8(buf_b + i, v);
        }
        e.mem.set_u32(a + 4, size);
        e.mem.set_u32(a + 8, buf_a);
        e.mem
            .set_u32(b + 4, if mode == 1 { size + 1 } else { size });
        e.mem.set_u32(b + 8, buf_b);
        if mode >= 2 && size > 0 {
            let diff_at = match mode {
                2 => 0,
                3 => 1.min(size - 1),
                4 => 2.min(size - 1),
                _ => size - 1,
            };
            let cur = e.mem.u8(buf_b + diff_at);
            e.mem.set_u8(buf_b + diff_at, cur ^ 0x55);
        }
        vec![a, b]
    })
    .run()
    .assert_same();
}

fn trig_world(e: &mut Engine, skip_math_exit: bool) {
    for page in [
        0x0109_e000,
        0x010f_2000,
        0x011a_b000,
        0x011f_4000,
        0x011f_5000,
        0x0126_f000,
        0x0127_0000,
    ] {
        e.map(page, 0x1000);
    }
    e.mem.set_u16(0x010f_2a98, 0x027f);
    e.mem.set_u32(0x0127_0a64, 0);
    e.mem.set_u32(0x0126_fd90, u32::from(skip_math_exit));
    e.mem.set_u32(0x011a_b3fc, 0x40c9_0fdb);
    e.mem.set_u64(0x0109_e268, 0x3f60_0000_0000_0000);
    for i in 0..512 {
        e.mem.set_u32(0x011f_4ae0 + 4 * i, 0x6b6b_6b6b);
        e.mem.set_u32(0x011f_52e0 + 4 * i, 0x6b6b_6b6b);
    }
}

#[test]
fn init_sin_cos_tables() {
    let report = Diff::new(entry!(0x00a8_13c0, unplaced_b_g2::init_sin_cos_tables()))
        .family(&DISPATCH)
        .family(&engine_typed::crt::CRT)
        .family(&leaf::LEAVES)
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            trig_world(e, true);
            if c.word(0) != 0 {
                e.mem.set_u32(0x011a_b3fc, 5.713_189f32.to_bits());
                e.mem.set_u64(0x0109_e268, 0.002_317_9f64.to_bits());
            }
            vec![]
        })
        .run();
    report.assert_same();
    // Each table element calls sine and cosine, each with its exponent helper and x87 body.
    assert_eq!(report.direct_calls, report.direct_runs * 512 * 2 * 3);
}

#[test]
fn trig_tables_with_crt() {
    Diff::new(entry!(0x00a8_13c0, unplaced_b_g2::init_sin_cos_tables()))
        .family(&DISPATCH)
        .family(&engine_typed::crt::CRT)
        .family(&leaf::LEAVES)
        .control_words(ROUNDING_BY_THREAD)
        .setup(|e, _| {
            thread_data(e, 0);
            trig_world(e, false);
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn compare_string_ptrs() {
    Diff::new(entry!(
        0x00a8_6280,
        unplaced_b_g2::compare_string_ptrs(u32, u32) -> i32
    ))
    .family(&DISPATCH)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7])])
    .setup(|e, c| {
        let p = |e: &mut Engine, s: &[u8]| {
            let text = alloc_cstr(e, s);
            let slot = e.mem.alloc(4);
            e.mem.set_u32(slot, text);
            slot
        };
        match c.word(0) {
            0 => vec![0, p(e, b"a")],
            1 => vec![p(e, b"a"), 0],
            2 => vec![p(e, b""), p(e, b"")],
            3 => vec![p(e, b"abc"), p(e, b"abc")],
            4 => vec![p(e, b"abcd"), p(e, b"abcd")],
            5 => vec![p(e, b"abXd"), p(e, b"abYd")],
            6 => vec![p(e, b"aXcd"), p(e, b"aYcd")],
            _ => vec![p(e, &[0x80, 0x41]), p(e, &[0x7f, 0x41])],
        }
    })
    .run()
    .assert_same();
}

#[test]
fn quaternion_exp() {
    Diff::new(entry!(
        0x00a8_8970,
        unplaced_b_g2::quaternion_exp(Ptr, Ptr) -> Ptr
    ))
    .family(&DISPATCH)
    .family(&engine_typed::crt::CRT)
    .family(&leaf::LEAVES)
    .family(&engine_typed::anim_keys::ANIM_KEYS)
    .ignore_calls(&[0x00ed_2808, 0x00ec_605d])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, c| {
        thread_data(e, 0);
        e.map(0x0109_c000, 0x1000);
        // Real .rdata constant 0.001f32
        e.mem.set_u32(0x0109_c9c0, 0x3a83_126f);
        let result = alloc_sentinel(e, 0x10);
        let q = alloc_sentinel(e, 0x10);
        let (x, y, z): (f32, f32, f32) = match c.word(0) {
            // Small angle: |sin(angle)| < 0.001 -> scale = 1.0
            0 => (0.000_173, -0.000_229, 0.000_311),
            // Normal angle 1
            1 => (0.371_25, -0.619_75, 0.283_5),
            // Normal angle 2
            2 => (-1.137_2, 0.773_4, -0.491_8),
            3 => (0.913_7, 0.841_3, -0.629_1),
            _ => (f32::from_bits(0x5f00_0000), 0.0, 0.0),
        };
        e.mem.set_u32(q, 0.4321f32.to_bits());
        e.mem.set_u32(q + 4, x.to_bits());
        e.mem.set_u32(q + 8, y.to_bits());
        e.mem.set_u32(q + 0xc, z.to_bits());
        vec![result, q]
    })
    .run()
    .assert_same();
}

#[test]
fn skin_build_vertex_weights() {
    Diff::new(entry!(
        0x00a8_4810,
        unplaced_b_g2::skin_build_vertex_weights(u32, u32, u32) -> u32
    ))
    .family(&DISPATCH)
    .family(&engine_typed::nimain::NIMAIN)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        let mode = c.word(0);
        let skin = alloc_sentinel(e, 0x50);
        let bones = alloc_sentinel(e, 2 * 0x4c);
        let w0 = alloc_sentinel(e, 3 * 8);
        e.mem.set_u16(w0, 0);
        e.mem.set_u32(w0 + 4, 0.375f32.to_bits());
        e.mem.set_u16(w0 + 8, 1);
        e.mem.set_u32(w0 + 12, 0.625f32.to_bits());
        e.mem.set_u16(w0 + 16, 0);
        e.mem.set_u32(w0 + 20, 0x7f80_0007); // sNaN quieted by x87 load/store
        let w1 = alloc_sentinel(e, 2 * 8);
        e.mem.set_u16(w1, 0);
        e.mem.set_u32(w1 + 4, 0.213f32.to_bits());
        e.mem.set_u16(w1 + 8, 1);
        e.mem.set_u32(w1 + 12, 0.417f32.to_bits());

        e.mem.set_u32(bones + 0x44, w0);
        e.mem.set_u16(bones + 0x48, if mode == 0 { 0 } else { 3 });
        e.mem.set_u32(bones + 0x4c + 0x44, w1);
        e.mem
            .set_u16(bones + 0x4c + 0x48, if mode == 0 { 0 } else { 2 });

        e.mem.set_u32(skin + 0x40, bones);
        e.mem.set_u32(skin + 0x44, if mode == 0 { 0 } else { 2 });

        e.register(0x00aa_3e40, |e, a| ret(alloc_sentinel(e, a[1].max(4))));
        e.register(0x00aa_4060, |_, _| ret(0));
        install_allocator(e);
        // mode 0: count=0; mode 1: count=2 (all vertices weighted); mode 2: count=3 (vertex 2 empty -> cleanup + 0)
        let count = match mode {
            0 => 0,
            1 => 2,
            _ => 3,
        };
        vec![0x1111, count, skin]
    })
    .run()
    .assert_same();
}

#[test]
fn skin_partition_make_partitions() {
    Diff::new(entry!(
        0x00a8_4980,
        unplaced_b_g2::skin_partition_make_partitions(
            u32, u32, u32, u32, u32, u32, u32, u32, u32
        ) -> bool
    ))
    .family(&DISPATCH)
    .family_with_doubles(&engine_typed::nimain::NIMAIN)
    .family(&engine_typed::crt::CRT)
    .family(&engine_typed::geometry::GEOMETRY)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c| {
        let mode = c.word(0);
        let this = alloc_sentinel(e, 0x20);
        let geom = make_vtable_obj(e, 0x50, &[(0xac, 0x0330_0810)]);
        e.map(0x0101_5000, 0x1000);
        e.mem.set_f32(0x0101_5f5c, -f32::MAX);
        e.register(0x0330_0810, |e, a| {
            assert!(a[1] < 3);
            e.mem.set_u16(a[2], 0);
            e.mem.set_u16(a[3], 1);
            e.mem.set_u16(a[4], 2);
            ret(0)
        });
        let skin = alloc_sentinel(e, 0x50);
        e.mem.set_u16(geom + 8, 3);
        e.mem.set_u16(geom + 0x40, if mode == 2 { 2 } else { 3 });
        let bones = e.mem.alloc(2 * 0x4c);
        e.mem.set_u32(skin + 0x40, bones);
        e.mem.set_u32(skin + 0x44, 2);
        for bone in 0..2 {
            let weights = e.mem.alloc(3 * 8);
            for (vertex, weight) in (0u32..).zip([0.213f32, 0.687, 0.339]) {
                e.mem.set_u16(weights + vertex * 8, vertex as u16);
                e.mem.set_f32(
                    weights + vertex * 8 + 4,
                    if bone == 0 { weight } else { 1.0 - weight },
                );
            }
            e.mem.set_u32(bones + bone * 0x4c + 0x44, weights);
            e.mem
                .set_u16(bones + bone * 0x4c + 0x48, if mode == 0 { 2 } else { 3 });
        }
        let entries = alloc_sentinel(e, 16);
        let words = alloc_sentinel(e, 16);
        let flags = alloc_sentinel(e, 16);
        for i in 0..3u32 {
            e.mem.set_u32(entries + i * 4, 0x100 + i);
        }

        install_allocator(e);
        e.register(0x00aa_3e40, |e, a| ret(alloc_sentinel(e, a[1].max(4))));
        e.register(0x00aa_4060, |_, _| ret(0));
        e.register_double(0x00a8_33b0, move |_, _| ret(u32::from(mode != 1)));
        // Supply three sorted bone sets. In mode 2 no triangle belongs to
        // the middle partition, so the real fill and compaction move the last one.
        e.register_double(0x00a8_4310, move |e, a| {
            let arr = e.mem.alloc(12);
            let owners = e.mem.alloc(12);
            for i in 0..3u32 {
                let item = alloc_sentinel(e, 0x10);
                let ids = e.mem.alloc(4);
                e.mem.set_u16(ids, 0);
                e.mem.set_u16(ids + 2, 1);
                e.mem.set_u32(item, ids);
                e.mem.set_u32(item + 4, 2);
                e.mem.set_u32(item + 8, if i == 2 { 1 } else { 2 });
                e.mem.set_u16(item + 0xc, (0x10 + i) as u16);
                e.mem.set_u32(arr + i * 4, item);
                e.mem
                    .set_u32(owners + i * 4, if mode == 2 && i == 1 { 2 } else { i });
            }
            e.mem.set_u32(a[5], arr);
            e.mem.set_u32(a[5] + 8, 3);
            e.mem.set_u32(a[6], owners);
            e.mem.set_u32(a[0] + 8, 3);
            ret(1)
        });

        let (first, second, e_p, w_p, f_p) = match mode {
            3 => (0x0000_0004, 0x0000_0004, 0, 0, 0),
            _ => (0x00aa_0004, 0x00bb_0003, entries, words, flags),
        };
        vec![this, geom, skin, first, second, 1, e_p, w_p, f_p]
    })
    .run()
    .assert_same();
}

#[test]
fn noop_8_words() {
    Diff::new(entry!(
        0x00a8_5510,
        unplaced_b_g2::noop_8_words(u32, u32, u32, u32, u32, u32, u32, u32, u32)
    ))
    .family(&DISPATCH)
    .setup(|_, _| vec![1, 2, 3, 4, 5, 6, 7, 8, 9])
    .run()
    .assert_same();
}

fn install_unitize_table(e: &mut Engine) {
    // UnitizeVectors looks up the high mantissa bits of the square root.
    let table = e.mem.alloc(0x400);
    for index in 0..256u32 {
        let input = f32::from_bits(0x3f80_0000 + (index << 16));
        e.mem
            .set_u32(table + 4 * index, input.sqrt().to_bits() & 0x007f_ffff);
    }
    e.mem.set_u32(0x011f_4aa8, table);
}

#[test]
fn skin_instance_deform() {
    let mut calls = [0; 3];
    for (mode, direct) in calls.iter_mut().enumerate() {
        let report = Diff::new(entry!(
            0x00a8_55f0,
            unplaced_b_g2::skin_instance_deform(Ptr, u32, u32, u32, u32, u32, u32, u32, u32)
        ))
        .family(&DISPATCH)
        .family(&leaf::LEAVES)
        .family(&engine_typed::crt::CRT)
        .family(&engine_typed::nimain::NIMAIN)
        .family(&engine_typed::animation::ANIMATION)
        .family(&engine_typed::pathing::PATHING)
        .translation_calls_plainly(&[0x0047_6930, 0x0047_6980, 0x0047_69c0])
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[12, 24])])
        .setup(move |e, c| {
            e.map(0x011f_4000, 0x1000);
            // START_POINT at 011f426c (non-zero asymmetric fractional seed for non-12 stride)
            e.mem.set_u32(0x011f_426c, 0.125f32.to_bits());
            e.mem.set_u32(0x011f_4270, (-0.375f32).to_bits());
            e.mem.set_u32(0x011f_4274, 0.0625f32.to_bits());

            install_unitize_table(e);
            let stride = c.word(0);
            let count = 3u32;

            let this = alloc_sentinel(e, 0x20);
            let root_parent = alloc_sentinel(e, 0xa0);
            let skin_data = alloc_sentinel(e, 0x50);
            let bone_nodes = e.mem.alloc(8);
            let bone0_node = alloc_sentinel(e, 0xa0);
            let bone1_node = alloc_sentinel(e, 0xa0);
            e.mem.set_u32(bone_nodes, bone0_node);
            e.mem.set_u32(bone_nodes + 4, bone1_node);
            e.mem.set_u32(this + 0x08, skin_data);
            e.mem.set_u32(this + 0x10, root_parent);
            e.mem.set_u32(this + 0x14, bone_nodes);

            // Two bone entries in skin_data
            let bone_data = alloc_sentinel(e, 2 * 0x4c);
            e.mem.set_u32(skin_data + 0x40, bone_data);
            e.mem.set_u32(skin_data + 0x44, 2);

            let w0 = e.mem.alloc(3 * 8);
            for (k, (v, wt)) in [(0u16, 0.617_3f32), (1, 0.413_7), (2, 0.729_1)]
                .iter()
                .enumerate()
            {
                e.mem.set_u16(w0 + (k as u32) * 8, *v);
                e.mem.set_u32(w0 + (k as u32) * 8 + 4, wt.to_bits());
            }
            let w1 = e.mem.alloc(3 * 8);
            for (k, (v, wt)) in [(0u16, 0.382_7f32), (1, 0.586_3), (2, 0.270_9)]
                .iter()
                .enumerate()
            {
                e.mem.set_u16(w1 + (k as u32) * 8, *v);
                e.mem.set_u32(w1 + (k as u32) * 8 + 4, wt.to_bits());
            }
            e.mem.set_u32(bone_data + 0x44, w0);
            e.mem.set_u16(bone_data + 0x48, 3);
            e.mem.set_u32(bone_data + 0x4c + 0x44, w1);
            e.mem.set_u16(bone_data + 0x4c + 0x48, 3);

            // Distinct dyadic transforms keep the real compositions exact on both precision paths.
            let identity = [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0];
            let turn = [0.0, -1.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0];
            let tilt = [0.75, -0.5, 0.25, 0.375, 0.875, -0.25, -0.125, 0.375, 0.875];
            write_transform(e, root_parent + 0x68, identity, [0.5, -0.25, 0.75], 0.5);
            write_transform(e, skin_data + 0x0c, turn, [0.125, -0.375, 0.625], 1.25);
            write_transform(e, bone0_node + 0x68, tilt, [-0.75, 0.375, 1.125], 0.875);
            write_transform(e, bone1_node + 0x68, turn, [1.25, -1.75, 0.125], 1.125);
            write_transform(e, bone_data, turn, [-0.5, 0.25, 0.125], 1.25);
            write_transform(e, bone_data + 0x4c, tilt, [0.75, -0.875, 0.5], 0.75);

            let positions = e.mem.alloc(count * 12);
            let normals = e.mem.alloc(count * 36);
            let verts = [
                [1.371f32, -2.183, 0.917],
                [-0.731, 1.497, -1.823],
                [2.113, 0.319, -0.647],
            ];
            for (i, v) in verts.iter().enumerate() {
                for (j, &component) in v.iter().enumerate() {
                    e.mem.set_u32(
                        positions + (i as u32) * 12 + (j as u32) * 4,
                        component.to_bits(),
                    );
                    e.mem.set_u32(
                        normals + (i as u32) * 12 + (j as u32) * 4,
                        (component * 0.471 + 0.13).to_bits(),
                    );
                    e.mem.set_u32(
                        normals + count * 12 + (i as u32) * 12 + (j as u32) * 4,
                        (component * -0.613 + 0.29).to_bits(),
                    );
                    e.mem.set_u32(
                        normals + count * 24 + (i as u32) * 12 + (j as u32) * 4,
                        (component * 0.289 - 0.51).to_bits(),
                    );
                }
            }
            let out_pos = alloc_sentinel(e, count * stride);
            let out_norm = alloc_sentinel(e, count * stride);
            let out_sec = alloc_sentinel(e, count * stride);
            let out_thd = alloc_sentinel(e, count * stride);
            let (n_in, n_out, s_out, t_out) = match mode {
                0 => (0, 0, 0, 0),
                1 => (normals, out_norm, 0, 0),
                _ => (normals, out_norm, out_sec, out_thd),
            };
            vec![
                this, positions, n_in, count, out_pos, n_out, s_out, t_out, stride,
            ]
        })
        .run();
        report.assert_same();
        *direct = report.direct_calls;
    }
    // Per control word, each added vector stream has two unitizations and one contiguous clear.
    if cfg!(debug_assertions) {
        assert_eq!(calls[1], calls[0] + 3 * ROUNDING_BY_THREAD.len());
        assert_eq!(calls[2], calls[0] + 9 * ROUNDING_BY_THREAD.len());
    }
}

#[test]
fn skin_instance_deform_with_real_transforms() {
    Diff::new(entry!(
        0x00a8_55f0,
        unplaced_b_g2::skin_instance_deform(Ptr, u32, u32, u32, u32, u32, u32, u32, u32)
    ))
    .family(&DISPATCH)
    .family(&leaf::LEAVES)
    .family(&engine_typed::crt::CRT)
    .family(&engine_typed::nimain::NIMAIN)
    .family(&engine_typed::animation::ANIMATION)
    .family(&engine_typed::pathing::PATHING)
    .translation_calls_plainly(&[0x0047_6930, 0x0047_6980, 0x0047_69c0])
    .control_words(ROUNDING_BY_THREAD)
    .setup(|e, _| {
        thread_data(e, 0);
        e.map(0x011f_4000, 0x1000);
        install_unitize_table(e);
        let this = alloc_sentinel(e, 0x20);
        let root_parent = alloc_sentinel(e, 0xa0);
        let skin_data = alloc_sentinel(e, 0x50);
        let bone_nodes = e.mem.alloc(4);
        let bone0 = alloc_sentinel(e, 0xa0);
        e.mem.set_u32(bone_nodes, bone0);
        e.mem.set_u32(this + 0x08, skin_data);
        e.mem.set_u32(this + 0x10, root_parent);
        e.mem.set_u32(this + 0x14, bone_nodes);
        write_transform(
            e,
            root_parent + 0x68,
            [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0],
            [0.5, -0.25, 0.75],
            1.0,
        );
        write_transform(
            e,
            skin_data + 0x0c,
            [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0],
            [0.125, 0.25, -0.5],
            1.0,
        );
        write_transform(
            e,
            bone0 + 0x68,
            [0.0, -1.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0],
            [1.0, 2.0, -1.0],
            1.25,
        );
        let bone_data = alloc_sentinel(e, 0x4c);
        write_transform(
            e,
            bone_data,
            [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0],
            [-0.5, 0.25, 0.125],
            1.0,
        );
        let w = e.mem.alloc(8);
        e.mem.set_u16(w, 0);
        e.mem.set_u32(w + 4, 0.75f32.to_bits());
        e.mem.set_u32(bone_data + 0x44, w);
        e.mem.set_u16(bone_data + 0x48, 1);
        e.mem.set_u32(skin_data + 0x40, bone_data);
        e.mem.set_u32(skin_data + 0x44, 1);

        let pos = e.mem.alloc(12);
        let norm = e.mem.alloc(12);
        for (i, v) in [1.25f32, -0.5, 0.75].iter().enumerate() {
            e.mem.set_u32(pos + (i as u32) * 4, v.to_bits());
            e.mem.set_u32(norm + (i as u32) * 4, v.to_bits());
        }
        let out_pos = alloc_sentinel(e, 12);
        let out_norm = alloc_sentinel(e, 12);
        vec![this, pos, norm, 1, out_pos, out_norm, 0, 0, 12]
    })
    .run()
    .assert_same();
}

#[test]
fn tri_strips_dynamic_data_construct() {
    Diff::new(entry!(
        0x00a9_2340,
        unplaced_b_g2::tri_strips_dynamic_data_construct(
            Ptr, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32, u16, u16
        ) -> Ptr
    ))
    .family(&DISPATCH)
    .family_with_doubles(&engine_typed::geometry::GEOMETRY)
    .setup(|e, _| {
        let this = alloc_sentinel(e, 0x60);
        e.register(0x00a7_5dc0, |e, a| {
            e.mem.set_u32(a[0], 0x1111_2222);
            ret(a[0])
        });
        vec![
            this, 11, 22, 33, 44, 55, 66, 77, 88, 99, 111, 222, 0x0123, 0x0456,
        ]
    })
    .run()
    .assert_same();
}

#[test]
fn persistent_src_renderer_data_destruct() {
    Diff::new(entry!(
        0x00a9_8240,
        unplaced_b_g2::persistent_src_renderer_data_destruct(u32)
    ))
    .family(&DISPATCH)
    .family_with_doubles(&engine_typed::nimain::NIMAIN)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c| {
        let mode = c.word(0);
        let this = alloc_sentinel(e, 0xa0);
        let ref_obj = make_vtable_obj(e, 0x10, &[(4, 0x0330_0500)]);
        e.mem.set_u32(ref_obj + 4, if mode == 1 { 1 } else { 2 });
        let ref_obj2 = make_vtable_obj(e, 0x10, &[(4, 0x0330_0500)]);
        e.mem.set_u32(ref_obj2 + 4, 1);

        e.mem
            .set_u32(this + 0x90, if mode == 0 { 0 } else { ref_obj });
        e.mem
            .set_u32(this + 0x60, if mode == 0 { 0 } else { 0x6060_0000 });
        e.mem.set_u32(this + 0x64, 0x1111);
        e.mem.set_u32(this + 0x68, 0x2222);
        e.mem.set_u32(this + 0x6c, 0x3333);

        e.register(0x00fd_f1c4, |e, a| {
            let n = e.mem.u32(a[0]).wrapping_sub(1);
            e.mem.set_u32(a[0], n);
            ret(n)
        });
        e.register(0x0330_0500, |_, _| ret(0));
        install_allocator(e);
        e.register_double(FREE_SLOT, move |e, _| {
            if mode == 3 {
                e.mem.set_u32(this + 0x90, ref_obj2);
            }
            ret(0)
        });
        e.register(0x00a5_d3d0, |_, _| ret(0));
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn array_extra_data_load_binary() {
    Diff::new(entry!(
        0x00a9_9a90,
        unplaced_b_g2::array_extra_data_load_binary(u32, u32)
    ))
    .family(&DISPATCH)
    .family_with_doubles(&engine_typed::nimain::NIMAIN)
    .inputs(&[Input::Of(&[0, 3])])
    .setup(|e, c| {
        let this = alloc_sentinel(e, 0x20);
        let stream = alloc_sentinel(e, 0x260);
        let input = alloc_sentinel(e, 0x10);
        e.mem.set_u32(input + 4, 10);
        e.mem.set_u32(input + 8, 0x0330_0510);
        e.mem.set_u32(stream + 0x24c, input);
        let count = c.word(0);
        e.register(0x00a7_b4a0, |_, _| ret(0));
        install_allocator(e);
        e.register_double(0x0330_0510, move |e, a| {
            if a[2] == 4 {
                e.mem.set_u32(a[1], count);
            } else {
                for i in 0..count {
                    e.mem.set_u32(a[1] + i * 4, 0x100 + i);
                }
            }
            ret(a[2])
        });
        vec![this, stream]
    })
    .run()
    .assert_same();
}

#[test]
fn ni_t_map_remove_at() {
    Diff::new(entry!(
        0x00aa_0250,
        unplaced_b_g2::ni_t_map_remove_at(Ptr, Ptr) -> bool
    ))
    .family(&DISPATCH)
    .inputs(&[Input::Of(&[1, 5, 9, 13, 2])])
    .setup(|e, c| {
        let map = make_vtable_obj(e, 0x10, &[(8, 0x0330_0520)]);
        let table = e.mem.alloc(16);
        for i in 0..4u32 {
            e.mem.set_u32(table + i * 4, 0);
        }
        // Bucket 1: chain 1 -> 5 -> 9
        let n9 = alloc_sentinel(e, 0xc);
        e.mem.set_u32(n9, 0);
        e.mem.set_u32(n9 + 4, 9);
        let n5 = alloc_sentinel(e, 0xc);
        e.mem.set_u32(n5, n9);
        e.mem.set_u32(n5 + 4, 5);
        let n1 = alloc_sentinel(e, 0xc);
        e.mem.set_u32(n1, n5);
        e.mem.set_u32(n1 + 4, 1);
        e.mem.set_u32(table + 4, n1);
        e.mem.set_u32(map + 4, 4);
        e.mem.set_u32(map + 8, table);
        e.mem.set_u32(map + 0xc, 3);
        let key = e.mem.alloc(4);
        e.mem.set_u32(key, c.word(0));
        e.register(0x0330_0520, |_, _| ret(0));
        vec![map, key]
    })
    .run()
    .assert_same();
}

#[test]
fn ni_realloc_default() {
    Diff::new(entry!(
        0x00aa_11b0,
        unplaced_b_g2::ni_realloc_default(Ptr, u32) -> Ptr
    ))
    .family(&DISPATCH)
    .inputs(&[Input::Of(&[0, 0x2000_1234]), Input::Of(&[0, 48])])
    .setup(|e, c| {
        e.map(0x011f_6000, 0x1000);
        let alloc_obj = make_vtable_obj(
            e,
            0x10,
            &[
                (0x10, 0x0330_0600),
                (0x14, 0x0330_0604),
                (0x18, 0x0330_0608),
            ],
        );
        let holder = e.mem.alloc(4);
        e.mem.set_u32(holder, alloc_obj);
        e.mem.set_u32(0x011f_6080, holder);
        e.register(0x0330_0600, |e, a| {
            ret(e.mem.u32(a[1]) ^ e.mem.u32(a[2]) ^ a[3])
        });
        e.register(0x0330_0604, |_, _| ret(0));
        e.register(0x0330_0608, |e, a| {
            ret(a[1] ^ e.mem.u32(a[2]) ^ e.mem.u32(a[3]) ^ a[4])
        });
        vec![c.word(0), c.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn ni_realloc_aligned() {
    Diff::new(entry!(
        0x00aa_1250,
        unplaced_b_g2::ni_realloc_aligned(Ptr, u32, u32) -> Ptr
    ))
    .family(&DISPATCH)
    .inputs(&[Input::Of(&[0, 0x2000_5678]), Input::Of(&[0, 64])])
    .setup(|e, c| {
        e.map(0x011f_6000, 0x1000);
        let alloc_obj = make_vtable_obj(
            e,
            0x10,
            &[
                (0x10, 0x0330_0600),
                (0x14, 0x0330_0604),
                (0x18, 0x0330_0608),
            ],
        );
        let holder = e.mem.alloc(4);
        e.mem.set_u32(holder, alloc_obj);
        e.mem.set_u32(0x011f_6080, holder);
        e.register(0x0330_0600, |e, a| {
            ret(e.mem.u32(a[1]) ^ e.mem.u32(a[2]) ^ a[3])
        });
        e.register(0x0330_0604, |_, _| ret(0));
        e.register(0x0330_0608, |e, a| {
            ret(a[1] ^ e.mem.u32(a[2]) ^ e.mem.u32(a[3]) ^ a[4])
        });
        vec![c.word(0), c.word(1), 16]
    })
    .run()
    .assert_same();
}

#[test]
fn ni_get_current_time_in_sec() {
    Diff::new(entry!(
        0x00aa_12f0,
        unplaced_b_g2::ni_get_current_time_in_sec() -> f32
    ))
    .family(&DISPATCH)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Flag, Input::Of(&[7, 10_000_007, u32::MAX])])
    .setup(|e, c| {
        e.map(0x011a_c000, 0x1000);
        e.map(0x011f_6000, 0x1000);
        let first = c.word(0);
        let (delta, frequency) = if c.word(1) == u32::MAX {
            ((1u64 << 54) + 1, 1u64 << 54)
        } else {
            (u64::from(c.word(1)), 3_333_333)
        };
        e.mem.set_u8(0x011a_c222, first as u8);
        e.mem.set_u64(0x011f_6068, 5_000);
        e.mem.set_u64(0x011f_6070, frequency);
        e.register_double(0x00fd_f0a4, move |e, a| {
            e.mem.set_u64(a[0], frequency);
            ret(1)
        });
        let call_n = Cell::new(0u64);
        e.register_double(0x00fd_f0a0, move |e, a| {
            let n = call_n.get();
            call_n.set(n + 1);
            let value = if first != 0 && n == 0 {
                5_000
            } else {
                5_000 + delta
            };
            e.mem.set_u64(a[0], value);
            ret(1)
        });
        vec![]
    })
    .run()
    .assert_same();
}

#[test]
fn fixed_allocator_find_chunk() {
    Diff::new(entry!(
        0x00aa_34b0,
        unplaced_b_g2::fixed_allocator_find_chunk(u32, u32) -> u32
    ))
    .family(&DISPATCH)
    .inputs(&[
        Input::Of(&[0, 1, 3]),
        Input::Of(&[
            0x2000_0010,
            0x2000_0110,
            0x2000_0210,
            0x2000_0310,
            0x2000_0999,
        ]),
    ])
    .setup(|e, c| {
        let this = alloc_sentinel(e, 0x24);
        let chunks = e.mem.alloc(4 * 8);
        for i in 0..4u32 {
            e.mem.set_u32(chunks + i * 8, 0x2000_0000 + i * 0x100);
        }
        e.mem.set_u32(this, 0x10);
        e.mem.set_u8(this + 4, 8);
        e.mem.set_u32(this + 8, chunks);
        e.mem.set_u32(this + 0xc, 4);
        e.mem.set_u32(this + 0x18, chunks + c.word(0) * 8);
        vec![this, c.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn fixed_allocator_allocate() {
    Diff::new(entry!(
        0x00aa_35a0,
        unplaced_b_g2::fixed_allocator_allocate(u32) -> u32
    ))
    .family(&DISPATCH)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, c| {
        let mode = c.word(0);
        let this = alloc_sentinel(e, 0xa0);
        e.mem.set_u32(this, 8);
        e.mem.set_u8(this + 4, if mode == 4 { 0 } else { 4 });
        let chunks = e.mem.alloc(16);
        let data0 = alloc_sentinel(e, 32);
        let data1 = alloc_sentinel(e, 32);
        for i in 0..4u8 {
            e.mem.set_u8(data0 + u32::from(i) * 8, i + 1);
            e.mem.set_u8(data1 + u32::from(i) * 8, i + 1);
        }
        e.mem.set_u32(chunks, data0);
        e.mem.set_u8(chunks + 4, 1);
        e.mem.set_u8(chunks + 5, if mode == 0 { 2 } else { 0 });
        e.mem.set_u32(chunks + 8, data1);
        e.mem.set_u8(chunks + 12, 0);
        e.mem
            .set_u8(chunks + 13, if mode == 1 || mode == 2 { 3 } else { 0 });

        e.mem.set_u32(this + 8, chunks);
        e.mem.set_u32(this + 0xc, 2);
        e.mem.set_u32(this + 0x10, 2);
        e.mem.set_u32(this + 0x14, chunks);
        e.mem.set_u32(this + 0x18, chunks);
        e.mem
            .set_u32(this + 0x1c, if mode == 1 { chunks + 8 } else { 0 });

        e.register(0x00fd_f05c, |_, _| ret(0));
        e.register(0x00fd_f100, |_, _| ret(0));
        install_allocator(e);
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn fixed_allocator_deallocate() {
    Diff::new(entry!(
        0x00aa_36f0,
        unplaced_b_g2::fixed_allocator_deallocate(u32, u32)
    ))
    .family(&DISPATCH)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, c| {
        let mode = c.word(0);
        let this = alloc_sentinel(e, 0x24);
        e.mem.set_u32(this, 8);
        e.mem.set_u8(this + 4, 4);
        let chunks = e.mem.alloc(24);
        let datas = [
            alloc_sentinel(e, 32),
            alloc_sentinel(e, 32),
            alloc_sentinel(e, 32),
        ];
        for (i, &d) in datas.iter().enumerate() {
            e.mem.set_u32(chunks + (i as u32) * 8, d);
            e.mem.set_u8(chunks + (i as u32) * 8 + 4, 2);
            e.mem.set_u8(chunks + (i as u32) * 8 + 5, 3);
        }
        e.mem.set_u32(this + 8, chunks);
        e.mem.set_u32(this + 0xc, 3);
        let (dealloc_idx, empty_ptr, avail_before) = match mode {
            // Partially full after deallocate
            0 => (0u32, 0u32, 1u8),
            // First empty chunk (empty == 0)
            1 => (1, 0, 3),
            // Second empty chunk: last == chunk
            2 => (2, chunks, 3),
            // Second empty chunk: last == empty
            3 => (0, chunks + 16, 3),
            // Second empty chunk: last != chunk && last != empty (calls 00aa_3530)
            _ => (0, chunks + 8, 3),
        };
        let chunk = chunks + dealloc_idx * 8;
        e.mem.set_u8(chunk + 5, avail_before);
        e.mem.set_u32(this + 0x14, chunks);
        e.mem.set_u32(this + 0x18, chunk);
        e.mem.set_u32(this + 0x1c, empty_ptr);
        install_allocator(e);
        vec![this, datas[dealloc_idx as usize] + 16]
    })
    .run()
    .assert_same();
}

#[test]
fn memory_manager_construct() {
    Diff::new(entry!(
        0x00aa_3880,
        unplaced_b_g2::memory_manager_construct(Ptr) -> Ptr
    ))
    .family(&DISPATCH)
    .family_with_doubles(&engine_typed::bs_core::BS_CORE)
    .family_with_doubles(&engine_typed::crt::CRT)
    .family_with_doubles(&engine_typed::save::SAVE)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        let mode = c.word(0);
        let this = alloc_sentinel(e, 0x140);
        e.register(0x00aa_3e40, |e, a| {
            assert_eq!(a[1], 0x25 * 4);
            ret(alloc_sentinel(e, a[1]))
        });
        e.register(0x00aa_6840, |_, _| ret(0));
        e.register(0x0086_6e00, |_, _| ret(0));
        e.register(0x0086_6770, |e, a| {
            assert_eq!(e.mem.u8(a[0]), 1);
            assert_eq!(e.mem.u32(a[0] + 0x118), 0x25);
            let buckets = e.mem.u32(a[0] + 0x11c);
            assert!((0..0x25).all(|i| e.mem.u32(buckets + i * 4) == 0));
            ret(0)
        });
        let tls = e.tls();
        e.mem.set_u32(tls + 0x2b4, 0x6b6b_6b6b);
        e.register_double(0x00fd_f14c, move |e, a| match mode {
            0 => {
                e.mem.set_u64(a[0] + 0x20, 0x4000_0000);
                ret(1)
            }
            1 => {
                e.mem.set_u64(a[0] + 0x20, 0x1000_0000);
                ret(1)
            }
            _ => ret(0),
        });
        e.register(0x00fd_f2f4, |_, _| ret(1));
        e.register(0x00ec_cec5, |_, _| ret(0));
        e.register(0x0086_6690, |_, _| ret(0));
        e.register(0x00aa_58d0, |_, _| ret(0));
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn abstract_heap_report_free_list() {
    let report_hits = Rc::new(Cell::new(0usize));
    let rh = report_hits.clone();
    Diff::new(entry!(
        0x00aa_9760,
        unplaced_b_g2::abstract_heap_report_free_list(u32, u32, u32)
    ))
    .family(&DISPATCH)
    .family(&engine_typed::crt::CRT)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(move |e, c| {
        e.map(0x011f_6000, 0x1000);
        let mode = c.word(0);
        install_formatting(e);
        e.map(0x010a_2000, 0x1000);
        write_cstr(e, 0x010a_2a78, b"list %u");
        write_cstr(e, 0x010a_2aa8, b"%u %u %u %u");
        let hits = rh.clone();
        e.register_double(0x0330_0700, move |_, _| {
            hits.set(hits.get() + 1);
            ret(0)
        });
        e.register(0x00fd_f144, |e, a| {
            e.mem.set_u32(a[0] + 0xc, 0x00ab_cdef);
            ret(0)
        });
        if mode == 0 {
            e.mem.set_u32(0x011f_6388, 0);
            return vec![0x1111, 0x40, 0];
        }
        let handler = make_vtable_obj(e, 0x10, &[(0x14, 0x0330_0700)]);
        e.mem.set_u32(0x011f_6388, handler);
        if mode == 1 {
            return vec![0x1111, 0x40, 0];
        }
        // Three blocks at the top of 32-bit address space wrapping to 0:
        // 0xffff_fe00 (+0x78+8 -> 0xffff_fe80), 0xffff_fe80 (+0xf8+8 -> 0xffff_ff80),
        // 0xffff_ff80 (+0x78+8 -> 0x0000_0000).
        e.map(0xffff_f000, 0x1000);
        e.mem.set_u32(0xffff_fe04, 0x4000_0078);
        e.mem.set_u32(0xffff_fe84, 0x4000_00f8);
        e.mem.set_u32(0xffff_ff84, 0x4000_0078);
        let list = e.mem.alloc(4);
        e.mem.set_u32(list, 0xffff_fe00);
        vec![0x1111, 0x80, list]
    })
    .run()
    .assert_same();
    assert!(report_hits.get() >= 4);
}

fn merge_heap(e: &mut Engine, blocks: u32) -> u32 {
    let heap = e.mem.alloc(0x2100);
    e.mem.set_u32(heap + 8, 8);
    e.mem.set_u32(heap + 0x34, blocks);
    heap
}

// Populate each size class in memory order so the real unlink and reinsert operations
// must update both list endpoints, both directions, and the matching bucket counts.
fn link_free_blocks(e: &mut Engine, heap: u32, blocks: &[u32]) {
    let mut count = 0;
    for &block in blocks {
        let flags = e.mem.u32(block + 4);
        if flags & 0x4000_0000 == 0 {
            continue;
        }
        let size = flags & 0x0fff_ffff;
        let list = heap + 0x44 + (size / 8 - 1) * 8;
        let prev = e.mem.u32(list + 4);
        e.mem.set_u32(block + 8, prev);
        e.mem.set_u32(block + 12, 0);
        if prev == 0 {
            e.mem.set_u32(list, block);
        } else {
            e.mem.set_u32(prev + 12, block);
        }
        e.mem.set_u32(list + 4, block);
        count += 1;
    }
    e.mem.set_u32(heap + 0x40, count);
    e.mem.set_u32(heap + 0x2058, count);
}

#[test]
fn abstract_heap_merge_blocks() {
    Diff::new(entry!(
        0x00aa_9970,
        unplaced_b_g2::abstract_heap_merge_blocks(Ptr, Ptr, Ptr)
    ))
    .family(&DISPATCH)
    .inputs(&[Input::Flag, Input::Flag])
    .setup(|e, c| {
        let heap = merge_heap(e, 3);
        let region = alloc_sentinel(e, 0x100);
        let first = region;
        let second = region + 0x28; // size 0x20 + 8
        let third = second + 0x38; // size 0x30 + 8
        e.mem.set_u32(first, 0);
        e.mem.set_u32(first + 4, 0x4000_0020);
        e.mem.set_u32(second, first);
        let second_flags = if c.word(0) != 0 {
            0x6000_0030
        } else {
            0x4000_0030
        };
        e.mem.set_u32(second + 4, second_flags);
        e.mem.set_u32(third, second);
        e.mem.set_u32(third + 4, 0x0000_0010);
        let is_tail = c.word(1) != 0;
        link_free_blocks(e, heap, &[first, second]);
        e.mem
            .set_u32(heap + 0x3c, if is_tail { second } else { third });
        vec![heap, first, second]
    })
    .run()
    .assert_same();
}

#[test]
fn abstract_heap_coalesce_block() {
    Diff::new(entry!(
        0x00aa_9bd0,
        unplaced_b_g2::abstract_heap_coalesce_block(Ptr, Ptr)
    ))
    .family(&DISPATCH)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, c| {
        let heap = merge_heap(e, 5);
        e.mem.set_u32(heap + 0x10, 0);
        e.mem.set_u32(heap + 0x3c, 0);
        if c.word(0) == 0 {
            return vec![heap, 0];
        }
        // Layout: [used b0] [free b1] [free b2 (target)] [free b3] [used b4 (tail)]
        let r = alloc_sentinel(e, 0x100);
        let b0 = r;
        let b1 = r + 0x18;
        let b2 = r + 0x30;
        let b3 = r + 0x48;
        let b4 = r + 0x60;
        e.mem.set_u32(b0, 0);
        e.mem.set_u32(b0 + 4, 0x0000_0010);
        e.mem.set_u32(b1, b0);
        e.mem.set_u32(b1 + 4, 0x4000_0010);
        e.mem.set_u32(b2, b1);
        e.mem.set_u32(b2 + 4, 0x4000_0010);
        e.mem.set_u32(b3, b2);
        e.mem.set_u32(b3 + 4, 0x4000_0010);
        e.mem.set_u32(b4, b3);
        e.mem.set_u32(b4 + 4, 0x0000_0010);
        e.mem.set_u32(heap + 0x3c, b4);
        match c.word(0) {
            2 => {
                // Both preceding blocks are free. Stop on the used successor.
                e.mem.set_u32(b0 + 4, 0x4000_0010);
                e.mem.set_u32(b3 + 4, 0x10);
            }
            3 => {
                // Merge two successors, then release the whole free tail.
                e.mem.set_u32(b1 + 4, 0x10);
                e.mem.set_u32(b4 + 4, 0x4000_0010);
                e.mem.set_u32(heap + 0x30, b0);
                e.mem.set_u32(heap + 0x24, 5 * 0x18);
                e.mem.set_u32(heap + 0x38, b0);
            }
            4 => {
                // A free block between occupied neighbors needs no merge.
                e.mem.set_u32(b1 + 4, 0x10);
                e.mem.set_u32(b3 + 4, 0x10);
            }
            _ => {}
        }
        link_free_blocks(e, heap, &[b0, b1, b2, b3, b4]);
        vec![heap, b2]
    })
    .run()
    .assert_same();

    // Check the final topology independently of the translated implementation.
    let mut e = Engine::new_untyped_for_test();
    e.typed_apply_for_test(&[&DISPATCH], "dispatch");
    let heap = merge_heap(&mut e, 4);
    let first = e.mem.alloc(0x60);
    let second = first + 0x18;
    let third = first + 0x30;
    let tail = first + 0x48;
    for (node, previous) in [(first, 0), (second, first), (third, second), (tail, third)] {
        e.mem.set_u32(node, previous);
        e.mem
            .set_u32(node + 4, if node == tail { 0x10 } else { 0x4000_0010 });
    }
    e.mem.set_u32(heap + 0x3c, tail);
    link_free_blocks(&mut e, heap, &[first, second, third]);
    unplaced_b_g2::abstract_heap_coalesce_block(&mut e, Ptr::new(heap), Ptr::new(second));
    assert_eq!(e.mem.u32(first + 4), 0x4000_0040);
    assert_eq!(e.mem.u32(tail), first);
    assert_eq!(e.mem.u32(heap + 0x34), 2);
    assert_eq!(e.mem.u32(heap + 0x40), 1);
    assert_eq!(e.mem.u32(heap + 0x2058), 1);
    for list in [heap + 0x4c, heap + 0x64] {
        assert_eq!(e.mem.u32(list), 0);
        assert_eq!(e.mem.u32(list + 4), 0);
    }
    assert_eq!(e.mem.u32(heap + 0x7c), first);
    assert_eq!(e.mem.u32(heap + 0x80), first);
}
