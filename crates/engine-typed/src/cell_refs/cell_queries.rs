use engine_core::prelude::*;
use engine_core::types::{NiTListItem, NiTPointerList};
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

// Typed from 00559a70
/// Appends a node to a pointer list (name not confirmed): links `node`
/// (next 0, previous the old tail) after the tail, makes it the head when
/// the list was empty, makes it the tail and counts it.
pub fn fn_00559a70(e: &mut Engine, this: Ptr<NiTPointerList>, node: Ptr<NiTListItem>) {
    e.set(node, NiTListItem::m_pkNext, 0);
    let tail = e.get(this, NiTPointerList::m_pkTail);
    e.set(node, NiTListItem::m_pkPrev, tail);
    if tail == 0 {
        e.set(this, NiTPointerList::m_pkHead, node.addr());
    } else {
        e.mem.set_u32(tail, node.addr());
    }
    e.set(this, NiTPointerList::m_pkTail, node.addr());
    let count = e.get(this, NiTPointerList::m_uiCount);
    e.set(this, NiTPointerList::m_uiCount, count.wrapping_add(1));
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![entry!(
        0x0055_9a70,
        fn_00559a70(Ptr<NiTPointerList>, Ptr<NiTListItem>)
    )]
}
