//! Differential tests for `engine_typed::animation::anim_note_listener` (`00a413d0`..`00a41520`).

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_core::types::NiTArray;
use engine_typed::animation::{anim_note_listener, ANIMATION};
use engine_typed::crt::CRT;
use engine_typed::dispatch::DISPATCH;
use engine_typed::scene::SCENE;

const MEMORY_ALLOCATE: u32 = 0x00aa_3e40;
const MEMORY_DEALLOCATE: u32 = 0x00aa_4060;
const ARRAY_SET_SIZE: u32 = 0x00a9_0180;

fn build_array(e: &mut Engine, records: &[(u32, u32)], capacity: u16, grow_by: u16) -> u32 {
    let arr = e.new_object::<NiTArray>();
    let cap = u32::from(capacity).max(records.len() as u32).max(1);
    let base = e.mem.alloc(cap * 4);
    for (i, &(first, second)) in records.iter().enumerate() {
        let rec = e.mem.alloc(8);
        e.mem.set_u32(rec, first);
        e.mem.set_u32(rec + 4, second);
        e.mem.set_u32(base + 4 * i as u32, rec);
    }
    e.set(arr, NiTArray::m_pBase, base);
    e.set(arr, NiTArray::m_usMaxSize, capacity);
    e.set(arr, NiTArray::m_usSize, records.len() as u16);
    e.set(arr, NiTArray::m_usESize, records.len() as u16);
    e.set(arr, NiTArray::m_usGrowBy, grow_by);
    arr.addr()
}

#[test]
fn find_receiver_finds_last_match_or_minus_one() {
    Diff::new(entry!(
        0x00a4_13d0,
        anim_note_listener::find_receiver(Ptr<NiTArray>, u32, u32) -> i32
    ))
    .family(&ANIMATION)
    .inputs(&[Input::Flag, Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        let arr = if case.word(0) == 0 {
            build_array(e, &[], 0, 1)
        } else {
            build_array(e, &[(1, 2), (3, 4), (1, 2), (1, 5)], 4, 2)
        };
        let (first, second) = match case.word(1) {
            0 => (1, 2),
            1 => (3, 4),
            2 => (1, 5),
            _ => (9, 9),
        };
        vec![arr, first, second]
    })
    .run()
    .assert_same();
}

#[test]
fn destruct_receivers_pops_null_and_non_null_entries() {
    Diff::new(entry!(
        0x00a4_1450,
        anim_note_listener::destruct_receivers(Ptr<NiTArray>)
    ))
    .family(&ANIMATION)
    .family(&CRT)
    .family(&DISPATCH)
    .inputs(&[Input::Of(&[0, 1, 3])])
    .setup(|e, case| {
        super::gamebryo_heap(e);
        e.register(MEMORY_DEALLOCATE, |_, _| Ret::default());
        let records: &[(u32, u32)] = match case.word(0) {
            0 => &[],
            1 => &[(1, 2)],
            _ => &[(1, 2), (3, 4), (5, 6)],
        };
        let arr = build_array(e, records, 4, 1);
        if case.word(0) == 3 {
            let base = e.mem.u32(arr + 4);
            e.mem.set_u32(base + 4, 0);
        }
        vec![arr]
    })
    .run()
    .assert_same();
}

#[test]
fn array_scalar_deleting_destructor_respects_flag_bit_0() {
    Diff::new(entry!(
        0x00a4_14c0,
        anim_note_listener::array_scalar_deleting_destructor(Ptr<NiTArray>, u32) -> Ptr<NiTArray>
    ))
    .family(&ANIMATION)
    .family(&CRT)
    .family(&DISPATCH)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        super::gamebryo_heap(e);
        e.register(MEMORY_DEALLOCATE, |_, _| Ret::default());
        let arr = build_array(e, &[(1, 2)], 2, 1);
        vec![arr, case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn construct_receivers_initializes_empty_array() {
    Diff::new(entry!(
        0x00a4_14f0,
        anim_note_listener::construct_receivers(Ptr<NiTArray>) -> Ptr<NiTArray>
    ))
    .family(&ANIMATION)
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        let arr = e.new_object::<NiTArray>();
        let fill = if case.word(0) == 1 { 0xff } else { 0x55 };
        e.mem.write(arr.addr(), &[fill; 16]);
        vec![arr.addr()]
    })
    .run()
    .assert_same();
}

#[test]
fn add_receiver_dedups_grows_and_handles_alloc_failure() {
    // Exercises: existing duplicate (early return), room available (no resize), full array
    // (real growth via 00a90180 + store via 00ba3aa0), and failed allocation (null record).
    Diff::new(entry!(
        0x00a4_1520,
        anim_note_listener::add_receiver(Ptr<NiTArray>, u32, u32) -> bool
    ))
    .family(&ANIMATION)
    .family(&SCENE)
    .inputs(&[Input::Flag, Input::Flag, Input::Flag])
    .setup(|e, case| {
        let alloc_ok = case.word(0) == 1;
        let full = case.word(1) == 1;
        let duplicate = case.word(2) == 1;
        e.register_double(MEMORY_ALLOCATE, move |e, a| {
            if alloc_ok {
                e.mem.alloc(a[1]).into_ret()
            } else {
                0u32.into_ret()
            }
        });
        e.register(MEMORY_DEALLOCATE, |_, _| Ret::default());
        // Simulate real NiTArray::SetSize growth so subsequent texture_array_set_at writes into
        // the grown buffer.
        e.register(ARRAY_SET_SIZE, |e, a| {
            let arr = a[0];
            let new_cap = a[1];
            let old_base = e.mem.u32(arr + 4);
            let old_size = u32::from(e.mem.u16(arr + 0xa));
            let new_base = e.mem.alloc(new_cap.max(1) * 4);
            for i in 0..old_size.min(new_cap) {
                let v = e.mem.u32(old_base + i * 4);
                e.mem.set_u32(new_base + i * 4, v);
            }
            e.mem.set_u32(arr + 4, new_base);
            e.mem.set_u16(arr + 8, new_cap as u16);
            Ret::default()
        });
        let capacity = if full { 2 } else { 4 };
        let arr = build_array(e, &[(10, 20), (30, 40)], capacity, 2);
        let (first, second) = if duplicate { (30, 40) } else { (77, 88) };
        vec![arr, first, second]
    })
    .goes_by_address(&[ARRAY_SET_SIZE])
    .run()
    .assert_same();
}
