use engine_core::prelude::*;
fn copy_vector(e: &mut Engine, from: u32, to: u32) {
    for word in 0..4 {
        let value = e.mem.u32(from + 4 * word);
        e.mem.set_u32(to + 4 * word, value);
    }
}

// Typed from 00de47e0
pub fn update_common_parameters(
    e: &mut Engine,
    this: Ptr,
    constraint: Ptr,
    first_out: Ptr,
    second_out: Ptr,
) {
    let at = this.addr();
    let second_body = e.mem.u32(constraint.addr() + 0x18);
    let first_body = e.mem.u32(constraint.addr() + 0x14);
    for index in 0..4 {
        copy_vector(
            e,
            second_body + 0xf0 + 0x10 * index,
            first_out.addr() + 0x10 * index,
        );
    }
    for index in 0..4 {
        copy_vector(
            e,
            first_body + 0xf0 + 0x10 * index,
            second_out.addr() + 0x10 * index,
        );
    }
    for index in 0..3 {
        copy_vector(e, first_out.addr() + 0x10 * index, at + 0x90 + 0x10 * index);
    }
    for index in 0..3 {
        copy_vector(
            e,
            second_out.addr() + 0x10 * index,
            at + 0x60 + 0x10 * index,
        );
    }
    copy_vector(e, first_out.addr() + 0x30, at + 0x30);
    copy_vector(e, second_out.addr() + 0x30, at + 0x20);
}
