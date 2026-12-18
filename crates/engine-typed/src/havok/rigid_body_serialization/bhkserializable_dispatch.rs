use engine_core::prelude::*;
const VSLOT_CINFO_SIZE: u32 = 0xa8;

pub(in crate::havok) fn create_cinfo(e: &mut Engine, this: u32) -> (u32, u32) {
    e.with_stack(4, |e, created| {
        let cinfo = e.vcall(this, VSLOT_CREATE_CINFO, &args![created]).u32();
        (cinfo, e.mem.u32(created.addr()))
    })
}

const VSLOT_CREATE_CINFO: u32 = 0xb4;

// Typed from 00c87710
pub fn bhk_serializable_load_c_info(e: &mut Engine, this: Ptr, stream: Ptr) -> u32 {
    let (cinfo, _) = create_cinfo(e, this.addr());
    let size = e.vcall(this.addr(), VSLOT_CINFO_SIZE, &args![]).u32();
    let file = e.mem.u32(stream.addr() + 0x24c);
    let read = e.mem.u32(file + 8);
    let count = e.call(read, &args![file, cinfo, size, 0u32, 0u32]).u32();
    let total = e.mem.u32(file + 4);
    e.mem.set_u32(file + 4, total.wrapping_add(count));
    size
}
