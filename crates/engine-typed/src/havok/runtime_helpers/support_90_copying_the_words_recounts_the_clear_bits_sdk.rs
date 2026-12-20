use engine_core::prelude::*;

// Typed from 00cf4f70
pub fn copying_the_words_recounts_the_clear_bits(e: &mut Engine, this: Ptr, source: Ptr) {
    let base = this.addr();
    let source = source.addr();
    let mut index = 0;
    if e.mem.i32(source + 4) > 0 {
        let mut target = base + 0x50;
        loop {
            let data = e.mem.u32(source);
            let word = e.mem.u32(data.wrapping_add(index * 4));
            e.mem.set_u32(target, word);
            index += 1;
            target += 4;
            if index as i32 >= e.mem.i32(source + 4) {
                break;
            }
        }
    }
    let count = e.mem.u32(source + 4);
    let data = e.mem.u32(source);
    let total = e.mem.u32(base + 0x1c);
    let set = engine_core::typed_call!(crate::dispatch::FAMILY, 0x00d8_6680, crate::dispatch::object_callbacks::read_packed_word_range(e,crate::word_as(data),crate::word_as(count)); registers data, count).u32();
    e.mem.set_u16(
        base + 0x26,
        u16::from_le_bytes(
            total.wrapping_sub(set).to_le_bytes()[..2]
                .try_into()
                .unwrap(),
        ),
    );
}
