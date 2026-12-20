//! BSShader: texture kinds.
use super::FAMILY;
use engine_core::prelude::*;

const QUERY_ARGUMENT_011F9490: u32 = 0x011f_9490;

const SIZE_OVERRIDE_011F9426: u32 = 0x011f_9426;

const WIDTH_011F9430: u32 = 0x011f_9430;

const HEIGHT_011F9434: u32 = 0x011f_9434;

const SIZE_01200054: u32 = 0x0120_0054;

const WIDTH_011AD814: u32 = 0x011a_d814;

const HEIGHT_011AD818: u32 = 0x011a_d818;

const EXTRA_011AD810: u32 = 0x011a_d810;

const WIDTH_011AD81C: u32 = 0x011a_d81c;

const HEIGHT_011AD820: u32 = 0x011a_d820;

const SIZE_011ADBC8: u32 = 0x011a_dbc8;

const SIZE_011AD830: u32 = 0x011a_d830;

const FORMAT_011AD870: u32 = 0x011a_d870;

const BYTE_SETTING_011F941E: u32 = 0x011f_941e;

const BYTE_SETTING_011AD80E: u32 = 0x011a_d80e;

const BYTE_SETTING_012004FC: u32 = 0x0120_04fc;

const TWO_TO_32_01099378: u32 = 0x0109_9378;

const HALF_01011588: u32 = 0x0101_1588;

const MAKING_FLAG_011F4AC0: u32 = 0x011f_4ac0;

const MAKING_FORMAT_011AB3C8: u32 = 0x011a_b3c8;

const FLAG_011AB3C4: u32 = 0x011a_b3c4;

const SETTING_011BF400: u32 = 0x011b_f400;

const KEEP_SIZE_011F9183: u32 = 0x011f_9183;

const RENDERER_011F9508: u32 = 0x011f_9508;

const MAKE_FIXED_STRING_00A5B690: u32 = 0x00a5_b690;

const EMPTY_NAME_01011584: u32 = 0x0101_1584;

const NULL_NAME_0109B220: u32 = 0x0109_b220;

const IMPORT_INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;

const NAMED_BLOCK_011FA050: u32 = 0x011f_a050;

const NAMED_BLOCK_011FA054: u32 = 0x011f_a054;

const MEMORY_MANAGER: u32 = 0x011f_6238;

const MEMORY_DEALLOCATE: u32 = 0x00aa_4060;
fn target_size(e: &mut Engine, renderer: Ptr, slot: u32) -> u32 {
    let target = e.vcall(renderer.addr(), 0xc8, &args![]).u32();
    e.vcall(target, slot, &args![0u32]).u32()
}

fn signed_quarter(value: u32) -> u32 {
    let value = value.cast_signed();
    (value.wrapping_add((value >> 31) & 3) >> 2).cast_unsigned()
}

fn signed_half(value: u32) -> u32 {
    let value = value.cast_signed();
    (value.wrapping_sub(value >> 31) >> 1).cast_unsigned()
}

fn load_unsigned(e: &Engine, value: u32) -> f64 {
    let loaded = f64::from(value.cast_signed());
    if (value.cast_signed()) < 0 {
        x87_add(loaded, x87_m32(e.global::<u32>(TWO_TO_32_01099378)))
    } else {
        loaded
    }
}

fn truncate_low(value: f64) -> u32 {
    u32::try_from(engine_core::x87::fistp_chop64(value).cast_unsigned() & 0xffff_ffff).unwrap()
}

fn helper_or_override_size(e: &mut Engine, renderer: Ptr, width: Ptr, height: Ptr) {
    if e.global::<u8>(SIZE_OVERRIDE_011F9426) == 0 {
        let w = typed_call!(
            FAMILY,
            0x00b6_c1a0,
            crate::shader::texture_kinds::width(e, crate::word_as(renderer))
        );
        e.mem.set_u32(width.addr(), w);
        let h = typed_call!(
            FAMILY,
            0x00b6_c1d0,
            crate::shader::texture_kinds::height(e, crate::word_as(renderer))
        );
        e.mem.set_u32(height.addr(), h);
    } else {
        e.mem.set_u32(width.addr(), e.global::<u32>(WIDTH_011F9430));
        e.mem
            .set_u32(height.addr(), e.global::<u32>(HEIGHT_011F9434));
    }
}

fn target_or_override_size(e: &mut Engine, renderer: Ptr, width: Ptr, height: Ptr) {
    if e.global::<u8>(SIZE_OVERRIDE_011F9426) == 0 {
        let w = target_size(e, renderer, 0x8c);
        e.mem.set_u32(width.addr(), w);
        let h = target_size(e, renderer, 0x90);
        e.mem.set_u32(height.addr(), h);
    } else {
        e.mem.set_u32(width.addr(), e.global::<u32>(WIDTH_011F9430));
        e.mem
            .set_u32(height.addr(), e.global::<u32>(HEIGHT_011F9434));
    }
}

fn aspect_size(
    e: &mut Engine,
    renderer: Ptr,
    width: Ptr,
    height: Ptr,
    format: Ptr,
    flags: Ptr,
    flag_word: u32,
) {
    e.mem.set_u32(width.addr(), 0x500);
    let first = e.vcall(renderer.addr(), 0xc8, &args![]).u32();
    let second = e.vcall(renderer.addr(), 0xc8, &args![]).u32();
    let target_height = e.vcall(first, 0x90, &args![0u32]).u32();
    let target_height = load_unsigned(e, target_height);
    let target_width = e.vcall(second, 0x8c, &args![0u32]).u32();
    let target_width = load_unsigned(e, target_width);
    let ratio = x87_div(target_height, target_width);
    let width_back = e.mem.u32(width.addr());
    let product = x87_mul(ratio, load_unsigned(e, width_back));
    e.mem.set_u32(height.addr(), truncate_low(product));
    e.mem.set_u32(flags.addr(), flag_word);
    e.mem.set_u32(format.addr(), 0);
}

fn renderer_surface_word(e: &mut Engine, renderer: Ptr, offset: u32) -> u32 {
    let target = e.vcall(renderer.addr(), 0xc8, &args![]).u32();
    if target == 0 {
        return 0;
    }
    let surface = e.vcall(target, 0xb0, &args![0u32]).u32();
    if surface == 0 {
        return 0;
    }
    e.mem.u32(surface + offset)
}

fn free_named_block(e: &mut Engine, block: u32) {
    let name = e.mem.u32(block);
    if name != e.mem.u32(NULL_NAME_0109B220) {
        e.call(IMPORT_INTERLOCKED_DECREMENT, &[name.wrapping_sub(8)]);
    }
    e.call(MEMORY_DEALLOCATE, &[MEMORY_MANAGER, block]);
}

// Typed from 00b6c130
pub fn free_blocks(e: &mut Engine) {
    let block = e.mem.u32(NAMED_BLOCK_011FA050);
    if block != 0 {
        free_named_block(e, block);
    }
    let block = e.mem.u32(NAMED_BLOCK_011FA054);
    if block != 0 {
        free_named_block(e, block);
    }
    e.mem.set_u32(NAMED_BLOCK_011FA054, 0);
    e.mem.set_u32(NAMED_BLOCK_011FA050, 0);
}

// Typed from 00b6c1a0
pub fn width(e: &mut Engine, renderer: Ptr) -> u32 {
    renderer_surface_word(e, renderer, 0x8)
}

// Typed from 00b6c1d0
pub fn height(e: &mut Engine, renderer: Ptr) -> u32 {
    renderer_surface_word(e, renderer, 0xc)
}

// Typed from 00b6c200
pub fn samples(_e: &mut Engine, value: i32) -> u32 {
    if value < 0 {
        return 1;
    }
    match value {
        2..=0x10 => value.cast_unsigned(),
        _ => 0,
    }
}

// Typed from 00b6c2c0
pub fn describe(
    e: &mut Engine,
    renderer: Ptr,
    kind: u32,
    width: Ptr,
    height: Ptr,
    format: Ptr,
    cleared: Ptr,
    flags: Ptr,
    last: Ptr,
) {
    let put = |e: &mut Engine, at: Ptr, value: u32| e.mem.set_u32(at.addr(), value);
    put(e, cleared, 0);
    let word = e.global::<u32>(QUERY_ARGUMENT_011F9490);
    let first = typed_call!(
        FAMILY,
        0x00b6_c200,
        crate::shader::texture_kinds::samples(e, crate::word_as(word))
    );
    put(e, last, first);
    let overridden = |e: &Engine| e.global::<u8>(SIZE_OVERRIDE_011F9426) != 0;
    match kind {
        0 | 2 => {
            put(e, flags, 0x26);
            if target_size(e, renderer, 0x8c) <= 0x500 {
                put(e, height, 0x100);
                put(e, width, 0x100);
                put(e, format, 0x71);
            } else {
                let w = if overridden(e) {
                    signed_quarter(e.global::<u32>(WIDTH_011F9430))
                } else {
                    target_size(e, renderer, 0x8c) >> 2
                };
                put(e, width, w);
                let h = if overridden(e) {
                    signed_quarter(e.global::<u32>(HEIGHT_011F9434))
                } else {
                    target_size(e, renderer, 0x90) >> 2
                };
                put(e, height, h);
                put(e, format, 0x71);
            }
        }
        1 => {
            put(e, flags, 0x26);
            let w = typed_call!(
                FAMILY,
                0x00b6_c1a0,
                crate::shader::texture_kinds::width(e, crate::word_as(renderer))
            );
            let half = f64::from_bits(e.global::<u64>(HALF_01011588));
            let product = x87_mul(load_unsigned(e, w), half);
            let mut value = truncate_low(product);
            if value < 0x100 {
                value = 0x100;
            }
            put(e, width, value);
            put(e, height, 0x100);
            put(e, format, 0x71);
        }
        3 => {
            if overridden(e) {
                put(e, width, e.global::<u32>(WIDTH_011F9430));
                put(e, height, e.global::<u32>(HEIGHT_011F9434));
            } else {
                let w = typed_call!(
                    FAMILY,
                    0x00b6_c1a0,
                    crate::shader::texture_kinds::width(e, crate::word_as(renderer))
                );
                put(e, width, w);
                let h = typed_call!(
                    FAMILY,
                    0x00b6_c1d0,
                    crate::shader::texture_kinds::height(e, crate::word_as(renderer))
                );
                put(e, height, h);
            }
            put(e, flags, 0x26);
            put(e, format, 0);
        }
        4 => {
            helper_or_override_size(e, renderer, width, height);
            let word = e.global::<u32>(QUERY_ARGUMENT_011F9490);
            let answer = i32::from_ne_bytes(
                typed_call!(
                    FAMILY,
                    0x00b6_c200,
                    crate::shader::texture_kinds::samples(e, crate::word_as(word))
                )
                .to_ne_bytes(),
            );
            put(e, flags, if answer <= 0 { 0x22 } else { 0x62 });
            let byte = e.global::<u8>(BYTE_SETTING_011F941E) != 0;
            put(e, format, if byte { 0x71 } else { 0 });
        }
        5 => {
            helper_or_override_size(e, renderer, width, height);
            put(e, flags, 0x22);
            put(e, format, 0x71);
        }
        6 => {
            target_or_override_size(e, renderer, width, height);
            put(e, flags, 6);
            put(e, format, 0);
        }
        7 | 0xf | 0x10 | 0x15 => {
            put(e, height, e.global::<u32>(SIZE_01200054));
            put(e, width, e.global::<u32>(SIZE_01200054));
            let (flag_word, format_word) = match kind {
                7 => (6, 0x74),
                0xf => (0xc, 0x72),
                0x10 => (0xc, 0x74),
                _ => (4, 0),
            };
            put(e, flags, flag_word);
            put(e, format, format_word);
        }
        8 => {
            put(e, height, 0x200);
            put(e, width, 0x200);
            put(e, flags, 2);
            put(e, format, 0x24);
        }
        9 | 0x16 => {
            put(e, width, e.global::<u32>(WIDTH_011AD814));
            put(e, height, e.global::<u32>(HEIGHT_011AD818));
            put(e, flags, 0x40);
            put(e, format, 0);
            put(e, last, e.global::<u32>(EXTRA_011AD810));
            let value = e.mem.u32(flags.addr()) | 0x20;
            put(e, flags, value);
        }
        0xa => {
            put(e, height, 0x200);
            put(e, width, 0x200);
            put(e, flags, 0x40);
            put(e, format, 0);
        }
        0xb => {}
        0xc => {
            put(e, height, 0x80);
            put(e, width, 0x80);
            put(e, flags, 6);
            put(e, format, 0x24);
        }
        0xd | 0xe => {
            put(e, width, e.global::<u32>(SIZE_01200054));
            put(e, height, if kind == 0xd { 1 } else { 0x10 });
            put(e, flags, 0xc);
            put(e, format, if kind == 0xd { 0x51 } else { 0x74 });
        }
        0x11 => {
            put(e, width, 0x200);
            put(e, height, 0x200);
            put(e, flags, 0x122);
            put(e, format, 0x15);
        }
        0x12 => {
            put(e, width, e.global::<u32>(WIDTH_011AD81C));
            put(e, height, e.global::<u32>(HEIGHT_011AD820));
            put(e, flags, 0xc);
            put(e, format, 0x15);
        }
        0x13 => {
            put(e, width, e.global::<u32>(WIDTH_011AD81C));
            put(e, height, e.global::<u32>(HEIGHT_011AD820));
            put(e, flags, 4);
            put(e, format, 0x15);
            let value = e.mem.u32(flags.addr()) | 0x20;
            put(e, flags, value);
        }
        0x14 => {
            put(e, height, 0x200);
            put(e, width, 0x200);
            put(e, flags, 6);
            put(e, format, 0x71);
        }
        0x17 | 0x29 | 0x2c | 0x32 => {
            put(e, height, 0x100);
            put(e, width, 0x100);
            let flag_word = match kind {
                0x17 => 6,
                0x29 => 2,
                0x2c => 0x10,
                _ => 4,
            };
            put(e, flags, flag_word);
            put(e, format, 0);
        }
        0x18 => {
            let h = if overridden(e) {
                put(e, width, signed_quarter(e.global::<u32>(WIDTH_011F9430)));
                signed_quarter(e.global::<u32>(HEIGHT_011F9434))
            } else {
                let w = target_size(e, renderer, 0x8c) >> 2;
                put(e, width, w);
                target_size(e, renderer, 0x90) >> 2
            };
            put(e, height, h);
            put(e, flags, 6);
            put(e, format, 0);
        }
        0x19 | 0x22 => {
            target_or_override_size(e, renderer, width, height);
            put(e, flags, 0x26);
            put(e, format, 0);
        }
        0x1a | 0x1b => {
            put(e, height, e.global::<u32>(SIZE_011ADBC8));
            put(e, width, e.global::<u32>(SIZE_011ADBC8));
            put(e, flags, 6);
            put(e, format, 0);
        }
        0x1c..=0x1e => {
            let size = if e.global::<u8>(BYTE_SETTING_012004FC) != 0 {
                0x200
            } else {
                0x80
            };
            put(e, height, size);
            put(e, width, size);
            put(e, flags, if kind == 0x1c { 4 } else { 0 });
            put(e, format, 0x17);
        }
        0x1f => {
            helper_or_override_size(e, renderer, width, height);
            put(e, flags, 6);
            let word = e.global::<u32>(QUERY_ARGUMENT_011F9490);
            if i32::from_ne_bytes(
                typed_call!(
                    FAMILY,
                    0x00b6_c200,
                    crate::shader::texture_kinds::samples(e, crate::word_as(word))
                )
                .to_ne_bytes(),
            ) > 0
            {
                put(e, flags, 0x46);
            }
            put(e, format, 0);
        }
        0x20 | 0x21 => {
            if kind == 0x20 {
                target_or_override_size(e, renderer, width, height);
            } else {
                helper_or_override_size(e, renderer, width, height);
            }
            put(e, flags, if kind == 0x20 { 0x42 } else { 2 });
            let byte = e.global::<u8>(BYTE_SETTING_011AD80E) != 0;
            let format_word = match (kind, byte) {
                (0x20, true) => 0x71,
                (_, true) => 0x72,
                _ => 0x15,
            };
            put(e, format, format_word);
        }
        0x23 | 0x24 => {
            target_or_override_size(e, renderer, width, height);
            put(e, flags, 0x42);
            put(e, format, 0x15);
        }
        0x25 | 0x26 | 0x28 => {
            let h = if overridden(e) {
                put(e, width, signed_quarter(e.global::<u32>(WIDTH_011F9430)));
                signed_quarter(e.global::<u32>(HEIGHT_011F9434))
            } else {
                let w = typed_call!(
                    FAMILY,
                    0x00b6_c1a0,
                    crate::shader::texture_kinds::width(e, crate::word_as(renderer))
                ) >> 2;
                put(e, width, w);
                typed_call!(
                    FAMILY,
                    0x00b6_c1d0,
                    crate::shader::texture_kinds::height(e, crate::word_as(renderer))
                ) >> 2
            };
            put(e, height, h);
            put(e, flags, 6);
            put(e, format, 0x15);
        }
        0x27 | 0x2f => {
            helper_or_override_size(e, renderer, width, height);
            put(e, flags, if kind == 0x27 { 2 } else { 0x40 });
            put(e, format, if kind == 0x27 { 0x15 } else { 0 });
        }
        0x2a => {
            put(e, height, 0x200);
            put(e, width, 0x200);
            put(e, flags, 6);
            put(e, format, 0x72);
        }
        0x2b => {
            let size = u32::from(e.global::<u16>(SIZE_011AD830));
            put(e, height, size);
            put(e, width, size);
            put(e, flags, 6);
            put(e, format, e.global::<u32>(FORMAT_011AD870));
        }
        0x2d | 0x31 => aspect_size(e, renderer, width, height, format, flags, 4),
        0x30 => aspect_size(e, renderer, width, height, format, flags, 0x40),
        0x2e => {
            let h = if overridden(e) {
                put(e, width, signed_half(e.global::<u32>(WIDTH_011F9430)));
                signed_half(e.global::<u32>(HEIGHT_011F9434))
            } else {
                let w = target_size(e, renderer, 0x8c) >> 1;
                put(e, width, w);
                target_size(e, renderer, 0x90) >> 1
            };
            put(e, height, h);
            put(e, flags, 4);
            put(e, format, 0);
        }
        0x33 => {
            put(e, height, 8);
            put(e, width, 8);
            put(e, flags, 0);
            put(e, format, 0);
        }
        _ => {}
    }
    if e.mem.u32(flags.addr()) & 0x40 == 0 {
        put(e, last, 0);
    }
}

// Typed from 00b6d130
pub fn release(e: &mut Engine, this: Ptr) {
    let slot = this.addr().wrapping_add(0xac);
    let object = e.mem.u32(slot);
    if object != 0 {
        super::bs_shader::release_reference(e, object);
        e.mem.set_u32(slot, 0);
    }
}

// Typed from 00b6d170
pub fn make(
    e: &mut Engine,
    this: Ptr,
    _unused_1: u32,
    width: u32,
    height: u32,
    format: u32,
    _unused_5: u32,
    flags: u32,
    _unused_7: u32,
    multisample: u32,
    last_but_one: u32,
    last: u32,
) -> u32 {
    let (made_width, made_height) = if e.global::<u8>(KEEP_SIZE_011F9183) != 0 {
        (width, height)
    } else {
        let larger = if width > height { width } else { height };
        let mut size = 1u32;
        while size < larger {
            size = size.wrapping_add(size);
        }
        (size, size)
    };
    if format != 0 {
        e.set_global::<u8>(MAKING_FLAG_011F4AC0, 1);
        e.set_global::<u32>(MAKING_FORMAT_011AB3C8, format);
    }
    let flag_8 = flags & 8;
    if flag_8 != 0 {
        e.set_global::<u8>(FLAG_011AB3C4, 0);
    }
    let flag_80 = flags & 0x80;
    if flag_80 != 0 {
        e.set_global::<u32>(SETTING_011BF400, 0);
    }
    let word = if flags & 0x100 == 0 {
        e.mem.u32(this.addr() + 0xa8)
    } else {
        0
    };
    let samples = if flags & 0x40 != 0 {
        match multisample {
            2 => 1u32,
            4 => 2,
            8 => 3,
            _ => 0,
        }
    } else {
        0
    };
    let bit_word = (height & 0xffff_ff00) | (!(flags >> 2) & 1);
    let made = e.with_stack(0x10, |e, frame| {
        let block = frame.addr();
        for offset in [0u32, 4, 8] {
            e.mem.set_u32(block + offset, 2);
        }
        let name_slot = block + 0xc;
        if flags & 0x10 != 0 {
            let renderer = e.global::<u32>(RENDERER_011F9508);
            let surface = typed_call!(crate::nimain::FAMILY, 0x00ee_8330, crate::nimain::rendered_cube_map::create(e, crate::word_as(made_width), crate::word_as(renderer), crate::word_as(block))).addr();
            if surface == 0 {
                return 0;
            }
            let object = typed_call!(crate::crt::FAMILY, 0x00aa_13e0, crate::crt::ni_file::allocate(e, 0x40));
            if object == 0 {
                return 0;
            }
            typed_call!(FAMILY, 0x00b6_b380, crate::shader::render_targets::construct(e, crate::word_as(object), crate::word_as(surface), crate::word_as(1u32), crate::word_as(word)); words object, surface, 1u32, word).addr()
        } else {
            let name = e
                .call(MAKE_FIXED_STRING_00A5B690, &args![EMPTY_NAME_01011584])
                .u32();
            e.mem.set_u32(name_slot, name);
            let made = typed_call!(FAMILY, 0x00b6_b610, crate::shader::render_targets::create(e, crate::word_as(name_slot), crate::word_as(made_width), crate::word_as(made_height), crate::word_as(block), crate::word_as(samples), crate::word_as(bit_word), crate::word_as(word), crate::word_as(last_but_one), crate::word_as(last))).addr();
            let name = e.mem.u32(name_slot);
            if name != e.global::<u32>(NULL_NAME_0109B220) {
                e.call(IMPORT_INTERLOCKED_DECREMENT, &args![name.wrapping_sub(8)]);
            }
            made
        }
    });
    if format != 0 {
        e.set_global::<u8>(MAKING_FLAG_011F4AC0, 0);
    }
    if flag_8 != 0 {
        e.set_global::<u8>(FLAG_011AB3C4, 1);
    }
    if flag_80 != 0 {
        e.set_global::<u32>(SETTING_011BF400, 1);
    }
    made
}

// Typed from 00b6d370
pub fn acquire(
    e: &mut Engine,
    this: Ptr,
    renderer: u32,
    kind: u32,
    third: u32,
    fourth: u32,
) -> u32 {
    e.with_stack(0x18, |e, frame| {
        let at = |offset: u32| Ptr::new(frame.addr() + offset);

        e.mem.set_u32(frame.addr() + 0x10, renderer);
        e.mem.set_u32(frame.addr() + 0x14, kind);
        typed_call!(
            FAMILY,
            0x00b6_c2c0,
            describe(
                e,
                Ptr::new(renderer),
                kind,
                at(0xc),
                at(8),
                at(4),
                at(0),
                at(0x10),
                at(0x14)
            )
        );
        let word = |e: &Engine, offset: u32| e.mem.u32(frame.addr() + offset);
        let (width, height, format, cleared) = (word(e, 0xc), word(e, 8), word(e, 4), word(e, 0));
        let (flags, last) = (word(e, 0x10), word(e, 0x14));
        typed_call!(
            FAMILY,
            0x00b6_d170,
            make(
                e, this, renderer, width, height, format, cleared, flags, kind, last, third, fourth
            )
        )
    })
}
