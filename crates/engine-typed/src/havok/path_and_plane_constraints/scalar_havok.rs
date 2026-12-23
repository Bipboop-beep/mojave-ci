use engine_core::prelude::*;
// Typed from 00d84780
pub fn point_to_plane_get_runtime_info(e: &mut Engine, _this: Ptr, flag: u8, info: Ptr) {
    let (size, count) = if flag != 0 { (8, 1) } else { (0, 0) };
    e.mem.set_u32(info.addr() + 4, count);
    e.mem.set_u32(info.addr(), size);
}

// Typed from 00deef60
pub fn pulley_get_runtime_info(e: &mut Engine, _this: Ptr, flag: u8, info: Ptr) {
    let (size, count) = if flag != 0 { (8, 1) } else { (0, 0) };
    e.mem.set_u32(info.addr() + 4, count);
    e.mem.set_u32(info.addr(), size);
}
