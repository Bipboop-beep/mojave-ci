use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;

fn with_aligned_frame<R>(e: &mut Engine, below: u32, f: impl FnOnce(&mut Engine, u32) -> R) -> R {
    e.with_stack(below + 0x10, |e, raw| {
        let boundary = (raw.addr() + below + 0xf) & !0xf;
        f(e, boundary - below)
    })
}

fn write_float_result(e: &mut Engine, archive: u32, value: f64) {
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d6_09c0,
        crate::havok::display_streams::hk_oarchive_write_float32(
            e,
            crate::word_as(archive),
            crate::word_as(store_float(value))
        )
    );
}

fn write_vector_from(e: &mut Engine, archive: u32, function: u32, shape: u32, scratch: u32) {
    let vector = e.call(function, &args![shape, scratch]).u32();
    engine_core::typed_call!(crate::dispatch::FAMILY, 0x00dd_a730, crate::dispatch::forward::hkdisplayserializeostream_forward_write_array_float32(e,crate::word_as(Ptr::<()>::new(archive)),crate::word_as(vector)); registers Ptr::<()>::new(archive),
            vector).u32();
}

// Typed from 00dda8c0
pub fn the_first_types_write_their_transform_and_vectors(e: &mut Engine, this: u32, shape: u32) {
    // The exe aligns ESP, then `SUB ESP,0x64` and three pushes: a 0x70-byte frame with the vector
    // copy at +0x10 (type 1, 00dda91b), the two vectors of type 4 at +0x20 and +0x30 and the three
    // of type 5 at +0x40, +0x50 and +0x60 (00ddaa4e..00ddaada).
    with_aligned_frame(e, 0x70, |e, frame| {
        let kind = e.mem.u32(shape + 0x50);
        engine_core::typed_call!(crate::havok::FAMILY, 0x00d6_05b0, crate::havok::memory_and_packfiles::hkoarchive_callback::hk_oarchive_write8(e,crate::word_as(Ptr::<()>::new(this)),crate::word_as(kind.to_le_bytes()[0])); registers Ptr::<()>::new(this),
                kind.to_le_bytes()[0]).u32();
        if kind.wrapping_sub(1) > 8 {
            return;
        }
        match kind {
            1 => {
                engine_core::typed_call!(crate::havok::FAMILY, 0x00dd_a740, crate::havok::command_and_memory_ops::hkdisplayserializeostream_vector::hk_display_serialize_o_stream_write_transform(e,crate::word_as(Ptr::<()>::new(this)),crate::word_as(shape + 0x10)); registers Ptr::<()>::new(this), shape + 0x10).u32();
                let copy = frame + 0x10;
                for lane in 0..4 {
                    let word = e.mem.u32(shape + 0x60 + 4 * lane);
                    e.mem.set_u32(copy + 4 * lane, word);
                }
                let lane_three = e.mem.u32(copy + 0xc);
                engine_core::typed_call!(
                    crate::havok::FAMILY,
                    0x00d6_09c0,
                    crate::havok::display_streams::hk_oarchive_write_float32(
                        e,
                        crate::word_as(this),
                        crate::word_as(x87_quiet_bits(lane_three))
                    )
                );
                engine_core::typed_call!(crate::dispatch::FAMILY, 0x00dd_a730, crate::dispatch::forward::hkdisplayserializeostream_forward_write_array_float32(e,crate::word_as(Ptr::<()>::new(this)),crate::word_as(copy)); registers Ptr::<()>::new(this), copy).u32();
                let word = e.mem.u32(shape + 0x70);
                engine_core::typed_call!(
                    crate::havok::FAMILY,
                    0x00d6_0940,
                    crate::havok::display_streams::hk_oarchive_write32(
                        e,
                        crate::word_as(this),
                        crate::word_as(word)
                    )
                );
                let word = e.mem.u32(shape + 0x74);
                engine_core::typed_call!(
                    crate::havok::FAMILY,
                    0x00d6_0940,
                    crate::havok::display_streams::hk_oarchive_write32(
                        e,
                        crate::word_as(this),
                        crate::word_as(word)
                    )
                );
            }
            2 => {
                engine_core::typed_call!(crate::havok::FAMILY, 0x00dd_a740, crate::havok::command_and_memory_ops::hkdisplayserializeostream_vector::hk_display_serialize_o_stream_write_transform(e,crate::word_as(Ptr::<()>::new(this)),crate::word_as(shape + 0x10)); registers Ptr::<()>::new(this), shape + 0x10).u32();
                engine_core::typed_call!(crate::dispatch::FAMILY, 0x00dd_a730, crate::dispatch::forward::hkdisplayserializeostream_forward_write_array_float32(e,crate::word_as(Ptr::<()>::new(this)),crate::word_as(shape + 0x60)); registers Ptr::<()>::new(this), shape + 0x60).u32();
            }
            3 => {
                for vector in [
                    typed_call!(FAMILY, 0x00de_1150, crate::havok::fields::member_address_at_60_1(e, crate::word_as(shape)); registers shape).u32(),
                    typed_call!(FAMILY, 0x00de_1160, crate::havok::fields::member_address_at_70_1(e, crate::word_as(shape)); registers shape).u32(),
                ] {
                    engine_core::typed_call!(crate::dispatch::FAMILY, 0x00dd_a730, crate::dispatch::forward::hkdisplayserializeostream_forward_write_array_float32(e,crate::word_as(Ptr::<()>::new(this)),crate::word_as(vector)); registers Ptr::<()>::new(this), vector).u32();
                }
            }
            4 => {
                let scratch = frame + 0x20;
                write_vector_from(e, this, 0x00de_5300, shape, scratch);
                write_vector_from(e, this, 0x00de_5320, shape, scratch + 0x10);
                for value in [
                    typed_call!(FAMILY, 0x00de_5350, crate::havok::fields::read_f32_at_84(e, crate::word_as(shape)); registers shape).f64(),
                    typed_call!(FAMILY, 0x00de_5340, crate::havok::fields::read_f32_at_88(e, crate::word_as(shape)); registers shape).f64(),
                ] {
                    write_float_result(e, this, value);
                }
                let word = typed_call!(
                    FAMILY,
                    0x00de_5360,
                    crate::havok::fields::read_i32_at_80(e, Ptr::new(shape))
                ) as u32;
                engine_core::typed_call!(
                    crate::havok::FAMILY,
                    0x00d6_0940,
                    crate::havok::display_streams::hk_oarchive_write32(
                        e,
                        crate::word_as(this),
                        crate::word_as(word)
                    )
                );
            }
            5 => {
                let scratch = frame + 0x40;
                write_vector_from(e, this, 0x00de_4920, shape, scratch);
                write_vector_from(e, this, 0x00de_48a0, shape, scratch + 0x10);
                write_vector_from(e, this, 0x00de_48c0, shape, scratch + 0x20);
                for value in [
                    typed_call!(FAMILY, 0x00de_4900, crate::havok::fields::read_f32_at_98(e, crate::word_as(shape)); registers shape).f64(),
                    typed_call!(FAMILY, 0x00de_48e0, crate::havok::fields::read_f32_at_90(e, crate::word_as(shape)); registers shape).f64(),
                    typed_call!(FAMILY, 0x00de_48f0, crate::havok::fields::read_f32_at_94(e, crate::word_as(shape)); registers shape).f64(),
                ] {
                    write_float_result(e, this, value);
                }
                let word = typed_call!(
                    FAMILY,
                    0x00de_4910,
                    crate::havok::fields::read_i32_at_9c(e, Ptr::new(shape))
                ) as u32;
                engine_core::typed_call!(
                    crate::havok::FAMILY,
                    0x00d6_0940,
                    crate::havok::display_streams::hk_oarchive_write32(
                        e,
                        crate::word_as(this),
                        crate::word_as(word)
                    )
                );
            }
            6 => {
                engine_core::typed_call!(crate::havok::FAMILY, 0x00dd_a740, crate::havok::command_and_memory_ops::hkdisplayserializeostream_vector::hk_display_serialize_o_stream_write_transform(e,crate::word_as(Ptr::<()>::new(this)),crate::word_as(shape + 0x10)); registers Ptr::<()>::new(this), shape + 0x10).u32();
                let lists = e.mem.u32(shape + 8);
                typed_call!(
                    FAMILY,
                    0x00dd_a7c0,
                    crate::havok::data_containers::hk_o_archive_invoke_archive_write_32_2(
                        e, this, lists
                    )
                );
            }
            7 => {
                for vector in [
                    typed_call!(FAMILY, 0x00de_4df0, crate::havok::fields::member_address_at_70_2(e, crate::word_as(shape)); registers shape).u32(),
                    typed_call!(FAMILY, 0x00de_4de0, crate::havok::fields::member_address_at_60_2(e, crate::word_as(shape)); registers shape).u32(),
                    typed_call!(FAMILY, 0x00de_4e00, crate::havok::fields::member_address_at_80(e, crate::word_as(shape)); registers shape).u32(),
                ] {
                    engine_core::typed_call!(crate::dispatch::FAMILY, 0x00dd_a730, crate::dispatch::forward::hkdisplayserializeostream_forward_write_array_float32(e,crate::word_as(Ptr::<()>::new(this)),crate::word_as(vector)); registers Ptr::<()>::new(this), vector).u32();
                }
                let at = typed_call!(
                    FAMILY,
                    0x00de_4e10,
                    crate::havok::fields::member_address_at_90(e, Ptr::new(shape))
                )
                .addr();
                let bits = e.mem.u32(at);
                engine_core::typed_call!(
                    crate::havok::FAMILY,
                    0x00d6_09c0,
                    crate::havok::display_streams::hk_oarchive_write_float32(
                        e,
                        crate::word_as(this),
                        crate::word_as(x87_quiet_bits(bits))
                    )
                );
            }
            _ => {
                // Types 8 and 9: two identical blocks in the code.
                engine_core::typed_call!(crate::havok::FAMILY, 0x00dd_a740, crate::havok::command_and_memory_ops::hkdisplayserializeostream_vector::hk_display_serialize_o_stream_write_transform(e,crate::word_as(Ptr::<()>::new(this)),crate::word_as(shape + 0x10)); registers Ptr::<()>::new(this), shape + 0x10).u32();
                let bits = e.mem.u32(shape + 0x80);
                engine_core::typed_call!(
                    crate::havok::FAMILY,
                    0x00d6_09c0,
                    crate::havok::display_streams::hk_oarchive_write_float32(
                        e,
                        crate::word_as(this),
                        crate::word_as(x87_quiet_bits(bits))
                    )
                );
                engine_core::typed_call!(crate::dispatch::FAMILY, 0x00dd_a730, crate::dispatch::forward::hkdisplayserializeostream_forward_write_array_float32(e,crate::word_as(Ptr::<()>::new(this)),crate::word_as(shape + 0x60)); registers Ptr::<()>::new(this), shape + 0x60).u32();
                engine_core::typed_call!(crate::dispatch::FAMILY, 0x00dd_a730, crate::dispatch::forward::hkdisplayserializeostream_forward_write_array_float32(e,crate::word_as(Ptr::<()>::new(this)),crate::word_as(shape + 0x70)); registers Ptr::<()>::new(this), shape + 0x70).u32();
                let word = e.mem.u32(shape + 0x84);
                engine_core::typed_call!(
                    crate::havok::FAMILY,
                    0x00d6_0940,
                    crate::havok::display_streams::hk_oarchive_write32(
                        e,
                        crate::word_as(this),
                        crate::word_as(word)
                    )
                );
                let word = e.mem.u32(shape + 0x88);
                engine_core::typed_call!(
                    crate::havok::FAMILY,
                    0x00d6_0940,
                    crate::havok::display_streams::hk_oarchive_write32(
                        e,
                        crate::word_as(this),
                        crate::word_as(word)
                    )
                );
            }
        }
    })
}

fn store_float(v: f64) -> u32 {
    crate::native::to_float(v).to_bits()
}
