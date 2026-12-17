use engine_core::prelude::*;

// Typed from 00d2f2c0
pub fn three_entries_are_registered_with_their_types(e: &mut Engine, dispatcher: Ptr) {
    let entries: [([u32; 4], [u8; 2], u32, u32); 3] = [
        (
            [0x00d2_fa00, 0x00d2_e970, 0x00d2_e9b0, 0x00d2_daf0],
            [1, 0],
            10,
            0xffff_ffff,
        ),
        (
            [0x00d2_f9d0, 0x00d3_12f0, 0x00d3_1110, 0x00d2_f0d0],
            [0, 0],
            0xffff_ffff,
            10,
        ),
        (
            [0x00d2_f240, 0x00d3_12f0, 0x00d3_1110, 0x00d2_f0d0],
            [0, 1],
            10,
            10,
        ),
    ];
    e.with_stack(0x14, |e, entry| {
        for (functions, flags, first, second) in entries {
            for (index, function) in functions.into_iter().enumerate() {
                e.mem.set_u32(
                    entry.addr() + 4 * u32::try_from(index).expect("index fits in a game word"),
                    function,
                );
            }
            e.mem.set_u8(entry.addr() + 0x10, flags[0]);
            e.mem.set_u8(entry.addr() + 0x11, flags[1]);
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00cf_bbe0,
                crate::havok::collision_manifolds::register_collision_agents(
                    e,
                    crate::word_as(dispatcher),
                    crate::word_as(entry),
                    crate::word_as(first),
                    crate::word_as(second)
                )
            );
        }
    });
}
