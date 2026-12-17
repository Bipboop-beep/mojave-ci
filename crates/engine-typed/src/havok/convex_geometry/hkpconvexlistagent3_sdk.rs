use engine_core::prelude::*;

fn child_body(
    e: &mut Engine,
    body: u32,
    info: u32,
    first: bool,
    stand_in: u32,
    buffer: u32,
) -> Option<u32> {
    let shape = e.mem.u32(body);
    if e.mem.u32(shape + 0xc) != 0x16 {
        return Some(body);
    }
    let first_count = i32::from(e.mem.u8(info + 8));
    let (start, end) = if first {
        (1, first_count)
    } else {
        (first_count + 1, i32::from(e.mem.u8(info + 9)) + first_count)
    };
    let key_offset = if first { 0 } else { first_count as u32 };
    let key = u32::from(e.mem.u8(info + 1 + 2 * key_offset));
    for pair in start..end {
        if u32::from(e.mem.u8(info + 1 + 2 * pair as u32)) != key {
            return None;
        }
    }
    let child = e.vcall(shape + 0x14, 0x14, &args![key, buffer]).u32();
    let third = e.mem.u32(body + 8);
    e.mem.set_u32(stand_in, child);
    e.mem.set_u32(stand_in + 4, key);
    e.mem.set_u32(stand_in + 8, third);
    e.mem.set_u32(stand_in + 0xc, body);
    Some(stand_in)
}

// Typed from 00d32c40
#[allow(clippy::too_many_arguments)]
pub fn update_shape_collection_filter(
    e: &mut Engine,
    _unused_0: u32,
    entry: Ptr,
    input: u32,
    owner: Ptr,
    word_5: u32,
    word_6: u32,
    word_7: u32,
) {
    if e.mem.u8(entry.addr() + 0xb) & 0x20 != 0 {
        return;
    }
    let object = e.mem.u32(owner.addr());
    let answer = e.vcall(object, 0x10, &args![]).u32();
    e.with_stack(0x20, |e, description| {
        let description = description.addr();
        let words = [input, owner.addr(), 0, answer, word_5, word_6, word_7];
        for (index, word) in words.into_iter().enumerate() {
            e.mem.set_u32(
                description + 4 * u32::try_from(index).expect("index fits in a game word"),
                word,
            );
        }
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00da_48e0,
            crate::havok::operations::hk_agent1n_machine_update_shape_collection_filter(
                e,
                crate::word_as(entry.addr() + 0x10),
                crate::word_as(description)
            )
        );
    });
}

// Typed from 00d33390
#[allow(clippy::too_many_arguments)]
pub fn add_contact_point(
    e: &mut Engine,
    this: Ptr,
    body_a: Ptr,
    body_b: Ptr,
    word_3: u32,
    word_4: u32,
    info: Ptr,
    word_6: u32,
) -> u32 {
    e.with_stack(0x240, |e, frame| {
        let frame = frame.addr();
        let (stand_in_b, stand_in_a, buffer) = (frame, frame + 0x10, frame + 0x20);
        let Some(a) = child_body(e, body_a.addr(), info.addr(), true, stand_in_a, buffer) else {
            e.mem.set_u8(this.addr() + 0x10, 1);
            return 0xffff;
        };
        let Some(b) = child_body(e, body_b.addr(), info.addr(), false, stand_in_b, buffer) else {
            e.mem.set_u8(this.addr() + 0x10, 1);
            return 0xffff;
        };
        let inner = e.mem.u32(this.addr() + 0xc);
        e.vcall(inner, 0xc, &args![a, b, word_3, word_4, info, word_6])
            .u32()
    })
}

// Typed from 00d334c0
#[allow(clippy::too_many_arguments)]
pub fn add_toi(
    e: &mut Engine,
    this: Ptr,
    body_a: Ptr,
    body_b: Ptr,
    word_3: u32,
    word_4: u32,
    time: u32,
    word_6: u32,
    info: Ptr,
    word_8: u32,
    word_9: u32,
) -> u32 {
    e.with_stack(0x240, |e, frame| {
        let frame = frame.addr();
        let (stand_in_b, stand_in_a, buffer) = (frame, frame + 0x10, frame + 0x20);
        let Some(a) = child_body(e, body_a.addr(), info.addr(), true, stand_in_a, buffer) else {
            e.mem.set_u8(this.addr() + 0x10, 1);
            return 1;
        };
        let Some(b) = child_body(e, body_b.addr(), info.addr(), false, stand_in_b, buffer) else {
            e.mem.set_u8(this.addr() + 0x10, 1);
            return 1;
        };
        let inner = e.mem.u32(this.addr() + 0xc);
        let time = x87_quiet_bits(time);
        e.vcall(
            inner,
            0x1c,
            &args![a, b, word_3, word_4, time, word_6, info, word_8, word_9],
        )
        .u32()
    })
}
