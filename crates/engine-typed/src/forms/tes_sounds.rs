//! Movement sounds and sound record compatibility.
use super::{
    ammunition::cast_form,
    record_loaders::{convert_endian, form_type, read_sized, size_of_chunk},
    save_maps::temporary,
    tesform, FAMILY,
};
use crate::{ai, game_update, magic};
use engine_core::prelude::*;
fn movement(e: &mut Engine) -> u32 {
    let player = e.global(0x011d_ea3c);
    if typed_call!(
        game_update::FAMILY,
        0x0049_97b0,
        game_update::readers::is_walking(e, player)
    ) {
        return 0x0104_4fd8;
    }
    let player = Ptr::new(e.global(0x011d_ea3c));
    if typed_call!(
        ai::FAMILY,
        0x0088_4730,
        ai::actor_core_packages::is_running(e, player)
    ) {
        0x0104_4fd4
    } else {
        0x0104_4fcc
    }
}
// Typed from 005e2a70
pub fn pass_through(e: &mut Engine, index: i32) -> u32 {
    let player: u32 = e.global(0x011d_ea3c);
    e.with_stack(40, |e, name| {
        let suffix = (player != 0).then(|| movement(e));
        let material = typed_call!(
            FAMILY,
            0x005e_2b50,
            super::component_queries::tessound_get_limit(e, index); inline
        );
        if let Some(suffix) = suffix {
            e.call(
                0x0040_6d00,
                &args![name, 40u32, 0x0104_4fc0u32, material, suffix],
            );
        } else {
            e.call(0x0040_6d00, &args![name, 40u32, 0x0104_4fb4u32, material]);
        }
        let handler = Ptr::new(e.global(0x011c_3f2c));
        typed_call!(
            FAMILY,
            0x0046_16c0,
            super::methods::tes_data_handler_get_sound_ov2(e, handler, name)
        )
        .addr()
    })
}
const CURVE: [u32; 5] = [0x50, 0x52, 0x54, 0x56, 0x58];
// Typed from 005e2d90
pub fn differs(e: &mut Engine, sound: Ptr, form: u32) -> bool {
    let other = cast_form(e, form, 0x0118_32fc);
    if other == 0 {
        return true;
    }
    let a = |offset| other.wrapping_add(offset);
    let b = |offset| sound.addr().wrapping_add(offset);
    let byte = |offset| e.mem.u8(a(offset)) != e.mem.u8(b(offset));
    let half = |offset| e.mem.u16(a(offset)) != e.mem.u16(b(offset));
    let word = |offset| e.mem.u32(a(offset)) != e.mem.u32(b(offset));
    if byte(0x68)
        || CURVE.into_iter().any(half)
        || word(0x48)
        || [0x45, 0x44, 0x46].into_iter().any(byte)
        || [0x4c, 0x4e, 0x5a].into_iter().any(half)
        || [0x5c, 0x60, 0x64].into_iter().any(word)
    {
        return true;
    }
    typed_call!(
        FAMILY,
        0x0048_5270,
        tesform::compare_all_components(e, sound.addr(), other)
    ) != 0
}
fn swap_for_output(e: &mut Engine, data: Ptr) {
    if typed_call!(FAMILY, 0x0040_1500, super::fields::read_byte_order_flag(e)) != 0 {
        typed_call!(
            FAMILY,
            0x005e_3020,
            super::entry_conditions::tessound_invoke_swap_u32(e, data); inline
        );
    }
}
// Typed from 005e2fa0
pub fn save_sound(e: &mut Engine, sound: Ptr) {
    let base = sound.addr();
    typed_call!(FAMILY, 0x0048_55a0, tesform::start_form(e, base));
    typed_call!(
        FAMILY,
        0x0048_cea0,
        super::component_parts::string_part_save(e, base.wrapping_add(0x30))
    );
    let flags = u32::from(e.mem.u8(base.wrapping_add(0x68)));
    typed_call!(
        FAMILY,
        0x0048_58f0,
        tesform::add_chunk_byte(e, u32::from_le_bytes(*b"RNAM"), flags)
    );
    let data = Ptr::new(base.wrapping_add(0x44));
    swap_for_output(e, data);
    typed_call!(
        FAMILY,
        0x0048_5990,
        tesform::add_chunk_data(e, u32::from_le_bytes(*b"SNDD"), data.addr(), 36u32)
    );
    swap_for_output(e, data);
    typed_call!(FAMILY, 0x0048_5680, tesform::close_form(e, base));
}
fn load(e: &mut Engine, sound: Ptr, file: Ptr, dest: u32, len: u16) {
    typed_call!(
        FAMILY,
        0x0048_61f0,
        tesform::load_data(e, sound.addr(), file.addr(), dest, len)
    );
}
fn curve(e: &mut Engine, sound: Ptr, file: Ptr) {
    let base = sound.addr();
    load(e, sound, file, base + 0x50, 10);
    if convert_endian(e, file) {
        for offset in CURVE {
            typed_call!(
                magic::FAMILY,
                0x0040_7a90,
                magic::effect_setting::swap_half(e, Ptr::new(base + offset), 0u32)
            );
        }
    }
    if CURVE.map(|offset| e.mem.u16(base + offset)) == [100, 75, 50, 25, 0] {
        for (offset, value) in CURVE.into_iter().zip([100, 50, 20, 5, 0]) {
            e.mem.set_u16(base + offset, value);
        }
    }
}
fn legacy(e: &mut Engine, sound: Ptr, file: Ptr) {
    temporary(e, 12, |e, buf| {
        load(e, sound, file, buf.addr(), 12);
        if convert_endian(e, file) {
            typed_call!(
                FAMILY,
                0x005e_3510,
                super::lifecycle::tessound_invoke_swap_u32(e, buf)
            );
        }
        // SNDX leaves the padding byte between the first three bytes and the flags alone.
        let bytes = e.mem.bytes(buf.addr(), 3);
        let tail = e.mem.bytes(buf.addr() + 4, 8);
        e.mem.write(sound.addr() + 0x44, &bytes);
        e.mem.write(sound.addr() + 0x48, &tail);
    });
}
// Typed from 005e3160
pub fn load_sound(e: &mut Engine, sound: Ptr, file: Ptr) -> bool {
    if form_type(e, file) != 13 {
        return false;
    }
    let base = sound.addr();
    typed_call!(
        FAMILY,
        0x0048_5110,
        tesform::load_form(e, base, file.addr())
    );
    loop {
        let tag = typed_call!(
            FAMILY,
            0x0047_26b0,
            super::operations::tes_file_get_tes_chunk(e, file)
        );
        if tag == 0 {
            break;
        }
        match &tag.to_le_bytes() {
            b"FNAM" | b"EDID" => {
                let size = size_of_chunk(e, file);
                temporary(e, size, |e, buf| {
                    if tag == u32::from_le_bytes(*b"FNAM") {
                        read_sized(e, file, buf, 0);
                        e.vcall(base + 0x30, 0x10, &args![buf]);
                    } else {
                        read_sized(e, file, buf, 0x200);
                        e.vcall(base, 0x134, &args![buf]);
                    }
                });
            }
            b"OBND" => {
                e.vcall(base, 0xe0, &args![file]);
            }
            b"SNDD" => {
                load(e, sound, file, base + 0x44, 36);
                if convert_endian(e, file) {
                    typed_call!(
                        FAMILY,
                        0x005e_3020,
                        super::entry_conditions::tessound_invoke_swap_u32(e, Ptr::new(base + 0x44))
                    );
                }
            }
            b"ANAM" => curve(e, sound, file),
            b"RNAM" => load(e, sound, file, base + 0x68, 1),
            b"GNAM" => load(e, sound, file, base + 0x5a, 2),
            b"HNAM" => load(e, sound, file, base + 0x5c, 4),
            b"SNDX" => legacy(e, sound, file),
            _ => {}
        }
        if !typed_call!(
            FAMILY,
            0x0047_26f0,
            super::components::tes_file_next_chunk(e, file)
        ) {
            break;
        }
    }
    true
}
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x005e_2a70,pass_through(i32)->u32),
        entry!(0x005e_2d90,differs(Ptr,u32)->bool),
        entry!(0x005e_2fa0, save_sound(Ptr)),
        entry!(0x005e_3160,load_sound(Ptr,Ptr)->bool),
    ]
}
