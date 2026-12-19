use engine_core::prelude::*;

use crate::havok::counted_block_helpers::quantized_rays_havok::walk;

// Typed from 00df2750
pub fn sweep(e: &mut Engine, result: Ptr, tree: Ptr, path: Ptr, listener: Ptr, radius: f32) -> Ptr {
    let p = path.addr();
    let reach = [32, 36, 40].map(|off| radius + e.mem.f32(p + off));
    e.with_stack(0x1a0, |e, f| {
        walk::<1>(
            e,
            result.addr(),
            tree.addr(),
            p,
            p + 16,
            listener.addr(),
            reach,
            0,
            f.addr(),
        );
    });
    result
}
