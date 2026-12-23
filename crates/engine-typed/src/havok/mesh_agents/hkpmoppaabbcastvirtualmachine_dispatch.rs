use super::hkpmoppaabbcastvirtualmachine_box_casts::set_vec4;
use engine_core::prelude::*;

fn vec4(e: &Engine, at: u32) -> [f32; 4] {
    [
        e.mem.f32(at),
        e.mem.f32(at + 4),
        e.mem.f32(at + 8),
        e.mem.f32(at + 12),
    ]
}

// Typed from 00da7180
pub fn the_record_copy_moves_vectors_floats_and_words(e: &mut Engine, this: Ptr, source: Ptr) {
    let to = this.addr();
    let from = source.addr();
    set_vec4(e, to, vec4(e, from));
    set_vec4(e, to + 0x10, vec4(e, from + 0x10));
    let value = x87_quiet(e.mem.f32(from + 0x20));
    e.mem.set_f32(to + 0x20, value);
    let word = e.mem.u32(from + 0x24);
    e.mem.set_u32(to + 0x24, word);
    let value = x87_quiet(e.mem.f32(from + 0x28));
    e.mem.set_f32(to + 0x28, value);
    let word = e.mem.u32(from + 0x2c);
    e.mem.set_u32(to + 0x2c, word);
    let word = e.mem.u32(from + 0x30);
    e.mem.set_u32(to + 0x30, word);
}
