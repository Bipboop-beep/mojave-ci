use engine_core::prelude::*;
const DEFAULT_VECTOR_FLOAT: u32 = 0x0101_1d78;

const VECTOR_ASSIGN: u32 = 0x004b_4db0;

fn action_of(e: &Engine, this: Ptr) -> u32 {
    if this.is_null() {
        0
    } else {
        e.mem.u32(this.addr() + 8)
    }
}

fn copy_bytes(e: &mut Engine, to: u32, from: u32, len: u32) {
    let data = e.mem.bytes(from, len);
    e.mem.write(to, &data);
}

// Typed from 00cc3a50
pub fn bhk_dashpot_action_copy_cinfo(e: &mut Engine, this: Ptr, cinfo: u32) {
    engine_core::typed_call!(crate::havok::FAMILY, 0x00c8_a800, crate::havok::triangle_and_weapon_shapes::support_21_copies_the_two_words_of_the_inner_object_object::copies_the_two_words_of_the_inner_object(e,crate::word_as(this.addr()),crate::word_as(cinfo)));
    let default = e.mem.u32(DEFAULT_VECTOR_FLOAT);
    e.with_stack(0x20, |e, local| {
        let first = local.addr();
        let second = first + 0x10;
        for lane in [0, 4, 8, 12] {
            e.mem.set_u32(first + lane, default);
            e.mem.set_u32(second + lane, default);
        }
        let action = action_of(e, this);
        if action != 0 {
            copy_bytes(e, first, action + 0x20, 16);
            copy_bytes(e, second, action + 0x30, 16);
        }
        e.call(VECTOR_ASSIGN, &args![cinfo + 0x10, first]);
        e.call(VECTOR_ASSIGN, &args![cinfo + 0x10, second]);
    });
    let action = action_of(e, this);
    let first = if action != 0 {
        x87_quiet_bits(e.mem.u32(action + 0x40))
    } else {
        0
    };
    e.mem.set_u32(cinfo + 0x30, first);
    let action = action_of(e, this);
    let second = if action != 0 {
        x87_quiet_bits(e.mem.u32(action + 0x44))
    } else {
        0
    };
    e.mem.set_u32(cinfo + 0x34, second);
}
