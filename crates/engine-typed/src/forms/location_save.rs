//! PackageLocation serialization. The legacy stream holds a numeric ID, while
//! the newer buffer handles form references through the save index.
use super::{actor_forms, operations, record_streams, tesform, FAMILY};
use crate::save;
use engine_core::prelude::*;
use engine_core::typed::leaf;

const STREAM: u32 = 0x011d_e45c;
const RADIUS: u32 = 4;
const VALUE: u32 = 8;
const OBJECT_TYPE: u8 = 5;

pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0067_f990, save_size(u32) -> u16),
        entry!(0x0067_fa00, save_old(u32)),
        entry!(0x0067_faa0, load_old(u32)),
        entry!(0x0067_fb20, after_load(u32)),
        entry!(0x0067_fb60, save_game(u32, u32)),
        entry!(0x0067_fbe0, load_game(u32, u32)),
        entry!(0x0067_fc50, init_load_game(u32, engine_core::abi::Unread)),
    ]
}

// Typed from 0067f990
pub fn save_size(e: &mut Engine, location: u32) -> u16 {
    if e.mem.u8(location) <= OBJECT_TYPE {
        9
    } else {
        5
    }
}

fn write_location_bytes(e: &mut Engine, stream: Ptr, address: u32, bytes: u32) {
    typed_call!(
        FAMILY,
        0x0085_79b0,
        operations::tessaveloadgame_invoke_memcpy(e, stream, Ptr::new(address), bytes)
    );
}

fn read_location_bytes(e: &mut Engine, stream: Ptr, address: u32, bytes: u32) {
    typed_call!(
        FAMILY,
        0x0085_79e0,
        operations::tessaveloadgame_invoke_memcpy_2(e, stream, Ptr::new(address), bytes)
    );
}

// Typed from 0067fa00
pub fn save_old(e: &mut Engine, location: u32) {
    let stream = Ptr::new(e.global::<u32>(STREAM));
    write_location_bytes(e, stream, location, 1);
    write_location_bytes(e, stream, location + RADIUS, 4);
    match e.mem.u8(location) {
        0..=4 => e.with_stack(4, |e, slot| {
            let form = e.mem.u32(location + VALUE);
            if form != 0 {
                let id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, form));
                e.mem.set_u32(slot.addr(), id);
            }
            typed_call!(
                FAMILY,
                0x0085_7a10,
                record_streams::tes_save_load_game_save_numeric_id(e, stream, slot, 4)
            );
        }),
        OBJECT_TYPE => write_location_bytes(e, stream, location + VALUE, 4),
        _ => {}
    }
}

// Typed from 0067faa0
pub fn load_old(e: &mut Engine, location: u32) {
    let stream = Ptr::new(e.global::<u32>(STREAM));
    read_location_bytes(e, stream, location, 1);
    read_location_bytes(e, stream, location + RADIUS, 4);
    match e.mem.u8(location) {
        0..=4 => {
            let id = e.with_stack(4, |e, slot| {
                typed_call!(
                    FAMILY,
                    0x0085_7aa0,
                    actor_forms::tes_save_load_game_load_numeric_id(e, stream, slot, 4)
                );
                e.mem.u32(slot.addr())
            });
            e.mem.set_u32(location + VALUE, id);
        }
        OBJECT_TYPE => read_location_bytes(e, stream, location + VALUE, 4),
        _ => {}
    }
}

fn resolve_location(e: &mut Engine, location: u32, skip_null: bool) {
    if e.mem.u8(location) >= OBJECT_TYPE {
        return;
    }
    let id = e.mem.u32(location + VALUE);
    let form = if skip_null && id == 0 {
        0
    } else {
        typed_call!(FAMILY, 0x0048_39c0, tesform::form_by_id(e, id))
    };
    e.mem.set_u32(location + VALUE, form);
}

// Typed from 0067fb20
pub fn after_load(e: &mut Engine, location: u32) {
    resolve_location(e, location, false);
}

fn save_field(e: &mut Engine, buffer: Ptr, address: u32, size: u32) {
    typed_call!(
        save::FAMILY,
        0x0086_5e50,
        save::savegame_buffer::save_bytes(e, buffer, Ptr::new(address), size, 0)
    );
}
fn load_field(e: &mut Engine, buffer: Ptr, address: u32, size: u32) {
    typed_call!(
        save::FAMILY,
        0x0086_4980,
        save::load_game_buffer::load_raw(e, buffer, Ptr::new(address), size)
    );
}

// Typed from 0067fb60
pub fn save_game(e: &mut Engine, location: u32, buffer: u32) {
    let buffer = Ptr::new(buffer);
    save_field(e, buffer, location, 1);
    save_field(e, buffer, location + RADIUS, 4);
    match e.mem.u8(location) {
        0..=4 => {
            let form = Ptr::new(e.mem.u32(location + VALUE));
            typed_call!(
                save::FAMILY,
                0x0086_5df0,
                save::refs::save_form_id(e, buffer, form, 0)
            );
        }
        OBJECT_TYPE => save_field(e, buffer, location + VALUE, 4),
        _ => {}
    }
}

// Typed from 0067fbe0
pub fn load_game(e: &mut Engine, location: u32, buffer: u32) {
    let buffer = Ptr::new(buffer);
    load_field(e, buffer, location, 1);
    load_field(e, buffer, location + RADIUS, 4);
    match e.mem.u8(location) {
        0..=4 => {
            typed_call!(
                save::FAMILY,
                0x0086_48e0,
                save::load_game_buffer::load_form_id_into(e, buffer, Ptr::new(location + VALUE))
            );
        }
        OBJECT_TYPE => load_field(e, buffer, location + VALUE, 4),
        _ => {}
    }
}

// Typed from 0067fc50
/// The package passes its buffer (RET 4), but resolution only uses the stored ID.
pub fn init_load_game(e: &mut Engine, location: u32, _buffer: engine_core::abi::Unread) {
    resolve_location(e, location, true);
}
