//! Combat cover procedures store positions and timers by value. References
//! are encoded relative to the controller's current and previous cover.
use super::{combat_procedures, fields, FAMILY};
use crate::{cell_refs, dispatch, save};
use engine_core::{entry, typed_call, AbiFn, Engine, Ptr};

fn cover_location(e: &mut Engine, p: Ptr, current: bool) -> u32 {
    let controller = Ptr::new(e.mem.u32(p.byte_add(4).addr()));
    let state = typed_call!(
        cell_refs::FAMILY,
        0x0058_6150,
        cell_refs::records::get_tes_world_space_p_music_type(e, controller)
    );
    if current {
        typed_call!(
            FAMILY,
            0x0097_fb60,
            fields::combatcontroller_read_u32_at_e8(e, state)
        )
    } else {
        typed_call!(
            FAMILY,
            0x0097_b050,
            fields::combatactions_read_u32_at_e4(e, state)
        )
    }
}

fn read_field(e: &mut Engine, buffer: Ptr, address: Ptr, bytes: u32) {
    typed_call!(
        save::FAMILY,
        0x0086_4980,
        save::load_game_buffer::load_raw(e, buffer, address, bytes)
    );
}
fn write_field(e: &mut Engine, buffer: Ptr, address: Ptr, bytes: u32) {
    typed_call!(
        save::FAMILY,
        0x0086_5e50,
        save::savegame_buffer::save_bytes(e, buffer, address, bytes, 0u32)
    );
}
fn read_timer(e: &mut Engine, buffer: Ptr, timer: Ptr) {
    typed_call!(
        FAMILY,
        0x009a_5f20,
        combat_procedures::combat_timer_load_game(e, timer, buffer)
    );
}
fn read_base(e: &mut Engine, p: Ptr, buffer: Ptr) {
    typed_call!(
        dispatch::FAMILY,
        0x0099_6ef0,
        dispatch::forward::combat_procedure_load_game(e, p, buffer)
    );
}

// Typed from 009d38f0
pub fn load_cover(e: &mut Engine, p: Ptr, buffer: Ptr) {
    read_base(e, p, buffer);
    e.with_stack(4, |e, tag| {
        e.mem.set_u8(tag.addr(), 0);
        read_field(e, buffer, p.byte_add(16), 4);
        read_field(e, buffer, tag, 1);
        let controller = Ptr::new(e.mem.u32(p.byte_add(4).addr()));
        let state = typed_call!(
            cell_refs::FAMILY,
            0x0058_6150,
            cell_refs::records::get_tes_world_space_p_music_type(e, controller)
        );
        let location = if e.mem.u8(tag.addr()) != 0 {
            typed_call!(
                FAMILY,
                0x0097_fb60,
                fields::combatcontroller_read_u32_at_e8(e, state)
            )
        } else {
            typed_call!(
                FAMILY,
                0x0097_b050,
                fields::combatactions_read_u32_at_e4(e, state)
            )
        };
        e.mem.set_u32(p.byte_add(20).addr(), location);
    });
    for offset in [0x18, 0x24, 0x30] {
        read_field(e, buffer, p.byte_add(offset), 12);
    }
    for offset in [0x3c, 0x44, 0x4c, 0x54, 0x5c, 0x64] {
        read_timer(e, buffer, p.byte_add(offset));
    }
}

const HIDE_FIELDS: [(u32, u32); 4] = [(0x20, 12), (0x2c, 12), (0x3c, 1), (0x3d, 1)];

// Typed from 009d6820
pub fn save_hiding(e: &mut Engine, p: Ptr, buffer: Ptr) {
    typed_call!(
        dispatch::FAMILY,
        0x0099_6ed0,
        dispatch::forward::combat_procedure_save_game(e, p, buffer)
    );
    for offset in [16, 20] {
        write_field(e, buffer, p.byte_add(offset), 4);
    }
    typed_call!(
        FAMILY,
        0x009a_5eb0,
        combat_procedures::combat_timer_save_game(e, p.byte_add(24), buffer)
    );
    for (off, size) in HIDE_FIELDS {
        write_field(e, buffer, p.byte_add(off), size);
    }
    e.with_stack(4, |e, tag| {
        let slot = p.byte_add(0x38).addr();
        let kind = if e.mem.u32(slot) == 0 {
            0
        } else {
            let current = cover_location(e, p, true);
            1 + u8::from(e.mem.u32(slot) == current)
        };
        e.mem.set_u8(tag.addr(), kind);
        write_field(e, buffer, tag, 1);
    });
}

// Typed from 009d6900
pub fn load_hiding(e: &mut Engine, p: Ptr, buffer: Ptr) {
    read_base(e, p, buffer);
    for offset in [16, 20] {
        read_field(e, buffer, p.byte_add(offset), 4);
    }
    read_timer(e, buffer, p.byte_add(24));
    for (off, size) in HIDE_FIELDS {
        read_field(e, buffer, p.byte_add(off), size);
    }
    e.with_stack(4, |e, tag| {
        e.mem.set_u8(tag.addr(), 0);
        read_field(e, buffer, tag, 1);
        let kind = e.mem.u8(tag.addr());
        if matches!(kind, 1 | 2) {
            let location = cover_location(e, p, kind == 2);
            e.mem.set_u32(p.byte_add(0x38).addr(), location);
        }
    });
}
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x009d_38f0, load_cover(Ptr, Ptr)),
        entry!(0x009d_6820, save_hiding(Ptr, Ptr)),
        entry!(0x009d_6900, load_hiding(Ptr, Ptr)),
    ]
}
