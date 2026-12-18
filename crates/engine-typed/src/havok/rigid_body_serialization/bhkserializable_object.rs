use engine_core::prelude::*;
const NI_COPY_MEMBERS: u32 = 0x00a5_d450;

const VSLOT_POST_INIT: u32 = 0xa4;

const VSLOT_SET_CINFO: u32 = 0xb0;

fn create_cinfo(e: &mut Engine, this: u32) -> (u32, u32) {
    e.with_stack(4, |e, created| {
        let cinfo = e.vcall(this, VSLOT_CREATE_CINFO, &args![created]).u32();
        (cinfo, e.mem.u32(created.addr()))
    })
}

const VSLOT_CREATE_CINFO: u32 = 0xb4;

// Typed from 00c87600
pub fn bhk_serializable_copy_members(e: &mut Engine, this: Ptr, clone: Ptr, process: Ptr) {
    e.call(NI_COPY_MEMBERS, &args![this, clone, process]);
    let (cinfo, _) = create_cinfo(e, this.addr());
    e.vcall(clone.addr(), VSLOT_SET_CINFO, &args![cinfo]);
    e.vcall(this.addr(), VSLOT_POST_INIT, &args![1u32]);
}
