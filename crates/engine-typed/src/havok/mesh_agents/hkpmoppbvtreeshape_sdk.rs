use engine_core::prelude::*;
// Typed from 00d54440
pub fn hkp_mopp_bv_tree_shape_calc_size_for_spu(
    e: &mut Engine,
    this: Ptr,
    word: u32,
    _unused_2: u32,
) -> u32 {
    let me = this.addr();
    let code = e.mem.u32(me + 0x14);
    if e.mem.u8(code + 0x2c) != 0 {
        return 0xffff_ffff;
    }
    let child = e.mem.u32(me + 0x34);
    let size = e.vcall(child, 0x18, &args![word, 0x100u32]).u32() as i32;
    if !(0..=0x100).contains(&size) {
        return 0xffff_ffff;
    }
    e.mem.set_u32(me + 0x38, size as u32);
    0x40
}
