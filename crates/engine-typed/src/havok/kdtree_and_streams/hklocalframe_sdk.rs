use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
// Typed from 00df6710
pub fn the_world_position_applies_each_ancestors_transform(
    e: &mut Engine,
    this: Ptr,
    position: Ptr,
) {
    e.vcall(this.addr(), 0x14, &args![position]);
    let mut frame = e.vcall(this.addr(), 0x20, &args![]).u32();
    if frame != 0 {
        e.with_stack(0x40, |e, transform| {
            while frame != 0 {
                e.vcall(frame, 0xc, &args![transform]);
                typed_call!(
                    FAMILY,
                    0x00c7_f640,
                    crate::havok::maths::set_transformed_pos(e, position, transform, position)
                );
                frame = e.vcall(frame, 0x20, &args![]).u32();
            }
        });
    }
}
