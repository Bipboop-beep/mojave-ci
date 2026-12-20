//! BSShader: pass reset.
use super::FAMILY;
use engine_core::prelude::*;

const OBJECTS_011FDD88: u32 = 0x011f_dd88;

const OBJECTS_011FDD88_BYTES: u32 = 0x270;

const OBJECTS_011FDA48: u32 = 0x011f_da48;

const OBJECTS_011FDA48_BYTES: u32 = 0x340;

// Typed from 00b71b90
pub fn reset(e: &mut Engine, this: Ptr) {
    if e.mem.u32(this.addr() + 0x28) != 0 {
        let mut offset = 0u32;
        while offset < OBJECTS_011FDD88_BYTES {
            let object = e.mem.u32(OBJECTS_011FDD88 + offset);
            if object != 0 {
                e.vcall(object, 0xa0, &args![]);
            }
            offset += 4;
        }
    }
    let mut offset = 0u32;
    while offset < OBJECTS_011FDA48_BYTES {
        let object = e.mem.u32(OBJECTS_011FDA48 + offset);
        if object != 0 {
            e.vcall(object, 0x88, &args![]);
        }
        offset += 4;
    }
    typed_call!(
        FAMILY,
        0x00e8_14b0,
        crate::shader::d3d_render_state_group::d3d_shader_recreate_renderer_data(
            e,
            crate::word_as(this)
        )
    );
}
