//! The Gamebryo allocator `00aa1070` allocates through, for tests that let `00aa1070` run: it reads
//! the allocator from the word `011f6080` points at (`00aa1086`) and calls its vtable's slot 4
//! (`00aa10a2`, thiscall) with the address of the size first. Its slot 8 is the free
//! `ni_allocator` installs: either install leaves both slots, so a test may make both.
use engine_core::{AbiFn, Engine};

const ALLOCATOR_REFERENCE: u32 = 0x011f_6080;
const PAGE: u32 = 0x1000;
const ALLOCATE_SLOT: u32 = 4;
/// Where the stand-in allocate slot is registered; the draw and shader suites use it the same way.
const ALLOCATE: u32 = 0x00ff_e100;
const FREE_SLOT: u32 = 8;
/// `ni_allocator`'s free.
const FREE: u32 = 0x00ff_e104;
const WORD: u32 = 4;

/// Puts an allocator behind `011f6080` whose allocate slot is `allocate`. Its words are the allocator,
/// then the size's address ([`size`]).
pub fn install(e: &mut Engine, allocate: AbiFn) {
    if !e.mem.is_mapped(ALLOCATOR_REFERENCE) {
        e.map(ALLOCATOR_REFERENCE & !(PAGE - 1), PAGE);
    }
    let vtable = e.mem.alloc(FREE_SLOT + WORD);
    e.mem.set_u32(vtable + ALLOCATE_SLOT, ALLOCATE);
    e.mem.set_u32(vtable + FREE_SLOT, FREE);
    let allocator = e.mem.alloc(WORD);
    e.mem.set_u32(allocator, vtable);
    let holder = e.mem.alloc(WORD);
    e.mem.set_u32(holder, allocator);
    e.mem.set_u32(ALLOCATOR_REFERENCE, holder);
    e.register(ALLOCATE, allocate);
}

/// The size the allocate slot is asked for, from its words.
pub fn size(e: &Engine, words: &[u32]) -> u32 {
    e.mem.u32(words[1])
}
