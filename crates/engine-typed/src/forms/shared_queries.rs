//! String buckets, ammunition selection and destruction stages in Fallout's shared form code.
use super::{component_queries, impact_records, FAMILY};
use crate::{extra_data, scripts};
use engine_core::prelude::*;
use engine_core::typed::leaf;
use engine_core::x87::{fistp_chop, x87_div, x87_load32, x87_mul, x87_store32};

pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0058_05c0, apply_source(Ptr, u32, u32, u32, u32, u32) -> bool),
        entry!(0x0058_b510, camera_path(Ptr, u32, u32) -> u32),
        entry!(0x0059_0120, load_changed_forms(Ptr, u32)),
        entry!(0x0059_4d60, accepts_form(Ptr, u32) -> bool),
        entry!(0x0043_8af0, clear_buckets(Ptr)),
        entry!(0x0047_bb50, repair_compatible(u32, u32) -> bool),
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

fn repair_perk(e: &mut Engine) -> bool {
    e.with_stack(4,|e,slot|{
 e.mem.set_f32(slot.addr(),0.0);
 let player=e.global::<u32>(0x011d_ea3c);
 typed_call!(FAMILY,0x005e_58f0,super::bgs_entry_point::handle_entry_point_words(e,&args![0x30u32,player,slot]); words 0x30u32,player,slot);
 x87_load32(e.mem.u32(slot.addr()))>e.global::<f64>(0x0101_2060)
 })
}

fn armor_class(e: &mut Engine, form: u32) -> u8 {
    typed_call!(
        FAMILY,
        0x0051_4410,
        super::file_records::query_in_order(e, Ptr::new(form))
    )
}

fn armor_matches(e: &mut Engine, form: u32, other: u32) -> bool {
    if !typed_call!(
        FAMILY,
        0x0048_0d90,
        super::fields::tes_biped_model_form_get_playable(e, Ptr::new(form.wrapping_add(0x70)))
    ) || armor_class(e, form) != armor_class(e, other)
    {
        return false;
    }
    let mine = typed_call!(
        leaf::FAMILY,
        0x0072_6070,
        leaf::word_at_4(e, form.wrapping_add(0x154))
    );
    let theirs = typed_call!(
        leaf::FAMILY,
        0x0072_6070,
        leaf::word_at_4(e, other.wrapping_add(0x154))
    );
    mine == theirs
}

fn weapon_matches(e: &mut Engine, form: u32, other: u32) -> bool {
    if !typed_call!(
        FAMILY,
        0x0047_bcf0,
        super::fields::test_bit_7_at_100(e, Ptr::new(form))
    ) {
        return false;
    }
    let category = |e: &mut Engine, item: u32| {
        typed_call!(
            crate::ai::FAMILY,
            0x008d_85e0,
            crate::ai::actor_steps::word_15c(e, Ptr::new(item))
        )
    };
    let weapon = |e: &mut Engine, item: u32| {
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0044_6390,
            crate::cell_refs::methods::modelloader_get_current_weapon(e, Ptr::new(item))
        )
    };
    category(e, form) == category(e, other) && weapon(e, form) == weapon(e, other)
}

// Typed from 0047bb50
/// Accept identical forms and explicit repair-list entries before checking Jury Rigging.
pub fn repair_compatible(e: &mut Engine, form: u32, other: u32) -> bool {
    if form == 0 || other == 0 {
        return false;
    }
    if form == other {
        return true;
    }
    let repair =
        typed_call!(FAMILY,0x0047_bac0,super::inventory_updates::query_form_type(e,other); inline);
    if repair == 0 {
        return false;
    }
    if typed_call!(FAMILY,0x0047_ba80,super::file_records::test_form_list(e,Ptr::new(repair),form); inline)
    {
        return true;
    }
    if !repair_perk(e) {
        return false;
    }
    let kind = super::record_streams::component_form_type_of(e, other);
    let answer = if e.hook_users(engine_core::extend::Hook::CheckUniqueItem) != 0 {
        e.site(0x0047_bbec, &[form, kind])
    } else {
        None
    };
    let candidate =
        answer.unwrap_or_else(|| super::record_streams::component_form_type_of(e, form));
    if candidate != kind || e.vcall(form, 0x94, &args![]).bool() {
        return false;
    }
    match super::record_streams::component_form_type_of(e, other) {
        0x18 => armor_matches(e, form, other),
        0x28 => weapon_matches(e, form, other),
        _ => false,
    }
}

// Typed from 00438af0
/// Unlink before invoking the map's cleanup and release slots. Either callback
/// may replace the bucket array, so reacquire it before reading the next head.
pub fn clear_buckets(e: &mut Engine, table: Ptr) {
    let base = table.addr();
    let mut index = 0;
    while index < e.mem.u32(base + 4) {
        loop {
            let buckets = e.mem.u32(base + 8);
            let head = buckets.wrapping_add(index.wrapping_mul(4));
            let entry = e.mem.u32(head);
            if entry == 0 {
                break;
            }
            e.mem.set_u32(head, e.mem.u32(entry));
            e.vcall(base, 0x10, &args![entry]);
            e.vcall(base, 0x18, &args![entry]);
        }
        index += 1;
    }
    e.mem.set_u32(base + 12, 0);
}

// Typed from 005805c0
/// Apply the actor's entry-point multiplier to the source component.
pub fn apply_source(
    e: &mut Engine,
    this: Ptr,
    _first: u32,
    actor: u32,
    _third: u32,
    _fourth: u32,
    _fifth: u32,
) -> bool {
    let slot = this.addr() + 0x178;
    if e.mem.u32(slot) == 0 || actor == 0 {
        return false;
    }
    let target = e.vcall(actor, 0x198, &args![]).u32();
    if target == 0 {
        return false;
    }
    e.with_stack(4, |e, multiplier| {
        e.mem.set_f32(multiplier.addr(), 1.0);
        if e.vcall(actor, 0x100, &args![]).bool() {
            typed_call!(FAMILY, 0x005e_58f0,
                super::bgs_entry_point::handle_entry_point_words(e, &args![0x1au32, actor, multiplier]);
                words 0x1au32, actor, multiplier);
        }
        let source = e.mem.u32(slot);
        let part = if source == 0 { 0 } else { source + 0x18 };
        let value = engine_core::x87::x87_quiet_bits(e.mem.u32(multiplier.addr()));
        e.vcall(target, 0x0c, &args![part, 0u32, 0u32, value, 1u32]);
    });
    true
}

// Typed from 0058b510
/// Descend in array order. An eligible parent is a fallback if no child qualifies.
pub fn camera_path(e: &mut Engine, path: Ptr, first: u32, second: u32) -> u32 {
    if typed_call!(leaf::FAMILY, 0x0044_0d80, leaf::form_flag_20(e, path)) {
        return 0;
    }
    let conditions = typed_call!(scripts::FAMILY, 0x0050_0940, scripts::run::plus_18(e, path));
    if !typed_call!(
        scripts::FAMILY,
        0x0068_0c30,
        scripts::condition::condition_is_true(e, Ptr::new(conditions), first, second)
    ) {
        return 0;
    }
    let eligible = typed_call!(
        FAMILY,
        0x0058_b470,
        super::fields::test_bit_7_at_28(e, path)
    ) || {
        let shots = typed_call!(
            crate::scene::FAMILY,
            0x0089_1170,
            crate::scene::frame::member_at_20(e, path)
        );
        !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, shots))
    };
    let count = typed_call!(FAMILY, 0x0058_b600, super::methods::get_form_array(e, path));
    for index in 0..count {
        let child = typed_call!(
            FAMILY,
            0x0058_b630,
            super::methods::ni_form_array_get_form_at(e, path, index)
        );
        if !child.is_null() {
            let found = typed_call!(FAMILY, 0x0058_b510, camera_path(e, child, first, second));
            if found != 0 {
                return found;
            }
        }
    }
    if eligible {
        path.addr()
    } else {
        0
    }
}

// Typed from 00590120
/// Restore the changed portion of a form list, retaining the original ID order.
pub fn load_changed_forms(e: &mut Engine, list: Ptr, buffer: u32) {
    typed_call!(
        FAMILY,
        0x0048_4da0,
        super::tesform::read_flags(e, list.addr(), buffer)
    );
    e.with_stack(0x10, |e, frame| {
        let flags = typed_call!(extra_data::FAMILY, 0x0042_8110,
            extra_data::classes::save_kind_to(e, buffer, frame.addr()));
        if !typed_call!(extra_data::FAMILY, 0x0042_80f0,
            extra_data::classes::has_any(e, flags, 0x8000_0000u32)) {
            return;
        }
        if e.mem.u32(list.addr() + 0x20) != 0 {
            typed_call!(FAMILY, 0x0058_ffd0, super::actor_forms::update_form_list(e, list); inline);
        }
        let count = frame.addr() + 12;
        e.mem.set_u32(count, 0);
        typed_call!(crate::save::FAMILY, 0x0086_4980,
            crate::save::load_game_buffer::load_raw(e, Ptr::new(buffer), Ptr::new(count), 4u32));
        let mut index = 0;
        while index < e.mem.u32(count) {
            let id = typed_call!(crate::save::FAMILY, 0x0086_48a0,
                crate::save::load_game_buffer::load_form_id(e, Ptr::new(buffer)));
            let form = typed_call!(FAMILY, 0x0048_39c0, super::tesform::form_by_id(e, id));
            typed_call!(FAMILY, 0x0059_0010, super::actor_forms::update_form_list_2(e, list, form); inline);
            index += 1;
        }
    });
}

// Typed from 00594d60
/// Script command 0x198 accepts a form in its second parameter for these modes.
pub fn accepts_form(e: &mut Engine, data: Ptr, index: u32) -> bool {
    index == 1 && matches!(e.mem.u32(data.addr() + 4), 0..=3 | 9 | 10)
}
