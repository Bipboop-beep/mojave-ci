//! `BGSUnloadedFormBuffer` (`fallout_misc/bgsunloadedformbuffer.rs`): the buffer's one-word
//! constructor, its save and load, the advanced-buffer and size getters, the size-type and
//! record-size helpers, the load form buffer it creates and the initialize that fills it.
//!
//! Each function keeps the translation's body and call structure. Integer and pointer work only:
//! every function is exact.

use super::FAMILY;
use engine_core::layout;
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::{args, typed_call, Engine};

layout! {
    /// `BGSUnloadedFormBuffer` (Xbox PDB), 4 bytes.
    pub struct BGSUnloadedFormBuffer: 0x04 {
        0x00 pBuffer: u32,
    }
}

/// `LoadGameSizeFromFile` / `LoadGameSizeFromBuffer`.
const LOAD_SIZE_FROM_FILE: u32 = 0x0084_5e50;
/// `008a8150` (thiscall `(load_form_buffer, byte)`).

fn buffer(e: &Engine, this: Ptr<BGSUnloadedFormBuffer>) -> u32 {
    e.get(this, BGSUnloadedFormBuffer::pBuffer)
}

// Typed from 00537e90
/// `BGSUnloadedFormBuffer::BGSUnloadedFormBuffer` (Xbox PDB): stores `buffer` in `pBuffer`.
pub fn bgs_unloaded_form_buffer_bgs_unloaded_form_buffer(
    e: &mut Engine,
    this: Ptr<BGSUnloadedFormBuffer>,
    buffer: u32,
) -> Ptr<BGSUnloadedFormBuffer> {
    e.set(this, BGSUnloadedFormBuffer::pBuffer, buffer);
    // 00537e97 leaves this in EAX, which the forwarding method at 005e0b80 returns.
    this
}

// Typed from 00866200
/// `BGSUnloadedFormBuffer::Save` (Xbox PDB): writes the 9-byte record, the data size in the
/// header's size type and, if not zero, the data.
pub fn bgs_unloaded_form_buffer_save(
    e: &mut Engine,
    this: Ptr<BGSUnloadedFormBuffer>,
    file: u32,
    id: u32,
    word: u32,
) {
    let header = buffer(e, this);
    let mut data = header.wrapping_add(2);
    // The frame from EBP-0x20: the record at -0x1c, the size at -0x8.
    e.with_stack(0x20, |e, frame| {
        let record = frame.addr() + 4;
        let size = frame.addr() + 0x18;
        typed_call!(
            crate::save::FAMILY,
            0x0086_4450,
            crate::save::load_form_buffer::construct_header(e, crate::word_as(record))
        );
        typed_call!(
            crate::save::FAMILY,
            0x0085_3570,
            crate::save::refs::set_numeric_id(e, crate::word_as(record), crate::word_as(id))
        );
        e.mem.set_u32(record + 3, word);
        let first = e.mem.u8(header);
        e.mem.set_u8(record + 7, first);
        let second = e.mem.u8(header.wrapping_add(1));
        e.mem.set_u8(record + 8, second);
        typed_call!(
            crate::save::FAMILY,
            0x0084_6330,
            crate::save::save_file::file_write(
                e,
                crate::word_as(file),
                crate::word_as(record),
                9u32
            )
        );
        let size_type = typed_call!(
            crate::save::FAMILY,
            0x0086_4520,
            crate::save::load_form_buffer::fn_00864520(e, crate::word_as(record + 7))
        );
        e.mem.set_u32(size, 0);
        let taken = typed_call!(
            crate::save::FAMILY,
            0x0084_5ee0,
            crate::save::defines::load_game_size_from_buffer(
                e,
                crate::word_as(data),
                crate::word_as(size),
                crate::word_as(size_type)
            )
        );
        data = taken.wrapping_add(data);
        let count = e.mem.u32(size);
        typed_call!(
            crate::save::FAMILY,
            0x0084_5d80,
            crate::save::defines::save_game_size_to_file(
                e,
                crate::word_as(file),
                crate::word_as(count),
                crate::word_as(size_type)
            )
        );
        if count != 0 {
            typed_call!(
                crate::save::FAMILY,
                0x0084_6330,
                crate::save::save_file::file_write(
                    e,
                    crate::word_as(file),
                    crate::word_as(data),
                    crate::word_as(count)
                )
            );
        }
    });
}

// Typed from 008662c0
/// `BGSUnloadedFormBuffer::Load` (Xbox PDB): reads the record and the data size, allocates,
/// stores the header and the size, and reads the data.
pub fn bgs_unloaded_form_buffer_load(e: &mut Engine, this: Ptr<BGSUnloadedFormBuffer>, file: u32) {
    // The frame from EBP-0x2c: the record at -0x24, the size at -0x4.
    e.with_stack(0x2c, |e, frame| {
        let record = frame.addr() + 8;
        let size = frame.addr() + 0x28;
        typed_call!(
            crate::save::FAMILY,
            0x0086_4450,
            crate::save::load_form_buffer::construct_header(e, crate::word_as(record))
        );
        typed_call!(
            crate::save::FAMILY,
            0x0084_6300,
            crate::save::save_file::file_read(
                e,
                crate::word_as(file),
                crate::word_as(record),
                9u32
            )
        );
        let size_type = typed_call!(
            crate::save::FAMILY,
            0x0086_4520,
            crate::save::load_form_buffer::fn_00864520(e, crate::word_as(record + 7))
        );
        e.mem.set_u32(size, 0);
        let taken = e
            .call(LOAD_SIZE_FROM_FILE, &args![file, size, size_type])
            .u32();
        let count = e.mem.u32(size);
        let total = count.wrapping_add(taken).wrapping_add(2);
        let block = typed_call!(
            crate::crt::FAMILY,
            0x0040_1000,
            crate::crt::crt_a::operator_new(e, crate::word_as(total))
        )
        .addr();
        e.set(this, BGSUnloadedFormBuffer::pBuffer, block);
        let header = buffer(e, this);
        let second = e.mem.u8(record + 8);
        e.mem.set_u8(header.wrapping_add(1), second);
        let first = e.mem.u8(record + 7);
        e.mem.set_u8(header, first);
        let sized = header.wrapping_add(2);
        typed_call!(
            crate::save::FAMILY,
            0x0084_5de0,
            crate::save::defines::save_game_size_to_buffer(
                e,
                crate::word_as(sized),
                crate::word_as(count),
                crate::word_as(size_type)
            )
        );
        let data = sized.wrapping_add(taken);
        if count != 0 {
            typed_call!(
                crate::save::FAMILY,
                0x0084_6300,
                crate::save::save_file::file_read(
                    e,
                    crate::word_as(file),
                    crate::word_as(data),
                    crate::word_as(count)
                )
            );
        }
    });
}

// Typed from 00866390
/// `BGSUnloadedFormBuffer::GetAdvancedBuffer` (Xbox PDB): the address of the data, or 0
/// without a buffer.
pub fn bgs_unloaded_form_buffer_get_advanced_buffer(
    e: &mut Engine,
    this: Ptr<BGSUnloadedFormBuffer>,
) -> u32 {
    let header = buffer(e, this);
    if header == 0 {
        return 0;
    }
    let size_type = typed_call!(
        crate::save::FAMILY,
        0x0086_4520,
        crate::save::load_form_buffer::fn_00864520(e, crate::word_as(header))
    );
    let size_bytes = typed_call!(
        crate::save::FAMILY,
        0x0084_5d70,
        crate::save::defines::get_size_type_size(e, crate::word_as(size_type))
    );
    buffer(e, this).wrapping_add(size_bytes).wrapping_add(2)
}

// Typed from 008663e0
/// `BGSUnloadedFormBuffer::GetSize` (Xbox PDB): the data size after the header, or 0 without a
/// buffer.
pub fn bgs_unloaded_form_buffer_get_size(e: &mut Engine, this: Ptr<BGSUnloadedFormBuffer>) -> u32 {
    if buffer(e, this) == 0 {
        return 0;
    }
    let size_type = typed_call!(FAMILY, 0x0086_6430, fn_00866430(e, this));
    let sized = buffer(e, this).wrapping_add(2);
    e.with_stack(4, |e, size| {
        typed_call!(
            crate::save::FAMILY,
            0x0084_5ee0,
            crate::save::defines::load_game_size_from_buffer(
                e,
                crate::word_as(sized),
                crate::word_as(size),
                crate::word_as(size_type)
            )
        );
        e.mem.u32(size.addr())
    })
}

// Typed from 00866430
/// The size type of the buffer's header.
pub fn fn_00866430(e: &mut Engine, this: Ptr<BGSUnloadedFormBuffer>) -> u32 {
    let header = buffer(e, this);
    typed_call!(
        crate::save::FAMILY,
        0x0086_4520,
        crate::save::load_form_buffer::fn_00864520(e, crate::word_as(header))
    )
}

// Typed from 00866450
/// The bytes of the header's size type plus 9.
pub fn fn_00866450(e: &mut Engine, this: Ptr<BGSUnloadedFormBuffer>) -> u32 {
    let size_type = typed_call!(FAMILY, 0x0086_6430, fn_00866430(e, this));
    let size_bytes = typed_call!(
        crate::save::FAMILY,
        0x0084_5d70,
        crate::save::defines::get_size_type_size(e, crate::word_as(size_type))
    );
    size_bytes.wrapping_add(9)
}

// Typed from 00866480
/// `BGSUnloadedFormBuffer::CreateLoadFormBuffer` (Xbox PDB): allocates and constructs a
/// 0x30-byte load form buffer, passes it the version byte, and points it at this buffer.
pub fn bgs_unloaded_form_buffer_create_load_form_buffer(
    e: &mut Engine,
    this: Ptr<BGSUnloadedFormBuffer>,
) -> u32 {
    let block = typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, 0x30u32)
    )
    .addr();
    let load = if block == 0 {
        0
    } else {
        typed_call!(
            crate::save::FAMILY,
            0x0086_43b0,
            crate::save::load_form_buffer::construct(e, crate::word_as(block))
        )
        .addr()
    };
    let version = typed_call!(
        crate::save::FAMILY,
        0x0084_b450,
        crate::save::game::fn_0084b450(e, crate::word_as(this))
    );
    typed_call!(
        crate::dispatch::FAMILY,
        0x008a_8150,
        crate::dispatch::lifecycle::set_field_1c(
            e,
            crate::word_as(load),
            crate::word_as(u32::from(version))
        )
    );
    let size_type = typed_call!(FAMILY, 0x0086_6430, fn_00866430(e, this));
    let sized = buffer(e, this).wrapping_add(2);
    let (taken, count) = e.with_stack(4, |e, size| {
        let taken = typed_call!(
            crate::save::FAMILY,
            0x0084_5ee0,
            crate::save::defines::load_game_size_from_buffer(
                e,
                crate::word_as(sized),
                crate::word_as(size),
                crate::word_as(size_type)
            )
        );
        (taken, e.mem.u32(size.addr()))
    });
    let offset = taken.wrapping_add(2);
    let header = buffer(e, this);
    typed_call!(
        crate::save::FAMILY,
        0x0086_47f0,
        crate::save::load_game_buffer::set_buffer(
            e,
            crate::word_as(load),
            crate::word_as(header),
            crate::word_as(count.wrapping_add(offset)),
            crate::word_as(offset)
        )
    );
    load
}

// Typed from 00866570
/// Fills this buffer from a load form buffer: `Initialize(data, size, form_type, version)`.
pub fn fn_00866570(e: &mut Engine, this: Ptr<BGSUnloadedFormBuffer>, load: u32) {
    let version = typed_call!(
        crate::save::FAMILY,
        0x008a_81c0,
        crate::save::load_form_buffer::get_version(e, crate::word_as(load))
    );
    let form_type = typed_call!(FAMILY, 0x0086_65b0, fn_008665b0(e, Ptr::new(load)));
    let size = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, load));
    let data = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, load));
    typed_call!(
        FAMILY,
        0x0086_65d0,
        bgs_unloaded_form_buffer_initialize(e, this, data, size, form_type, version)
    );
}

// Typed from 008665b0
/// `00853640` on `this + 0x1b`.
pub fn fn_008665b0(e: &mut Engine, this: Ptr) -> u32 {
    typed_call!(
        crate::save::FAMILY,
        0x0085_3640,
        crate::save::structs::fn_00853640(e, crate::word_as(this.addr().wrapping_add(0x1b)))
    )
}

// Typed from 008665d0
/// `BGSUnloadedFormBuffer::Initialize` (Xbox PDB): allocates, stores the version and the size
/// type and form type in the header, the size after it, and copies the data behind.
pub fn bgs_unloaded_form_buffer_initialize(
    e: &mut Engine,
    this: Ptr<BGSUnloadedFormBuffer>,
    data: u32,
    size: u32,
    form_type: u32,
    version: u8,
) {
    let size_type = typed_call!(
        crate::save::FAMILY,
        0x0084_5d40,
        crate::save::defines::get_size_type_for_size(e, crate::word_as(size))
    );
    let size_bytes = typed_call!(
        crate::save::FAMILY,
        0x0084_5d70,
        crate::save::defines::get_size_type_size(e, crate::word_as(size_type))
    );
    let total = size.wrapping_add(size_bytes).wrapping_add(2);
    let block = typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, crate::word_as(total))
    )
    .addr();
    e.set(this, BGSUnloadedFormBuffer::pBuffer, block);
    let header = buffer(e, this);
    e.mem.set_u8(header.wrapping_add(1), version);
    typed_call!(
        crate::save::FAMILY,
        0x0086_5aa0,
        crate::save::save_form_buffer::fn_00865aa0(
            e,
            crate::word_as(header),
            crate::word_as(size_type)
        )
    );
    typed_call!(
        crate::save::FAMILY,
        0x0085_3670,
        crate::save::structs::bgs_save_load_form_info_set_form_type(
            e,
            crate::word_as(header),
            crate::word_as(form_type)
        )
    );
    let sized = header.wrapping_add(2);
    typed_call!(
        crate::save::FAMILY,
        0x0084_5de0,
        crate::save::defines::save_game_size_to_buffer(
            e,
            crate::word_as(sized),
            crate::word_as(size),
            crate::word_as(size_type)
        )
    );
    typed_call!(
        crate::crt::FAMILY,
        0x0040_1460,
        crate::crt::mem::memcpy_wrapper(
            e,
            crate::word_as(sized.wrapping_add(size_bytes)),
            crate::word_as(data),
            crate::word_as(size)
        )
    );
}

/// This module's functions, by exe address.
pub fn funcs() -> Vec<(u32, engine_core::abi::AbiFn)> {
    use engine_core::entry;
    vec![
        entry!(
            0x00537e90,
            bgs_unloaded_form_buffer_bgs_unloaded_form_buffer(
                Ptr<BGSUnloadedFormBuffer>,
                u32,
            )
                -> Ptr<BGSUnloadedFormBuffer>
        ),
        entry!(
            0x00866200,
            bgs_unloaded_form_buffer_save(Ptr<BGSUnloadedFormBuffer>, u32, u32, u32)
        ),
        entry!(
            0x008662c0,
            bgs_unloaded_form_buffer_load(Ptr<BGSUnloadedFormBuffer>, u32)
        ),
        entry!(
            0x00866390,
            bgs_unloaded_form_buffer_get_advanced_buffer(Ptr<BGSUnloadedFormBuffer>) -> u32
        ),
        entry!(
            0x008663e0,
            bgs_unloaded_form_buffer_get_size(Ptr<BGSUnloadedFormBuffer>) -> u32
        ),
        entry!(0x00866430, fn_00866430(Ptr<BGSUnloadedFormBuffer>) -> u32),
        entry!(0x00866450, fn_00866450(Ptr<BGSUnloadedFormBuffer>) -> u32),
        entry!(
            0x00866480,
            bgs_unloaded_form_buffer_create_load_form_buffer(Ptr<BGSUnloadedFormBuffer>) -> u32
        ),
        entry!(0x00866570, fn_00866570(Ptr<BGSUnloadedFormBuffer>, u32)),
        entry!(0x008665b0, fn_008665b0(Ptr) -> u32),
        entry!(
            0x008665d0,
            bgs_unloaded_form_buffer_initialize(Ptr<BGSUnloadedFormBuffer>, u32, u32, u32, u8)
        ),
    ]
}
