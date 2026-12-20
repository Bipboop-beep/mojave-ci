//! BSShader: fog property.
use engine_core::prelude::*;

crate::image! {
    /// `BSFogProperty` (Xbox PDB), using PC field offsets.
    pub struct BSFogProperty / BSFogPropertyImage: 0x64 {
        0x00 bytes_00: [u8; 24],
        0x18 m_uFlags: u16,
        0x1a bytes_1a: [u8; 2],
        0x1c m_fDepth: f32,
        0x20 bytes_20: [u8; 12],
        0x2c fStartDistance: f32,
        0x30 fEndDistance: f32,
        0x34 bytes_34: [u8; 44],
        0x60 fPower: f32,
    }
}

const NI_FOG_PROPERTY_VTABLE: u32 = 0x010a_0e0c;

const BS_FOG_PROPERTY_VTABLE: u32 = 0x010b_9e38;

const COLOR_011F4998: u32 = 0x011f_4998;

const DEPTH_FACTOR: u32 = 0x010b_9e30;

const DISTANCE_SCALE: u32 = 0x0103_a480;

const END_DISTANCE: u32 = 0x0103_17c4;

// Typed from 00a99f40
pub fn delete(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(
        crate::nimain::FAMILY,
        0x00a5_c240,
        crate::nimain::object_net::destruct(e, crate::word_as(this))
    );
    if flags & 1 != 0 {
        typed_call!(
            crate::crt::FAMILY,
            0x00aa_1460,
            crate::crt::ni_file::free_sized(e, crate::word_as(this), 0x2c)
        );
    }
    this
}

// Typed from 00bb8180
pub fn construct(e: &mut Engine, this: Ptr<BSFogProperty>) -> Ptr<BSFogProperty> {
    let base = this.addr();
    typed_call!(
        crate::nimain::FAMILY,
        0x00a5_c200,
        crate::nimain::object_net::construct(e, crate::word_as(base))
    );
    e.mem.set_u32(base, NI_FOG_PROPERTY_VTABLE);
    for offset in [0x20u32, 0x24, 0x28] {
        e.mem.set_u32(base + offset, 0);
    }
    e.set(this, BSFogProperty::m_uFlags, 0);
    e.set(this, BSFogProperty::m_fDepth, 1.0);
    for i in 0..3 {
        let word = e.global::<u32>(COLOR_011F4998 + 4 * i);
        e.mem.set_u32(base + 0x20 + 4 * i, word);
    }
    e.mem.set_u32(base, BS_FOG_PROPERTY_VTABLE);
    typed_call!(
        crate::culling::FAMILY,
        0x00a6_9940,
        crate::culling::camera::plane_new(e, crate::word_as(base + 0x3c))
    );
    for offset in [0x54u32, 0x58, 0x5c] {
        e.mem.set_u32(base + offset, 0);
    }
    let factor: f64 = e.global(DEPTH_FACTOR);
    let scale: f64 = e.global(DISTANCE_SCALE);
    let depth = e.mem.u32(base + 0x1c);
    let product = x87_mul(x87_load32(depth), factor);
    let start = x87_mul(x87_sub(1.0, product), scale);
    e.mem.set_u32(base + 0x2c, x87_store32(start));
    let end = x87_quiet_bits(e.global::<u32>(END_DISTANCE));
    e.mem.set_u32(base + 0x30, end);
    for offset in [0x3cu32, 0x40, 0x44, 0x48] {
        e.mem.set_u32(base + offset, 0);
    }
    e.set(this, BSFogProperty::fPower, 1.0);
    this
}
