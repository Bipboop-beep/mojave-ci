//! Stand-ins over functions a mod can replace, for the tests that show that a caller reaches them.
//! The comparison ([`Diff`](engine_core::typed::diff::Diff)) checks that the translation and the
//! typed version make the same calls; [`Reached`] checks that these are the calls the original
//! makes, so both sides passing a replacement by is no agreement.

use engine_core::prelude::*;
use std::cell::RefCell;
use std::rc::Rc;

/// An expected word that is the address of a local: any word in the frames open at the call. The
/// comparison checks which local it is.
pub const LOCAL: u32 = 0x10ca_10ca;

/// A call to a stand-in: the address, the words.
pub type Call = (u32, Vec<u32>);

struct Run {
    /// Where the stack stood at the setup: the frames of the call go down from here.
    stack: u32,
    expected: Vec<Call>,
    calls: Vec<Call>,
}

/// The address the next local gets.
fn stack_top(e: &mut Engine) -> u32 {
    e.with_stack(4, |_, local| local.addr())
}

/// The calls each engine of a comparison makes to its stand-ins.
#[derive(Clone, Default)]
pub struct Reached(Rc<RefCell<Vec<Run>>>);

impl Reached {
    /// Starts an engine's list with the calls it has to make, in order. Each setup calls this once.
    pub fn expect(&self, e: &mut Engine, expected: Vec<Call>) {
        self.0.borrow_mut().push(Run {
            // The last byte of the frame, which is a multiple of 8 bytes.
            stack: stack_top(e) + 7,
            expected,
            calls: Vec::new(),
        });
    }

    /// Puts a stand-in that answers `answer` over the function at `addr` and lists its calls.
    pub fn stand_in(
        &self,
        e: &mut Engine,
        addr: u32,
        mut answer: impl FnMut(&mut Engine, &[u32]) -> Ret + 'static,
    ) {
        let runs = self.0.clone();
        e.register_double(addr, move |e, a| {
            let here = stack_top(e);
            {
                let mut runs = runs.borrow_mut();
                let run = runs.last_mut().expect("`expect` comes first");
                let word = |w: &u32| {
                    if (here..=run.stack).contains(w) {
                        LOCAL
                    } else {
                        *w
                    }
                };
                let words = a.iter().map(word).collect();
                run.calls.push((addr, words));
            }
            answer(e, a)
        });
    }

    /// Every engine made exactly the calls expected of it. Call it before the comparison's own
    /// check: where neither side reaches a stand-in the two agree.
    pub fn check(&self) {
        let runs = self.0.borrow();
        assert!(!runs.is_empty(), "nothing ran");
        // A case has two runs or three: the translation, the typed version by address and, where it
        // has a typed call, direct.
        let wrong: Vec<String> = runs
            .iter()
            .enumerate()
            .filter(|(_, run)| run.calls != run.expected)
            .map(|(i, run)| {
                let (calls, expected) = (&run.calls, &run.expected);
                format!("run {i}: {calls:x?}\n  instead of {expected:x?}")
            })
            .collect();
        assert!(
            wrong.is_empty(),
            "{} of {} runs reached the stand-ins by other calls:\n{}",
            wrong.len(),
            runs.len(),
            wrong.join("\n")
        );
    }
}
