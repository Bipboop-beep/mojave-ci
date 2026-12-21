use engine_core::prelude::*;
fn forward_query(e: &mut Engine, child: u32, offset: u32, slot: u32, words: &[u32]) -> bool {
    if child == 0 {
        return true;
    }

    e.with_stack(8, |e, scratch| {
        let mut all = vec![scratch.addr()];
        all.extend_from_slice(words);
        let result = e.vcall(child.wrapping_add(offset), slot, &all).u32();
        e.mem.u8(result) != 0
    })
}

// Typed from 00def020
#[allow(clippy::too_many_arguments)] // Preserve the upstream calling convention.
pub fn the_five_word_query_allows_without_a_child(
    e: &mut Engine,
    this: Ptr,
    out: Ptr,
    a2: u32,
    a3: u32,
    a4: u32,
    a5: u32,
    a6: u32,
) -> Ptr {
    let child = e.mem.u32(this.addr().wrapping_add(0x30));
    let allowed = forward_query(e, child, 0xc, 4, &[a2, a3, a4, a5, a6]);
    e.mem.set_u8(out.addr(), u8::from(allowed));
    out
}

// Typed from 00def070
#[allow(clippy::too_many_arguments)] // Preserve the upstream calling convention.
pub fn the_seven_word_query_forwards_to_slot_zero_of_the_child(
    e: &mut Engine,
    this: Ptr,
    out: Ptr,
    a2: u32,
    a3: u32,
    a4: u32,
    a5: u32,
    a6: u32,
    a7: u32,
    a8: u32,
) -> Ptr {
    let child = e.mem.u32(this.addr().wrapping_add(0x30));
    let allowed = forward_query(e, child, 0xc, 0, &[a2, a3, a4, a5, a6, a7, a8]);
    e.mem.set_u8(out.addr(), u8::from(allowed));
    out
}

// Typed from 00def0d0
pub fn the_four_word_query_forwards_to_the_sub_object_at_0x10(
    e: &mut Engine,
    this: Ptr,
    out: Ptr,
    a2: u32,
    a3: u32,
    a4: u32,
    a5: u32,
) -> Ptr {
    let child = e.mem.u32(this.addr().wrapping_add(0x2c));
    let allowed = forward_query(e, child, 0x10, 0, &[a2, a3, a4, a5]);
    e.mem.set_u8(out.addr(), u8::from(allowed));
    out
}
