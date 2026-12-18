use engine_core::prelude::*;

// Typed from 00c8a800
pub fn copies_the_two_words_of_the_inner_object(e: &mut Engine, this: u32, out: u32) {
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_79e0,
        crate::havok::actions::fn_00c879e0(e, crate::word_as(this), crate::word_as(out))
    );
    let object = if this == 0 { 0 } else { e.mem.u32(this + 8) };
    let (first, second) = if object == 0 {
        (0, 0)
    } else {
        (e.mem.u32(object + 0x18), e.mem.u32(object + 0x1c))
    };
    e.mem.set_u32(out + 4, first);
    e.mem.set_u32(out + 8, second);
}
