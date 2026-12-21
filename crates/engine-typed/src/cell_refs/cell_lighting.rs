//! Cell land visibility and interior lighting. The packed channels are divided by the
//! executable's double scale before each single-precision store on either thread.
use super::{
    cell_state::{ExteriorData, InteriorData},
    components, records, FAMILY,
};
use crate::{ai, ai_queries, forms, game_update, pathing};
use engine_core::prelude::*;
use engine_core::typed::leaf;
use engine_core::x87::x87_step;

// Typed from 00544590
/// The signed hide byte is extended before the x86 shift count is masked.
pub fn hides_land(e: &mut Engine, cell: u32, bit: u32) -> bool {
    let exterior = typed_call!(
        game_update::FAMILY,
        0x0054_45d0,
        game_update::frame::cell_exterior_data(e, cell)
    );
    exterior != 0
        && (e.get(Ptr::new(exterior), ExteriorData::cLandHideFlags) as i32 as u32
            & 1u32.wrapping_shl(bit))
            != 0
}

/// Fetch the data before testing inheritance. The template is queried once to check
/// for null and again for the actual read, as both calls are observable.
fn lighting<T>(
    e: &mut Engine,
    cell: Ptr,
    mask: u32,
    missing: T,
    local: impl FnOnce(&Engine, Ptr<InteriorData>) -> T,
    inherited: impl FnOnce(&mut Engine, Ptr) -> T,
) -> T {
    let data = typed_call!(
        FAMILY,
        0x0054_4600,
        components::tesobjectcell_query_p_cell_data(e, cell)
    );
    if data.is_null() {
        return missing;
    }
    let inherits = typed_call!(
        FAMILY,
        0x0055_8b80,
        records::get_tes_object_cell_i_lighting_template_inheritance_flags(e, cell, mask)
    );
    let template = |e: &mut Engine| {
        typed_call!(
            FAMILY,
            0x0055_8b40,
            records::get_tes_object_cell_p_lighting_template(e, cell)
        )
    };
    if inherits && template(e) != 0 {
        let address = template(e);
        inherited(e, Ptr::new(address))
    } else {
        local(e, data.cast())
    }
}

fn write_rgb(e: &mut Engine, packed: u32, out: u32) {
    let scale: f64 = e.global(0x0101_e568);
    let [red, green, blue, _] = packed.to_le_bytes();
    for (offset, byte) in [(0, red), (4, green), (8, blue)] {
        e.mem.set_f32(
            out.wrapping_add(offset),
            (x87_step(f64::from(byte)) / scale).single(),
        );
    }
}

// Typed from 00544750
/// Read the cell's ambient using inheritance bit 0x1.
pub fn ambient(e: &mut Engine, cell: u32) -> u32 {
    lighting(
        e,
        Ptr::new(cell),
        0x1,
        0,
        |e, d| e.get(d, InteriorData::iAmbient),
        |e, t| typed_call!(ai::FAMILY, 0x0096_11e0, ai::actor_frame::word_at_18(e, t)),
    )
}

// Typed from 005447b0
/// Store the ambient colour as three normalized components.
pub fn ambient_rgb(e: &mut Engine, cell: u32, out: u32) {
    let packed = typed_call!(FAMILY, 0x0054_4750, ambient(e, cell));
    write_rgb(e, packed, out);
}

// Typed from 00544830
/// Read the cell's directional using inheritance bit 0x2.
pub fn directional(e: &mut Engine, cell: u32) -> u32 {
    lighting(
        e,
        Ptr::new(cell),
        0x2,
        0,
        |e, d| e.get(d, InteriorData::iDirectional),
        |e, t| {
            typed_call!(
                pathing::FAMILY,
                0x0044_1110,
                pathing::location::world_space(e, t.cast())
            )
        },
    )
}

// Typed from 00544890
/// Store the directional colour as three normalized components.
pub fn directional_rgb(e: &mut Engine, cell: u32, out: u32) {
    let packed = typed_call!(FAMILY, 0x0054_4830, directional(e, cell));
    write_rgb(e, packed, out);
}

// Typed from 00544910
/// Read the cell's direction xy using inheritance bit 0x20.
pub fn direction_xy(e: &mut Engine, cell: u32) -> u32 {
    lighting(
        e,
        Ptr::new(cell),
        0x20,
        0,
        |e, d| e.get(d, InteriorData::iDirectionalXY),
        |e, t| {
            typed_call!(
                ai_queries::FAMILY,
                0x0055_b980,
                ai_queries::queries::word_at_2c(e, t.addr())
            )
        },
    )
}

// Typed from 00544970
/// Read the cell's direction z using inheritance bit 0x20.
pub fn direction_z(e: &mut Engine, cell: u32) -> u32 {
    lighting(
        e,
        Ptr::new(cell),
        0x20,
        0,
        |e, d| e.get(d, InteriorData::iDirectionalZ),
        |e, t| typed_call!(leaf::FAMILY, 0x0067_1d10, leaf::word_at_30(e, t)),
    )
}

// Typed from 005449d0
/// Read the cell's fog using inheritance bit 0x4.
pub fn fog(e: &mut Engine, cell: u32) -> u32 {
    lighting(
        e,
        Ptr::new(cell),
        0x4,
        0,
        |e, d| e.get(d, InteriorData::iFog),
        |e, t| typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, t)),
    )
}

// Typed from 00544a30
/// Store the fog colour as three normalized components.
pub fn fog_rgb(e: &mut Engine, cell: u32, out: u32) {
    let packed = typed_call!(FAMILY, 0x0054_49d0, fog(e, cell));
    write_rgb(e, packed, out);
}

// Typed from 00544ab0
/// Read the cell's fog near using inheritance bit 0x8.
pub fn fog_near(e: &mut Engine, cell: u32) -> f32 {
    lighting(
        e,
        Ptr::new(cell),
        0x8,
        0.0,
        |e, d| e.get(d, InteriorData::fFogNear),
        |e, t| {
            engine_core::typed_call!(crate::multibound::FAMILY, 0x0052_6ac0, crate::multibound::bsmultiboundcapsule::fn_00526ac0(e, crate::word_as(t)); registers t).f32()
        },
    )
}

// Typed from 00544b10
/// Read the cell's fog far using inheritance bit 0x10.
pub fn fog_far(e: &mut Engine, cell: u32) -> f32 {
    lighting(
        e,
        Ptr::new(cell),
        0x10,
        0.0,
        |e, d| e.get(d, InteriorData::fFogFar),
        |e, t| e.call(0x0052_6ae0, &args![t]).f32(),
    )
}

// Typed from 00544b70
/// Read the cell's fog power using inheritance bit 0x100.
pub fn fog_power(e: &mut Engine, cell: u32) -> f32 {
    lighting(
        e,
        Ptr::new(cell),
        0x100,
        1.0,
        |e, d| e.get(d, InteriorData::fFogPower),
        |e, t| typed_call!(forms::FAMILY, 0x0059_8040, forms::media::level_float(e, t)),
    )
}

// Typed from 00544bd0
/// Read the cell's clip distance using inheritance bit 0x80.
pub fn clip_distance(e: &mut Engine, cell: u32) -> f32 {
    lighting(
        e,
        Ptr::new(cell),
        0x80,
        0.0,
        |e, d| e.get(d, InteriorData::fClipDist),
        |e, t| {
            typed_call!(
                ai::FAMILY,
                0x009a_9350,
                ai::combat_utilities::sectors::float_at_38(e, t)
            )
        },
    )
}

pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0054_4590, hides_land(u32,u32) -> bool),
        entry!(0x0054_4750, ambient(u32) -> u32),
        entry!(0x0054_47b0, ambient_rgb(u32, u32)),
        entry!(0x0054_4830, directional(u32) -> u32),
        entry!(0x0054_4890, directional_rgb(u32, u32)),
        entry!(0x0054_4910, direction_xy(u32) -> u32),
        entry!(0x0054_4970, direction_z(u32) -> u32),
        entry!(0x0054_49d0, fog(u32) -> u32),
        entry!(0x0054_4a30, fog_rgb(u32, u32)),
        entry!(0x0054_4ab0, fog_near(u32) -> f32),
        entry!(0x0054_4b10, fog_far(u32) -> f32),
        entry!(0x0054_4b70, fog_power(u32) -> f32),
        entry!(0x0054_4bd0, clip_distance(u32) -> f32),
    ]
}
