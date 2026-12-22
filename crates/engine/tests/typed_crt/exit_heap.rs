//! `__onexit`, the exit and heap locks' helpers, `_V6_HeapAlloc`, `__callnewh` and the vector
//! destructor's `__finally` block (`engine_typed::crt::exit_heap`), and the body of `malloc`
//! (`engine_typed::wrapped::crt`), each against its translation.
//!
//! What stands in, besides the family's [`world`]: the critical-section imports the family's
//! `_lock` and `_unlock` reach (the lock table's sections all set up), the exit table's pointers,
//! `_msize` and `__realloc_crt` of `__onexit_nolock`'s tests ([`runtime::onexit_world`]), the
//! small-block heap's stand-ins ([`sbh::heap_world`]), the new handler and the vector's destructor,
//! each logging its words; the destructor runs under the family's `__ArrayUnwind`.

use super::runtime::{onexit_world, ONEXIT_FUNCTION, ONEXIT_INPUTS};
use super::sbh::{heap_world, lock_world, ready_heap_world, DATA};
use super::*;
use engine_typed::crt::exit_heap;
use engine_typed::wrapped::crt as wrapped_crt;

/// The new handler, and the word that says what it answers.
const HANDLER: u32 = 0x0400_0400;
const HANDLER_ANSWER: u32 = OUT + 0x800;
/// `__sbh_threshold` and the encoded new handler.
const THRESHOLD: u32 = 0x0127_0938;
const NEW_HANDLER: u32 = 0x0127_072c;
/// Where the runtime's errors are reported, and the table of its messages.
const ERROR_MODE: u32 = 0x0126_fdb4;
const RUNTIME_MESSAGES: u32 = 0x011c_1d30;

/// The world of a function of no arguments that only takes or gives back a lock.
fn locks(e: &mut Engine, _: &Case) -> Vec<u32> {
    world(e);
    lock_world(e);
    vec![]
}

#[test]
fn lock_exit() {
    Diff::new(entry!(0x00ec_ccc1, exit_heap::lock_exit()))
        .common()
        .inputs(&[Input::Of(&[0])])
        .setup(locks)
        .run()
        .assert_same();
}

#[test]
fn unlock_exit() {
    Diff::new(entry!(0x00ec_ccca, exit_heap::unlock_exit()))
        .common()
        .inputs(&[Input::Of(&[0])])
        .setup(locks)
        .run()
        .assert_same();
}

#[test]
fn onexit_finally() {
    Diff::new(entry!(0x00ec_6589, exit_heap::onexit_finally()))
        .common()
        .inputs(&[Input::Of(&[0])])
        .setup(locks)
        .run()
        .assert_same();
}

/// Every table `__onexit_nolock`'s test builds (empty, with room, full and growing by its size or
/// by 0x800, the reallocation failing once or twice, the end below the start, byte counts at the
/// limits whose sums wrap), under the exit lock.
#[test]
fn onexit() {
    Diff::new(entry!(0x00ec_6553, exit_heap::onexit(u32) -> u32))
        .common()
        .inputs(&ONEXIT_INPUTS)
        .max_cases(200)
        .setup(|e, case| {
            onexit_world(e, case);
            lock_world(e);
            vec![ONEXIT_FUNCTION]
        })
        .run()
        .assert_same();
}

#[test]
fn heap_alloc_finally() {
    Diff::new(entry!(0x00ec_d1be, exit_heap::heap_alloc_finally()))
        .common()
        .inputs(&[Input::Of(&[0])])
        .setup(locks)
        .run()
        .assert_same();
}

/// Sizes at, below and above each threshold (unsigned), on an empty heap.
#[test]
fn v6_heap_alloc() {
    Diff::new(entry!(0x00ec_d178, exit_heap::v6_heap_alloc(u32) -> u32))
        .common()
        .inputs(&[
            Input::Of(&[0, 0x10, 0x3f8, 0x3f9, 0xffff_ffff]),
            Input::Of(&[0x3f8, 0, 0x8000_0000]),
        ])
        .setup(|e, case| {
            heap_world(e);
            lock_world(e);
            e.mem.set_u32(THRESHOLD, case.word(1));
            vec![case.word(0)]
        })
        .run()
        .assert_same();
}

/// No handler, and one answering 0 or not.
#[test]
fn callnewh() {
    Diff::new(entry!(0x00ed_e20b, exit_heap::callnewh(u32) -> u32))
        .common()
        .inputs(&[
            Input::Of(&[0x20, 0]),
            Input::Of(&[HANDLER, 0]),
            Input::Of(&[1, 0, 0x100]),
        ])
        .setup(|e, case| {
            world(e);
            e.mem.set_u32(NEW_HANDLER, case.word(1));
            e.mem.set_u32(HANDLER_ANSWER, case.word(2));
            e.register(HANDLER, |e, a| {
                log(e, 0x0400, a[0]);
                ret(e.mem.u32(HANDLER_ANSWER))
            });
            vec![case.word(0)]
        })
        .run()
        .assert_same();
}

/// The runtime's heap, which one serves a request, and whether a failed request calls the new handler.
const HEAP: u32 = 0x0127_05bc;
const ACTIVE_HEAP: u32 = 0x0127_0948;
const NEW_MODE: u32 = 0x0127_0730;
/// How often `HeapAlloc` fails before it answers, and how often the new handler asks for another try.
const HEAP_FAILS: u32 = OUT + 0x804;
const TRIES_AGAIN: u32 = OUT + 0x808;

/// Sizes around the rounding, the small blocks' threshold and the largest request, from each heap, answered at once,
/// after a few tries or not at all; and before the heap is set up, which reports it and ends the process.
#[test]
fn malloc() {
    Diff::new(entry!(0x00ec_d1c7, wrapped_crt::malloc_body(u32) -> u32))
        .common()
        .max_cases(2_000)
        .inputs(&[
            Input::Of(&[
                0,
                1,
                0x10,
                0x11,
                0x3f8,
                0x3f9,
                0x7fff_fff1,
                0xffff_ffe0,
                0xffff_ffe1,
                0xffff_ffff,
            ]),
            Input::Of(&[1, 3, 2]),
            Input::Of(&[0, 1, 3]),
            Input::Of(&[0, 1]),
            Input::Of(&[0, 1, 2]),
            Input::Of(&[0x5555, 0]),
        ])
        .expect_stops(|case| case.word(5) == 0 && case.word(0) <= 0xffff_ffe0)
        .setup(|e, case| {
            ready_heap_world(e);
            lock_world(e);
            e.mem.set_u32(HEAP, case.word(5));
            e.mem.set_u32(THRESHOLD, 0x3f8);
            e.mem.set_u32(ACTIVE_HEAP, case.word(1));
            e.mem.set_u32(NEW_MODE, case.word(3));
            // The first try and the small blocks' region take one failure each.
            e.mem.set_u32(HEAP_FAILS, case.word(2));
            e.mem.set_u32(TRIES_AGAIN, case.word(4));
            e.mem.set_u32(NEW_HANDLER, HANDLER);
            e.register(HANDLER, |e, a| {
                log(e, 0x0400, a[0]);
                ret(u32::from(count_down(e, TRIES_AGAIN)))
            });
            e.register(0x00fd_f1a0, |e, a| {
                for w in a {
                    log(e, 0xf1a0, *w);
                }
                ret(if count_down(e, HEAP_FAILS) { 0 } else { DATA })
            });
            // The report that the heap isn't ready goes to the console.
            e.mem.set_u32(ERROR_MODE, 1);
            e.mem.set_u32(RUNTIME_MESSAGES, 0x1e);
            e.mem.set_u32(RUNTIME_MESSAGES + 4, PAGE + 0x10);
            for (at, answer) in [
                (0x00fd_f1e0, 0x77u32),
                (0x00fd_f0dc, 1),
                (0x00fd_f198, 0),
                (0x00fd_f0ec, 0),
            ] {
                e.register_double(at, move |e, a| {
                    log(e, at & 0xffff, a[0]);
                    ret(answer)
                });
            }
            vec![case.word(0)]
        })
        .run()
        .assert_same();
}

/// Whether the count at `at` was above 0, and one less there.
fn count_down(e: &mut Engine, at: u32) -> bool {
    let left = e.mem.u32(at);
    e.mem.set_u32(at, left.saturating_sub(1));
    left > 0
}

/// A loop that finished, and one that didn't.
#[test]
fn eh_vector_destructor_finally() {
    Diff::new(entry!(
        0x00ec_6019,
        exit_heap::eh_vector_destructor_finally(u32, u32, u32, u32, u32)
    ))
    .common()
    .inputs(&[
        Input::Of(&[0, 1, 5]),
        Input::Of(&[OUT]),
        Input::Of(&[4, 0x10]),
        Input::Of(&[3, 0]),
        Input::Of(&[0x0400_0410]),
    ])
    .setup(|e, case| {
        world(e);
        e.register(0x0400_0410, |e, a| {
            log(e, 0x0410, a[0]);
            ret(0)
        });
        case.words()
    })
    .run()
    .assert_same();
}
