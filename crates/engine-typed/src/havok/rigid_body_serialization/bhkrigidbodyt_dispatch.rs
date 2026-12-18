use engine_core::prelude::*;

const VSLOT_CREATE_CINFO: u32 = 0xb4;

pub(in crate::havok) fn copy_vector(e: &mut Engine, destination: u32, source: u32) {
    for word in 0..4 {
        let value = e.mem.u32(source + 4 * word);
        e.mem.set_u32(destination + 4 * word, value);
    }
}

pub(in crate::havok) fn load_vector(e: &Engine, address: u32) -> Vector {
    [0, 4, 8, 12].map(|lane| e.mem.f32(address + lane))
}

pub(in crate::havok) fn multiply(a: Vector, b: Vector) -> Vector {
    [a[0] * b[0], a[1] * b[1], a[2] * b[2], a[3] * b[3]]
}

pub(in crate::havok) fn store_vector(e: &mut Engine, address: u32, vector: Vector) {
    for (lane, value) in vector.into_iter().enumerate() {
        e.mem.set_f32(
            address + 4 * u32::try_from(lane).expect("index fits in a game word"),
            value,
        );
    }
}

type Vector = [f32; 4];

// Typed from 00cb30d0
pub fn bhk_rigid_body_t_copy_members(e: &mut Engine, this: Ptr, clone: u32, process: u32) {
    let me = this.addr();
    let cinfo = e
        .with_stack(4, |e, created| {
            e.vcall(me, VSLOT_CREATE_CINFO, &args![created])
        })
        .u32();
    copy_vector(e, cinfo + 0x40, me + 0x20);
    copy_vector(e, cinfo + 0x30, me + 0x30);
    let scale = f32::from_bits(x87_quiet_bits(e.mem.u32(process + 0x10)));
    if scale != 1.0 {
        let translation = load_vector(e, cinfo + 0x30);
        store_vector(e, cinfo + 0x30, multiply([scale; 4], translation));
    }
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_f2a0,
        crate::havok::ragdoll_motion::copy_members(
            e,
            crate::word_as(this),
            crate::word_as(clone),
            crate::word_as(process)
        )
    );
}
