use engine_core::prelude::*;
// Typed from 00d33260
pub fn copy_record(e: &mut Engine, this: Ptr, source: Ptr) -> Ptr {
    let (to, from) = (this.addr(), source.addr());
    for offset in [0, 4, 8, 0xc, 0x10] {
        let word = e.mem.u32(from + offset);
        e.mem.set_u32(to + offset, word);
    }
    let staged: Vec<u32> = (0..16)
        .map(|word| e.mem.u32(from + 0x20 + 4 * word))
        .collect();
    for (word, value) in staged.into_iter().enumerate() {
        e.mem.set_u32(
            to + 0x20 + 4 * u32::try_from(word).expect("index fits in a game word"),
            value,
        );
    }
    this
}
