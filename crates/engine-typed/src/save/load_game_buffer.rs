//! `BGSLoadGameBuffer` (`fallout_misc/bgsloadgamebuffer.rs`): the buffer over the loaded save
//! bytes, its reader and the typed values it decodes.
//!
//! Each function keeps the translation's body; its calls of a function of this family go through
//! `typed_call!`, the rest by address with `e.call`. Integer and pointer work only: every function
//! is exact.

use super::FAMILY;
use super::{game, refs, save_file};
use engine_core::ptr::Ptr;
use engine_core::{args, typed_call, Engine};

/// `BGSLoadGameBuffer`'s fields (Xbox PDB, PC fields verified in `008646b0`).
const BUFFER: u32 = 0x04;
const BUFFER_SIZE: u32 = 0x08;
const BUFFER_POSITION: u32 = 0x0c;

/// `BGSLoadGameBuffer`'s vtable (`01082048`; RTTI `.?AVBGSLoadGameBuffer@@`).
const VTABLE_LOAD_GAME_BUFFER: u32 = 0x0108_2048;

// Typed from 008646b0
/// Installs the PC vtable and clears the three buffer words.
pub fn construct(e: &mut Engine, this: Ptr) -> Ptr {
    e.mem.set_u32(this.addr(), VTABLE_LOAD_GAME_BUFFER);
    for offset in [4, 8, 12] {
        e.mem.set_u32(this.addr().wrapping_add(offset), 0);
    }
    this
}

// Typed from 008647f0
/// Attaches an existing buffer and cursor without taking ownership.
pub fn set_buffer(e: &mut Engine, this: Ptr, buffer: Ptr, size: u32, position: u32) {
    e.mem
        .set_u32(this.addr().wrapping_add(BUFFER), buffer.addr());
    e.mem.set_u32(this.addr().wrapping_add(BUFFER_SIZE), size);
    e.mem
        .set_u32(this.addr().wrapping_add(BUFFER_POSITION), position);
}

// Typed from 00864820
pub fn read_data(e: &mut Engine, this: Ptr, destination: Ptr, size: u32) {
    if e.mem.u32(this.addr().wrapping_add(BUFFER_SIZE)) == 0 {
        return;
    }
    let source = e
        .mem
        .u32(this.addr().wrapping_add(BUFFER))
        .wrapping_add(e.mem.u32(this.addr().wrapping_add(BUFFER_POSITION)));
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
    let position = e
        .mem
        .u32(this.addr().wrapping_add(BUFFER_POSITION))
        .wrapping_add(size);
    e.mem
        .set_u32(this.addr().wrapping_add(BUFFER_POSITION), position);
    let separator = e
        .mem
        .u32(this.addr().wrapping_add(BUFFER))
        .wrapping_add(position);
    if e.mem.u8(separator) != b'|' {
        e.call(0x0084_5cc0, &args![0x0107_ee40u32]);
    }
    let position = e
        .mem
        .u32(this.addr().wrapping_add(BUFFER_POSITION))
        .wrapping_add(1);
    e.mem
        .set_u32(this.addr().wrapping_add(BUFFER_POSITION), position);
}

// Typed from 008648a0
/// Reads a three-byte `FormIDIndex` (Xbox PDB) and resolves the saved ID.
pub fn load_form_id(e: &mut Engine, this: Ptr) -> u32 {
    e.with_stack(4, |e, index| {
        typed_call!(FAMILY, 0x0084_eaf0, refs::index_new(e, index));
        typed_call!(FAMILY, 0x0086_4820, read_data(e, this, index, 3));
        typed_call!(FAMILY, 0x0085_3500, refs::get_numeric_id(e, index))
    })
}

// Typed from 008648e0
pub fn load_form_id_into(e: &mut Engine, this: Ptr, output: Ptr) -> bool {
    e.with_stack(4, |e, index| {
        typed_call!(FAMILY, 0x0084_eaf0, refs::index_new(e, index));
        typed_call!(FAMILY, 0x0086_4820, read_data(e, this, index, 3));
        let form = typed_call!(FAMILY, 0x0085_3500, refs::get_numeric_id(e, index));
        e.mem.set_u32(output.addr(), form);
        !typed_call!(FAMILY, 0x0086_4940, compact_id_is_zero(e, index))
            && e.mem.u32(output.addr()) == 0
    })
}

// Typed from 00864940
pub fn compact_id_is_zero(e: &mut Engine, this: Ptr) -> bool {
    e.mem.u8(this.addr()) == 0
        && e.mem.u8(this.addr().wrapping_add(1)) == 0
        && e.mem.u8(this.addr().wrapping_add(2)) == 0
}

// Typed from 00864980
/// Two-word raw-data wrapper (RET 8).
pub fn load_raw(e: &mut Engine, this: Ptr, destination: Ptr, size: u32) {
    typed_call!(FAMILY, 0x0086_4820, read_data(e, this, destination, size));
}

// Typed from 00864a60
pub fn load_variable(e: &mut Engine, this: Ptr) -> u32 {
    let source = e
        .mem
        .u32(this.addr().wrapping_add(BUFFER))
        .wrapping_add(e.mem.u32(this.addr().wrapping_add(BUFFER_POSITION)));
    let size = match e.mem.u8(source) & 3 {
        0 => 1,
        1 => 2,
        2 => 4,
        _ => return 0,
    };
    e.with_stack(4, |e, value| {
        match size {
            1 => e.mem.set_u8(value.addr(), 0),
            2 => e.mem.set_u16(value.addr(), 0),
            _ => e.mem.set_u32(value.addr(), 0),
        }
        typed_call!(FAMILY, 0x0086_4820, read_data(e, this, value, size));
        let encoded = match size {
            1 => u32::from(e.mem.u8(value.addr())),
            2 => u32::from(e.mem.u16(value.addr())),
            _ => e.mem.u32(value.addr()),
        };
        encoded >> 2
    })
}

// Typed from 008646f0
pub fn fn_008646f0(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), VTABLE_LOAD_GAME_BUFFER);
    let buffer = e.mem.u32(this.addr().wrapping_add(BUFFER));
    typed_call!(
        crate::draw_f::FAMILY,
        0x0040_1030,
        crate::draw_f::memory::operator_delete(e, crate::word_as(buffer))
    );
}

// Typed from 00864740
/// `BGSLoadGameBuffer::Load` (engine map): reads the size word from `file` into `iBufferSize`,
/// then that many bytes. The count read, or -1 when it is not the size.
pub fn bgs_load_game_buffer_load(e: &mut Engine, this: Ptr, file: u32) -> u32 {
    typed_call!(
        crate::save::FAMILY,
        0x0084_5d20,
        crate::save::defines::load_game_data_from_file_function(
            e,
            crate::word_as(file),
            crate::word_as(this.addr().wrapping_add(BUFFER_SIZE)),
            4u32
        )
    );
    let size = e.mem.u32(this.addr().wrapping_add(BUFFER_SIZE));
    let read = typed_call!(
        FAMILY,
        0x0086_4790,
        bgs_load_game_buffer_load_ov2(e, this, file, size)
    );
    if read == e.mem.u32(this.addr().wrapping_add(BUFFER_SIZE)) {
        read
    } else {
        0xffff_ffff
    }
}

// Typed from 00864790
pub fn bgs_load_game_buffer_load_ov2(e: &mut Engine, this: Ptr, file: u32, size: u32) -> u32 {
    e.mem.set_u32(this.addr().wrapping_add(BUFFER_SIZE), size);
    let size = e.mem.u32(this.addr().wrapping_add(BUFFER_SIZE));
    let buffer = typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, crate::word_as(size))
    )
    .addr();
    e.mem.set_u32(this.addr().wrapping_add(BUFFER), buffer);
    let size = e.mem.u32(this.addr().wrapping_add(BUFFER_SIZE));
    let buffer = e.mem.u32(this.addr().wrapping_add(BUFFER));
    let read = typed_call!(
        FAMILY,
        0x0084_6300,
        save_file::file_read(e, Ptr::new(file), buffer, size)
    );
    if read == e.mem.u32(this.addr().wrapping_add(BUFFER_SIZE)) {
        read
    } else {
        0xffff_ffff
    }
}

// Typed from 008649a0
pub fn bgs_load_game_buffer_load_string(e: &mut Engine, this: Ptr, output: u32) -> u32 {
    let mut output = output;
    e.with_stack(4, |e, length| {
        e.mem.set_u16(length.addr(), 0);
        typed_call!(FAMILY, 0x0086_4820, read_data(e, this, length, 2));
        let count = u32::from(e.mem.u16(length.addr()));
        if count != 0 {
            if output == 0 {
                output = typed_call!(
                    crate::crt::FAMILY,
                    0x0040_1000,
                    crate::crt::crt_a::operator_new(e, crate::word_as(count + 1))
                )
                .addr();
            }
            typed_call!(
                FAMILY,
                0x0086_4820,
                read_data(e, this, Ptr::new(output), count)
            );
            e.mem.set_u8(output.wrapping_add(count), 0);
        } else if output != 0 {
            e.mem.set_u8(output, 0);
        }
    });
    output
}

// Typed from 00864720
/// `BGSLoadGameBuffer::GetVersion` (Xbox PDB; `ECX` only, not read): the save/load game's
/// current minor version, its `EAX` passed on.
pub fn bgs_load_game_buffer_get_version(e: &mut Engine, _this: Ptr) -> u32 {
    /// The save/load game singleton pointer (`011ddf38`).
    const SAVE_LOAD_GAME: u32 = 0x011d_df38;
    let game = e.global::<u32>(SAVE_LOAD_GAME);
    u32::from(typed_call!(
        FAMILY,
        0x0084_7570,
        game::bgssaveloadgame_get_current_minor_version(e, Ptr::new(game))
    ))
}

// Typed from 00864a20
/// `BGSLoadGameBuffer::LoadData` (Xbox PDB) for a rotation (`thiscall`, `RET 8`; the second word
/// is not read): loads a 16-byte quaternion into a local and converts it into the matrix.
pub fn bgs_load_game_buffer_load_data(e: &mut Engine, this: Ptr, rotation: u32, _unused_2: u32) {
    e.with_stack(0x10, |e, quaternion| {
        typed_call!(
            engine_core::typed::leaf::FAMILY,
            0x0068_15c0,
            engine_core::typed::leaf::same_word(e, quaternion)
        );
        typed_call!(FAMILY, 0x0086_4980, load_raw(e, this, quaternion, 0x10));
        typed_call!(
            crate::animation::FAMILY,
            0x004f_0180,
            crate::animation::bip::to_rotation(
                e,
                crate::word_as(quaternion),
                crate::word_as(rotation)
            )
        );
    });
}

/// This module's functions, by exe address.
pub fn funcs() -> Vec<(u32, engine_core::abi::AbiFn)> {
    use engine_core::entry;
    vec![
        entry!(0x0086_46b0, construct(Ptr) -> Ptr),
        entry!(0x0086_47f0, set_buffer(Ptr, Ptr, u32, u32)),
        entry!(0x0086_4820, read_data(Ptr, Ptr, u32)),
        entry!(0x0086_48a0, load_form_id(Ptr) -> u32),
        entry!(0x0086_48e0, load_form_id_into(Ptr, Ptr) -> bool),
        entry!(0x0086_4940, compact_id_is_zero(Ptr) -> bool),
        entry!(0x0086_4980, load_raw(Ptr, Ptr, u32)),
        entry!(0x0086_4a60, load_variable(Ptr) -> u32),
        entry!(0x0086_46f0, fn_008646f0(Ptr)),
        entry!(0x0086_4740, bgs_load_game_buffer_load(Ptr, u32) -> u32),
        entry!(0x0086_4790, bgs_load_game_buffer_load_ov2(Ptr, u32, u32) -> u32),
        entry!(0x0086_49a0, bgs_load_game_buffer_load_string(Ptr, u32) -> u32),
        entry!(0x0086_4720, bgs_load_game_buffer_get_version(Ptr) -> u32),
        entry!(0x0086_4a20, bgs_load_game_buffer_load_data(Ptr, u32, u32)),
    ]
}
