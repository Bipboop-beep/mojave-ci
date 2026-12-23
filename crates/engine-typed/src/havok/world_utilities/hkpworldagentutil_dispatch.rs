use engine_core::prelude::*;
// Typed from 00cc0e20
pub fn hkp_world_agent_util_get_island_from_agent_entry(
    e: &mut Engine,
    entry: u32,
    first: Ptr,
    second: Ptr,
) -> Ptr {
    let searched_first = e.mem.i32(first.addr() + 0x60) <= e.mem.i32(second.addr() + 0x60);
    let searched = if searched_first { first } else { second };
    let count = e.mem.i32(searched.addr() + 0x60);
    let mut found = false;
    if count > 0 {
        let chunks = e.mem.u32(searched.addr() + 0x5c);
        for index in 0..count as u32 {
            let start = e.mem.u32(chunks + 4 * index);
            if start <= entry && entry < start.wrapping_add(0x200) {
                found = true;
                break;
            }
        }
    }
    if found == searched_first {
        first
    } else {
        second
    }
}
