use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const SPLIT_THRESHOLD: u32 = 0x0101_ffa0;

const SPLIT_THRESHOLD_NEGATIVE: u32 = 0x0106_b170;

fn generator_push(e: &mut Engine, generator: u32, byte: u8) {
    let at = e
        .mem
        .u32(generator + 0x10)
        .wrapping_sub(e.mem.u32(generator + 0xc))
        .wrapping_add(e.mem.u32(generator + 8))
        .wrapping_sub(1);
    e.mem.set_u8(at, byte);
    let used = e.mem.u32(generator + 0xc).wrapping_add(1);
    e.mem.set_u32(generator + 0xc, used);
    if used as i32 >= e.mem.i32(generator + 8) {
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00e0_6490,
            crate::havok::methods::hkp_mopp_code_generator_resize(e, crate::word_as(generator))
        );
    }
}

// Typed from 00e06f20
pub fn hkp_mopp_default_assembler_get_split_code(e: &mut Engine, _this: Ptr, vector: Ptr) -> u32 {
    let threshold = e.mem.f64(SPLIT_THRESHOLD);
    let negative = e.mem.f64(SPLIT_THRESHOLD_NEGATIVE);
    let load = |e: &Engine, offset: u32| f64::from(e.mem.f32(vector.addr() + offset));
    let (x, y, z) = (load(e, 0), load(e, 4), load(e, 8));
    if x > threshold {
        if z > threshold {
            if y > threshold {
                9
            } else if y < negative {
                0xb
            } else {
                5
            }
        } else if z < negative {
            if y > threshold {
                0xa
            } else if y < negative {
                0xc
            } else {
                6
            }
        } else if y > threshold {
            7
        } else if y < negative {
            8
        } else {
            0
        }
    } else if y > threshold {
        if z > threshold {
            3
        } else if z < negative {
            4
        } else {
            1
        }
    } else {
        2
    }
}

// Typed from 00e07680
pub fn split_command(
    e: &mut Engine,
    this: Ptr,
    first: i32,
    second: i32,
    third: i32,
    fourth: i32,
    fifth: i32,
) {
    let this_addr = this.addr();
    let generator = e.mem.u32(this_addr + 0x10);
    let used = e.mem.i32(generator + 0xc);
    let distance = used.wrapping_sub(fifth);
    let mut mark = fifth;
    let mut long_form = true;
    if third < 3 {
        let near = used.wrapping_sub(fourth);
        if (near > 0 || distance > 0xf8) && near < 0x10000 && distance < 0x10000 {
            for byte in [
                distance.to_le_bytes()[0],
                (distance >> 8).to_le_bytes()[0],
                near.to_le_bytes()[0],
                (near >> 8).to_le_bytes()[0],
                first.to_le_bytes()[0],
                second.to_le_bytes()[0],
                (third.to_le_bytes()[0]).wrapping_add(0x23),
            ] {
                let generator = e.mem.u32(this_addr + 0x10);
                generator_push(e, generator, byte);
            }
            return;
        }
        long_form = second.wrapping_sub(first) != 1;
    }
    if distance > 0xfb {
        typed_call!(
            FAMILY,
            0x00e0_6ed0,
            crate::havok::vehicle_meshes::hkp_mopp_default_assembler_add_jump(e, this, fifth)
        );
        let generator = e.mem.u32(this_addr + 0x10);
        mark = e.mem.i32(generator + 0xc);
    }
    typed_call!(
        FAMILY,
        0x00e0_6ed0,
        crate::havok::vehicle_meshes::hkp_mopp_default_assembler_add_jump(e, this, fourth)
    );
    let generator = e.mem.u32(this_addr + 0x10);
    let spent = e
        .mem
        .u8(generator + 0xc)
        .wrapping_sub(mark.to_le_bytes()[0]);
    generator_push(e, generator, spent);
    let generator = e.mem.u32(this_addr + 0x10);
    generator_push(e, generator, first.to_le_bytes()[0]);
    if long_form {
        let generator = e.mem.u32(this_addr + 0x10);
        generator_push(e, generator, second.to_le_bytes()[0]);
        let generator = e.mem.u32(this_addr + 0x10);
        generator_push(e, generator, (third.to_le_bytes()[0]).wrapping_add(0x10));
    } else {
        let generator = e.mem.u32(this_addr + 0x10);
        generator_push(e, generator, (third.to_le_bytes()[0]).wrapping_add(0x20));
    }
}
