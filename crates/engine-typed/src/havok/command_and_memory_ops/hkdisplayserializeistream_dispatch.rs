use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
fn read(e: &mut Engine, this: Ptr, buffer: u32, size: u32, count: u32) {
    engine_core::typed_call!(crate::havok::FAMILY, 0x00dd_8fe0, crate::havok::geometry_and_allocators::hkiarchive_record::hk_i_archive_read_array_generic(e,crate::word_as(this.cast::<()>()),crate::word_as(buffer),crate::word_as(size),crate::word_as(count as i32)));
}

// Typed from 00ddac80
pub fn hk_display_serialize_i_stream_read_transform(e: &mut Engine, this: Ptr, out: Ptr) {
    e.with_stack(0x50, |e, block| {
        let b = (block.addr() + 0xf) & !0xf;
        read(e, this, b + 0x10, 4, 3);
        e.mem.set_f32(b + 0x1c, 1.0);
        read(e, this, b + 0x20, 4, 4);
        let translation = load_vec(e, b + 0x10);
        store_vec(e, out.addr() + 0x30, translation);
        typed_call!(
            FAMILY,
            0x00cb_2d90,
            crate::havok::maths::rotation_from_quaternion(e, out, Ptr::new(b + 0x20))
        );
    });
}

type Vec4 = [f32; 4];

fn load_vec(e: &Engine, addr: u32) -> Vec4 {
    std::array::from_fn(|lane| {
        e.mem
            .f32(addr + 4 * u32::try_from(lane).expect("four lanes"))
    })
}

fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
    for (lane, value) in v.into_iter().enumerate() {
        e.mem
            .set_f32(addr + 4 * u32::try_from(lane).expect("four lanes"), value);
    }
}
