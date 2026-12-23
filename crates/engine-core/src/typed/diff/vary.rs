//! Worlds beside the ones a test builds ([`Diff::varied`]).
//!
//! A fixture written by hand often reaches one way through a function. From each of the test's worlds, this makes others:
//! it runs the translation alone, notes what the run loaded, changes some of those words (or the call's), and runs again.
//! A world whose run makes a step no other made is kept, and changed further. Only the worlds where the translation ends
//! are compared: one that sends it to memory it does not have says nothing about either version.
//!
//! The sequence is fixed for each address, so a failure comes back.

use super::*;
use crate::mem::{accesses_of, Access};
use std::cell::Cell;

/// The loads and stores a run on a varied world may make, for the translation. The typed version gets more, so that
/// only a loop that doesn't end stops it.
const WORK: u64 = 20_000;
/// How many of the test's own worlds are varied.
const BASES: usize = 12;
/// The executable's constants: a typed version may hold them as its own.
const CONSTANTS: std::ops::Range<u32> = 0x00fd_f000..0x0118_3000;

/// One word of a world or of the call that is not as the test's setup made it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Change {
    /// These many bytes at this address.
    Memory { at: u32, bytes: u8, value: u64 },
    /// A word of the call.
    Argument { at: usize, value: u32 },
}

impl Change {
    pub(super) fn make(&self, e: &mut Engine, words: &mut [u32]) {
        match *self {
            Change::Memory { at, bytes, value } => {
                e.mem.write(at, &value.to_le_bytes()[..usize::from(bytes)]);
            }
            Change::Argument { at, value } => words[at] = value,
        }
    }
}

/// The changes, for a report.
pub(super) fn shown(changes: &[Change]) -> String {
    let mut text = String::new();
    for change in changes {
        text += &match *change {
            Change::Memory { at, bytes, value } => {
                format!(
                    ", [{at:08x}]={value:0width$x}",
                    width = 2 * usize::from(bytes)
                )
            }
            Change::Argument { at, value } => format!(", argument {at}={value:08x}"),
        };
    }
    text
}

/// How many worlds a test without [`Diff::varied`] tries: none, unless `NV_VARY` says how many.
pub(super) fn by_default() -> usize {
    static ASKED: OnceLock<usize> = OnceLock::new();
    *ASKED.get_or_init(|| {
        std::env::var("NV_VARY").map_or(0, |n| n.parse().expect("NV_VARY is a number of worlds"))
    })
}

pub(super) fn work(branch: Branch) -> u64 {
    if branch == Branch::Translation {
        WORK
    } else {
        4 * WORK
    }
}

thread_local! {
    static SEARCHING: Cell<bool> = const { Cell::new(false) };
}

/// Whether this thread looks for worlds: its runs have no failure to report.
pub(super) fn searching() -> bool {
    SEARCHING.get()
}

/// The stops of a search are its result, so their messages are left out of the test's output.
fn stay_quiet_while_searching() {
    static HOOK: Once = Once::new();
    HOOK.call_once(|| {
        let before = std::panic::take_hook();
        std::panic::set_hook(Box::new(move |info| {
            if !searching() {
                before(info);
            }
        }));
    });
}

/// xorshift64.
struct Random(u64);

impl Random {
    fn new(seed: u32) -> Random {
        Random((u64::from(seed) ^ 0x9e37_79b9_7f4a_7c15).wrapping_mul(0xbf58_476d_1ce4_e5b9) | 1)
    }

    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }

    fn below(&mut self, n: usize) -> usize {
        ((self.next() >> 16) % n as u64) as usize
    }

    fn one_of<T: Copy>(&mut self, of: &[T]) -> T {
        of[self.below(of.len())]
    }

    /// A float of ordinary size with all its mantissa bits random.
    fn float(&mut self) -> f32 {
        let bits = self.next();
        let exponent = 120 + (bits >> 40) as u32 % 16;
        f32::from_bits((bits as u32 & 0x807f_ffff) | exponent << 23)
    }
}

/// What a run loaded that the test's world held, not what the run itself stored.
struct Loaded {
    at: u32,
    bytes: u8,
    value: u64,
    pointer: bool,
}

/// A world whose run ended, and what it says about the function.
struct World {
    case: Case,
    changes: Vec<Change>,
    words: Vec<u32>,
    loaded: Vec<Loaded>,
}

impl World {
    /// Another value for something the run loaded, or for a word of the call.
    fn change(&self, random: &mut Random) -> Option<Change> {
        if self.loaded.is_empty() || (!self.words.is_empty() && random.below(8) == 0) {
            let at = random.below(self.words.len().max(1));
            let value = *self.words.get(at)?;
            let value = self.word(value, value >= 0x1_0000, random);
            return Some(Change::Argument { at, value });
        }
        let old = &self.loaded[random.below(self.loaded.len())];
        let value = match old.bytes {
            8 => {
                let float = f64::from_bits(old.value);
                let new = f64::from(random.float());
                random
                    .one_of(&[new, new / 3.0, -float, float * 1.5, 0.0, f64::NAN])
                    .to_bits()
            }
            4 => u64::from(self.word(old.value as u32, old.pointer, random)),
            bytes => {
                let mask = (1u64 << (8 * bytes)) - 1;
                let bit = 1 << random.below(8 * usize::from(bytes));
                let any = random.next();
                let small = any % 0x54;
                random.one_of(&[
                    0,
                    1,
                    small,
                    any,
                    old.value ^ bit,
                    old.value ^ 1,
                    old.value.wrapping_add(1),
                    old.value.wrapping_sub(1),
                    mask,
                ]) & mask
            }
        };
        Some(Change::Memory {
            at: old.at,
            bytes: old.bytes,
            value,
        })
    }

    /// Another value for a 32-bit word: an integer, a float, or one the function met elsewhere, which can be a pointer to
    /// another object or make two words equal.
    fn word(&self, old: u32, pointer: bool, random: &mut Random) -> u32 {
        let met: Vec<u32> = (self.loaded.iter())
            .filter(|l| l.bytes == 4 && l.pointer == pointer)
            .map(|l| l.value as u32)
            .collect();
        if pointer {
            return if met.is_empty() || random.below(2) == 0 {
                0
            } else {
                random.one_of(&met)
            };
        }
        let exponent = old >> 23 & 0xff;
        let float = f32::from_bits(old);
        let new = random.float();
        // Zero is as often a float as an integer.
        if (0x60..0xa0).contains(&exponent) || (old == 0 && random.below(2) == 0) {
            let near = f32::from_bits(old ^ 1 << random.below(23));
            let special = f32::from_bits(random.one_of(F32_VALUES));
            return match random.below(16) {
                0 => special,
                1 | 2 => -float,
                3 | 4 => near,
                5 | 6 if !met.is_empty() => f32::from_bits(random.one_of(&met)),
                7 | 8 => float * 1.25,
                9 => 0.0,
                _ => new,
            }
            .to_bits();
        }
        let bit = 1 << random.below(32);
        let any = random.next() as u32;
        let values = [
            0,
            1,
            2,
            any % 0x54,
            any % 0x10,
            old.wrapping_add(1),
            old.wrapping_sub(1),
            old ^ bit,
            old ^ 1 << (any % 12),
            u32::MAX,
            new.to_bits(),
            if met.is_empty() {
                3
            } else {
                random.one_of(&met)
            },
        ];
        random.one_of(&values)
    }
}

/// The steps of a run that tell its way through the function: each load or store with the one before it, by their place
/// in the page, and each call with the one before it.
fn steps(accesses: &[Access], calls: &[Seen]) -> Vec<u64> {
    let place =
        |a: &Access| u64::from(a.at & 0xfff) << 5 | u64::from(a.bytes) << 1 | u64::from(a.store);
    let pairs = accesses
        .windows(2)
        .map(|two| place(&two[0]) << 20 | place(&two[1]));
    let calls = calls
        .windows(2)
        .map(|two| 1 << 63 | u64::from(two[0].addr) << 32 | u64::from(two[1].addr));
    pairs.chain(calls).collect()
}

impl Diff {
    /// Beside the test's own worlds, tries `n` made from them by changing what the function loads, and compares those
    /// that lead it another way (and some that don't). For a test whose own worlds reach little; `NV_VARY=n` does it for
    /// every test of a run.
    pub fn varied(mut self, n: usize) -> Diff {
        self.varied = Some(n);
        self
    }

    pub(super) fn vary(
        &self,
        n: usize,
        watched: &Watched,
        applied: &OnceCell<Applied>,
        report: &mut Report,
    ) {
        stay_quiet_while_searching();
        let control_words = report.control_words.clone();
        let mut random = Random::new(self.addr);
        let mut seen = HashSet::new();
        let mut kept: Vec<World> = Vec::new();
        let look = |case: Case, changes: Vec<Change>| {
            SEARCHING.set(true);
            let (side, accesses) = accesses_of(|| {
                self.side(
                    &case,
                    control_words[0],
                    watched,
                    applied,
                    Branch::Translation,
                    &changes,
                )
            });
            SEARCHING.set(false);
            if side.stop.is_some() {
                return None;
            }
            let mut stored = HashSet::new();
            let mut loaded: Vec<Loaded> = Vec::new();
            for a in &accesses {
                if a.store {
                    stored.extend(a.at..a.at.saturating_add(u32::from(a.bytes)));
                } else if !stored.contains(&a.at)
                    && !side.on_stack(a.at)
                    && !CONSTANTS.contains(&a.at)
                {
                    stored.insert(a.at);
                    loaded.push(Loaded {
                        at: a.at,
                        bytes: a.bytes,
                        value: a.value,
                        pointer: a.bytes == 4
                            && a.value >= 0x1_0000
                            && side.engine.mem.is_mapped(a.value as u32),
                    });
                }
            }
            let steps = steps(&accesses, &side.calls);
            let words = side.words;
            Some((
                World {
                    case,
                    changes,
                    words,
                    loaded,
                },
                steps,
            ))
        };
        let mut own = cases(&self.inputs, self.max_cases);
        own.extend(swept_cases(
            &self.inputs,
            self.float_sweep,
            u64::from(self.addr),
        ));
        for k in 0..own.len().min(BASES) {
            let case = own[k * own.len() / own.len().min(BASES)].clone();
            if self.stop_cases.as_ref().is_some_and(|on| on(&case)) {
                continue;
            }
            if let Some((world, steps)) = look(case, Vec::new()) {
                seen.extend(steps);
                kept.push(world);
            }
        }
        let before = seen.len();
        let mut ended = 0;
        for _ in 0..n {
            if kept.is_empty() {
                break;
            }
            // Half of them from the newest worlds, which have been changed least often.
            let from = if random.below(2) == 0 {
                kept.len() - 1 - random.below(kept.len().min(4))
            } else {
                random.below(kept.len())
            };
            let parent = &kept[from];
            let mut changes = parent.changes.clone();
            for _ in 0..=random.below(3) {
                changes.extend(parent.change(&mut random));
            }
            if changes.len() == parent.changes.len() {
                continue;
            }
            let Some((world, steps)) = look(parent.case.clone(), changes) else {
                continue;
            };
            ended += 1;
            let is_new = steps.into_iter().filter(|step| seen.insert(*step)).count() > 0;
            if is_new || ended % 4 == 0 {
                report.varied += 1;
                let mut own = Report {
                    control_words: control_words.clone(),
                    changes: world.changes.clone(),
                    ..Report::default()
                };
                for word in &control_words {
                    self.run_case(&world.case, *word, watched, applied, &mut own);
                }
                // The bits of a NaN a changed word made are no difference in the game, and what the calls do with them
                // after the first is the same difference again.
                if own.found > 0 && !own.first.first().is_some_and(|d| nan_bits_only(&d.what)) {
                    report.found += own.found;
                    report.first.extend(own.first);
                    report.first.truncate(KEEP_FOUND);
                }
            }
            // Some that go no new way too: a way behind several conditions is reached by changing one after another.
            if is_new || random.below(8) == 0 {
                kept.push(world);
            }
        }
        note(self.addr, n, before, seen.len(), kept.len(), ended, report);
    }
}

/// Whether the two sides differ in the bits of a NaN alone.
fn nan_bits_only(found: &Found) -> bool {
    let nan = |w: u32| f32::from_bits(w).is_nan();
    match found {
        Found::Call {
            translation: Some((a, one)),
            typed: Some((b, other)),
            ..
        } => {
            a == b
                && one.len() == other.len()
                && one.iter().zip(other).all(|two| match two {
                    (Word::Plain(x), Word::Plain(y)) => x == y || nan(*x) && nan(*y),
                    (x, y) => x == y,
                })
        }
        Found::Return { translation, typed } => {
            (translation.eax, translation.edx) == (typed.eax, typed.edx)
                && translation.st0.is_nan()
                && typed.st0.is_nan()
        }
        _ => false,
    }
}

/// One line a test to the file `NV_VARY_LOG` names: what its varied worlds came to.
fn note(
    addr: u32,
    n: usize,
    before: usize,
    after: usize,
    kept: usize,
    ended: usize,
    report: &Report,
) {
    let Ok(path) = std::env::var("NV_VARY_LOG") else {
        return;
    };
    let test = std::thread::current().name().unwrap_or("?").to_string();
    let first = report
        .first
        .first()
        .map_or(String::new(), Difference::to_string);
    let line = format!(
        "{addr:08x}\t{test}\t{n}\t{ended}\t{before}\t{after}\t{kept}\t{}\t{}\t{first}\n",
        report.varied, report.found
    );
    let file = std::fs::File::options()
        .create(true)
        .append(true)
        .open(path);
    file.and_then(|mut f| f.write_all(line.as_bytes()))
        .expect("NV_VARY_LOG can be written");
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::prelude::*;

    /// Reads a kind, and for one kind out of 256 a list of floats up to a limit it also reads.
    fn right(e: &mut Engine, p: Ptr) -> f32 {
        if e.mem.u8(p.addr() + 4) != 0x31 {
            return 0.0;
        }
        let list = e.mem.u32(p.addr() + 8);
        let mut sum = 0.0;
        for k in 0..e.mem.u32(p.addr() + 12).min(4) {
            sum += e.mem.f32(list + 4 * k);
        }
        sum
    }

    fn wrong(e: &mut Engine, p: Ptr) -> f32 {
        let sum = right(e, p);
        if e.mem.u8(p.addr() + 4) == 0x31 && e.mem.u32(p.addr() + 12) == 2 {
            return -sum;
        }
        sum
    }

    fn compared(typed: (u32, AbiFn), n: usize) -> Report {
        Diff::new(typed)
            .translation(entry!(0x0040_2000, right(Ptr) -> f32).1)
            .setup(|e, _| {
                let list = e.mem.alloc(16);
                for k in 0..4 {
                    e.mem.set_f32(list + 4 * k, 1.5 + k as f32);
                }
                let p = e.mem.alloc(16);
                e.mem.set_u32(p + 8, list);
                e.mem.set_u32(p + 12, 1);
                vec![p]
            })
            .varied(n)
            .run()
    }

    #[test]
    fn a_way_the_fixture_never_takes_is_found_and_compared() {
        let typed = entry!(0x0040_2000, wrong(Ptr) -> f32);
        assert!(compared(typed, 0).is_same());
        let report = compared(typed, 4000);
        assert!(report.found > 0 && report.varied > 0);
        let first = report.first[0].to_string();
        assert!(first.contains("]=31"), "{first}");
        // The same worlds each time.
        assert_eq!(first, compared(typed, 4000).first[0].to_string());
    }

    #[test]
    fn equal_versions_agree_on_every_varied_world() {
        fn alike(e: &mut Engine, p: Ptr) -> f32 {
            right(e, p)
        }
        let report = compared(entry!(0x0040_2000, alike(Ptr) -> f32), 4000);
        assert!(report.varied > 100);
        report.assert_same();
    }
}
