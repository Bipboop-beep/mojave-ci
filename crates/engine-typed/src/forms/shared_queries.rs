//! String buckets, ammunition selection and destruction stages in Fallout's shared form code.
use super::{component_queries, impact_records, FAMILY};
use crate::{extra_data, scripts};
use engine_core::prelude::*;
use engine_core::typed::leaf;
use engine_core::x87::{fistp_chop, x87_div, x87_load32, x87_mul, x87_store32};

pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0040_ea20, apply_item_extra(u32, u32, u32)),
        entry!(0x0044_9cb0, string_bucket(Ptr, u32) -> u32),
        entry!(0x0047_4920, selected_ammo(Ptr) -> u32),
        entry!(0x0047_7bc0, damage_stage(u32, u32) -> u32),
    ]
}

// Typed from 00449cb0
/// The hash treats each nonzero character as signed, including bytes above 0x7f.
pub fn string_bucket(e: &mut Engine, table: Ptr, mut key: u32) -> u32 {
    let mut hash = 0u32;
    loop {
        let ch = e.mem.i8(key);
        if ch == 0 {
            break;
        }
        hash = hash.wrapping_mul(33).wrapping_add_signed(i32::from(ch));
        key = key.wrapping_add(1);
    }
    let buckets = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, table));
    hash % buckets
}

fn ammo_list(e: &mut Engine, component: Ptr) -> u32 {
    typed_call!(
        FAMILY,
        0x0047_4a40,
        component_queries::query_argument_2(e, component)
    )
}

fn ammo_head(e: &mut Engine, component: Ptr) -> u32 {
    let list = ammo_list(e, component);
    typed_call!(
        scripts::FAMILY,
        0x0050_0940,
        scripts::run::plus_18(e, Ptr::new(list))
    )
}

// Typed from 00474920
/// A direct ammo form wins. An out-of-range list index falls back to its head.
pub fn selected_ammo(e: &mut Engine, component: Ptr) -> u32 {
    if typed_call!(
        FAMILY,
        0x0047_4a00,
        component_queries::query_argument(e, component)
    ) != 0
    {
        return typed_call!(
            FAMILY,
            0x0047_4a00,
            component_queries::query_argument(e, component)
        );
    }
    if ammo_list(e, component) == 0 {
        return 0;
    }
    let list = ammo_list(e, component);
    let index = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, list));
    let first = ammo_head(e, component);
    let count = e.call(0x005a_e380, &args![first]).u32();
    let mut node = ammo_head(e, component);
    if index < count {
        for _ in 0..index {
            node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
        }
    }
    let item = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
    e.mem.u32(item)
}

// Typed from 00477bc0
/// Select the last stage whose threshold still covers the rounded damage percentage.
pub fn damage_stage(e: &mut Engine, reference: u32, damage: u32) -> u32 {
    if reference == 0 || x87_load32(damage) == e.global::<f64>(0x0101_2060) {
        return 0;
    }
    let base = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, reference));
    let component = typed_call!(
        FAMILY,
        0x0047_5400,
        impact_records::bgs_destructible_object_form_get_destruction_form(e, Ptr::new(base))
    );
    if component.is_null() {
        return 0;
    }
    let data = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, component));
    if data == 0 {
        return 0;
    }
    let health = typed_call!(
        FAMILY,
        0x0047_5ab0,
        impact_records::total_actor_health(e, component.cast(), Ptr::new(reference))
    );
    let scaled = x87_mul(x87_load32(damage), e.global::<f64>(0x0101_7a40));
    let ratio = f32::from_bits(x87_store32(x87_div(scaled, f64::from(health))));
    let percent = typed_call!(
        FAMILY,
        0x0047_6b20,
        impact_records::round_health_up(e, ratio)
    );
    let threshold = fistp_chop(f64::from(percent)).to_le_bytes()[0];
    let mut result = 0;
    for index in 0..u32::from(e.mem.u8(data + 4)) {
        let stages = e.mem.u32(data + 8);
        let stage = e.mem.u32(stages.wrapping_add(index * 4));
        if e.mem.u8(stage + 1) < threshold {
            break;
        }
        result = e.mem.u32(stage + 4);
    }
    result
}

fn apply_owner(e: &mut Engine, extra: u32, list: u32, owner: u32) {
    typed_call!(
        extra_data::FAMILY,
        0x0041_9700,
        extra_data::access::set_ownership(e, list, owner)
    );
    let owner = e.mem.u32(extra);
    let kind = super::record_streams::component_form_type_of(e, owner);
    let detail = e.mem.u32(extra + 4);
    match kind {
        8 if detail != u32::MAX => {
            typed_call!(
                extra_data::FAMILY,
                0x0041_98a0,
                extra_data::access::set_rank(e, list, detail as i32)
            );
        }
        0x2a if detail != 0 => {
            typed_call!(
                extra_data::FAMILY,
                0x0041_97d0,
                extra_data::access::set_global(e, list, detail)
            );
        }
        _ => {}
    }
}

// Typed from 0040ea20
/// Apply ContainerItemExtra ownership and the optional condition multiplier.
pub fn apply_item_extra(e: &mut Engine, extra: u32, list: u32, health_form: u32) {
    if list == 0 {
        return;
    }
    let owner = e.mem.u32(extra);
    if owner != 0 {
        apply_owner(e, extra, list, owner);
    }
    if health_form == 0 {
        return;
    }
    let epsilon = f64::from(e.global::<f32>(0x0101_41cc));
    let factor = f64::from(e.mem.f32(extra + 8));
    // The near-equality test is strict. Unordered operands still query health.
    if epsilon >= e.global::<f64>(0x0101_2060) && (factor - 1.0).abs() < epsilon {
        return;
    }
    let health = e.vcall(health_form, 0x10, &args![]).u32();
    if health != 0 {
        let factor = f64::from(e.mem.f32(extra + 8));
        let scaled = crate::native::to_float(f64::from(health) * factor);
        typed_call!(
            extra_data::FAMILY,
            0x0041_9970,
            extra_data::access::set_health(e, list, scaled)
        );
    }
}
