//! Worlds a test does not have to build: [`Explore::explore`] gives a [`Diff`] cases whose memory is made up as the
//! translation asks for it.
//!
//! A seed names a world. Every word of it is a function of the seed and the word's address: a pointer into a small
//! arena, a small count, a float or any bits. A call through a table that the world made up lands on a made-up
//! function, and each translated callee the test names is one too: it answers a word that depends on the seed, its
//! address and how often it ran. Before the comparison, the translation runs alone. Where it stops on memory or a
//! function the world does not have, the world gets it and the run starts again. A seed whose run still does not end is
//! left out for the next one, and [`Explore::explore`] fails when it finds fewer than [`ENOUGH`].
//!
//! A world holds the whole arena and keeps the made-up answers in memory, so that [`Diff::varied`] can take a function past
//! the check that ends its run in every seed.
//!
//! The comparison is the harness's own, so both sides see the same finished world. What a seed can't reach (a rare
//! constant, a long list) needs the words the function looks for ([`Worlds::words`]) and the seeds that reach the
//! branch ([`Worlds::chosen`]), or a case written by hand.

use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input, ROUNDING_BY_THREAD};
use engine_core::typed::moved::{SLAB_RANGE, TOKEN_RANGE};
use engine_core::units::crt::set_x87_control_word;
use engine_core::x87::{set_control_word, DEFAULT_CONTROL_WORD};
use std::cell::{Cell, RefCell};
use std::collections::{BTreeMap, BTreeSet};
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::rc::Rc;
use std::sync::Once;

const PAGE: u32 = 0x1000;
/// The arena's objects, a page each. The first word of one is a table of made-up functions.
const ARENA: u32 = 0x0600_0000;
const OBJECTS: u32 = 24;
const TABLES: u32 = 0x0610_0000;
const FUNCTIONS: u32 = 0x0620_0000;
/// The made-up answers, [`LOOPS`] words for each made-up callee.
const ANSWERS: u32 = 0x0630_0000;
/// How often a world may grow before its seed is given up.
const GROWTH: usize = 160;
/// The loads and stores a search's run may make: past them it is in a loop over made-up memory.
const WORK: u64 = 20_000;
/// The runs one test's search may make: past them it goes with the worlds it has.
const RUNS: u32 = 6_000;
/// How many seeds are tried for each world the test wants.
const TRIES: u32 = 8;
/// Set in the seeds of the second half of them, or of the runs: worlds whose words are an object or 0, for a function that
/// follows many pointers and stops at any other word.
const TIDY: u32 = 0x8000_0000;
const CALLS: u32 = 4000;
/// How often a made-up function answers any word before it answers 0 for a while, then 1.
const LOOPS: u32 = 64;
/// The fewest worlds a comparison is worth.
const ENOUGH: usize = 8;

/// One argument of the function.
#[derive(Clone, Copy)]
#[allow(dead_code)]
pub enum Arg {
    /// An object of the arena, always the same one for the same number.
    Object(u32),
    /// Any word the world would hold.
    Word,
    /// One of these.
    Of(&'static [u32]),
    /// A byte, a half word or a flag: mostly a small number, with the word's other bytes set for some seeds.
    Small,
    /// A float, bits that are asymmetric and round differently at 24 and 53 bits.
    Float,
    /// Two words, the low one first: such a float times a third.
    Double,
}

#[derive(Default)]
struct World {
    pages: BTreeSet<u32>,
    functions: BTreeSet<u32>,
}

/// What a test says of its worlds.
#[derive(Clone, Copy)]
pub struct Worlds {
    pub args: &'static [Arg],
    /// Translated callees that answer made-up words.
    pub answers: &'static [u32],
    /// Words with a fixed value, such as the constants a function reads. With the address of one of `answers`, what
    /// that callee answers, as a word and as the bits of a float.
    pub data: &'static [(u32, u32)],
    /// What a made-up callee writes: the callee, which of its arguments is the address, how far behind it (a frame's
    /// other locals can lie before it), and how many bytes.
    pub fills: &'static [(u32, usize, u32, u32)],
    /// Words the function compares with, such as a form type: a quarter of a world's words are among them.
    pub words: &'static [u32],
    /// How many worlds to compare in.
    pub seeds: u32,
    /// The worlds to compare in, when the first ones do not reach every branch.
    pub chosen: &'static [u32],
    pub floats: bool,
    /// How many worlds more [`Diff::varied`] makes from them; 0 leaves it to `NV_VARY`.
    pub varied: usize,
}

fn mix(seed: u32, at: u32) -> u32 {
    let mut h = seed.wrapping_mul(0x9e37_79b9) ^ at.wrapping_mul(0x85eb_ca6b);
    h = (h ^ (h >> 15)).wrapping_mul(0x2c1b_3c6d);
    h = (h ^ (h >> 12)).wrapping_mul(0x297a_2d39);
    h ^ (h >> 15)
}

fn float(h: u32) -> u32 {
    let whole = f32::from(((h >> 8) & 0xfff) as u16) - 1900.0;
    (whole / 7.3).to_bits()
}

fn small(h: u32) -> u32 {
    let low = match h >> 29 {
        0 | 1 => 0,
        2 | 3 => 1,
        4 | 5 => h % 8,
        _ => h & 0xffff,
    };
    if h & 0x1000_0000 == 0 {
        low
    } else {
        low | 0x5a6b_0000
    }
}

fn object(n: u32) -> u32 {
    ARENA + (n % OBJECTS) * PAGE
}

/// One of `words`, for a quarter of the addresses. A byte fills the word for half of them, so that a function that
/// reads any one byte finds it.
fn known_word(words: &[u32], seed: u32, at: u32) -> Option<u32> {
    let h = mix(seed ^ 0x3c6e_f372, at);
    if words.is_empty() || h >> 30 != 0 {
        return None;
    }
    let word = words[(h & 0xffff) as usize % words.len()];
    if word < 0x100 && h & 0x1_0000 != 0 {
        Some(word * 0x0101_0101)
    } else {
        Some(word)
    }
}

fn word(words: &[u32], seed: u32, at: u32) -> u32 {
    if let Some(word) = known_word(words, seed, at) {
        return word;
    }
    let h = mix(seed, at);
    let pick = h >> 28;
    let rest = h & 0x0fff_ffff;
    match pick {
        9.. if seed & TIDY != 0 => 0,
        0..=5 => object(rest),
        6..=8 => 0,
        9 => 1,
        10 => 2 + rest % 4,
        11 | 12 => float(rest),
        13 => rest % 0x100,
        14 => 0x0101_0101 & rest,
        _ => mix(rest, seed),
    }
}

fn held(words: &[u32], seed: u32, at: u32) -> u32 {
    let page = at & !(PAGE - 1);
    if (TABLES..TABLES + OBJECTS * PAGE).contains(&page) {
        FUNCTIONS + (at - TABLES)
    } else if at == page && (ARENA..ARENA + OBJECTS * PAGE).contains(&page) {
        TABLES + (page - ARENA)
    } else {
        word(words, seed, at)
    }
}

fn put_page(e: &mut Engine, words: &[u32], seed: u32, page: u32) {
    e.map(page, PAGE);
    let mut bytes = Vec::with_capacity(PAGE as usize);
    for at in (page..page + PAGE).step_by(4) {
        bytes.extend(held(words, seed, at).to_le_bytes());
    }
    e.mem.write(page, &bytes);
}

/// Made-up callees whose answer the executable's callers take as 0 or 1.
const FLAGS: [u32; 11] = [
    0x0049_e2f0,
    0x0068_0c60,
    0x0049_10d0,
    0x0071_7920,
    0x00a2_39e0,
    0x00a2_3a50,
    0x00a2_4180,
    0x00af_7400,
    0x0059_d250,
    0x0095_d450,
    0x00a3_50d0,
];

/// Made-up callees whose answer is a byte or a length.
const COUNTS: [u32; 6] = [
    0x009d_2510,
    0x0096_11e0,
    0x0040_1660,
    0x0086_4a60,
    0x0057_2d10,
    0x0043_cc60,
];

/// Made-up callees whose answer is a form its caller works on, or 0.
const FORMS: [u32; 3] = [0x0061_a310, 0x0061_9d00, 0x0048_39c0];

/// `TESFile::GetTESChunk`, and the tags a script's loader ends at or acts on.
const CHUNK: u32 = 0x0047_26b0;
const TAGS: [&[u8; 4]; 8] = [
    b"TNAM", b"INAM", b"SCHR", b"SCDA", b"SCRO", b"SCRV", b"SLSD", b"SCVR",
];

/// What the callee at `at` always answers, when `data` says so.
fn fixed_answer(said: &Worlds, at: u32) -> Option<u32> {
    let mut data = said.data.iter();
    data.find(|(to, _)| *to == at).map(|(_, bits)| *bits)
}

/// What the made-up callee at `at` answers when it runs for the `ran`th time. `tags` are the chunk tags among the
/// words the function compares with.
fn answer_word(said: &Worlds, tags: &[u32], seed: u32, at: u32, ran: u32) -> u32 {
    if let Some(fixed) = fixed_answer(said, at) {
        return fixed;
    }
    let eax = word(
        said.words,
        seed ^ 0x5bd1,
        at.wrapping_add(ran.wrapping_mul(0x0011_0003)),
    );
    let eax = if eax == 0 && seed & TIDY != 0 {
        mix(seed, at ^ ran) & 1
    } else {
        eax
    };
    if FLAGS.contains(&at) {
        eax & 1
    } else if COUNTS.contains(&at) {
        eax & 0xf
    } else if FORMS.contains(&at) {
        [0, object(eax)][usize::from(eax & 0x300 != 0)]
    } else if at == CHUNK && !tags.is_empty() {
        let pick = mix(seed, at ^ ran) as usize % (tags.len() + 1);
        tags.get(pick).copied().unwrap_or(0)
    } else if at == CHUNK && eax & 1 == 0 {
        u32::from_le_bytes(*TAGS[(eax >> 1) as usize % TAGS.len()])
    } else {
        eax
    }
}

/// `at` answers the words at `answers`, their complement and a float, another one each time it runs, and fills the
/// buffers `fills` names.
fn answer(
    e: &mut Engine,
    said: &Worlds,
    seed: u32,
    at: u32,
    answers: u32,
    count: &Rc<RefCell<BTreeMap<u32, u32>>>,
) {
    let count = Rc::clone(count);
    let words = said.words;
    let fixed = fixed_answer(said, at);
    let fills = said.fills;
    e.register_double(at, move |e, args| {
        let mut count = count.borrow_mut();
        let ran = count.entry(at).or_default();
        *ran += 1;
        assert!(*ran < CALLS, "made-up {at:08x} ran {CALLS} times");
        for &(_, k, offset, size) in fills.iter().filter(|(callee, ..)| *callee == at) {
            let at = at ^ ran.wrapping_mul(0x0011_0003);
            for n in (0..size).filter(|_| args[k] != 0) {
                let n = offset.wrapping_add(n);
                let key = at.wrapping_add((k as u32) << 16 | (n & 0xfffc));
                let byte = word(words, seed, key).to_le_bytes()[(n % 4) as usize];
                e.mem.set_u8(args[k].wrapping_add(n), byte);
            }
        }
        // A loop up to a callee's answer of 0, or of 1, ends in the end.
        let eax = match *ran {
            0..=LOOPS => e.mem.u32(answers + 4 * (*ran - 1)),
            _ if *ran % (4 * LOOPS) < 2 * LOOPS => 0,
            _ => 1,
        };
        Ret {
            eax,
            edx: !eax,
            st0: f64::from(f32::from_bits(fixed.unwrap_or_else(|| float(eax)))),
        }
    });
}

/// The words of `data` that are in memory.
fn places(said: &Worlds) -> impl Iterator<Item = (u32, u32)> {
    let Worlds { answers, data, .. } = *said;
    data.iter().copied().filter(|(at, _)| !answers.contains(at))
}

fn build(e: &mut Engine, seed: u32, world: &World, said: &Worlds) -> Vec<u32> {
    for &page in &world.pages {
        put_page(e, said.words, seed, page);
    }
    for (at, bits) in places(said) {
        if world.pages.contains(&(at & !(PAGE - 1))) {
            e.mem.set_u32(at, bits);
        }
    }
    let count = Rc::default();
    // Four letters each, so no small number is one.
    let known_tags = said.words.iter().filter(|word| **word > 0x2020_2020);
    let tags: Vec<u32> = known_tags.copied().collect();
    let callees: Vec<u32> = (world.functions.iter().chain(said.answers))
        .copied()
        .collect();
    let mut bytes = Vec::with_capacity(callees.len() * 4 * LOOPS as usize);
    for &at in &callees {
        let words = (1..=LOOPS).map(|ran| answer_word(said, &tags, seed, at, ran));
        bytes.extend(words.flat_map(u32::to_le_bytes));
    }
    e.map(ANSWERS, bytes.len().next_multiple_of(PAGE as usize) as u32);
    e.mem.write(ANSWERS, &bytes);
    for (&at, answers) in callees.iter().zip((ANSWERS..).step_by(4 * LOOPS as usize)) {
        answer(e, said, seed, at, answers, &count);
    }
    said.args
        .iter()
        .zip(1..)
        .flat_map(|(arg, k)| match arg {
            Arg::Object(n) => vec![object(*n)],
            Arg::Word => vec![word(said.words, seed, k)],
            Arg::Of(words) => vec![words[mix(seed, k) as usize % words.len()]],
            Arg::Small => vec![small(mix(seed, k))],
            Arg::Float => vec![float(mix(seed, k))],
            Arg::Double => {
                let bits = (f64::from(f32::from_bits(float(mix(seed, k)))) / 3.0).to_bits();
                vec![bits as u32, (bits >> 32) as u32]
            }
        })
        .collect()
}

/// Whether a world may hold this page: not where the engine keeps handles (`typed::moved`), its own routines or the
/// end of the address space.
fn may_hold(page: u32) -> bool {
    !(SLAB_RANGE.start..TOKEN_RANGE.end).contains(&page)
        && !(0x7e00_0000..0x8000_0000).contains(&page)
        && page < 0xf000_0000
}

fn stop_text(payload: &(dyn std::any::Any + Send)) -> String {
    payload
        .downcast_ref::<String>()
        .cloned()
        .or_else(|| payload.downcast_ref::<&str>().map(|s| (*s).to_string()))
        .unwrap_or_default()
}

/// The world `seed` names for the function at `addr`, or why it has none.
fn find(addr: u32, seed: u32, said: &Worlds, runs: &mut u32) -> Result<World, String> {
    let mut world = World::default();
    world
        .pages
        .extend(places(said).map(|(at, _)| at & !(PAGE - 1)));
    let words: &[u16] = if said.floats {
        &ROUNDING_BY_THREAD
    } else {
        &[DEFAULT_CONTROL_WORD]
    };
    let mut ended = 0;
    for _ in 0..GROWTH {
        *runs += 1;
        let mut e = Engine::new_untyped_from_kept_table();
        // A comparison starts with these, so its addresses are the ones found here.
        e.with_stack(8, |_, _| ());
        e.tls();
        // In the thread block too, where the C runtime reads it, as a comparison sets it.
        set_x87_control_word(&mut e, words[ended]);
        let args = build(&mut e, seed, &world, said);
        e.mem.limit_work(WORK);
        SEARCHING.set(true);
        let run = catch_unwind(AssertUnwindSafe(|| e.call(addr, &args)));
        set_control_word(DEFAULT_CONTROL_WORD);
        SEARCHING.set(false);
        let Err(payload) = run else {
            // Another rounding can take another way through the function.
            ended += 1;
            if ended == words.len() {
                let arena = (0..OBJECTS).flat_map(|n| [ARENA + n * PAGE, TABLES + n * PAGE]);
                world.pages.extend(arena);
                return Ok(world);
            }
            continue;
        };
        let text = stop_text(payload.as_ref());
        let named = |before: &str| {
            let at = text.split_once(before)?.1.get(..8)?;
            u32::from_str_radix(at, 16).ok()
        };
        if let Some(at) = named("unmapped memory at ") {
            let page = at & !(PAGE - 1);
            if !may_hold(page) || !world.pages.insert(page) {
                return Err(text);
            }
        } else if let Some(at) = named("open function ") {
            if !world.functions.insert(at) {
                return Err(text);
            }
        } else {
            return Err(text);
        }
    }
    Err(format!("still growing after {GROWTH} runs"))
}

thread_local! {
    static SEARCHING: Cell<bool> = const { Cell::new(false) };
}

/// The stops of a search are its result, so their messages are left out of a failed test's output.
fn stay_quiet_while_searching() {
    static HOOK: Once = Once::new();
    HOOK.call_once(|| {
        let others = std::panic::take_hook();
        std::panic::set_hook(Box::new(move |info| {
            if !SEARCHING.get() {
                others(info);
            }
        }));
    });
}

pub trait Explore {
    fn explore(self, addr: u32, said: Worlds) -> Self;
}

impl Explore for Diff {
    fn explore(self, addr: u32, said: Worlds) -> Self {
        stay_quiet_while_searching();
        let mut worlds = BTreeMap::new();
        let mut runs = 0;
        let mut refused = BTreeMap::<String, u32>::new();
        for &seed in said.chosen {
            match find(addr, seed, &said, &mut runs) {
                Ok(world) => _ = worlds.insert(seed, world),
                Err(why) => panic!("{addr:08x}: the world of seed {seed:#x} does not end: {why}"),
            }
        }
        for n in 0..said.seeds * TRIES {
            if !said.chosen.is_empty() {
                break;
            }
            let seed = if n < said.seeds * TRIES / 2 && runs <= RUNS / 2 {
                n
            } else {
                n | TIDY
            };
            if worlds.len() == said.seeds as usize || runs > RUNS {
                break;
            }
            match find(addr, seed, &said, &mut runs) {
                Ok(world) => _ = worlds.insert(seed, world),
                Err(why) => *refused.entry(why).or_default() += 1,
            }
        }
        assert!(
            worlds.len() >= ENOUGH || !said.chosen.is_empty(),
            "{addr:08x}: {} of {} worlds found: {refused:#?}",
            worlds.len(),
            said.seeds
        );
        let seeds: &'static [u32] = Vec::leak(worlds.keys().copied().collect());
        let diff = if said.floats {
            self.control_words(&ROUNDING_BY_THREAD)
        } else {
            self
        };
        let diff = if said.varied == 0 {
            diff
        } else {
            diff.varied(said.varied)
        };
        diff.max_calls(100_000)
            .inputs(&[Input::Of(seeds)])
            .setup(move |e, case| build(e, case.word(0), &worlds[&case.word(0)], &said))
    }
}
