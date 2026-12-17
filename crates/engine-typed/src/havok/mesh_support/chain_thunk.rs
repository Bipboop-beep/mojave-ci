use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
// Typed from 00e458c0
#[allow(clippy::too_many_arguments)]
pub fn chain_thunk_walks_to_the_root_node(
    e: &mut Engine,
    this: Ptr,
    out: u32,
    _unused_2: u32,
    node: u32,
    _unused_4: u32,
    object: u32,
    argument: u32,
) -> u32 {
    let against = e.vcall(object, 0x10, &args![argument]).u32();
    let mut root = node;
    loop {
        let parent = e.mem.u32(root.wrapping_add(0xc));
        if parent == 0 {
            break;
        }
        root = parent;
    }
    let layers = e.mem.u32(root.wrapping_add(0x1c));
    typed_call!(
        FAMILY,
        0x00e4_55f0,
        crate::havok::vehicle_meshes::get_step(
            e,
            Ptr::<()>::new(this.addr().wrapping_sub(0xc)),
            out,
            layers,
            against
        )
    );
    out
}
