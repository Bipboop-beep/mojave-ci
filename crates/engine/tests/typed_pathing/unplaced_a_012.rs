//! Differential tests for pathing functions converted in batch `unplaced-a-012`.

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_core::typed::leaf;
use engine_typed::pathing::layout::SimpleArray;
use engine_typed::pathing::unplaced_a_012;
use engine_typed::{crt, dispatch, draw_f, misc_arrays, pathing, scene};

const ROUNDING_BY_THREAD: &[u16] = &[0x007f, 0x027f, 0x047f, 0x087f, 0x0c7f];
const COMPARE_EXCHANGE: u32 = 0x0043_b460;
const OPERATOR_DELETE: u32 = 0x0040_1030;
const MEMORY_MANAGER: u32 = 0x0040_1020;
const VECTOR_CTOR_ITER: u32 = 0x00ec_782f;
const SMOOTHER_FLOAT_GLOBAL: u32 = 0x0101_e340;
const MEMBER_CTOR_F2630: u32 = 0x006f_2630;
const MEMBER_CTOR_F2750: u32 = 0x006f_2750;
const MEMBER_CTOR_F2510: u32 = 0x006f_2510;
const SCRAP_HEAP_CTOR: u32 = 0x006b_bc30;
const GET_THREAD_SCRAP_HEAP: u32 = 0x00aa_42e0;
const LOCATION_APPEND: u32 = 0x006c_f1b0;
const NEEDS_GROWTH: u32 = 0x0043_8b90;
const GROWN_CAPACITY: u32 = 0x009a_3910;
const SHOULD_SHRINK: u32 = 0x006f_3170;
const SHRUNK_CAPACITY: u32 = 0x0086_9600;
const CONSTRUCT_ELEMENTS: u32 = 0x006d_00a0;
const DESTROY_ELEMENTS: u32 = 0x006a_c070;
const RELEASE_BUFFER: u32 = 0x006a_8500;
const CLEAR_ARRAY: u32 = 0x006a_c010;
const LOCATION_ASSIGN: u32 = 0x006d_cce0;
const BASE_CONSTRUCT: u32 = 0x006c_f180;
const BASE_DESTROY: u32 = 0x006a_bfc0;
const RESERVE_ARRAY: u32 = 0x006d_0140;
const ALLOCATE_VTABLE: u32 = 0x0320_0000;
const ALLOCATE_SLOT_FN: u32 = 0x0320_1000;
const NEW_BUFFER_ADDR: u32 = 0x0321_0000;

fn ret(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}

fn nothing(_e: &mut Engine, _a: &[u32]) -> Ret {
    Ret::default()
}

/// Installs an atomic spinlock double at `0043b460` that reports busy `busy_spins` times
/// before succeeding on acquire (`a[1] == 0, a[2] == 1`), and records every invocation.
fn install_spinlock_double(e: &mut Engine, busy_spins: u32, calls: Arc<AtomicUsize>) {
    let mut left = busy_spins;
    e.register_double(COMPARE_EXCHANGE, move |e, a| {
        calls.fetch_add(1, Ordering::Relaxed);
        if a[1] == 0 && left > 0 {
            left -= 1;
            ret(1)
        } else {
            let old = e.mem.u32(a[0]);
            if old == a[1] {
                e.mem.set_u32(a[0], a[2]);
            }
            ret(old)
        }
    });
}

#[test]
fn free_list_pop_nonempty_empty_and_contended() {
    let spin_calls = Arc::new(AtomicUsize::new(0));
    let spin_calls_setup = spin_calls.clone();
    Diff::new(entry!(0x006e_cd60, unplaced_a_012::free_list_pop(Ptr, Ptr) -> bool))
        .family(&pathing::PATHING)
        .family(&leaf::LEAVES)
        .family_with_doubles(&dispatch::DISPATCH)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(move |e, case| {
            let mode = case.word(0);
            install_spinlock_double(e, if mode == 2 { 3 } else { 0 }, spin_calls_setup.clone());
            let list = e.mem.alloc(0x10);
            e.mem.write(list, &[0x6b; 0x10]);
            e.mem.set_u32(list + 4, 0);
            let out = e.mem.alloc(4);
            e.mem.set_u32(out, 0x6b6b_6b6b);
            if mode == 0 {
                e.mem.set_u32(list + 8, 0);
            } else {
                let first = e.mem.alloc(0xc);
                let second = e.mem.alloc(0xc);
                e.mem.write(first, &[0x6b; 0xc]);
                e.mem.write(second, &[0x6b; 0xc]);
                e.mem.set_u32(first, 0x1122_3344);
                e.mem.set_u32(first + 4, 0x5566_7788);
                e.mem.set_u32(first + 8, second);
                e.mem.set_u32(second + 8, 0);
                e.mem.set_u32(list + 8, first);
            }
            vec![list, out]
        })
        .run()
        .assert_same();
    // 3 cases (2+2+5 = 9 calls per engine across >= 2 engines).
    assert!(spin_calls.load(Ordering::Relaxed) >= 18);
}

#[test]
fn message_replace_copies_or_returns_null_when_placement_null() {
    Diff::new(entry!(0x006e_ce00, unplaced_a_012::message_replace(Ptr, Ptr) -> Ptr))
        .family_with_doubles(&pathing::PATHING)
        .family(&dispatch::DISPATCH)
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, case| {
            let dst = e.mem.alloc(8);
            let src = e.mem.alloc(8);
            e.mem.write(dst, &[0x6b; 8]);
            e.mem.set_u32(src, 0xdead_beef);
            e.mem.set_u32(src + 4, 0x1357_2468);
            if case.word(0) == 1 {
                e.register(0x006e_6da0, |_, _| ret(0));
            }
            vec![dst, src]
        })
        .run()
        .assert_same();
}

#[test]
fn static_free_list_ctor_builds_base_elements_and_chains() {
    let ctor_calls = Arc::new(AtomicUsize::new(0));
    let ctor_calls_setup = ctor_calls.clone();
    Diff::new(entry!(0x006e_ce90, unplaced_a_012::static_free_list_ctor(Ptr) -> Ptr))
        .family(&pathing::PATHING)
        .family(&leaf::LEAVES)
        .family_with_doubles(&dispatch::DISPATCH)
        .inputs(&[Input::Of(&[0])])
        .setup(move |e, _| {
            install_spinlock_double(e, 0, Arc::new(AtomicUsize::new(0)));
            let cc = ctor_calls_setup.clone();
            e.register_double(VECTOR_CTOR_ITER, move |e, a| {
                assert_eq!(e.mem.u32(a[0] - 0xc), 0x0106_d798);
                assert_eq!(&a[1..], &[12, 256, 0x006e_d0e0, 0x0048_3710]);
                for i in 0..a[2] {
                    e.call(a[3], &[a[0] + i * a[1]]);
                    cc.fetch_add(1, Ordering::Relaxed);
                }
                Ret::default()
            });
            let this = e.mem.alloc(0xc + 0x100 * 0xc);
            e.mem.write(this, &[0x6b; 0xc + 0x100 * 0xc]);
            vec![this]
        })
        .run()
        .assert_same();
    assert!(ctor_calls.load(Ordering::Relaxed) >= 2 * 256);
}

#[test]
fn free_list_dtor_restores_vtable() {
    Diff::new(entry!(0x006e_cf20, unplaced_a_012::free_list_dtor(Ptr)))
        .family(&pathing::PATHING)
        .inputs(&[Input::Of(&[0])])
        .setup(|e, _| {
            let this = e.mem.alloc(0x10);
            e.mem.write(this, &[0x6b; 0x10]);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn free_list_scalar_delete_handles_both_flags() {
    Diff::new(entry!(0x006e_cf40, unplaced_a_012::free_list_scalar_delete(Ptr, u32) -> Ptr))
        .family(&pathing::PATHING)
        .family_with_doubles(&draw_f::DRAW_F)
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, case| {
            e.register(OPERATOR_DELETE, nothing);
            let this = e.mem.alloc(0x10);
            e.mem.write(this, &[0x6b; 0x10]);
            vec![this, case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn static_free_list_scalar_delete_handles_both_flags() {
    Diff::new(entry!(0x006e_cf70, unplaced_a_012::static_free_list_scalar_delete(Ptr, u32) -> Ptr))
        .family(&pathing::PATHING)
        .family(&crt::CRT)
        .family(&dispatch::DISPATCH)
        .family_with_doubles(&draw_f::DRAW_F)
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, case| {
            e.register(OPERATOR_DELETE, nothing);
            let this = e.mem.alloc(0xc + 256 * 12);
            e.mem.write(this, &[0x6b; 0xc + 256 * 12]);
            vec![this, case.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn static_free_list_dtor_destroys_elements_then_base() {
    Diff::new(entry!(
        0x006e_cfa0,
        unplaced_a_012::static_free_list_dtor(Ptr)
    ))
    .family(&pathing::PATHING)
    .family(&crt::CRT)
    .family_with_doubles(&dispatch::DISPATCH)
    .inputs(&[Input::Of(&[0])])
    .setup(|e, _| {
        let this = e.mem.alloc(0xc + 256 * 12);
        e.mem.write(this, &[0x6b; 0xc + 256 * 12]);
        let mut remaining = 256;
        e.register_double(0x0048_3710, move |e, a| {
            remaining -= 1;
            assert_eq!(a[0], this + 12 + remaining * 12);
            assert_eq!(e.mem.u32(this), 0x0106_d798);
            e.mem.set_u32(a[0], remaining);
            Ret::default()
        });
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn free_list_ctor_initializes_vtable_lock_and_head() {
    Diff::new(entry!(0x006e_d010, unplaced_a_012::free_list_ctor(Ptr) -> Ptr))
        .family(&pathing::PATHING)
        .inputs(&[Input::Of(&[0])])
        .setup(|e, _| {
            let this = e.mem.alloc(0x10);
            e.mem.write(this, &[0x6b; 0x10]);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn free_list_chain_elements_links_multi_and_single_element_arrays() {
    let spin_calls = Arc::new(AtomicUsize::new(0));
    let spin_calls_setup = spin_calls.clone();
    Diff::new(entry!(
        0x006e_d040,
        unplaced_a_012::free_list_chain_elements(Ptr, u32, u32)
    ))
    .family(&pathing::PATHING)
    .family(&leaf::LEAVES)
    .family_with_doubles(&dispatch::DISPATCH)
    .inputs(&[Input::Of(&[1, 4, 7])])
    .setup(move |e, case| {
        let count = case.word(0);
        install_spinlock_double(e, if count == 4 { 2 } else { 0 }, spin_calls_setup.clone());
        let this = e.mem.alloc(0x10);
        e.mem.write(this, &[0x6b; 0x10]);
        e.mem.set_u32(this + 4, 0);
        let elements = e.mem.alloc(count * 0xc);
        e.mem.write(elements, &vec![0x6b; (count * 0xc) as usize]);
        vec![this, count, elements]
    })
    .run()
    .assert_same();
    assert!(spin_calls.load(Ordering::Relaxed) >= 16);
}

#[test]
fn free_list_element_ctor_clears_next_pointer() {
    Diff::new(entry!(0x006e_d0e0, unplaced_a_012::free_list_element_ctor(Ptr) -> Ptr))
        .family(&pathing::PATHING)
        .inputs(&[Input::Of(&[0])])
        .setup(|e, _| {
            let elem = e.mem.alloc(0xc);
            e.mem.write(elem, &[0x6b; 0xc]);
            vec![elem]
        })
        .run()
        .assert_same();
}

#[test]
fn smoother_state_ctor_constructs_members_and_quiets_float() {
    const FLOAT_BITS: &[u32] = &[
        32.0f32.to_bits(),
        (-17.375f32).to_bits(),
        0x7f80_0001, // signaling NaN
        0x7fc0_0042, // quiet NaN
    ];
    let member_calls = Arc::new(AtomicUsize::new(0));
    let member_calls_setup = member_calls.clone();
    Diff::new(entry!(0x006e_d100, unplaced_a_012::smoother_state_ctor(Ptr) -> Ptr))
        .family_with_doubles(&pathing::PATHING)
        .family(&leaf::LEAVES)
        .family_with_doubles(&draw_f::DRAW_F)
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(FLOAT_BITS)])
        .setup(move |e, case| {
            e.map(0x0101_e000, 0x1000);
            e.mem.set_u32(SMOOTHER_FLOAT_GLOBAL, case.word(0));
            e.register(SCRAP_HEAP_CTOR, |_, a| ret(a[0]));
            for addr in [MEMBER_CTOR_F2630, MEMBER_CTOR_F2750, MEMBER_CTOR_F2510] {
                let mc = member_calls_setup.clone();
                e.register_double(addr, move |_, _| {
                    mc.fetch_add(1, Ordering::Relaxed);
                    Ret::default()
                });
            }
            e.register(BASE_CONSTRUCT, |_, a| ret(a[0]));
            e.register(MEMORY_MANAGER, |_, _| ret(0x0310_0000));
            e.register(GET_THREAD_SCRAP_HEAP, |_, a| ret(a[0] + 0x10));
            e.register(RESERVE_ARRAY, nothing);
            let this = e.mem.alloc(0xc0);
            e.mem.write(this, &[0x6b; 0xc0]);
            vec![this]
        })
        .goes_by_address(&[0x006f_2510, 0x006f_2630, 0x006f_2750])
        .run()
        .assert_same();
    // Each side reaches all five member constructors for each input and control word.
    assert!(member_calls.load(Ordering::Relaxed) >= 2 * 5 * 4 * 5);
}

fn setup_location_array_engine(e: &mut Engine, grow_or_shrink: bool) -> u32 {
    for addr in [
        CONSTRUCT_ELEMENTS,
        DESTROY_ELEMENTS,
        RELEASE_BUFFER,
        BASE_CONSTRUCT,
        BASE_DESTROY,
        RESERVE_ARRAY,
    ] {
        e.register(addr, nothing);
    }
    e.register(CLEAR_ARRAY, |e, a| {
        e.mem.set_u32(a[0] + 8, 0);
        if a[1] != 0 {
            e.mem.set_u32(a[0] + 4, 0);
            e.mem.set_u32(a[0] + 0xc, 0);
        }
        Ret::default()
    });
    e.register(LOCATION_ASSIGN, |e, a| {
        let mut item = [0; 0x28];
        e.mem.read(a[1], &mut item);
        e.mem.write(a[0], &item);
        ret(a[0])
    });
    e.register(LOCATION_APPEND, |e, a| {
        let size = e.mem.u32(a[0] + 8);
        let at = e.mem.u32(a[0] + 4) + 0x28 * size;
        let mut item = [0; 0x28];
        e.mem.read(a[1], &mut item);
        e.mem.write(at, &item);
        e.mem.set_u32(a[0] + 8, size + 1);
        Ret::default()
    });
    e.register_double(NEEDS_GROWTH, move |_, _| ret(u32::from(grow_or_shrink)));
    e.register_double(SHOULD_SHRINK, move |_, _| ret(u32::from(grow_or_shrink)));
    e.register(GROWN_CAPACITY, |_, _| ret(16));
    e.register(SHRUNK_CAPACITY, |_, _| ret(4));
    e.register(ALLOCATE_SLOT_FN, |_, _| ret(NEW_BUFFER_ADDR));
    e.put_vtable(ALLOCATE_VTABLE, &[0, ALLOCATE_SLOT_FN]);
    e.register(MEMORY_MANAGER, |_, _| ret(0x0330_0000));
    e.register(GET_THREAD_SCRAP_HEAP, |_, a| ret(a[0] + 4));
    let arr = e.mem.alloc(0x14);
    e.mem.write(arr, &[0x6b; 0x14]);
    e.mem.set_u32(arr, ALLOCATE_VTABLE);
    let old = e.mem.alloc(8 * 0x28);
    e.map(NEW_BUFFER_ADDR, 0x1000);
    e.mem.write(NEW_BUFFER_ADDR, &[0x6b; 16 * 0x28]);
    for index in 0..8 {
        e.mem.write(old + index * 0x28, &[(index + 1) as u8; 0x28]);
    }
    e.mem.set_u32(arr + 4, old);
    e.mem.set_u32(arr + 8, 5);
    e.mem.set_u32(arr + 0xc, 8);
    arr
}

// Reallocation can change both inputs to the trailing move. Keep the old buffer
// mapped with different contents so a stale read shows up in the comparison.
fn replace_location_buffer_on(e: &mut Engine, address: u32) {
    let replacement = e.mem.alloc(8 * 0x28);
    e.mem.write(replacement, &[0x35; 8 * 0x28]);
    e.register_double(address, move |e, a| {
        e.mem.set_u32(a[0] + 4, replacement);
        e.mem.set_u32(a[0] + 8, 4);
        Ret::default()
    });
}

#[test]
fn location_array_insert_covers_append_in_place_and_grow() {
    Diff::new(entry!(
        0x006f_28a0,
        unplaced_a_012::location_array_insert(Ptr<SimpleArray>, u32, Ptr)
    ))
    .family_with_doubles(&pathing::PATHING)
    .family_with_doubles(&scene::SCENE)
    .family(&crt::CRT)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        let mode = case.word(0);
        let arr = setup_location_array_engine(e, mode >= 2);
        if mode == 3 {
            replace_location_buffer_on(e, CONSTRUCT_ELEMENTS);
        }
        let item = e.mem.alloc(0x28);
        e.mem.write(item, &[0x5a; 0x28]);
        let index = match mode {
            0 => 5, // index == size -> append
            1 => 2, // in-place shift
            _ => 1, // grow + reallocate
        };
        vec![arr, index, item]
    })
    .run()
    .assert_same();
}

#[test]
fn location_array_remove_covers_clear_in_place_and_shrink() {
    Diff::new(entry!(
        0x006f_29e0,
        unplaced_a_012::location_array_remove(Ptr<SimpleArray>, u32, u32, u8)
    ))
    .family_with_doubles(&pathing::PATHING)
    .family_with_doubles(&misc_arrays::MISC_ARRAYS)
    .family(&crt::CRT)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, case| {
        let mode = case.word(0);
        let should_shrink = mode >= 3;
        let arr = setup_location_array_engine(e, should_shrink);
        if mode == 4 {
            replace_location_buffer_on(e, DESTROY_ELEMENTS);
        }
        let (index, count, shrink) = match mode {
            0 => (0, 5, 1), // count >= size -> clear
            1 => (1, 2, 0), // shrink == 0 -> in-place
            2 => (1, 2, 1), // shrink == 1, should_shrink == false -> in-place
            _ => (1, 2, 1), // shrink == 1, should_shrink == true -> shrink reallocate
        };
        vec![arr, index, count, shrink]
    })
    .run()
    .assert_same();
}

#[test]
fn location_scrap_array_ctor_sets_vtable_heap_and_reserves() {
    Diff::new(entry!(
        0x006f_2b30,
        unplaced_a_012::location_scrap_array_ctor(Ptr<SimpleArray>) -> Ptr<SimpleArray>
    ))
    .family_with_doubles(&pathing::PATHING)
    .family_with_doubles(&draw_f::DRAW_F)
    .inputs(&[Input::Of(&[0])])
    .setup(|e, _| {
        let arr = setup_location_array_engine(e, false);
        e.mem.write(arr, &[0x6b; 0x14]);
        vec![arr]
    })
    .run()
    .assert_same();
}

#[test]
fn location_scrap_array_dtor_clears_and_destroys_base() {
    Diff::new(entry!(
        0x006f_2bb0,
        unplaced_a_012::location_scrap_array_dtor(Ptr<SimpleArray>)
    ))
    .family_with_doubles(&pathing::PATHING)
    .inputs(&[Input::Of(&[0])])
    .setup(|e, _| {
        let arr = setup_location_array_engine(e, false);
        vec![arr]
    })
    .run()
    .assert_same();
}
