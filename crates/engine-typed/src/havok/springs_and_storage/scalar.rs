use engine_core::prelude::*;
// Typed from 00d4f090
pub fn hkp_stiff_spring_constraint_data_get_runtime_info(
    e: &mut Engine,
    _this: Ptr,
    flag: u8,
    info: Ptr,
) {
    let (size, count) = if flag != 0 { (8, 1) } else { (0, 0) };
    e.mem.set_u32(info.addr() + 4, count);
    e.mem.set_u32(info.addr(), size);
}
