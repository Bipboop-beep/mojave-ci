//! Worlds a test does not have to build: [`Explore::explore`] gives a [`Diff`] cases whose memory is made up as the
//! translation asks for it.
//!
//! A seed names a world. Every word of it is a function of the seed and the word's address: a pointer into a small
//! arena, a small count, a float or any bits. A call through a table that the world made up lands on a made-up
//! function, and each translated callee the test names is one too: it answers a word that depends on the seed, its
//! address and how often it ran. Before the comparison, the translation runs alone. Where it stops on memory or a
//! function the world does not have, the world gets it and the run starts again. A seed whose run still does not end is
//! left out, and [`Explore::explore`] fails when fewer than half of the seeds stay.
//!
//! The comparison is the harness's own, so both sides see the same finished world. What a seed can't reach (a rare
//! constant, a long list) needs a case written by hand.

use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input, ROUNDING_BY_THREAD};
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
/// How often a world may grow before its seed is given up.
const GROWTH: usize = 160;
const CALLS: u32 = 4000;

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
    /// Words with a fixed value, such as the constants a function reads.
    pub data: &'static [(u32, u32)],
    pub seeds: u32,
    pub floats: bool,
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

fn word(seed: u32, at: u32) -> u32 {
    let h = mix(seed, at);
    let pick = h >> 28;
    let rest = h & 0x0fff_ffff;
    match pick {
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

fn held(seed: u32, at: u32) -> u32 {
    let page = at & !(PAGE - 1);
    if (TABLES..TABLES + OBJECTS * PAGE).contains(&page) {
        FUNCTIONS + (at - TABLES)
    } else if at == page && (ARENA..ARENA + OBJECTS * PAGE).contains(&page) {
        TABLES + (page - ARENA)
    } else {
        word(seed, at)
    }
}

fn put_page(e: &mut Engine, seed: u32, page: u32) {
    e.map(page, PAGE);
    let mut bytes = Vec::with_capacity(PAGE as usize);
    for at in (page..page + PAGE).step_by(4) {
        bytes.extend(held(seed, at).to_le_bytes());
    }
    e.mem.write(page, &bytes);
}

/// `at` answers a word, twice its complement and a float, another one each time it runs.
fn answer(e: &mut Engine, seed: u32, at: u32, count: &Rc<RefCell<BTreeMap<u32, u32>>>) {
    let count = Rc::clone(count);
    e.register_double(at, move |_, _| {
        let mut count = count.borrow_mut();
        let ran = count.entry(at).or_default();
        *ran += 1;
        assert!(*ran < CALLS, "a made-up function ran {CALLS} times");
        let eax = word(
            seed ^ 0x5bd1,
            at.wrapping_add(ran.wrapping_mul(0x0011_0003)),
        );
        Ret {
            eax,
            edx: !eax,
            st0: f64::from(f32::from_bits(float(eax))),
        }
    });
}

fn build(e: &mut Engine, seed: u32, world: &World, said: &Worlds) -> Vec<u32> {
    for &page in &world.pages {
        put_page(e, seed, page);
    }
    for &(at, bits) in said.data {
        if world.pages.contains(&(at & !(PAGE - 1))) {
            e.mem.set_u32(at, bits);
        }
    }
    let count = Rc::default();
    for &at in world.functions.iter().chain(said.answers) {
        answer(e, seed, at, &count);
    }
    said.args
        .iter()
        .zip(1..)
        .flat_map(|(arg, k)| match arg {
            Arg::Object(n) => vec![object(*n)],
            Arg::Word => vec![word(seed, k)],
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

fn stop_text(payload: &(dyn std::any::Any + Send)) -> String {
    payload
        .downcast_ref::<String>()
        .cloned()
        .or_else(|| payload.downcast_ref::<&str>().map(|s| (*s).to_string()))
        .unwrap_or_default()
}

/// The world `seed` names for the function at `addr`, or why it has none.
fn find(addr: u32, seed: u32, said: &Worlds) -> Result<World, String> {
    let mut world = World::default();
    world
        .pages
        .extend(said.data.iter().map(|(at, _)| at & !(PAGE - 1)));
    for _ in 0..GROWTH {
        let mut e = Engine::new_untyped_for_test();
        let args = build(&mut e, seed, &world, said);
        let Err(payload) = catch_unwind(AssertUnwindSafe(|| e.call(addr, &args))) else {
            return Ok(world);
        };
        let text = stop_text(payload.as_ref());
        let named = |before: &str| {
            let at = text.split_once(before)?.1.get(..8)?;
            u32::from_str_radix(at, 16).ok()
        };
        if let Some(at) = named("unmapped memory at ") {
            let page = at & !(PAGE - 1);
            if page >= 0x7000_0000 || !world.pages.insert(page) {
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
        let mut refused = BTreeMap::<String, u32>::new();
        SEARCHING.set(true);
        for seed in 0..said.seeds {
            match find(addr, seed, &said) {
                Ok(world) => _ = worlds.insert(seed, world),
                Err(why) => *refused.entry(why).or_default() += 1,
            }
        }
        SEARCHING.set(false);
        assert!(
            worlds.len() * 2 >= said.seeds as usize,
            "{addr:08x}: {} of {} seeds have a world: {refused:#?}",
            worlds.len(),
            said.seeds
        );
        let seeds: &'static [u32] = Vec::leak(worlds.keys().copied().collect());
        let diff = if said.floats {
            self.control_words(&ROUNDING_BY_THREAD)
        } else {
            self
        };
        diff.max_calls(100_000)
            .inputs(&[Input::Of(seeds)])
            .setup(move |e, case| build(e, case.word(0), &worlds[&case.word(0)], &said))
    }
}
