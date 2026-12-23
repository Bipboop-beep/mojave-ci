//! `fallout/ai/run_009c6380`: the search of a node and its children for the first `BSBlastNode`,
//! whose point is copied out (`009c6380`).
//!
//! **Native.** The recursive call is this family's typed call; the kind test, the point getter
//! and the child list are other addresses' calls, and the child list is read through its slot
//! (`vcall`), as the exe calls it.
//!
//! **Threads and floats.** No floats are computed (the point is copied); main and the AI threads
//! run it alike.

use super::FAMILY;
use engine_core::ptr::Ptr;
use engine_core::{typed_call, Engine};

/// The `NiRTTI` of `BSBlastNode` (`0x01202e7c`, by the name its static initializer gives it).
const RTTI_BS_BLAST_NODE: u32 = 0x0120_2e7c;

// Typed from 009c6380
pub fn find_first_blast_node(e: &mut Engine, this: Ptr, node: u32, out: u32) -> bool {
    if node == 0 {
        return false;
    }
    let mut found = false;
    if u8::from(typed_call!(
        crate::draw_f::FAMILY,
        0x0043_b300,
        crate::draw_f::helpers::is_kind_of(
            e,
            crate::word_as(RTTI_BS_BLAST_NODE),
            crate::word_as(node)
        )
    )) != 0
    {
        found = true;
        let point = typed_call!(
            crate::draw::FAMILY,
            0x0045_bb80,
            crate::draw::packet::world_translate(e, crate::word_as(node))
        );
        let words = e.mem.bytes(point, 0xc);
        e.mem.write(out, &words);
    }
    let children = e.vcall(node, 0xc, &[]).u32();
    if children != 0 {
        let mut index = 0u32;
        while !found
            && index
                < u32::from(typed_call!(
                    crate::dispatch::FAMILY,
                    0x0043_b480,
                    crate::dispatch::scene::child_count(e, crate::word_as(children))
                ))
        {
            let child = typed_call!(
                crate::dispatch::FAMILY,
                0x0043_b4a0,
                crate::dispatch::scene::child(e, crate::word_as(children), crate::word_as(index))
            )
            .addr();
            found |= typed_call!(
                FAMILY,
                0x009c_6380,
                find_first_blast_node(e, this, child, out)
            );
            index = index.wrapping_add(1);
        }
    }
    found
}
