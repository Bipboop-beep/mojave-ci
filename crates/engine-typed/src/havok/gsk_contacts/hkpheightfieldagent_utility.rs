use engine_core::prelude::*;

// Typed from 00d321e0
pub fn registration_builds_the_agent_entries_for_the_height_field_pair(
    e: &mut Engine,
    dispatcher: Ptr,
) {
    e.with_stack(0x14, |e, entry| {
        let entry = entry.addr();
        for (words, flag_a, type_a, type_b) in [
            (
                [0x00d3_2190, 0x00d3_2370, 0x00d3_23b0, 0x00d3_23f0],
                1u8,
                0x19u32,
                0x1au32,
            ),
            (
                [0x00d3_2110, 0x00d3_17d0, 0x00d3_19e0, 0x00d3_1d30],
                0,
                0x1a,
                0x19,
            ),
        ] {
            for (index, word) in words.into_iter().enumerate() {
                e.mem.set_u32(
                    entry + 4 * u32::try_from(index).expect("index fits in a game word"),
                    word,
                );
            }
            e.mem.set_u8(entry + 0x10, flag_a);
            e.mem.set_u8(entry + 0x11, 1);
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00cf_bbe0,
                crate::havok::collision_manifolds::register_collision_agents(
                    e,
                    crate::word_as(dispatcher),
                    crate::word_as(entry),
                    crate::word_as(type_a),
                    crate::word_as(type_b)
                )
            );
        }
    });
}
