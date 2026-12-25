//! How many argument words a translation reads, probed on a fresh engine: the function is called
//! with 0, 1, 2, ... zero words until its argument reads stop asking for more (`entry!` reads every
//! argument before the body runs, an entry that asserts its count says so, and a nested call stops
//! the probe before it reads its own). A call with too few words stops the game ("call has N
//! argument words, needs more"), one with too many hands a later argument to nobody. Here because
//! this crate registers every translation; the ignored test below probes listed translations
//! (`NV_PROBE`).

use engine as _;
use engine_core::prelude::*;
use std::cell::Cell;
use std::panic::{catch_unwind, AssertUnwindSafe};

thread_local! {
    /// Set by the probe's call hook when the probed function's body calls another.
    static BODY_REACHED: Cell<bool> = const { Cell::new(false) };
}

/// The probe's call hook: a call made while another runs (the probed function's body) stops it
/// before that callee reads its own arguments.
fn stop_nested(e: &mut Engine, _addr: u32, returning: bool) {
    if !returning && !e.call_stack.is_empty() {
        BODY_REACHED.with(|b| b.set(true));
        panic!("arity probe: the body was reached");
    }
}

/// Whether a probe's stop with `msg` after `k` words says the call was short of words: the
/// reads' own message, an index past the words, or an entry's count it asserts ("00703e80 needs
/// 9 argument words").
fn short_of_words(msg: &str, k: usize) -> bool {
    if msg == format!("call has {k} argument words, needs more")
        || msg.starts_with(&format!("index out of bounds: the len is {k} but"))
    {
        return true;
    }
    if !msg.contains("argument words") {
        return false;
    }
    let mut rest = msg;
    while let Some(at) = rest.find("needs ") {
        rest = &rest[at + 6..];
        let n: String = rest.chars().take_while(char::is_ascii_digit).collect();
        if n.parse::<usize>().is_ok_and(|n| k < n) {
            return true;
        }
    }
    false
}

/// How many argument words the function registered at `addr` reads before its body runs (the
/// first count that does not stop on a missing word), up to 32.
fn arity(make: fn() -> Engine, addr: u32) -> Option<usize> {
    for k in 0..=32usize {
        let mut e = make();
        e.set_call_hook(Some(stop_nested));
        BODY_REACHED.with(|b| b.set(false));
        let words = vec![0u32; k];
        let result = catch_unwind(AssertUnwindSafe(|| {
            e.call(addr, &words);
        }));
        let Err(payload) = result else {
            return Some(k);
        };
        let msg = payload
            .downcast_ref::<String>()
            .cloned()
            .or_else(|| payload.downcast_ref::<&str>().map(|s| s.to_string()))
            .unwrap_or_default();
        if !short_of_words(&msg, k) || BODY_REACHED.with(Cell::get) {
            return Some(k);
        }
    }
    None
}

/// One probe at a time: it silences the process's panic hook while it runs, and two tests swapping
/// it at once could leave it silent for a failing test's message.
static PROBING: std::sync::Mutex<()> = std::sync::Mutex::new(());

/// The word counts of the functions at `addrs`, probed with the panic hook silenced; none for an
/// address nothing is registered at.
fn arities(make: fn() -> Engine, addrs: &[u32]) -> Vec<Option<usize>> {
    let _turn = PROBING.lock().unwrap_or_else(|e| e.into_inner());
    let registered = make();
    let previous = std::panic::take_hook();
    std::panic::set_hook(Box::new(|_| {}));
    let found = addrs
        .iter()
        .map(|&addr| {
            registered
                .is_registered(addr)
                .then(|| arity(make, addr))
                .flatten()
        })
        .collect();
    std::panic::set_hook(previous);
    found
}

/// `Script::CopyVarList` and `Script::CopyRefList` (`005ab930`, `005ab7f0`) take three words, in
/// the translation and in the engine with its typed forms; an address inside a function
/// (`0040a320`, in `0040a300`) has no count.
#[test]
fn the_script_list_copies_take_three_words() {
    let addrs = [0x005a_b930, 0x005a_b7f0, 0x0040_a320];
    let three = [Some(3), Some(3), None];
    assert_eq!(arities(Engine::new_untyped_for_test, &addrs), three);
    assert_eq!(arities(Engine::new, &addrs), three);
}

/// Which stops say a call was short of words.
#[test]
fn a_stop_for_too_few_words_is_told_from_another() {
    assert!(short_of_words("call has 2 argument words, needs more", 2));
    assert!(short_of_words("00703e80 needs 9 argument words, got 3", 3));
    assert!(!short_of_words("00703e80 needs 9 argument words, got 9", 9));
    assert!(!short_of_words("some other stop", 0));
}

/// A sweep's tool, not a check: `NV_PROBE=addr:words,addr:words,...` (hex addresses, the words a
/// caller passes, `this` included) probes each listed translation the same way and fails naming
/// those that take another count (a vtable slot's targets, read from the exe, for instance).
#[test]
#[ignore = "a sweep's tool: needs NV_PROBE"]
fn listed_translations_take_the_listed_words() {
    let list = std::env::var("NV_PROBE").expect("NV_PROBE=addr:words,...");
    let (addrs, words): (Vec<u32>, Vec<usize>) = list
        .split(',')
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|item| {
            let (addr, words) = item.split_once(':').expect("addr:words");
            let addr = u32::from_str_radix(addr.trim_start_matches("0x"), 16).expect("hex address");
            (addr, words.parse::<usize>().expect("a word count"))
        })
        .unzip();
    let report: Vec<String> = arities(Engine::new_untyped_for_test, &addrs)
        .into_iter()
        .zip(addrs.iter().zip(&words))
        .filter(|(found, (_, words))| *found != Some(**words))
        .map(|(found, (addr, words))| format!("{addr:08x}: passed {words}, takes {found:?}"))
        .collect();
    assert!(report.is_empty(), "{report:#?}");
}
