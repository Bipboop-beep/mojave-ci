//! Memory common to the unplaced form, menu and pathing fixtures.
use engine_core::Engine;
use std::cell::Cell;
use std::rc::Rc;

/// Leave unused fields visible to the memory comparison.
pub fn alloc_filled(e: &mut Engine, size: u32) -> u32 {
    let at = e.mem.alloc(size);
    e.mem.write(at, &vec![0x6b; size as usize]);
    at
}

/// Count calls separately for each setup, including any direct-dispatch run.
#[derive(Clone, Default)]
pub struct CallCount(Rc<Cell<usize>>, Rc<Cell<usize>>);

impl CallCount {
    pub fn expect(&self, n: usize) -> impl Fn() + 'static {
        self.0.set(self.0.get() + n);
        let seen = Rc::clone(&self.1);
        move || seen.set(seen.get() + 1)
    }

    pub fn assert_complete(&self) {
        assert!(self.0.get() > 0);
        assert_eq!(self.1.get(), self.0.get());
    }
}
