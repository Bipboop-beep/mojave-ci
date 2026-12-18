use engine_core::prelude::*;
// Typed from 00e3df60
pub fn hkx_vertex_description_get_element_decl(
    e: &mut Engine,
    this: Ptr,
    usage: u16,
    index: i32,
) -> u32 {
    let size = e.mem.i32(this.addr() + 4);
    let mut found = 0;
    let mut position = 0;
    if size > 0 {
        let data = e.mem.u32(this.addr());
        let mut word = data.wrapping_add(6);
        loop {
            if e.mem.u16(word) == usage {
                if found == index {
                    return data.wrapping_add(position * 0xc);
                }
                found += 1;
            }
            position += 1;
            word = word.wrapping_add(0xc);
            if position as i32 >= size {
                break;
            }
        }
    }
    0
}
