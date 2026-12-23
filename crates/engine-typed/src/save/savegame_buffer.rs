//! `BGSSaveGameBuffer` (`fallout_misc/bgssavegamebuffer.rs`): the buffer a save writes its
//! records into - construction, destruction, the positioned write with its separator, the
//! append wrappers, the variable-sized value's placeholder, and the rotation record.
//!
//! Each function keeps the translation's body and call structure: a callee the translation calls
//! plainly is called plainly here too, the rest by address with `e.call`, and the leaf family's
//! short helpers with `typed_call!`. Integer and pointer work only: every function is exact.

use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::{args, typed_call, Engine};

/// `BGSSaveGameBuffer` fields (Xbox PDB; PC fields verified in 00865bd0).
const BUFFER_P_BUFFER: u32 = 0x04;
const BUFFER_SIZE: u32 = 0x08;
const BUFFER_POSITION: u32 = 0x0c;
const BUFFER_DEBUG_OVERHEAD: u32 = 0x10;
/// The vtable the constructor and destructor store.
const SAVE_GAME_BUFFER_VTABLE: u32 = 0x0108_2324;
/// The save-load mode object the code asks (`011de134`) and its query (`00424940`,
/// `thiscall`, a `bool` in AL; non-zero while only sizing).
const SAVE_LOAD_MODE: u32 = 0x011d_e134;
/// `SaveGameWarning` (`00845cc0`, cdecl, a format and its words).
const SAVE_GAME_WARNING: u32 = 0x0084_5cc0;
/// "SAVELOAD: Variable-sized value %08X is too large to be stored."
const VALUE_TOO_LARGE_FORMAT: u32 = 0x0107_ee00;

// Typed from 00865bd0
pub fn construct(e: &mut Engine, this: Ptr) -> Ptr {
    let t = this.addr();
    e.mem.set_u32(t, SAVE_GAME_BUFFER_VTABLE);
    for offset in [
        BUFFER_P_BUFFER,
        BUFFER_SIZE,
        BUFFER_POSITION,
        BUFFER_DEBUG_OVERHEAD,
    ] {
        e.mem.set_u32(t.wrapping_add(offset), 0);
    }
    this
}

// Typed from 00865c10
pub fn destruct(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), SAVE_GAME_BUFFER_VTABLE);
    let buffer = e.mem.u32(this.addr().wrapping_add(BUFFER_P_BUFFER));
    typed_call!(
        crate::draw_f::FAMILY,
        0x0040_1030,
        crate::draw_f::memory::operator_delete(e, crate::word_as(buffer))
    );
}

// Typed from 00865c40
pub fn save(e: &mut Engine, this: Ptr, file: Ptr) {
    typed_call!(
        crate::save::FAMILY,
        0x0084_5d00,
        crate::save::defines::save_game_data_to_file_function(
            e,
            crate::word_as(file),
            crate::word_as(this.addr().wrapping_add(BUFFER_POSITION)),
            4u32
        )
    );
    let size = e.mem.u32(this.addr().wrapping_add(BUFFER_POSITION));
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_5c80,
        save_ov2(e, this, file, size)
    );
}

// Typed from 00865c80
pub fn save_ov2(e: &mut Engine, this: Ptr, file: Ptr, size: u32) {
    let mode = e.global::<u32>(SAVE_LOAD_MODE);
    if u32::from(typed_call!(
        crate::extra_data::FAMILY,
        0x0042_4940,
        crate::extra_data::classes::byte_at_c(e, crate::word_as(mode))
    )) & 0xff
        != 0
    {
        if size != 0 {
            typed_call!(
                crate::save::FAMILY,
                0x0084_6330,
                crate::save::save_file::file_write(
                    e,
                    crate::word_as(file),
                    0u32,
                    crate::word_as(size)
                )
            );
        }
    } else {
        let buffer = e.mem.u32(this.addr().wrapping_add(BUFFER_P_BUFFER));
        if buffer != 0 && size != 0 {
            typed_call!(
                crate::save::FAMILY,
                0x0084_6330,
                crate::save::save_file::file_write(
                    e,
                    crate::word_as(file),
                    crate::word_as(buffer),
                    crate::word_as(size)
                )
            );
        }
    }
}

// Typed from 00865ce0
pub fn write_at(
    e: &mut Engine,
    this: Ptr,
    source: Ptr,
    size: u32,
    position: u32,
    no_separator: u8,
) {
    let t = this.addr();
    let end = position
        .wrapping_add(size)
        .wrapping_add(u32::from(no_separator == 0));
    while end > e.mem.u32(t.wrapping_add(BUFFER_SIZE)) {
        typed_call!(
            crate::save::FAMILY,
            0x0086_60b0,
            crate::save::misc_small::grow_save_buffer(e, crate::word_as(this))
        );
    }
    let state = e.mem.u32(SAVE_LOAD_MODE);
    if typed_call!(
        crate::extra_data::FAMILY,
        0x0042_4940,
        crate::extra_data::classes::byte_at_c(e, crate::word_as(state))
    ) == 0
    {
        let destination = e
            .mem
            .u32(t.wrapping_add(BUFFER_P_BUFFER))
            .wrapping_add(position);
        typed_call!(
            crate::crt::FAMILY,
            0x0040_1460,
            crate::crt::mem::memcpy_wrapper(
                e,
                crate::word_as(destination),
                crate::word_as(source),
                crate::word_as(size)
            )
        );
    }
    if no_separator == 0 {
        let state = e.mem.u32(SAVE_LOAD_MODE);
        if typed_call!(
            crate::extra_data::FAMILY,
            0x0042_4940,
            crate::extra_data::classes::byte_at_c(e, crate::word_as(state))
        ) == 0
        {
            let buffer = e.mem.u32(t.wrapping_add(BUFFER_P_BUFFER));
            e.mem
                .set_u8(buffer.wrapping_add(position).wrapping_add(size), b'|');
        }
        if position == e.mem.u32(t.wrapping_add(BUFFER_POSITION)) {
            let overhead = e
                .mem
                .u32(t.wrapping_add(BUFFER_DEBUG_OVERHEAD))
                .wrapping_add(1);
            e.mem
                .set_u32(t.wrapping_add(BUFFER_DEBUG_OVERHEAD), overhead);
        }
    }
    if e.mem.u32(t.wrapping_add(BUFFER_POSITION)) < end {
        e.mem.set_u32(t.wrapping_add(BUFFER_POSITION), end);
    }
}

// Typed from 00865e50
pub fn save_bytes(e: &mut Engine, this: Ptr, source: Ptr, size: u32, _unused: u32) {
    typed_call!(
        crate::save::FAMILY,
        0x0086_5570,
        crate::save::load_game_sub_buffer::append_bytes(
            e,
            crate::word_as(this),
            crate::word_as(source),
            crate::word_as(size),
            crate::word_as(0u8)
        )
    );
}

// Typed from 00865e70
pub fn save_string(e: &mut Engine, this: Ptr, text: Ptr, _unused_2: u32) {
    let length = if text.is_null() {
        0
    } else {
        typed_call!(
            crate::crt::FAMILY,
            0x00ec_6130,
            crate::crt::string::strlen(e, crate::word_as(text))
        )
    };
    let count = crate::crt::low_half(length);
    e.with_stack(4, |e, local| {
        e.mem.set_u16(local.addr(), count);
        typed_call!(
            crate::save::FAMILY,
            0x0086_5570,
            crate::save::load_game_sub_buffer::append_bytes(
                e,
                crate::word_as(this),
                crate::word_as(local),
                2u32,
                crate::word_as(0u8)
            )
        );
    });
    if count != 0 {
        typed_call!(
            crate::save::FAMILY,
            0x0086_5570,
            crate::save::load_game_sub_buffer::append_bytes(
                e,
                crate::word_as(this),
                crate::word_as(text),
                u32::from(count),
                crate::word_as(0u8)
            )
        );
    }
}

// Typed from 00865ee0
pub fn bgs_save_game_buffer_save_data(
    e: &mut Engine,
    this: Ptr,
    rotation: u32,
    _unused_2: u32,
    _unused_3: u32,
) {
    e.with_stack(0x10, |e, quaternion| {
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, quaternion));
        typed_call!(
            crate::collision::FAMILY,
            0x00a6_df40,
            crate::collision::body::quaternion_from_rotation(
                e,
                crate::word_as(quaternion),
                crate::word_as(rotation)
            )
        );
        engine_core::typed_call!(
            crate::save::FAMILY,
            0x0086_5e50,
            save_bytes(e, this, quaternion, 0x10, 0)
        );
    });
}

// Typed from 00865f20
pub fn start_variable_value(e: &mut Engine, this: Ptr) -> u32 {
    let start = e.mem.u32(this.addr().wrapping_add(BUFFER_POSITION));
    e.with_stack(4, |e, marker| {
        e.mem.set_u8(marker.addr(), b'#');
        let position = e.mem.u32(this.addr().wrapping_add(BUFFER_POSITION));
        engine_core::typed_call!(
            crate::save::FAMILY,
            0x0086_5ce0,
            write_at(e, this, marker, 1, position, 0)
        );
    });
    start
}

// Typed from 00865f60
pub fn save_variable_sized_value(e: &mut Engine, this: Ptr, value: u32) {
    if value < 0x40 {
        e.with_stack(4, |e, local| {
            e.mem.set_u8(local.addr(), crate::crt::low_byte(value << 2));
            typed_call!(
                crate::save::FAMILY,
                0x0086_5570,
                crate::save::load_game_sub_buffer::append_bytes(
                    e,
                    crate::word_as(this),
                    crate::word_as(local),
                    1u32,
                    crate::word_as(0u8)
                )
            );
        });
    } else if value < 0x4000 {
        e.with_stack(4, |e, local| {
            e.mem
                .set_u16(local.addr(), crate::crt::low_half((value << 2) | 1));
            typed_call!(
                crate::save::FAMILY,
                0x0086_5570,
                crate::save::load_game_sub_buffer::append_bytes(
                    e,
                    crate::word_as(this),
                    crate::word_as(local),
                    2u32,
                    crate::word_as(0u8)
                )
            );
        });
    } else if value < 0x4000_0000 {
        e.with_stack(4, |e, local| {
            e.mem.set_u32(local.addr(), (value << 2) | 2);
            typed_call!(
                crate::save::FAMILY,
                0x0086_5570,
                crate::save::load_game_sub_buffer::append_bytes(
                    e,
                    crate::word_as(this),
                    crate::word_as(local),
                    4u32,
                    crate::word_as(0u8)
                )
            );
        });
    } else {
        e.call(SAVE_GAME_WARNING, &args![VALUE_TOO_LARGE_FORMAT, value]);
    }
}

// Typed from 00865ff0
pub fn finish_variable_value(e: &mut Engine, this: Ptr, value: u32, start: u32) {
    e.with_stack(4, |e, encoded| {
        if value < 0x40 {
            e.mem
                .set_u8(encoded.addr(), crate::crt::low_byte(value << 2));
            engine_core::typed_call!(
                crate::save::FAMILY,
                0x0086_5ce0,
                write_at(e, this, encoded, 1, start, 0)
            );
        } else if value < 0x4000 {
            engine_core::typed_call!(
                crate::save::FAMILY,
                0x0086_6140,
                insert_space(e, this, start, 1)
            );
            e.mem
                .set_u16(encoded.addr(), crate::crt::low_half((value << 2) | 1));
            engine_core::typed_call!(
                crate::save::FAMILY,
                0x0086_5ce0,
                write_at(e, this, encoded, 2, start, 0)
            );
        } else if value < 0x4000_0000 {
            engine_core::typed_call!(
                crate::save::FAMILY,
                0x0086_6140,
                insert_space(e, this, start, 3)
            );
            e.mem.set_u32(encoded.addr(), (value << 2) | 2);
            engine_core::typed_call!(
                crate::save::FAMILY,
                0x0086_5ce0,
                write_at(e, this, encoded, 4, start, 0)
            );
        } else {
            e.call(SAVE_GAME_WARNING, &args![VALUE_TOO_LARGE_FORMAT, value]);
        }
    });
}

// Typed from 00866140
pub fn insert_space(e: &mut Engine, this: Ptr, position: u32, extra: u32) {
    let t = this.addr();
    let end = e
        .mem
        .u32(t.wrapping_add(BUFFER_POSITION))
        .wrapping_add(extra);
    if end as i32 <= 0 {
        return;
    }
    while (end as i32) > (e.mem.u32(t.wrapping_add(BUFFER_SIZE)) as i32) {
        typed_call!(
            crate::save::FAMILY,
            0x0086_60b0,
            crate::save::misc_small::grow_save_buffer(e, crate::word_as(this))
        );
    }
    let state = e.mem.u32(SAVE_LOAD_MODE);
    if typed_call!(
        crate::extra_data::FAMILY,
        0x0042_4940,
        crate::extra_data::classes::byte_at_c(e, crate::word_as(state))
    ) == 0
    {
        let buffer = e.mem.u32(t.wrapping_add(BUFFER_P_BUFFER));
        let source = buffer.wrapping_add(position);
        let destination = source.wrapping_add(extra);
        let capacity = e
            .mem
            .u32(t.wrapping_add(BUFFER_SIZE))
            .wrapping_sub(position.wrapping_add(extra));
        let size = e
            .mem
            .u32(t.wrapping_add(BUFFER_POSITION))
            .wrapping_sub(position);
        typed_call!(
            crate::save::FAMILY,
            0x0086_61e0,
            crate::save::misc_small::checked_move_bytes(
                e,
                crate::word_as(destination),
                crate::word_as(capacity),
                crate::word_as(source),
                crate::word_as(size)
            )
        );
    }
    e.mem.set_u32(t.wrapping_add(BUFFER_POSITION), end);
}
