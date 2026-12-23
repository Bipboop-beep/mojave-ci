//! `BSCore/run_00aa7810` (Xbox PDB source unit), subsystem `BSCore`: its functions in
//! FalloutNV.exe 1.4.0.525, typed.
//!
//! `MemoryHeap` (vtable `010a28fc`, RTTI `.?AVMemoryHeap@@`): its
//! constructor and destructor, and the members its vtable holds at `+0x08`
//! (allocate), `+0x0c` (free), `+0x10` (pointer in heap), `+0x24` (block
//! size), `+0x30` (reserve and commit the heap's memory), `+0x34` (release
//! it), `+0x38` (commit pages) and `+0x3c` (decommit pages); plus an empty
//! `IMemoryHeap` member (slot `+0x2c` of `010a28c8`). The base class's
//! fields are read at their offsets (`AbstractHeap`, Xbox PDB names, as in
//! `run_00aa8ca0.rs`); the two bytes after the base at +0x20f0 and +0x20f1
//! are `MemoryHeap`'s own (not in the Xbox PDB, whose class is larger).

use super::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;

/// `MemoryHeap`'s vtable.
const MEMORY_HEAP_VTABLE: u32 = 0x010a_28fc;
/// The `MemoryManager` singleton and its deallocation
/// (`thiscall(manager, block)`).
const MEMORY_MANAGER: u32 = 0x011f_6238;
const MEMORY_MANAGER_DEALLOCATE: u32 = 0x00aa_4060;
/// Import slots of `VirtualAlloc` and `VirtualFree`.
const VIRTUAL_ALLOC: u32 = 0x00fd_f114;
const VIRTUAL_FREE: u32 = 0x00fd_f10c;
/// `VirtualAlloc`/`VirtualFree` flags.
const MEM_COMMIT: u32 = 0x1000;
const MEM_RESERVE: u32 = 0x2000;
const MEM_DECOMMIT: u32 = 0x4000;
const MEM_RELEASE: u32 = 0x8000;
const PAGE_READWRITE: u32 = 4;

/// `AbstractHeap` field offsets (Xbox PDB names).
const PAGE_SIZE: u32 = 0x10; // iPageSize
const MEM_HEAP_SIZE: u32 = 0x14; // MemHeapSize
const MEM_HEAP: u32 = 0x30; // pMemHeap
/// `MemoryHeap`'s own bytes (PC): the constructor's last argument, and a
/// flag the destructor sets.
const OWN_FLAG: u32 = 0x20f0;
const DESTROYED: u32 = 0x20f1;

// Typed from 00aa7830
/// Leave the heap untouched in virtual slot 0x2c.
pub fn fn_00aa7830(_e: &mut Engine, _this: Ptr) {}

// Typed from 00aa78a0
/// Construct a memory heap with the requested initial capacity.
// Translation incomplete: 00aa78a0 - the FS:[0] exception frame (runs the AbstractHeap destructor if the set-up throws) is not translated
pub fn memory_heap_construct(
    e: &mut Engine,
    this: Ptr,
    size: u32,
    initial_size: u32,
    name: u32,
    flag: u8,
) -> Ptr {
    engine_core::typed_call!(
        crate::bs_core::FAMILY,
        0x00aa_8ca0,
        crate::bs_core::abstract_heap_setup::abstract_heap_construct(
            e,
            crate::word_as(this),
            crate::word_as(size),
            crate::word_as(initial_size),
            crate::word_as(name),
            crate::word_as(0x10000u32)
        )
    );
    e.mem.set_u32(this.addr(), MEMORY_HEAP_VTABLE);
    e.mem.set_u8(this.addr() + OWN_FLAG, flag);
    e.mem.set_u8(this.addr() + DESTROYED, 0);
    engine_core::typed_call!(
        crate::bs_core::FAMILY,
        0x00aa_8dd0,
        crate::bs_core::abstract_heap_setup::fn_00aa8dd0(e, crate::word_as(this))
    );
    this
}

// Typed from 00aa7930
/// Shut down the heap before base destruction.
// Translation incomplete: 00aa7930 - the FS:[0] exception frame (runs the AbstractHeap destructor if the tear-down throws) is not translated
pub fn memory_heap_destruct(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), MEMORY_HEAP_VTABLE);
    engine_core::typed_call!(
        crate::bs_core::FAMILY,
        0x00aa_8ea0,
        crate::bs_core::abstract_heap_setup::fn_00aa8ea0(e, crate::word_as(this))
    );
    e.mem.set_u8(this.addr() + DESTROYED, 1);
    engine_core::typed_call!(
        crate::bs_core::FAMILY,
        0x00aa_8da0,
        crate::bs_core::abstract_heap_setup::abstract_heap_destruct(e, crate::word_as(this))
    );
}

// Typed from 00aa79a0
/// Reserve a virtual address range for heap storage.
pub fn fn_00aa79a0(e: &mut Engine, this: Ptr, reserve: u32, commit: u32) -> u32 {
    let _page_size = e.mem.u32(this.addr() + PAGE_SIZE);
    let _flag = e.mem.u8(this.addr() + OWN_FLAG);
    let mut memory = e
        .call(
            VIRTUAL_ALLOC,
            &args![0u32, reserve, MEM_RESERVE, PAGE_READWRITE],
        )
        .u32();
    if memory != 0 {
        let committed = e
            .call(
                VIRTUAL_ALLOC,
                &args![memory, commit, MEM_COMMIT, PAGE_READWRITE],
            )
            .u32();
        if committed == 0 {
            e.call(VIRTUAL_FREE, &args![memory, 0u32, MEM_RELEASE]);
            memory = 0;
        }
    }
    memory
}

// Typed from 00aa7a30
/// Release the complete virtual allocation.
pub fn fn_00aa7a30(e: &mut Engine, _this: Ptr, memory: u32) -> u32 {
    e.call(VIRTUAL_FREE, &args![memory, 0u32, MEM_RELEASE])
        .u32()
}

// Typed from 00aa7a50
/// Commit page-aligned storage at the requested heap offset.
pub fn fn_00aa7a50(e: &mut Engine, this: Ptr, base: u32, offset: u32, size: u32) -> u32 {
    let at = base.wrapping_add(offset);
    let page = e.mem.u32(this.addr() + PAGE_SIZE);
    let mask = !e.mem.u32(this.addr() + PAGE_SIZE).wrapping_sub(1);
    let mut size = size.wrapping_add(page) & mask;
    let committed = e
        .call(VIRTUAL_ALLOC, &args![at, size, MEM_COMMIT, PAGE_READWRITE])
        .u32();
    if committed == 0 {
        size = 0;
    }
    size
}

// Typed from 00aa7ab0
/// Decommit only the whole pages covered by the size.
pub fn fn_00aa7ab0(e: &mut Engine, this: Ptr, base: u32, offset: u32, size: u32) -> u32 {
    let page = e.mem.u32(this.addr() + PAGE_SIZE);
    let mut size = !page.wrapping_sub(1) & size;
    if size < e.mem.u32(this.addr() + PAGE_SIZE) {
        size = 0;
    } else {
        let start = base.wrapping_add(offset).wrapping_sub(size);
        let freed = e
            .call(VIRTUAL_FREE, &args![start, size, MEM_DECOMMIT])
            .u32();
        if freed != 1 {
            size = 0;
        }
    }
    size
}

// Typed from 00aa7b20
/// Allocate a heap block using the size argument alone.
pub fn fn_00aa7b20(e: &mut Engine, this: Ptr, size: u32, _unused_2: u32) -> u32 {
    engine_core::typed_call!(crate::bs_core::FAMILY, 0x00aa_8f50, crate::bs_core::abstractheap::abstract_heap_base_allocate(e,crate::word_as(this),crate::word_as(size)); registers this, size).u32()
}

// Typed from 00aa7b40
/// Skip null pointers when returning blocks to the heap.
pub fn fn_00aa7b40(e: &mut Engine, this: Ptr, block: u32, _unused_2: u32) {
    if block != 0 {
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00aa_98f0,
            crate::dispatch::runtime_objects::abstract_heap_update_enter_critical_section(
                e,
                crate::word_as(this),
                crate::word_as(block)
            )
        );
    }
}

// Typed from 00aa7be0
/// Mask the header flags out of the block size.
pub fn fn_00aa7be0(e: &mut Engine, _this: Ptr, block: u32, _unused_2: u32) -> u32 {
    e.mem.u32(block.wrapping_sub(4)) & 0x0fff_ffff
}

// Typed from 00aa7e20
/// Optionally free the memory heap object after teardown.
pub fn fn_00aa7e20(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x00aa_7930, memory_heap_destruct(e, this));
    if flags & 1 != 0 {
        e.call(MEMORY_MANAGER_DEALLOCATE, &args![MEMORY_MANAGER, this]);
    }
    this
}

// Typed from 00aa7e70
/// Check the address against the half-open heap range.
pub fn fn_00aa7e70(e: &mut Engine, this: Ptr, pointer: u32) -> bool {
    let start = e.mem.u32(this.addr() + MEM_HEAP);
    if pointer < start {
        return false;
    }
    let end = e
        .mem
        .u32(this.addr() + MEM_HEAP)
        .wrapping_add(e.mem.u32(this.addr() + MEM_HEAP_SIZE));
    pointer < end
}

/// `IMemoryHeap`'s vtable (`010a28c8`, RTTI `.?AVIMemoryHeap@@`).
const I_MEMORY_HEAP_VTABLE: u32 = 0x010a_28c8;
/// `AbstractHeap::pName` (Xbox PDB, +4).
const NAME: u32 = 0x04;
/// A block header's flag the decommit sets in its size word (+4).
const DECOMMITTED: u32 = 0x2000_0000;

/// What `00aa7ca0` and `00aa7d00` write for a heap with the byte at +0x20f0 set: one zero
/// word through the stream's virtual slot +8 (`(buffer, 4)`), answering what it answers.
fn write_zero_word(e: &mut Engine, stream: u32) -> u32 {
    e.with_stack(4, |e, word| {
        e.mem.set_u32(word.addr(), 0);
        e.vcall(stream, 8, &args![word, 4u32]).u32()
    })
}

// Typed from 00aa7810
/// Restore the interface vtable during heap destruction.
pub fn fn_00aa7810(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), I_MEMORY_HEAP_VTABLE);
}

// Typed from 00aa7840
/// Finish interface teardown and conditionally release storage.
pub fn fn_00aa7840(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.mem.set_u32(this.addr(), I_MEMORY_HEAP_VTABLE);
    if flags & 1 != 0 {
        e.call(MEMORY_MANAGER_DEALLOCATE, &args![MEMORY_MANAGER, this]);
    }
    this
}

// Typed from 00aa7870
/// Read the zero-overhead heap's name pointer.
pub fn fn_00aa7870(e: &mut Engine, this: Ptr) -> u32 {
    e.mem.u32(this.addr() + 8)
}

// Typed from 00aa7890
/// Ignore the argument and return zero to the virtual caller.
pub fn fn_00aa7890(_e: &mut Engine, _this: Ptr, _unused_1: u32) -> u32 {
    0
}

// Typed from 00aa7b70
/// Check heap membership before inspecting the block header flag.
pub fn fn_00aa7b70(e: &mut Engine, this: Ptr, block: u32) -> bool {
    let header = block.wrapping_sub(8);
    if !e.vcall(this.addr(), 0x10, &args![block]).bool() {
        return false;
    }
    e.mem.u32(header.wrapping_add(4)) & 0x4000_0000 == 0
}

// Typed from 00aa7c00
/// Include the eight header bytes in the allocation footprint.
pub fn fn_00aa7c00(e: &mut Engine, _this: Ptr, block: u32) -> u32 {
    (e.mem.u32(block.wrapping_sub(4)) & 0x0fff_ffff).wrapping_add(8)
}

// Typed from 00aa7c30
/// Return a zero result through the local slot.
pub fn fn_00aa7c30(_e: &mut Engine, _this: Ptr) -> u32 {
    0
}

// Typed from 00aa7c50
/// Report zero without consulting heap state.
pub fn fn_00aa7c50(_e: &mut Engine, _this: Ptr) -> u32 {
    0
}

// Typed from 00aa7c60
/// Gate the detailed statistics flag on the heap mode.
pub fn fn_00aa7c60(e: &mut Engine, this: Ptr, stats: u32, flag: u8) -> u32 {
    let keep = if e.mem.u8(this.addr() + OWN_FLAG) != 0 {
        0
    } else {
        1
    };
    let flag = flag & keep;
    engine_core::typed_call!(crate::dispatch::FAMILY, 0x00aa_a0e0, crate::dispatch::object_callbacks::abstract_heap_update_in_order(e,crate::word_as(this),crate::word_as(stats),crate::word_as(u32::from(flag))); registers this, stats, u32::from(flag))
        .u32()
}

// Typed from 00aa7ca0
/// Write bucket details or an empty record according to heap mode.
pub fn fn_00aa7ca0(e: &mut Engine, this: Ptr, stream: u32) -> u32 {
    if e.mem.u8(this.addr() + OWN_FLAG) == 0 {
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00aa_a310,
            crate::dispatch::unplaced_b_g4_a::fn_00aaa310(e, this.addr(), stream)
        )
    } else {
        write_zero_word(e, stream)
    }
}

// Typed from 00aa7d00
/// Select block diagnostics according to the heap mode.
pub fn fn_00aa7d00(e: &mut Engine, this: Ptr, stream: u32, flag: u8) -> u32 {
    if e.mem.u8(this.addr() + OWN_FLAG) == 0 {
        engine_core::typed_call!(crate::dispatch::FAMILY, 0x00aa_a430, crate::dispatch::object_callbacks::abstract_heap_update_in_order_2(e,crate::word_as(this),crate::word_as(stream),crate::word_as(u32::from(flag))); registers this, stream, u32::from(flag))
            .u32()
    } else {
        write_zero_word(e, stream)
    }
}

// Typed from 00aa7d60
/// Check whether the free block spans at least one heap page.
pub fn fn_00aa7d60(e: &mut Engine, this: Ptr, header: u32) {
    let mut size = e.mem.u32(header.wrapping_add(4)) & 0x0fff_ffff;
    if size < e.mem.u32(this.addr() + PAGE_SIZE) {
        return;
    }
    let data = header.wrapping_add(8);
    let page = e.mem.u32(this.addr() + PAGE_SIZE);
    let mask = !e.mem.u32(this.addr() + PAGE_SIZE).wrapping_sub(1);
    let start = data.wrapping_add(page).wrapping_sub(1) & mask;
    let mask = !e.mem.u32(this.addr() + PAGE_SIZE).wrapping_sub(1);
    size = size.wrapping_sub(start.wrapping_sub(data)) & mask;
    if size < e.mem.u32(this.addr() + PAGE_SIZE) {
        return;
    }
    e.call(VIRTUAL_FREE, &args![start, size, MEM_DECOMMIT]);
    let word = e.mem.u32(header.wrapping_add(4));
    e.mem.set_u32(header.wrapping_add(4), word | DECOMMITTED);
}

// Typed from 00aa7e50
/// Expose the name stored in the abstract heap.
pub fn fn_00aa7e50(e: &mut Engine, this: Ptr) -> u32 {
    e.mem.u32(this.addr() + NAME)
}

pub(super) fn registrations() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00aa_7810, fn_00aa7810(Ptr)),
        entry!(0x00aa_7840, fn_00aa7840(Ptr, u32)-> Ptr),
        entry!(0x00aa_7870, fn_00aa7870(Ptr)-> u32),
        entry!(0x00aa_7890, fn_00aa7890(Ptr, u32)-> u32),
        entry!(0x00aa_7b70, fn_00aa7b70(Ptr, u32)-> bool),
        entry!(0x00aa_7c00, fn_00aa7c00(Ptr, u32)-> u32),
        entry!(0x00aa_7c30, fn_00aa7c30(Ptr)-> u32),
        entry!(0x00aa_7c50, fn_00aa7c50(Ptr)-> u32),
        entry!(0x00aa_7c60, fn_00aa7c60(Ptr, u32, u8)-> u32),
        entry!(0x00aa_7ca0, fn_00aa7ca0(Ptr, u32)-> u32),
        entry!(0x00aa_7d00, fn_00aa7d00(Ptr, u32, u8)-> u32),
        entry!(0x00aa_7d60, fn_00aa7d60(Ptr, u32)),
        entry!(0x00aa_7e50, fn_00aa7e50(Ptr)-> u32),
        entry!(0x00aa_7830, fn_00aa7830(Ptr)),
        entry!(0x00aa_78a0, memory_heap_construct(Ptr, u32, u32, u32, u8)-> Ptr),
        entry!(0x00aa_7930, memory_heap_destruct(Ptr)),
        entry!(0x00aa_79a0, fn_00aa79a0(Ptr, u32, u32)-> u32),
        entry!(0x00aa_7a30, fn_00aa7a30(Ptr, u32)-> u32),
        entry!(0x00aa_7a50, fn_00aa7a50(Ptr, u32, u32, u32)-> u32),
        entry!(0x00aa_7ab0, fn_00aa7ab0(Ptr, u32, u32, u32)-> u32),
        entry!(0x00aa_7b20, fn_00aa7b20(Ptr, u32, u32)-> u32),
        entry!(0x00aa_7b40, fn_00aa7b40(Ptr, u32, u32)),
        entry!(0x00aa_7be0, fn_00aa7be0(Ptr, u32, u32)-> u32),
        entry!(0x00aa_7e20, fn_00aa7e20(Ptr, u32)-> Ptr),
        entry!(0x00aa_7e70, fn_00aa7e70(Ptr, u32)-> bool),
    ]
}
