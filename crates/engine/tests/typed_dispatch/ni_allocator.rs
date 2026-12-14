//! The allocator NiAlloc's free (`00aa10f0`, native in the dispatch family) calls: `011f6080` points
//! to it through a word, and its vtable's +8 is [`FREE`] (thiscall: the allocator, then the block, 9
//! and -1). Its +4 is the allocate `typed_lifecycle/allocator.rs` installs: either install leaves
//! both slots, so a test may make both.
use engine_core::Engine;

/// The stand-in address of the allocator's free, which each test registers.
pub const FREE: u32 = 0x00ff_e104;

/// Points `011f6080` at the allocator.
pub fn install(e: &mut Engine) {
    const ALLOCATOR_REFERENCE: u32 = 0x011f_6080;
    const ALLOCATE_SLOT: u32 = 4;
    /// `typed_lifecycle/allocator.rs`'s allocate.
    const ALLOCATE: u32 = 0x00ff_e100;
    const FREE_SLOT: u32 = 8;
    const WORD: u32 = 4;
    if !e.mem.is_mapped(ALLOCATOR_REFERENCE) {
        e.map(ALLOCATOR_REFERENCE, WORD);
    }
    let vtable = e.mem.alloc(FREE_SLOT + WORD);
    e.mem.set_u32(vtable + ALLOCATE_SLOT, ALLOCATE);
    e.mem.set_u32(vtable + FREE_SLOT, FREE);
    let allocator = e.mem.alloc(WORD);
    e.mem.set_u32(allocator, vtable);
    let holder = e.mem.alloc(WORD);
    e.mem.set_u32(holder, allocator);
    e.mem.set_u32(ALLOCATOR_REFERENCE, holder);
}
