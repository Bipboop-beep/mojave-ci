use engine_core::prelude::*;
// Typed from 00cc0410
pub fn print_formatted_arguments(e: &mut Engine, words: &[u32]) -> Ret {
    let arguments = &words[2..];
    let len = u32::try_from(arguments.len()).expect("argument count fits in a game word");
    e.with_stack(0x2728, |e, buf| {
        e.with_stack((4 * len).max(4), |e, list| {
            for (i, &word) in (0u32..).zip(arguments) {
                e.mem.set_u32(list.addr() + 4 * i, word);
            }
            engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x00cb_0f50,
                crate::dispatch::forward::hk_string_vsnprintf(
                    e,
                    crate::word_as(buf),
                    crate::word_as(0x2728u32),
                    crate::word_as(words[1]),
                    crate::word_as(list)
                )
            );
        });
        let writer = e.mem.u32(words[0] + 8);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00cc_0080,
            crate::havok::methods::hkostream_query_string_length(
                e,
                crate::word_as(writer),
                crate::word_as(buf)
            )
        );
    });
    Ret::default()
}
