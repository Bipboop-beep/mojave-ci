use engine_core::prelude::*;
const ADD_REFERENCE: u32 = 0x00c9_0510;

// Typed from 00cf3e60
pub fn attaching_fills_a_missing_entity_with_the_fixed_body_of_the_other_world(
    e: &mut Engine,
    this: Ptr,
) {
    for slot in 0..2 {
        let at = this.addr() + 0x14 + 4 * slot;
        if e.mem.u32(at) == 0 {
            let other = e.mem.u32(this.addr() + 0x18) ^ e.mem.u32(this.addr() + 0x14);
            if other != 0 {
                let world = e.mem.u32(other + 8);
                if world != 0 {
                    let fixed = e.mem.u32(world + 0x24);
                    e.mem.set_u32(at, fixed);
                    e.call(ADD_REFERENCE, &args![fixed]);
                }
            }
        }
    }
}
