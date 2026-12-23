//! `NiDX9RenderState` subclass methods (`run_00e8f190`, `gamebryo-063`, 21 functions).

use super::d3d_render_state::pack_fog_color;
use crate::nimain::helpers::{assign_ref_counted, ni_new, ni_sized_delete};
use engine_core::ptr::Ptr;
use engine_core::{args, entry, typed_call, AbiFn, Engine};

const NI_DX9_RENDER_STATE_VTABLE: u32 = 0x010f_088c;
const RENDER_STATE_SIZE: u32 = 0x1248;
const CAPS_BYTES: u32 = 0x130;

const STATE_PAIRS_GLOBAL: u32 = 0x011b_fce8;
const DEFAULT_COLOR_GLOBAL: u32 = 0x011f_4998;
const SAMPLER_STATE_SLOTS_GLOBAL: u32 = 0x0126_f92c;
const PAIR_END_SENTINEL: u32 = u32::MAX;
const STATE_PAIR_LIMIT: u32 = 0x100;
const SAMPLER_SLOT_LIMIT: u32 = 5;
const ALPHA_BLEND_TABLE_LEN: u32 = 0x0b;
const INVALID_FVF_SENTINEL: u32 = 2;

const FIELD_FLAGS: u32 = 0x08;
const FIELD_ALPHA_TABLE: u32 = 0x20;
const FIELD_ALPHA_SRC: u32 = 0x38;
const FIELD_ALPHA_DST: u32 = 0x3c;
const FIELD_SRC_BLEND_MASK: u32 = 0x6c;
const FIELD_DST_BLEND_MASK: u32 = 0x70;
const FIELD_FOG_COLOR: u32 = 0x8c;
const FIELD_FOG_PACKED: u32 = 0x98;
const FIELD_MATERIAL_MGR: u32 = 0xf8;
const FIELD_SAMPLER_CACHE: u32 = 0xe20;
const FIELD_SAMPLER_SAVED: u32 = 0xe24;
const FIELD_VERTEX_SHADER: u32 = 0x10e0;
const FIELD_SAVED_VERTEX_SHADER: u32 = 0x10e4;
const FIELD_SHADER_CONSTANTS: u32 = 0x10f0;
const FIELD_DEVICE: u32 = 0x10f8;
const FIELD_RENDERER: u32 = 0x10fc;
const FIELD_USING_DECL: u32 = 0x1100;
const FIELD_FVF: u32 = 0x1104;
const FIELD_SAVED_FVF: u32 = 0x1108;
const FIELD_DECL: u32 = 0x110c;
const FIELD_SAVED_DECL: u32 = 0x1110;
const FIELD_SW_VERTEX_PROC: u32 = 0x1114;
const FIELD_CAPS: u32 = 0x1118;
const FIELD_CAPS_RASTER: u32 = 0x1138;
const FIELD_CAPS_SHADE: u32 = 0x113c;
const FIELD_CAPS_SRC_BLEND: u32 = 0x1144;
const FIELD_CAPS_DST_BLEND: u32 = 0x1148;
const FIELD_CAPS_VERTEX_PROC: u32 = 0x1164;

const SLOT_SET_RENDER_STATE: u32 = 0x68;
const SLOT_SET_VERTEX_SHADER: u32 = 0x8c;
const SLOT_CLEAR_VERTEX_SHADER: u32 = 0x98;
const SLOT_SET_FVF_SELF: u32 = 0x9c;
const SLOT_RESTORE_FVF: u32 = 0xa4;
const SLOT_SET_DECL_SELF: u32 = 0xac;
const SLOT_RESTORE_DECL: u32 = 0xb4;
const SLOT_SET_SAMPLER_STATE_SELF: u32 = 0xcc;
const SLOT_READ_CAPS: u32 = 0x104;
const SLOT_DEVICE_SET_SW_VP: u32 = 0x134;
const SLOT_DEVICE_SET_FVF: u32 = 0x164;
const SLOT_DEVICE_SET_VERTEX_SHADER: u32 = 0x170;

const INIT_RESET_SLOTS: [u32; 4] = [0x58, 0x70, 0xbc, 0xd8];

const DEFAULT_RENDER_STATES: [(u32, u32); 21] = [
    (0x16, 2),
    (8, 3),
    (9, 2),
    (0x1b, 0),
    (0x13, 0),
    (0x14, 0),
    (0xf, 0),
    (0x19, 8),
    (0x18, 0),
    (0x17, 8),
    (0xe, 0),
    (0x1a, 0),
    (0x1d, 0),
    (0x1c, 0),
    (0x23, 0),
    (0x8c, 3),
    (0x30, 0),
    (0x22, 0),
    (0x8f, 1),
    (7, 1),
    (0x8d, 1),
];

// Typed from 00e90d80
pub fn init_shader_state(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.mem.set_u8(base.wrapping_add(FIELD_USING_DECL), 0);
    e.mem.set_u32(base.wrapping_add(FIELD_FVF), 0);
    e.mem.set_u32(base.wrapping_add(FIELD_SAVED_FVF), 1);
    e.mem.set_u32(base.wrapping_add(FIELD_DECL), 0);
    e.mem.set_u32(base.wrapping_add(FIELD_SAVED_DECL), 1);
    typed_call!(
        super::FAMILY,
        0x00e8_7a50,
        super::d3d_render_state::reset_shader_cache(e, this)
    );
}

// Typed from 00e90db0
pub fn save_vertex_format_and_decl(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    let format = e.mem.u32(base.wrapping_add(FIELD_FVF));
    let declaration = e.mem.u32(base.wrapping_add(FIELD_DECL));
    e.mem.set_u32(base.wrapping_add(FIELD_SAVED_FVF), format);
    e.mem
        .set_u32(base.wrapping_add(FIELD_SAVED_DECL), declaration);
}

// Typed from 00e90dd0
pub fn restore_vertex_format_and_decl(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.vcall(base, SLOT_RESTORE_FVF, &args![]);
    e.vcall(base, SLOT_RESTORE_DECL, &args![]);
}

// Typed from 00e90df0
pub fn get_software_vertex_processing(e: &mut Engine, this: Ptr) -> u8 {
    e.mem.u8(this.addr().wrapping_add(FIELD_SW_VERTEX_PROC))
}

// Typed from 00e90e40
pub fn get_vertex_shader(e: &mut Engine, this: Ptr) -> u32 {
    e.mem.u32(this.addr().wrapping_add(FIELD_VERTEX_SHADER))
}

// Typed from 00e90e50
pub fn restore_vertex_shader(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    let kept = e.mem.u32(base.wrapping_add(FIELD_SAVED_VERTEX_SHADER));
    e.vcall(base, SLOT_SET_VERTEX_SHADER, &args![kept, 0u32]);
}

// Typed from 00e90e70
pub fn clear_vertex_shader(e: &mut Engine, this: Ptr, shader: u32) {
    let base = this.addr();
    if e.mem.u32(base.wrapping_add(FIELD_VERTEX_SHADER)) == shader {
        let device = e.mem.u32(base.wrapping_add(FIELD_DEVICE));
        e.mem.set_u32(base.wrapping_add(FIELD_VERTEX_SHADER), 0);
        e.vcall(device, SLOT_DEVICE_SET_VERTEX_SHADER, &args![0u32]);
    }
    if e.mem.u32(base.wrapping_add(FIELD_SAVED_VERTEX_SHADER)) == shader {
        e.mem
            .set_u32(base.wrapping_add(FIELD_SAVED_VERTEX_SHADER), 0);
    }
}

// Typed from 00e90ec0
pub fn set_fvf(e: &mut Engine, this: Ptr, format: u32, keep: u8) {
    let base = this.addr();
    if format == 0 {
        return;
    }
    if e.mem.u8(base.wrapping_add(FIELD_USING_DECL)) == 0
        && e.mem.u32(base.wrapping_add(FIELD_FVF)) == format
    {
        return;
    }
    e.mem.set_u8(base.wrapping_add(FIELD_USING_DECL), 0);
    if keep != 0 {
        let current = e.mem.u32(base.wrapping_add(FIELD_FVF));
        e.mem.set_u32(base.wrapping_add(FIELD_SAVED_FVF), current);
    }
    e.mem.set_u32(base.wrapping_add(FIELD_FVF), format);
    let device = e.mem.u32(base.wrapping_add(FIELD_DEVICE));
    e.vcall(device, SLOT_DEVICE_SET_FVF, &args![format]);
}

// Typed from 00e90f20
pub fn get_fvf(e: &mut Engine, this: Ptr) -> u32 {
    let base = this.addr();
    if e.mem.u8(base.wrapping_add(FIELD_USING_DECL)) != 0 {
        return 0;
    }
    e.mem.u32(base.wrapping_add(FIELD_FVF))
}

// Typed from 00e90f40
pub fn restore_fvf(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    let kept = e.mem.u32(base.wrapping_add(FIELD_SAVED_FVF));
    e.vcall(base, SLOT_SET_FVF_SELF, &args![kept, 0u32]);
}

// Typed from 00e90f60
pub fn clear_fvf(e: &mut Engine, this: Ptr, format: u32) {
    let base = this.addr();
    if format == 0 || e.mem.u8(base.wrapping_add(FIELD_USING_DECL)) != 0 {
        return;
    }
    if e.mem.u32(base.wrapping_add(FIELD_FVF)) == format {
        let device = e.mem.u32(base.wrapping_add(FIELD_DEVICE));
        e.mem
            .set_u32(base.wrapping_add(FIELD_FVF), INVALID_FVF_SENTINEL);
        e.vcall(device, SLOT_DEVICE_SET_FVF, &args![INVALID_FVF_SENTINEL]);
    }
    if e.mem.u32(base.wrapping_add(FIELD_SAVED_FVF)) == format {
        e.mem
            .set_u32(base.wrapping_add(FIELD_SAVED_FVF), INVALID_FVF_SENTINEL);
    }
}

// Typed from 00e91020
pub fn get_vertex_declaration(e: &mut Engine, this: Ptr) -> u32 {
    let base = this.addr();
    if e.mem.u8(base.wrapping_add(FIELD_USING_DECL)) != 0 {
        return e.mem.u32(base.wrapping_add(FIELD_DECL));
    }
    0
}

// Typed from 00e91040
pub fn restore_vertex_declaration(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    let kept = e.mem.u32(base.wrapping_add(FIELD_SAVED_DECL));
    e.vcall(base, SLOT_SET_DECL_SELF, &args![kept, 0u32]);
}

// Typed from 00e91060
pub fn clear_vertex_declaration(e: &mut Engine, this: Ptr, declaration: u32) {
    let base = this.addr();
    if declaration == 0 || e.mem.u8(base.wrapping_add(FIELD_USING_DECL)) == 0 {
        return;
    }
    if e.mem.u32(base.wrapping_add(FIELD_DECL)) == declaration {
        e.mem.set_u32(base.wrapping_add(FIELD_DECL), 0);
    }
    if e.mem.u32(base.wrapping_add(FIELD_SAVED_DECL)) == declaration {
        e.mem.set_u32(base.wrapping_add(FIELD_SAVED_DECL), 0);
    }
}

// Typed from 00e910f0
pub fn get_sampler_state(e: &mut Engine, this: Ptr, sampler: u32, state: u32) -> u32 {
    let slot = u32::from(
        e.mem
            .u16(SAMPLER_STATE_SLOTS_GLOBAL.wrapping_add(state.wrapping_mul(2))),
    );
    if slot >= SAMPLER_SLOT_LIMIT {
        return 0;
    }
    let index = sampler.wrapping_mul(SAMPLER_SLOT_LIMIT).wrapping_add(slot);
    e.mem.u32(
        this.addr()
            .wrapping_add(FIELD_SAMPLER_CACHE)
            .wrapping_add(index.wrapping_mul(8)),
    )
}

// Typed from 00e91120
pub fn restore_sampler_state(e: &mut Engine, this: Ptr, sampler: u32, state: u32) {
    let slot = u32::from(
        e.mem
            .u16(SAMPLER_STATE_SLOTS_GLOBAL.wrapping_add(state.wrapping_mul(2))),
    );
    if slot >= SAMPLER_SLOT_LIMIT {
        return;
    }
    let base = this.addr();
    let index = sampler.wrapping_mul(SAMPLER_SLOT_LIMIT).wrapping_add(slot);
    let value = e.mem.u32(
        base.wrapping_add(FIELD_SAMPLER_SAVED)
            .wrapping_add(index.wrapping_mul(8)),
    );
    e.vcall(
        base,
        SLOT_SET_SAMPLER_STATE_SELF,
        &args![sampler, state, value, 0u32],
    );
}

// Typed from 00e91160
pub fn deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.mem.set_u32(this.addr(), NI_DX9_RENDER_STATE_VTABLE);
    typed_call!(
        super::FAMILY,
        0x00e8_8b00,
        super::d3d_render_state::destruct(e, this)
    );
    if flags & 1 != 0 {
        ni_sized_delete(e, this.addr(), RENDER_STATE_SIZE);
    }
    this
}

// Typed from 00e91190
pub fn set_software_vertex_processing(e: &mut Engine, this: Ptr, value: u8) {
    let base = this.addr();
    if value == e.mem.u8(base.wrapping_add(FIELD_SW_VERTEX_PROC)) {
        return;
    }
    let renderer = e.mem.u32(base.wrapping_add(FIELD_RENDERER));
    if e.mem.u8(renderer.wrapping_add(0x5d5)) == 0 {
        return;
    }
    let device = e.mem.u32(base.wrapping_add(FIELD_DEVICE));
    e.mem.set_u8(base.wrapping_add(FIELD_SW_VERTEX_PROC), value);
    e.vcall(device, SLOT_DEVICE_SET_SW_VP, &args![u32::from(value)]);
    let shader = e.mem.u32(base.wrapping_add(FIELD_VERTEX_SHADER));
    e.vcall(base, SLOT_CLEAR_VERTEX_SHADER, &args![shader]);
}

// Typed from 00e911e0
pub fn init_render_states(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    if e.mem.u32(base.wrapping_add(FIELD_CAPS_RASTER)) & 0x4000 == 0 {
        let pair = |index: u32| STATE_PAIRS_GLOBAL.wrapping_add(index.wrapping_mul(8));
        let mut written = 0u32;
        let mut dropped = 0u32;
        if e.mem.u32(STATE_PAIRS_GLOBAL) != PAIR_END_SENTINEL {
            let mut write = STATE_PAIRS_GLOBAL;
            let mut test = STATE_PAIRS_GLOBAL;
            loop {
                let read = pair(dropped.wrapping_add(written));
                let state = e.mem.u32(read);
                if state == 0xbe || state == 0xbf || state == 0xc0 {
                    dropped = dropped.wrapping_add(1);
                } else {
                    e.mem.set_u32(write, state);
                    let value = e.mem.u32(read.wrapping_add(4));
                    e.mem.set_u32(write.wrapping_add(4), value);
                    if e.mem.u32(read) == PAIR_END_SENTINEL {
                        dropped = dropped.wrapping_sub(1);
                    }
                    written = written.wrapping_add(1);
                    write = write.wrapping_add(8);
                    test = write;
                }
                if e.mem.u32(test) == PAIR_END_SENTINEL {
                    break;
                }
            }
        }
    }
    for slot in INIT_RESET_SLOTS {
        e.vcall(base, slot, &args![]);
    }
    typed_call!(
        super::FAMILY,
        0x00e9_4130,
        super::d3d_vb_blocks::material_manager_set_default(
            e,
            Ptr::new(base.wrapping_add(FIELD_MATERIAL_MGR)),
        )
    );
    for (state, value) in DEFAULT_RENDER_STATES {
        let value = match state {
            0x13 => e.mem.u32(base.wrapping_add(FIELD_ALPHA_SRC)),
            0x14 => e.mem.u32(base.wrapping_add(FIELD_ALPHA_DST)),
            0x23 if e.mem.u8(base.wrapping_add(FIELD_FLAGS)) & 1 != 0 => 3,
            _ => value,
        };
        e.vcall(
            base,
            SLOT_SET_RENDER_STATE,
            &args![state, value, 0u32, 0u32],
        );
    }
    for word in 0..3u32 {
        let value = e.mem.u32(DEFAULT_COLOR_GLOBAL + 4 * word);
        e.mem
            .set_u32(base.wrapping_add(FIELD_FOG_COLOR + 4 * word), value);
    }
    let packed = pack_fog_color(
        e,
        e.mem.u32(base.wrapping_add(FIELD_FOG_COLOR)),
        e.mem.u32(base.wrapping_add(FIELD_FOG_COLOR + 4)),
        e.mem.u32(base.wrapping_add(FIELD_FOG_COLOR + 8)),
    );
    e.mem.set_u32(base.wrapping_add(FIELD_FOG_PACKED), packed);
}

// Typed from 00e914e0
pub fn read_caps(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    let caps = e.mem.u32(base.wrapping_add(FIELD_CAPS_SHADE));
    let flags = e.mem.u32(base.wrapping_add(FIELD_FLAGS));
    let flags = if caps & 0x100 != 0 && caps & 0x10_0000 != 0 {
        flags | 1
    } else {
        flags & !1
    };
    e.mem.set_u32(base.wrapping_add(FIELD_FLAGS), flags);
    let second_mask = e.mem.u32(base.wrapping_add(FIELD_CAPS_DST_BLEND));
    let first_mask = e.mem.u32(base.wrapping_add(FIELD_CAPS_SRC_BLEND));
    e.mem.set_u32(base.wrapping_add(FIELD_DST_BLEND_MASK), 0);
    e.mem.set_u32(base.wrapping_add(FIELD_SRC_BLEND_MASK), 0);
    let mut bit = 1u32;
    for index in 0..ALPHA_BLEND_TABLE_LEN {
        let word = e.mem.u32(base.wrapping_add(FIELD_ALPHA_TABLE + 4 * index));
        if word & first_mask != 0 {
            let value = e.mem.u32(base.wrapping_add(FIELD_SRC_BLEND_MASK)) | bit;
            e.mem
                .set_u32(base.wrapping_add(FIELD_SRC_BLEND_MASK), value);
        }
        if word & second_mask != 0 {
            let value = e.mem.u32(base.wrapping_add(FIELD_DST_BLEND_MASK)) | bit;
            e.mem
                .set_u32(base.wrapping_add(FIELD_DST_BLEND_MASK), value);
        }
        bit = bit.rotate_left(1);
    }
    let flags = e.mem.u32(base.wrapping_add(FIELD_FLAGS));
    let flags = if e.mem.u8(base.wrapping_add(FIELD_CAPS_VERTEX_PROC)) & 0x10 != 0 {
        flags | 4
    } else {
        flags & !4
    };
    e.mem.set_u32(base.wrapping_add(FIELD_FLAGS), flags);
    let renderer = e.mem.u32(base.wrapping_add(FIELD_RENDERER));
    let fixed =
        e.mem.u8(renderer.wrapping_add(0x5d4)) != 0 && e.mem.u8(renderer.wrapping_add(0x5d5)) == 0;
    e.mem
        .set_u8(base.wrapping_add(FIELD_SW_VERTEX_PROC), u8::from(fixed));
}

// Typed from 00e91590
pub fn create(e: &mut Engine, renderer: u32, caps: u32, flag: u8) -> u32 {
    let block = ni_new(e, RENDER_STATE_SIZE);
    let state = if block != 0 {
        typed_call!(
            super::FAMILY,
            0x00e8_81a0,
            super::d3d_render_state::construct(e, Ptr::new(block), renderer)
        );
        e.mem.set_u32(block, NI_DX9_RENDER_STATE_VTABLE);
        e.mem.set_u8(block.wrapping_add(FIELD_SW_VERTEX_PROC), 0);
        typed_call!(
            crate::crt::FAMILY,
            0x00ec_44d0,
            crate::crt::mem::memcpy(e, block.wrapping_add(FIELD_CAPS), caps, CAPS_BYTES)
        );
        block
    } else {
        0
    };
    e.vcall(state, SLOT_READ_CAPS, &args![]);
    for pair in 0..STATE_PAIR_LIMIT {
        let at = STATE_PAIRS_GLOBAL + 8 * pair;
        let id = e.mem.u32(at);
        if id == PAIR_END_SENTINEL {
            break;
        }
        if id == 7 {
            e.mem.set_u32(at + 4, u32::from(flag != 0));
        }
    }
    if flag != 0 {
        let flags = e.mem.u32(state.wrapping_add(FIELD_FLAGS)) | 2;
        e.mem.set_u32(state.wrapping_add(FIELD_FLAGS), flags);
    }
    let made = typed_call!(
        super::FAMILY,
        0x00e9_78a0,
        super::d3d_renderer_helpers::constant_desc_create(e, renderer, caps)
    );
    assign_ref_counted(e, state.wrapping_add(FIELD_SHADER_CONSTANTS), made);
    state
}

pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00e9_0d80, init_shader_state(Ptr)),
        entry!(0x00e9_0db0, save_vertex_format_and_decl(Ptr)),
        entry!(0x00e9_0dd0, restore_vertex_format_and_decl(Ptr)),
        entry!(0x00e9_0df0, get_software_vertex_processing(Ptr) -> u8),
        entry!(0x00e9_0e40, get_vertex_shader(Ptr) -> u32),
        entry!(0x00e9_0e50, restore_vertex_shader(Ptr)),
        entry!(0x00e9_0e70, clear_vertex_shader(Ptr, u32)),
        entry!(0x00e9_0ec0, set_fvf(Ptr, u32, u8)),
        entry!(0x00e9_0f20, get_fvf(Ptr) -> u32),
        entry!(0x00e9_0f40, restore_fvf(Ptr)),
        entry!(0x00e9_0f60, clear_fvf(Ptr, u32)),
        entry!(0x00e9_1020, get_vertex_declaration(Ptr) -> u32),
        entry!(0x00e9_1040, restore_vertex_declaration(Ptr)),
        entry!(0x00e9_1060, clear_vertex_declaration(Ptr, u32)),
        entry!(0x00e9_10f0, get_sampler_state(Ptr, u32, u32) -> u32),
        entry!(0x00e9_1120, restore_sampler_state(Ptr, u32, u32)),
        entry!(0x00e9_1160, deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00e9_1190, set_software_vertex_processing(Ptr, u8)),
        entry!(0x00e9_11e0, init_render_states(Ptr)),
        entry!(0x00e9_14e0, read_caps(Ptr)),
        entry!(0x00e9_1590, create(u32, u32, u8) -> u32),
    ]
}
