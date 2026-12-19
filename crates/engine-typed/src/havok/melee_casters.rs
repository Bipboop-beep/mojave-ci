//! Melee casts use two cached objects with separate radius settings.
use super::FAMILY;
use engine_core::x87::x87_quiet_bits;
use engine_core::{args, typed_call, Engine, Ptr};

const FIRST: u32 = 0x011c_c2f8;
const SECOND: u32 = 0x011c_c2fc;

// Typed from 00626da0
pub fn reset_layer(e: &mut Engine, _this: Ptr) {
    typed_call!(
        FAMILY,
        0x00c8_2870,
        super::collision_filter::bhk_collision_filter_set_multi_layer_collision(
            e,
            0x27,
            0x6016_777e,
            0
        )
    );
}

// Typed from 00626dd0
pub fn lookup(e: &mut Engine, kind: u32, create: u8) -> u32 {
    let (slot, setting) = match kind {
        0 => (FIRST, 0x011c_c30cu32),
        1 => (SECOND, 0x011c_c320u32),
        _ => return 0,
    };
    if e.mem.u32(slot) == 0 && create != 0 {
        let block = typed_call!(
            crate::cell_refs::FAMILY,
            0x0055_3300,
            crate::cell_refs::operations::tesobjectcell_query_argument_1(e, 0x3b0)
        );
        let caster = if block == 0 {
            0
        } else {
            let filter = typed_call!(
                crate::scripts::FAMILY,
                0x005d_be10,
                crate::scripts::methods::tesscriptfunctions_initialize_globals_counter(e)
            );
            let value = typed_call!(
                crate::game_update::FAMILY,
                0x0040_3e20,
                crate::game_update::readers::setting_float(e, setting)
            );
            let radius = x87_quiet_bits(e.mem.u32(value));
            e.call(0x0062_68b0, &args![block, radius, filter]).u32()
        };
        e.mem.set_u32(slot, caster);
    }
    e.mem.u32(slot)
}

// Typed from 00626f10
pub fn clear(e: &mut Engine) {
    for slot in [SECOND, FIRST] {
        let caster = e.mem.u32(slot);
        if caster != 0 {
            typed_call!(FAMILY, 0x0062_6fa0, delete(e, Ptr::new(caster), 1));
        }
        e.mem.set_u32(slot, 0);
    }
}

// Typed from 00626fa0
pub fn delete(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.call(0x0062_6930, &args![this]);
    if flags & 1 != 0 {
        typed_call!(
            crate::ai::FAMILY,
            0x0087_e9b0,
            crate::ai::actor_core::free_block(e, this)
        );
    }
    this
}
