//! `BSCore/run_00aa45a0` (Xbox PDB source unit), subsystem `BSCore`: its functions in
//! FalloutNV.exe 1.4.0.525, typed.
//!
//! `MemoryManager` (the singleton at `011f6238`) heap lookups and the
//! constructor of its `BSMapBase<unsigned long, ScrapHeap*>`. The manager's
//! fields are read at their PC offsets; their order matches the Xbox PDB's
//! `iNumHeaps` (+0x02, `u16`), `iNumPhysicalHeaps` (+0x04, `u16`),
//! `ppHeaps` (+0x08) and `ppPhysicalHeaps` (+0x124), names not confirmed
//! for the PC build. Heaps are `IMemoryHeap` objects called through their
//! vtables by slot offset.

use super::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;

/// `MemoryManager` (PC) +0x02: number of entries of the first heap array.
const HEAP_COUNT: u32 = 0x02;
/// `MemoryManager` (PC) +0x04: number of entries of the second heap array.
const SECOND_HEAP_COUNT: u32 = 0x04;
/// `MemoryManager` (PC) +0x08: the first heap array (`IMemoryHeap**`).
const HEAPS: u32 = 0x08;
/// `MemoryManager` (PC) +0x124: the second heap array (`IMemoryHeap**`).
const SECOND_HEAPS: u32 = 0x124;

/// The `MemoryManager` singleton.
const MEMORY_MANAGER: u32 = 0x011f_6238;
/// `MemoryManager`'s allocator (`this`, size).
const MEMORY_MANAGER_ALLOCATE: u32 = 0x00aa_3e40;
/// The vtable of `BSMapBase<unsigned long, ScrapHeap*>` (`.?AV?$BSMapBase@IPAVScrapHeap@@@@`
/// through its RTTI locator).
const SCRAP_HEAP_MAP_VTABLE: u32 = 0x010a_2618;

crate::image! {
    /// `BSMapBase<unsigned long,ScrapHeap *>` (Xbox PDB), 0x10 bytes.
    pub struct ScrapHeapMap / ScrapHeapMapImage: 0x10 {
0x00 vtable: u32,
0x04 m_uiHashSize: u32,
0x08 m_ppkHashTable: u32,
0x0C m_uiCount: u32,
}
}

fn count(e: &Engine, manager: Ptr, offset: u32) -> u32 {
    e.mem.u16(manager.addr().wrapping_add(offset)) as u32
}

fn array_entry(e: &Engine, manager: Ptr, offset: u32, index: u32) -> u32 {
    let array = e.mem.u32(manager.addr().wrapping_add(offset));
    e.mem.u32(array.wrapping_add(index.wrapping_mul(4)))
}

// Typed from 00aa45a0
/// Find the primary heap that owns the address.
pub fn fn_00aa45a0(e: &mut Engine, this: Ptr, pointer: u32) -> Ptr {
    let mut index: u16 = 0;
    while (index as u32) < count(e, this, HEAP_COUNT) {
        let heap = array_entry(e, this, HEAPS, index as u32);
        if e.vcall(heap, 0x10, &args![pointer]).bool() {
            return Ptr::new(heap);
        }
        index = index.wrapping_add(1);
    }
    Ptr::NULL
}

// Typed from 00aa4610
/// Search secondary heaps for the supplied pointer.
pub fn fn_00aa4610(e: &mut Engine, this: Ptr, pointer: u32) -> Ptr {
    let mut found = 0u32;
    let mut index: u16 = 0;
    while (index as u32) < count(e, this, SECOND_HEAP_COUNT) && found == 0 {
        let heap = array_entry(e, this, SECOND_HEAPS, index as u32);
        if e.vcall(heap, 0x10, &args![pointer]).bool() {
            found = array_entry(e, this, SECOND_HEAPS, index as u32);
        }
        index = index.wrapping_add(1);
    }
    Ptr::new(found)
}

// Typed from 00aa46a0
/// Resolve a combined index across both heap arrays.
pub fn fn_00aa46a0(e: &mut Engine, this: Ptr, index: u32) -> Ptr {
    if index < count(e, this, HEAP_COUNT) {
        Ptr::new(array_entry(e, this, HEAPS, index))
    } else if index.wrapping_sub(count(e, this, HEAP_COUNT)) < count(e, this, SECOND_HEAP_COUNT) {
        Ptr::new(array_entry(
            e,
            this,
            SECOND_HEAPS,
            index.wrapping_sub(count(e, this, HEAP_COUNT)),
        ))
    } else {
        Ptr::NULL
    }
}

// Typed from 00aa4710
/// Request statistics from the indexed heap.
pub fn fn_00aa4710(e: &mut Engine, this: Ptr, index: u32, flag: u8, stats: u32) -> bool {
    let heap = typed_call!(FAMILY, 0x00aa_46a0, fn_00aa46a0(e, this, index));
    if heap.is_null() {
        return false;
    }
    e.vcall(heap.addr(), 0x18, &args![stats, flag as u32]);
    true
}

// Typed from 00aa4760
/// Offset a secondary heap index before fetching its statistics.
pub fn fn_00aa4760(e: &mut Engine, this: Ptr, index: u32, flag: u8, stats: u32) -> bool {
    let first = count(e, this, HEAP_COUNT);
    typed_call!(
        FAMILY,
        0x00aa_4710,
        fn_00aa4710(e, this, first.wrapping_add(index), flag, stats)
    )
}

// Typed from 00aa4790
/// `00aa4710` with the same arguments (its result is returned in `AL`).
pub fn fn_00aa4790(e: &mut Engine, this: Ptr, index: u32, flag: u8, stats: u32) -> bool {
    typed_call!(
        FAMILY,
        0x00aa_4710,
        fn_00aa4710(e, this, index, flag, stats)
    )
}

// Typed from 00aa47c0
/// Returns 0; its two stack words are never read.
pub fn fn_00aa47c0(_e: &mut Engine, _this: Ptr, _unused_1: u32, _unused_2: u32) -> u32 {
    0
}

// Typed from 00aa47e0
/// Initialize the thread ID to scrap heap table.
pub fn fn_00aa47e0(e: &mut Engine, this: Ptr<ScrapHeapMap>, hash_size: u32) -> Ptr<ScrapHeapMap> {
    e.set(this, ScrapHeapMap::vtable, SCRAP_HEAP_MAP_VTABLE);
    e.set(this, ScrapHeapMap::m_uiHashSize, hash_size);
    e.set(this, ScrapHeapMap::m_uiCount, 0);
    if hash_size != 0 {
        let bytes = e.get(this, ScrapHeapMap::m_uiHashSize).wrapping_shl(2);
        let table = e
            .call(MEMORY_MANAGER_ALLOCATE, &args![MEMORY_MANAGER, bytes])
            .u32();
        e.set(this, ScrapHeapMap::m_ppkHashTable, table);
        let bytes = e.get(this, ScrapHeapMap::m_uiHashSize).wrapping_shl(2);
        let table = e.get(this, ScrapHeapMap::m_ppkHashTable);
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00ec_61c0,
            crate::crt::mem::memset(
                e,
                crate::word_as(table),
                crate::word_as(0u32),
                crate::word_as(bytes)
            )
        );
    }
    this
}

pub(super) fn registrations() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00aa_45a0, fn_00aa45a0(Ptr, u32)-> Ptr),
        entry!(0x00aa_4610, fn_00aa4610(Ptr, u32)-> Ptr),
        entry!(0x00aa_46a0, fn_00aa46a0(Ptr, u32)-> Ptr),
        entry!(0x00aa_4710, fn_00aa4710(Ptr, u32, u8, u32)-> bool),
        entry!(0x00aa_4760, fn_00aa4760(Ptr, u32, u8, u32)-> bool),
        entry!(0x00aa_4790, fn_00aa4790(Ptr, u32, u8, u32)-> bool),
        entry!(0x00aa_47c0, fn_00aa47c0(Ptr, u32, u32)-> u32),
        entry!(
            0x00aa_47e0,
            fn_00aa47e0(Ptr<ScrapHeapMap>, u32) -> Ptr<ScrapHeapMap>
        ),
    ]
}
