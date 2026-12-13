use engine_core::Engine;

pub(super) const EXPRESSION: u32 = 0x1000;
pub(super) const MODIFIER: u32 = 0x2000;
pub(super) const PHONEME: u32 = 0x3000;
pub(super) const CUSTOM: u32 = 0x4000;

pub(super) fn install(e: &mut Engine) {
    const WORD: u32 = 4;
    const EXPRESSIONS: u32 = 0x0119_b41c;
    const MODIFIERS: u32 = 0x0119_b458;
    const CUSTOM_NAME: u32 = 0x0119_b49c;
    const PHONEMES: u32 = 0x0119_b4a0;
    const PHONEME_COUNT: u32 = 16;
    const END: u32 = PHONEMES + PHONEME_COUNT * WORD;
    e.map(EXPRESSIONS, END - EXPRESSIONS);

    // The single custom name ends where the first phoneme begins.
    for (begin, end, first) in [
        (EXPRESSIONS, MODIFIERS, EXPRESSION),
        (MODIFIERS, CUSTOM_NAME, MODIFIER),
        (CUSTOM_NAME, PHONEMES, CUSTOM),
        (PHONEMES, END, PHONEME),
    ] {
        for index in 0..(end - begin) / WORD {
            e.mem.set_u32(begin + index * WORD, first + index);
        }
    }
}
