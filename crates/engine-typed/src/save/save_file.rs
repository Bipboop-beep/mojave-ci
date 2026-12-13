//! `BGSSaveLoadFile` and its entries (`fallout_misc/bgssaveloadfile.rs`): the file object a save
//! reads and writes through (real or simulated), its position and seeking, and the entry that
//! holds a save file's name, screenshot, play time and location.
//!
//! Each function keeps the translation's body and call structure: a callee the translation calls
//! plainly is called plainly here too, the rest by address with `e.call`. Integer and pointer
//! work only: every function is exact.

use engine_core::ptr::Ptr;
use engine_core::{args, Engine};

/// Save/load manager pointer; each call reloads it as the PC does.
const MANAGER: u32 = 0x011d_e134;

// ---- `BGSSaveLoadFile` fields (PC allocation at 00846545 is 0x110) ----------
const FILE_P_FILE: u32 = 0x104;
const FILE_SIMULATED_SIZE: u32 = 0x108;
const FILE_SIMULATED_POSITION: u32 = 0x10c;

// ---- `BGSSaveLoadFileEntry` fields (PC allocation at 00851708 is 0x7C) ------
const ENTRY_P_FILE_NAME: u32 = 0x00;
const ENTRY_B_LOADED: u32 = 0x04;
const ENTRY_B_CORRUPT: u32 = 0x05;
const ENTRY_P_LOCATION: u32 = 0x14;
const ENTRY_I_SCREENSHOT_WIDTH: u32 = 0x20;
const ENTRY_I_SCREENSHOT_HEIGHT: u32 = 0x24;
const ENTRY_I_SCREENSHOT_OFFSET: u32 = 0x28;
const ENTRY_FILE_TIME_LOW: u32 = 0x2c;
const ENTRY_FILE_TIME_HIGH: u32 = 0x30;
const ENTRY_I_DEVICE_ID: u32 = 0x34;

/// `00462d80` (`thiscall`: buffer, size): the real file's read.
/// `00473180` (`thiscall`: buffer, size): the real file's write.
/// The seek origins (`010a2480`, `010a2484`).
const SEEK_SET_ORIGIN: u32 = 0x010a_2480;
const SEEK_CURRENT_ORIGIN: u32 = 0x010a_2484;
const MANAGER_CREATE_FILE: u32 = 0x0085_03b0;
const MANAGER_OPEN_FILE: u32 = 0x0085_0030;
const SCREENSHOT_IMAGE: u32 = 0x0084_dda0;
const FIND_FIRST: u32 = 0x00fd_f070;
const FIND_CLOSE: u32 = 0x00fd_f064;

/// Whether the manager is in simulated-file mode (`00424940` on `[011de134]`).
fn simulated(e: &mut Engine) -> bool {
    let manager = e.mem.u32(MANAGER);
    (engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0042_4940,
        crate::extra_data::classes::byte_at_c(e, crate::word_as(manager))
    ) != 0)
}

// Typed from 008461e0
/// `BGSSaveLoadFile::BGSSaveLoadFile` (Xbox PDB): clears the file words and the first byte, then
/// opens a real file (a 0x158-byte object through `00b00260`) unless the manager simulates files.
pub fn file_construct(e: &mut Engine, this: Ptr, name: u32, writing: u8, size: u32) -> Ptr {
    let t = this.addr();
    e.mem.set_u32(t.wrapping_add(FILE_P_FILE), 0);
    e.mem.set_u32(t.wrapping_add(FILE_SIMULATED_SIZE), 0);
    e.mem.set_u32(t.wrapping_add(FILE_SIMULATED_POSITION), 0);
    e.mem.set_u8(t, 0);
    if !simulated(e) {
        let allocation = engine_core::typed_call!(
            crate::crt::FAMILY,
            0x0040_1000,
            crate::crt::crt_a::operator_new(e, 0x158u32)
        )
        .addr();
        let file = if allocation == 0 {
            0
        } else {
            engine_core::typed_call!(
                crate::archives::FAMILY,
                0x00b0_0260,
                crate::archives::files::construct(
                    e,
                    crate::word_as(allocation),
                    crate::word_as(name),
                    u32::from(writing != 0),
                    crate::word_as(size),
                    0u8
                )
            )
            .addr()
        };
        e.mem.set_u32(t.wrapping_add(FILE_P_FILE), file);
    }
    this
}

// Typed from 008462c0
/// Invoke the file's deleting destructor when present.
pub fn fn_008462c0(e: &mut Engine, this: Ptr) {
    let file = e.mem.u32(this.addr().wrapping_add(FILE_P_FILE));
    if file != 0 {
        e.vcall(file, 0, &args![1u32]);
    }
}

// Typed from 00846300
/// `BGSSaveLoadFile::Read` (Xbox PDB); forwards even in simulated mode.
pub fn file_read(e: &mut Engine, this: Ptr, buffer: u32, size: u32) -> u32 {
    let file = e.mem.u32(this.addr().wrapping_add(FILE_P_FILE));
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0046_2d80,
        crate::forms::file_records::tesdatahandler_update_frame_bytes(
            e,
            crate::word_as(file),
            crate::word_as(buffer),
            crate::word_as(size)
        )
    )
}

// Typed from 00846330
pub fn file_write(e: &mut Engine, this: Ptr, buffer: u32, size: u32) -> u32 {
    let t = this.addr();
    if simulated(e) {
        let remaining = e
            .mem
            .u32(t.wrapping_add(FILE_SIMULATED_SIZE))
            .wrapping_sub(e.mem.u32(t.wrapping_add(FILE_SIMULATED_POSITION)));
        if remaining < size {
            let length = size
                .wrapping_sub(remaining)
                .wrapping_add(e.mem.u32(t.wrapping_add(FILE_SIMULATED_SIZE)));
            e.mem.set_u32(t.wrapping_add(FILE_SIMULATED_SIZE), length);
        }
        let position = e
            .mem
            .u32(t.wrapping_add(FILE_SIMULATED_POSITION))
            .wrapping_add(size);
        e.mem
            .set_u32(t.wrapping_add(FILE_SIMULATED_POSITION), position);
        size
    } else {
        let file = e.mem.u32(t.wrapping_add(FILE_P_FILE));
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0047_3180,
            crate::forms::file_records::bs_file_update_bsfile_write(
                e,
                crate::word_as(file),
                crate::word_as(buffer),
                crate::word_as(size)
            )
        )
    }
}

// Typed from 008463c0
pub fn fn_008463c0(e: &mut Engine, this: Ptr) -> u8 {
    if simulated(e) {
        1
    } else {
        let file = e.mem.u32(this.addr().wrapping_add(FILE_P_FILE));
        crate::crt::low_byte(e.vcall(file, 0x20, &args![0u32, 0u32]).u32())
    }
}

// Typed from 00846400
/// `BGSSaveLoadFile::GetFilePosition` (Xbox PDB).
pub fn get_file_position(e: &mut Engine, this: Ptr) -> u32 {
    let t = this.addr();
    if simulated(e) {
        e.mem.u32(t.wrapping_add(FILE_SIMULATED_POSITION))
    } else {
        let file = e.mem.u32(t.wrapping_add(FILE_P_FILE));
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0047_20a0,
            crate::forms::methods::tesfile_get_offset(e, crate::word_as(file))
        )
    }
}

// Typed from 00846440
/// `BGSSaveLoadFile::SeekSet` (Xbox PDB); real origin comes from `010A2480`.
pub fn seek_set(e: &mut Engine, this: Ptr, position: u32) {
    let t = this.addr();
    if simulated(e) {
        e.mem
            .set_u32(t.wrapping_add(FILE_SIMULATED_POSITION), position);
    } else {
        let origin = e.mem.u32(SEEK_SET_ORIGIN);
        let file = e.mem.u32(t.wrapping_add(FILE_P_FILE));
        e.vcall(file, 0x14, &args![position, origin]);
    }
}

// Typed from 00846490
/// `BGSSaveLoadFile::SeekCurrent` (Xbox PDB); adds the raw signed-offset bits.
pub fn seek_current(e: &mut Engine, this: Ptr, offset: u32) {
    let t = this.addr();
    if simulated(e) {
        let position = e
            .mem
            .u32(t.wrapping_add(FILE_SIMULATED_POSITION))
            .wrapping_add(offset);
        e.mem
            .set_u32(t.wrapping_add(FILE_SIMULATED_POSITION), position);
    } else {
        let origin = e.mem.u32(SEEK_CURRENT_ORIGIN);
        let file = e.mem.u32(t.wrapping_add(FILE_P_FILE));
        e.vcall(file, 0x14, &args![offset, origin]);
    }
}

// Typed from 008464f0
/// Copy a name to the inline 260-byte filename buffer.
pub fn fn_008464f0(e: &mut Engine, this: Ptr, name: u32) {
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_6d30,
        crate::crt::game_wrappers::strcpy_s(
            e,
            crate::word_as(this),
            0x104u32,
            crate::word_as(name)
        )
    );
}

// Typed from 00846520
/// Allocate and construct a save/load file; this function is cdecl.
pub fn fn_00846520(e: &mut Engine, name: u32, writing: u8, size: u32) -> Ptr {
    let allocation = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, 0x110u32)
    )
    .addr();
    if allocation == 0 {
        Ptr::NULL
    } else {
        engine_core::typed_call!(
            crate::save::FAMILY,
            0x0084_61e0,
            file_construct(e, Ptr::new(allocation), name, writing, size)
        )
    }
}

// Typed from 008465b0
pub fn fn_008465b0(e: &mut Engine, this: Ptr, name: u32, device: u32) -> Ptr {
    let t = this.addr();
    e.mem.set_u8(t.wrapping_add(ENTRY_B_LOADED), 0);
    e.mem.set_u8(t.wrapping_add(ENTRY_B_CORRUPT), 0);
    for offset in (8..=0x28).step_by(4) {
        e.mem.set_u32(t.wrapping_add(offset), 0);
    }
    e.mem.set_u32(t.wrapping_add(ENTRY_I_DEVICE_ID), device);
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_3d30,
        crate::crt::mem::memset_wrapper(
            e,
            crate::word_as(t.wrapping_add(0x2c)),
            crate::word_as(0u32),
            8u32
        )
    );
    let length = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_6130,
        crate::crt::string::strlen(e, crate::word_as(name))
    );
    let buffer = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, crate::word_as(length.wrapping_add(1)))
    )
    .addr();
    e.mem.set_u32(t.wrapping_add(ENTRY_P_FILE_NAME), buffer);
    engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_6d30,
        crate::crt::game_wrappers::strcpy_s(
            e,
            crate::word_as(buffer),
            crate::word_as(length.wrapping_add(1)),
            crate::word_as(name)
        )
    );
    this
}

// Typed from 00846690
pub fn fn_00846690(e: &mut Engine, this: Ptr) {
    for offset in [0, 0x18, 0x14, 0x0c, 0x10] {
        let buffer = e.mem.u32(this.addr().wrapping_add(offset));
        engine_core::typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, crate::word_as(buffer))
        );
    }
}

// Typed from 00846710
/// `BGSSaveLoadFileEntry::SaveGame` (Xbox PDB): makes the file (a generated name first, else the
/// entry's, autosave names forced to 0), writes it, then runs the matching follow-up.
pub fn entry_save_game(e: &mut Engine, this: Ptr) -> bool {
    let t = this.addr();
    let name = e.mem.u32(t.wrapping_add(ENTRY_P_FILE_NAME));
    let manager = e.mem.u32(MANAGER);
    let mut generated = engine_core::typed_call!(
        crate::save::FAMILY,
        0x0085_1980,
        crate::save::manager_ops::bgssaveloadmanager_is_save_file_name_generated(
            e,
            crate::word_as(manager),
            crate::word_as(name)
        )
    );
    if !generated {
        let name = e.mem.u32(t.wrapping_add(ENTRY_P_FILE_NAME));
        let manager = e.mem.u32(MANAGER);
        generated = engine_core::typed_call!(
            crate::save::FAMILY,
            0x0085_1a20,
            crate::save::manager::fn_00851a20(e, crate::word_as(manager), crate::word_as(name))
        );
    }
    let device = e.mem.u32(t.wrapping_add(ENTRY_I_DEVICE_ID));
    let name = if generated {
        0
    } else {
        e.mem.u32(t.wrapping_add(ENTRY_P_FILE_NAME))
    };
    let manager = e.mem.u32(MANAGER);
    if !e
        .call(MANAGER_CREATE_FILE, &args![manager, name, device, 0u32])
        .bool()
    {
        return false;
    }
    if generated {
        engine_core::typed_call!(
            crate::save::FAMILY,
            0x0084_67e0,
            crate::save::manager_ops::bgssaveloadmanager_remove_save_game(e, crate::word_as(this))
        );
    } else {
        let manager = e.mem.u32(MANAGER);
        engine_core::typed_call!(
            crate::save::FAMILY,
            0x0085_1620,
            crate::save::manager_ops::fn_00851620(e, crate::word_as(manager), crate::word_as(this))
        );
    }
    true
}

/// Marks a header corrupt when the screenshot has no size or there is no location.
fn mark_bad_header(e: &mut Engine, this: Ptr) {
    let t = this.addr();
    if e.mem.u32(t.wrapping_add(ENTRY_I_SCREENSHOT_WIDTH)) == 0
        && e.mem.u32(t.wrapping_add(ENTRY_I_SCREENSHOT_HEIGHT)) == 0
    {
        e.mem.set_u8(t.wrapping_add(ENTRY_B_CORRUPT), 1);
    }
    if e.mem.u32(t.wrapping_add(ENTRY_P_LOCATION)) == 0 {
        e.mem.set_u8(t.wrapping_add(ENTRY_B_CORRUPT), 1);
    }
}

// Typed from 00846820
/// `BGSSaveLoadFileEntry::GetScreenshot` (Xbox PDB): opens the save, reads its header once, takes
/// the screenshot image when it has a size, and closes the file.
pub fn get_screenshot(e: &mut Engine, this: Ptr) -> u32 {
    let t = this.addr();
    let device = e.mem.u32(t.wrapping_add(ENTRY_I_DEVICE_ID));
    let name = e.mem.u32(t.wrapping_add(ENTRY_P_FILE_NAME));
    let manager = e.mem.u32(MANAGER);
    let file = e
        .call(MANAGER_OPEN_FILE, &args![manager, name, 0u32, 0u32, device])
        .u32();
    if file == 0 {
        return 0;
    }
    if e.mem.u8(t.wrapping_add(ENTRY_B_LOADED)) == 0 {
        engine_core::typed_call!(
            crate::save::FAMILY,
            0x0084_dab0,
            crate::save::header::fn_0084dab0(e, crate::word_as(file), crate::word_as(this))
        );
        mark_bad_header(e, this);
        e.mem.set_u8(t.wrapping_add(ENTRY_B_LOADED), 1);
    }
    let mut result = 0;
    let width = e.mem.u32(t.wrapping_add(ENTRY_I_SCREENSHOT_WIDTH));
    let height = e.mem.u32(t.wrapping_add(ENTRY_I_SCREENSHOT_HEIGHT));
    if width != 0 && height != 0 {
        let offset = e.mem.u32(t.wrapping_add(ENTRY_I_SCREENSHOT_OFFSET));
        result = e
            .call(SCREENSHOT_IMAGE, &args![file, offset, width, height])
            .u32();
    }
    let manager = e.mem.u32(MANAGER);
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0085_0100,
        crate::save::manager_ops::bgssaveloadmanager_close_save_file(
            e,
            crate::word_as(manager),
            crate::word_as(file),
            false
        )
    );
    result
}

// Typed from 00846900
/// `BGSSaveLoadFileEntry::LoadData` (Xbox PDB): opens and reads the save once, marks a bad
/// header, replaces the location name when the file names one, closes the file and marks the
/// entry loaded.
pub fn load_data(e: &mut Engine, this: Ptr) {
    let t = this.addr();
    if e.mem.u8(t.wrapping_add(ENTRY_B_LOADED)) != 0
        || e.mem.u8(t.wrapping_add(ENTRY_B_CORRUPT)) != 0
    {
        return;
    }
    let device = e.mem.u32(t.wrapping_add(ENTRY_I_DEVICE_ID));
    let name = e.mem.u32(t.wrapping_add(ENTRY_P_FILE_NAME));
    let manager = e.mem.u32(MANAGER);
    let file = e
        .call(MANAGER_OPEN_FILE, &args![manager, name, 0u32, 1u32, device])
        .u32();
    if file == 0 {
        e.mem.set_u8(t.wrapping_add(ENTRY_B_CORRUPT), 1);
        return;
    }
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0084_dab0,
        crate::save::header::fn_0084dab0(e, crate::word_as(file), crate::word_as(this))
    );
    mark_bad_header(e, this);
    let name = e.mem.u32(t.wrapping_add(ENTRY_P_FILE_NAME));
    let manager = e.mem.u32(MANAGER);
    if engine_core::typed_call!(
        crate::save::FAMILY,
        0x0085_1aa0,
        crate::save::manager_ops::fn_00851aa0(e, crate::word_as(manager), crate::word_as(name))
    ) {
        let old = e.mem.u32(t.wrapping_add(ENTRY_P_LOCATION));
        engine_core::typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, crate::word_as(old))
        );
        let name = e.mem.u32(t.wrapping_add(ENTRY_P_FILE_NAME));
        let size = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0044_a670,
            crate::forms::debug_string::text_length(e, crate::word_as(name))
        )
        .wrapping_add(1);
        let replacement = engine_core::typed_call!(
            crate::crt::FAMILY,
            0x0040_1000,
            crate::crt::crt_a::operator_new(e, crate::word_as(size))
        )
        .addr();
        e.mem.set_u32(t.wrapping_add(ENTRY_P_LOCATION), replacement);
        let name = e.mem.u32(t.wrapping_add(ENTRY_P_FILE_NAME));
        let location = e.mem.u32(t.wrapping_add(ENTRY_P_LOCATION));
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x0040_6d30,
            crate::crt::game_wrappers::strcpy_s(
                e,
                crate::word_as(location),
                crate::word_as(size),
                crate::word_as(name)
            )
        );
    }
    let manager = e.mem.u32(MANAGER);
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0085_0100,
        crate::save::manager_ops::bgssaveloadmanager_close_save_file(
            e,
            crate::word_as(manager),
            crate::word_as(file),
            false
        )
    );
    e.mem.set_u8(t.wrapping_add(ENTRY_B_LOADED), 1);
}

// Typed from 00846a20
pub fn fn_00846a20(e: &mut Engine, this: Ptr) {
    let t = this.addr();
    if e.mem.u32(t.wrapping_add(ENTRY_FILE_TIME_HIGH)) != 0
        || e.mem.u32(t.wrapping_add(ENTRY_FILE_TIME_LOW)) != 0
    {
        return;
    }
    // PC stack: 264-byte path followed by WIN32_FIND_DATAA (320 bytes).
    e.with_stack(584, |e, temporary| {
        let path = temporary.addr();
        let data = path + 264;
        let name = e.mem.u32(t.wrapping_add(ENTRY_P_FILE_NAME));
        let manager = e.mem.u32(MANAGER);
        engine_core::typed_call!(
            crate::main_unit::FAMILY,
            0x0084_ff90,
            crate::main_unit::misc_018::fn_0084ff90(
                e,
                crate::word_as(manager),
                crate::word_as(name),
                crate::word_as(path),
                0u32
            )
        );
        let handle = e.call(FIND_FIRST, &args![path, data]).u32();
        if handle != u32::MAX {
            let low = e.mem.u32(data + 0x14);
            e.mem.set_u32(t.wrapping_add(ENTRY_FILE_TIME_LOW), low);
            let high = e.mem.u32(data + 0x18);
            e.mem.set_u32(t.wrapping_add(ENTRY_FILE_TIME_HIGH), high);
        }
        e.call(FIND_CLOSE, &args![handle]);
    });
}

// Typed from 00846ad0
/// Forward this entry's filename to the manager's 00851A60 predicate.
pub fn fn_00846ad0(e: &mut Engine, this: Ptr) -> u8 {
    let name = e.mem.u32(this.addr().wrapping_add(ENTRY_P_FILE_NAME));
    let manager = e.mem.u32(MANAGER);
    crate::crt::low_byte(u32::from(engine_core::typed_call!(
        crate::save::FAMILY,
        0x0085_1a60,
        crate::save::manager::fn_00851a60(e, crate::word_as(manager), crate::word_as(name))
    )))
}

// Typed from 00846af0
/// `BGSSaveLoadFileEntry::IsAutosave` (Xbox PDB).
pub fn is_autosave(e: &mut Engine, this: Ptr) -> u8 {
    let name = e.mem.u32(this.addr().wrapping_add(ENTRY_P_FILE_NAME));
    let manager = e.mem.u32(MANAGER);
    crate::crt::low_byte(u32::from(engine_core::typed_call!(
        crate::save::FAMILY,
        0x0085_1a20,
        crate::save::manager::fn_00851a20(e, crate::word_as(manager), crate::word_as(name))
    )))
}

// Typed from 00846b10
/// Forward this entry's filename to the manager's 00851B00 predicate.
pub fn fn_00846b10(e: &mut Engine, this: Ptr) -> u8 {
    let name = e.mem.u32(this.addr().wrapping_add(ENTRY_P_FILE_NAME));
    let manager = e.mem.u32(MANAGER);
    crate::crt::low_byte(u32::from(engine_core::typed_call!(
        crate::save::FAMILY,
        0x0085_1b00,
        crate::save::manager::fn_00851b00(e, crate::word_as(manager), crate::word_as(name))
    )))
}

// Typed from 00846b30
pub fn is_corrupt(e: &mut Engine, this: Ptr) -> u8 {
    let corrupt = e.mem.u8(this.addr().wrapping_add(ENTRY_B_CORRUPT));
    if corrupt != 0 {
        1
    } else {
        engine_core::typed_call!(crate::save::FAMILY, 0x0084_6900, load_data(e, this));
        e.mem.u8(this.addr().wrapping_add(ENTRY_B_CORRUPT))
    }
}
