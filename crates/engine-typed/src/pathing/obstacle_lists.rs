//! The `BSSimpleList<NiPointer<ObstacleData>>` contains test of the navmesh obstacle manager.

use engine_core::ptr::Ptr;
use engine_core::Engine;

/// `00631820`: the node's item differs from the value at the argument's address.
/// The `BSSimpleList` node's `m_pkNext` offset.
const NEXT: u32 = 0x4;

// Typed from 006c6400
/// `BSSimpleList<NiPointer<ObstacleData>>::Contains`: walks the nodes while `00631820` says the
/// node's item differs from the value at `value`; true when a node was found.
pub fn obstacle_list_contains(e: &mut Engine, this: Ptr, value: u32) -> bool {
    let mut node = this.addr();
    while node != 0 {
        if engine_core::typed_call!(
            crate::env::FAMILY,
            0x0063_1820,
            crate::env::water_listener::first_words_differ(e, Ptr::new(node), Ptr::new(value))
        ) & 0xff
            == 0
        {
            break;
        }
        node = e.mem.u32(node + NEXT);
    }
    node != 0
}
