use engine_core::prelude::*;
// Typed from 00dcb280
pub fn struct_array_implementation_set_size(e: &mut Engine, this: u32, size: i32) {
    let count = e.mem.i32(this + 0x10);
    e.mem.set_i32(this + 0x1c, size);
    let mut index = 0i32;
    if count > 0 {
        loop {
            let records = e.mem.u32(this + 0xc);
            let array = e
                .mem
                .u32(records.wrapping_add((index as u32).wrapping_mul(8)) + 4);
            e.vcall(array, 0x10, &args![size]);
            index += 1;
            if index >= e.mem.i32(this + 0x10) {
                break;
            }
        }
    }
}
