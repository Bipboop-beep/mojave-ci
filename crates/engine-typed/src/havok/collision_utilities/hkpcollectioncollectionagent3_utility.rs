use engine_core::prelude::*;
// Typed from 00d34db0
#[allow(clippy::too_many_arguments)] // Registered argument list.
pub fn the_visit_block_holds_the_words_and_the_two_answers(
    e: &mut Engine,
    _unused_1: u32,
    stream: u32,
    first: Ptr,
    second: Ptr,
    fifth: u32,
    sixth: u32,
    seventh: u32,
) {
    let first_object = e.mem.u32(first.addr());
    let second_object = e.mem.u32(second.addr());
    let first_answer = e.vcall(first_object, 0x10, &args![]).u32();
    let second_answer = e.vcall(second_object, 0x10, &args![]).u32();
    e.with_stack(0x1c, |e, block| {
        let block = block.addr();
        for (index, word) in [
            first.addr(),
            second.addr(),
            first_answer,
            second_answer,
            fifth,
            sixth,
            seventh,
        ]
        .into_iter()
        .enumerate()
        {
            e.mem.set_u32(
                block + 4 * u32::try_from(index).expect("index fits in a game word"),
                word,
            );
        }
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00da_4900,
            crate::dispatch::forward::forward_visit_all_agents(
                e,
                crate::word_as(stream),
                crate::word_as(block)
            )
        );
    });
}
