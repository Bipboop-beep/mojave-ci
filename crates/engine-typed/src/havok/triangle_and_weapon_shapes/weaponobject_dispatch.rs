use engine_core::prelude::*;

fn copy_words(e: &mut Engine, from: u32, to: u32, words: u32) {
    for word in 0..words {
        let value = e.mem.u32(from + 4 * word);
        e.mem.set_u32(to + 4 * word, value);
    }
}

const CHAIN_TEXT: u32 = 0x010c_5dd8;

const EMPTY_STRING: u32 = 0x0109_b220;

const INTERN_STRING: u32 = 0x00a5_b690;

const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;

// Typed from 00c884c0
pub fn get_transform_recursive(e: &mut Engine, node: u32, stop: u32, out: u32) {
    visit_get_transform_recursive(e, node, stop, out)
}

fn visit_get_transform_recursive(e: &mut Engine, node: u32, stop: u32, out: u32) {
    if node == 0 {
        return;
    }
    if node == stop {
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00a8_6bf0,
            crate::dispatch::math::make_identity(e, crate::word_as(out))
        );
        return;
    }
    let parent = e.mem.u32(node + 0x18);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_84c0,
        get_transform_recursive(e, parent, stop, out)
    );
    e.with_stack(0x34, |e, result| {
        let product = engine_core::typed_call!(crate::dispatch::FAMILY, 0x0062_c250, crate::dispatch::math::compose(e,crate::word_as(out),crate::word_as(result),crate::word_as(node + 0x34)); registers out, result, node + 0x34)
            .u32();
        copy_words(e, product, out, 13);
    });
}

// Typed from 00c88810
pub fn weapon_object_update_chain(e: &mut Engine, this: u32) {
    let owner = e.vcall(this, 0xc, &args![]).u32();
    if owner == 0 {
        return;
    }
    let handle = e.call(INTERN_STRING, &args![CHAIN_TEXT]).u32();
    let (found, released) = e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), handle);
        let found = e.vcall(owner, 0x9c, &args![slot]).u32();
        (found, e.mem.u32(slot.addr()))
    });
    let empty = e.mem.u32(EMPTY_STRING);
    if released != empty {
        e.call(INTERLOCKED_DECREMENT, &args![released.wrapping_sub(8)]);
    }
    if found == 0 {
        return;
    }
    e.with_stack(0x10, |e, block| {
        e.mem.set_f32(block.addr(), 0.0);
        for byte in 0..5 {
            e.mem.set_u8(block.addr() + 4 + byte, 0);
        }
        engine_core::typed_call!(
            crate::scene::FAMILY,
            0x00a5_9c60,
            crate::scene::walk::update(e, crate::word_as(this), crate::word_as(block))
        );
    });
    let parent = e.mem.u32(found + 0x18);
    if parent == 0 {
        return;
    }
    let mut index = 0u32;
    while index < u32::from(e.mem.u16(parent + 0xa6)) {
        let children = e.mem.u32(parent + 0xa0);
        let child = e.mem.u32(children + 4 * index);
        if child != 0 {
            let field = e.mem.u32(child + 0x1c);
            if field != 0 {
                e.vcall(field, 0xa8, &args![]);
                engine_core::typed_call!(
                    crate::havok::FAMILY,
                    0x00c6_a350,
                    crate::havok::display_streams::bhk_world_set_motion(
                        e,
                        crate::word_as(child),
                        crate::word_as(1u32),
                        crate::word_as(0u32),
                        crate::word_as(1u32),
                        crate::word_as(1u32)
                    )
                );
            }
        }
        index += 1;
    }
}
