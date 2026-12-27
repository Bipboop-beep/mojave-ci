use super::*;

/// `NV_THREAD_HEAP`, read once: `1` turns the thread heap on in every memory made
/// (`mem/pools.rs`); anything else, or unset, leaves it off here. The host's row reads the same
/// variable and takes only `0` or `1` (another value stops the start), so this accepts only `1`.
fn thread_heap_from_env() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var("NV_THREAD_HEAP").is_ok_and(|v| v.trim() == "1"))
}

impl Default for Mem {
    fn default() -> Self {
        Self::new()
    }
}

impl Mem {
    pub fn new() -> Self {
        Self::with_space(Space::new())
    }

    /// [`Mem::new`] for a differential test's engine ([`crate::typed::diff`], which makes
    /// thousands a test): its block one an earlier one on this thread left ([`Space::reusing`]).
    #[cfg(any(test, feature = "test-support"))]
    pub(crate) fn new_reusing() -> Self {
        Self::with_space(Space::reusing())
    }

    fn with_space(space: Space) -> Self {
        Mem {
            space,
            kept: 0,
            keep_hand: 0,
            kept_groups: Box::new([0; KEEP_GROUP_WORDS]),
            #[cfg(test)]
            host_calls: 0,
            #[cfg(any(test, feature = "test-support"))]
            mapping: next_mapping(),
            live: Default::default(),
            heap: heap::Heap::new(),
            watch: None,
            check: None,
            check_store: false,
            #[cfg(any(test, feature = "test-support"))]
            work_left: None,
            #[cfg(any(test, feature = "test-support"))]
            changed: None,
            store_diag: false,
            other_diag: false,
            track: None,
            touch: None,
            store_log: None,
            read_audit: None,
            asked: HashMap::new(),
            pools: thread_heap_from_env().then(|| std::sync::Arc::new(pools::Tables::new())),
            pool_stocks: None,
            pool_cache: Default::default(),
            shared: None,
            defer_hand_back: false,
            race: None,
            view_check: false,
            checking: false,
            view_frame: (0, 0),
            view_path: Vec::new(),
            view_thread: 0,
        }
    }

    /// A `Mem` on the guest space at `base` that doesn't own it (a view, [`Mem::view`]): no heap
    /// of its own, no diagnostics.
    fn view_at(base: *mut u8, shared: Shared) -> Self {
        Mem {
            space: Space {
                base,
                owned: false,
                #[cfg(any(test, feature = "test-support"))]
                written: [!0; WRITTEN_WORDS],
                #[cfg(all(unix, any(test, feature = "test-support")))]
                reuse: false,
            },
            kept: 0,
            keep_hand: 0,
            kept_groups: Box::new([0; KEEP_GROUP_WORDS]),
            #[cfg(test)]
            host_calls: 0,
            #[cfg(any(test, feature = "test-support"))]
            mapping: next_mapping(),
            live: Default::default(),
            heap: heap::Heap::new(),
            watch: None,
            check: None,
            check_store: false,
            #[cfg(any(test, feature = "test-support"))]
            work_left: None,
            #[cfg(any(test, feature = "test-support"))]
            changed: None,
            store_diag: false,
            other_diag: false,
            track: None,
            touch: None,
            store_log: None,
            read_audit: None,
            asked: HashMap::new(),
            pools: None,
            pool_stocks: None,
            pool_cache: Default::default(),
            shared: Some(shared),
            defer_hand_back: false,
            race: None,
            view_check: false,
            checking: false,
            view_frame: (0, 0),
            view_path: Vec::new(),
            view_thread: 0,
        }
    }

    /// Whether [`Mem::start_sharing`] may run now: not shared yet, no memory diagnostic on.
    pub fn can_share(&self) -> bool {
        self.shared.is_none() && self.watch.is_none() && self.touch.is_none() && self.race.is_none()
    }

    /// Real threads (`crate::real_threads`), or the render helpers with stepped threads: this `Mem`
    /// becomes a view of itself, shared: its
    /// whole state moves to a `Mem` that lives for good, and this one keeps only the guest space's
    /// address. Guest loads and stores stay this one's own (the same instructions); the heap
    /// ([`Mem::alloc`], [`Mem::free`], the asked sizes) and the page table ([`Mem::map`],
    /// [`Mem::unmap`]) go to the shared one under one lock. Hand-backs to the system are deferred
    /// from now on ([`Mem::hand_back_deferred`]). Of the memory diagnostics only the block check
    /// may be on (the others need stepped threads); it then sees allocations and frees, which the
    /// views hand it with their thread's running function ([`Mem::with_shared`]), not stores.
    pub fn start_sharing(&mut self) {
        assert!(self.shared.is_none(), "this memory is shared already");
        assert!(
            self.watch.is_none() && self.touch.is_none() && self.race.is_none(),
            "real threads with a memory diagnostic on"
        );
        let checked = self.check.is_some();
        let shared = Shared {
            mem: std::ptr::NonNull::dangling(),
            lock: Box::leak(Box::new(Mutex::new(()))),
        };
        let mut view = Mem::view_at(self.space.base, shared);
        view.view_check = checked;
        view.pools = self.pools.clone();
        // The thread's free blocks go on with the thread (this memory becomes its view).
        view.pool_cache = std::mem::take(&mut self.pool_cache);
        view.checking = checked;
        view.track = self.track.clone();
        view.store_diag = view.track.is_some();
        let mut owner = std::mem::replace(self, view);
        owner.defer_hand_back = true;
        let owner = std::ptr::NonNull::from(Box::leak(Box::new(owner)));
        if let Some(s) = &mut self.shared {
            s.mem = owner;
        }
    }

    /// Another view of the shared memory (a new real thread's, [`Mem::start_sharing`]).
    pub fn view(&self) -> Mem {
        let shared = self.shared.expect("a view of memory that isn't shared");
        let mut view = Mem::view_at(self.space.base, shared);
        view.pools = self.pools.clone();
        view.view_check = self.view_check;
        view.checking = self.view_check;
        view.track = self.track.clone();
        view.store_diag = view.track.is_some();
        view
    }

    /// Real threads: the game thread this view is (its id), named by the block check.
    pub fn set_view_thread(&mut self, id: u32) {
        self.view_thread = id;
    }

    /// Whether this is a view of shared memory ([`Mem::start_sharing`]).
    pub fn is_shared(&self) -> bool {
        self.shared.is_some()
    }
}

#[cfg(test)]
mod tests;
