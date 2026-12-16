use engine_core::prelude::*;
// Typed from 00cf3dd0
pub fn get_entity_value(e: &mut Engine, this: Ptr) -> u32 {
    let mut entity = e.mem.u32(this.addr() + 0x14);
    if e.mem.u8(entity + 0xe8) == 5 {
        entity = e.mem.u32(this.addr() + 0x18);
    }
    e.mem.u32(entity + 0xcc)
}
