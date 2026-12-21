//! String buckets, ammunition selection and destruction stages in Fallout's shared form code.
use super::{component_queries, impact_records, FAMILY};
use crate::{extra_data, scripts};
use engine_core::prelude::*;
use engine_core::typed::leaf;
use engine_core::x87::x87_step;
use engine_core::x87::{fistp_chop, x87_div, x87_load32, x87_mul, x87_store32};

pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0067_0430, copy_actor_value_info(Ptr, Ptr)),
        entry!(0x0061_51f0, race_body_texture(Ptr, i32, i32) -> u32),
        entry!(0x0061_5330, set_race_text(Ptr, u32) -> bool),
        entry!(0x005f_cb70,load_faction(Ptr,Ptr)->bool),
        entry!(0x005f_7050, load_sound_paths(Ptr)),
        entry!(0x005f_c220, load_eyes(Ptr,Ptr)->bool),
        entry!(0x005f_c420, eyes_differ(Ptr,u32)->bool),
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
    let count = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::ai::FAMILY,
        0x005a_e380,
        crate::ai::vats::vats_get_count(e, crate::word_as(first))
    ))
    .u32();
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
    if epsilon >= e.global::<f64>(0x0101_2060) && ((x87_step(factor) - 1.0).value()).abs() < epsilon
    {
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

// Typed from 005fc420
pub fn eyes_differ(e: &mut Engine, this: Ptr, form: u32) -> bool {
    let other = super::components::component_checked_cast(e, form, 0x0118_3028, 0x0118_6388);
    if other == 0
        || typed_call!(
            FAMILY,
            0x0048_5270,
            super::tesform::compare_all_components(e, this.addr(), other)
        ) != 0
    {
        return true;
    }
    let other = Ptr::new(other);
    typed_call!(
        FAMILY,
        0x005f_c4d0,
        super::methods::tes_eyes_get_offset(e, other)
    ) != typed_call!(
        FAMILY,
        0x005f_c4d0,
        super::methods::tes_eyes_get_offset(e, this)
    ) || typed_call!(
        FAMILY,
        0x005f_c530,
        super::methods::tes_eyes_get_offset_2(e, other)
    ) != typed_call!(
        FAMILY,
        0x005f_c530,
        super::methods::tes_eyes_get_offset_2(e, this)
    ) || typed_call!(
        FAMILY,
        0x005f_c590,
        super::methods::tes_eyes_get_offset_3(e, other)
    ) != typed_call!(
        FAMILY,
        0x005f_c590,
        super::methods::tes_eyes_get_offset_3(e, this)
    )
}

fn read_saved_bytes(e: &mut Engine, out: Ptr, size: u32) {
    let buffer = e.global::<u32>(0x011d_e45c);
    typed_call!(
        FAMILY,
        0x0085_79e0,
        super::operations::tessaveloadgame_invoke_memcpy_2(e, Ptr::new(buffer), out, size)
    );
}

// Typed from 005f7050
/// Restore the fixed payload and the two optional, byte-counted sound paths.
pub fn load_sound_paths(e: &mut Engine, this: Ptr) {
    read_saved_bytes(e, this.byte_add(0x44), 0x1c);
    e.with_stack(4, |e, length| {
        for offset in [0x18, 0x2c] {
            read_saved_bytes(e, length, 1);
            let count = e.mem.u8(length.addr());
            if count == 0 {
                continue;
            }
            e.with_stack(0x104, |e, text| {
                typed_call!(
                    crate::crt::FAMILY,
                    0x0040_3d30,
                    crate::crt::mem::memset_wrapper(e, text, 0i32, 0x104u32)
                );
                read_saved_bytes(e, text, u32::from(count));
                typed_call!(
                    FAMILY,
                    0x0048_9100,
                    super::lifecycle::tessoundfile_set_sound_file(e, this.byte_add(offset), text)
                );
            });
        }
    });
}

// Typed from 005fc220
pub fn load_eyes(e: &mut Engine, this: Ptr, file: Ptr) -> bool {
    use super::{operations, plugin_loading};
    if typed_call!(
        FAMILY,
        0x0047_2660,
        operations::tes_file_get_tes_form(e, file)
    ) != 0xb
    {
        return false;
    }
    typed_call!(
        FAMILY,
        0x0048_5110,
        super::tesform::load_form(e, this.addr(), file.addr())
    );
    let component = |offset| {
        if this.is_null() {
            0
        } else {
            this.addr() + offset
        }
    };
    loop {
        let kind = typed_call!(
            FAMILY,
            0x0047_26b0,
            operations::tes_file_get_tes_chunk(e, file)
        );
        if kind == 0 {
            break;
        }
        match &kind.to_le_bytes() {
            b"EDID" => {
                let size = typed_call!(
                    FAMILY,
                    0x0040_1660,
                    super::records::get_tes_file_m_actual_chunk_size(e, file)
                );
                e.with_stack(size, |e, text| {
                    typed_call!(
                        FAMILY,
                        0x0047_2890,
                        plugin_loading::read_sized_chunk(e, file.cast(), text, 0x200u32)
                    );
                    e.vcall(this.addr(), 0x134, &args![text]);
                });
            }
            b"OBND" => {
                e.vcall(this.addr(), 0xe0, &args![file]);
            }
            b"FULL" => {
                typed_call!(
                    FAMILY,
                    0x0048_7050,
                    super::form_components::load_full_name(e, component(0x18), file.addr())
                );
            }
            b"ICON" => {
                engine_core::typed_call!(
                    crate::forms::FAMILY,
                    0x0048_e3d0,
                    crate::forms::record_loaders::load_texture(
                        e,
                        crate::word_as(component(0x24)),
                        crate::word_as(file)
                    )
                );
            }
            b"DATA" => {
                typed_call!(
                    FAMILY,
                    0x0047_2890,
                    plugin_loading::read_sized_chunk(e, file.cast(), this.byte_add(0x30), 1u32)
                );
            }
            _ => {}
        }
        if !typed_call!(
            FAMILY,
            0x0047_26f0,
            super::components::tes_file_next_chunk(e, file)
        ) {
            break;
        }
    }
    true
}

fn faction_text(e: &mut Engine, file: Ptr, limit: u32, consume: impl FnOnce(&mut Engine, Ptr)) {
    let size = typed_call!(
        FAMILY,
        0x0040_1660,
        super::records::get_tes_file_m_actual_chunk_size(e, file)
    );
    e.with_stack(size, |e, buffer| {
        typed_call!(
            FAMILY,
            0x0047_2890,
            super::plugin_loading::read_sized_chunk(e, file.cast(), buffer, limit)
        );
        consume(e, buffer);
    });
}

fn add_faction_item(e: &mut Engine, form: Ptr, value: u32, reaction: bool) {
    e.with_stack(4, |e, item| {
        e.mem.set_u32(item.addr(), value);
        let list = if reaction {
            engine_core::typed_call!(
                engine_core::typed::shared::FAMILY,
                0x0071_7e50,
                engine_core::typed::shared::address_plus_4(e, crate::word_as(form.addr() + 0x24))
            )
        } else {
            typed_call!(
                crate::multibound::FAMILY,
                0x005a_8080,
                crate::multibound::getters::address_3c(e, form)
            )
        };
        typed_call!(
            crate::ai::FAMILY,
            0x0090_5820,
            crate::ai::actor_state::highprocess_update_operator_new(e, Ptr::new(list), item)
        );
    });
}

fn faction_flags(e: &mut Engine, form: Ptr, file: Ptr) {
    let version = typed_call!(
        crate::magic::FAMILY,
        0x0040_3570,
        crate::magic::alchemy_item::form_version(e, file.cast())
    );
    let flags = form.addr() + 0x34;
    if version < 9 {
        let byte = e.with_stack(4, |e, out| {
            typed_call!(
                FAMILY,
                0x0048_61f0,
                super::tesform::load_data(e, form.addr(), file.addr(), out.addr(), 1u16)
            );
            e.mem.i8(out.addr())
        });
        e.mem.set_i32(flags, i32::from(byte));
    } else {
        typed_call!(
            FAMILY,
            0x0048_61f0,
            super::tesform::load_data(e, form.addr(), file.addr(), flags, 4u16)
        );
        if typed_call!(
            FAMILY,
            0x0040_1680,
            super::lifecycle::tes_file_get_b_must_endian_convert(e, file)
        ) != 0
        {
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0050_3210,
                crate::forms::unplaced_a_004::ammo_swap_data(e, crate::word_as(flags))
            );
        }
    }
}

// Typed from 005fcb70
/// Rank titles and insignia apply to the most recently allocated rank.
pub fn load_faction(e: &mut Engine, form: Ptr, file: Ptr) -> bool {
    let base = form.addr();
    let mut rank = 0;
    typed_call!(
        FAMILY,
        0x0048_5110,
        super::tesform::load_form(e, base, file.addr())
    );
    loop {
        let tag = typed_call!(
            FAMILY,
            0x0047_26b0,
            super::operations::tes_file_get_tes_chunk(e, file)
        );
        match &tag.to_le_bytes() {
            b"EDID" => faction_text(e, file, 0x200, |e, text| {
                e.vcall(base, 0x134, &args![text]);
            }),
            b"OBND" => {
                e.vcall(base, 0xe0, &args![file]);
            }
            b"FULL" => {
                let name = if form.is_null() { 0 } else { base + 0x18 };
                typed_call!(
                    FAMILY,
                    0x0048_7050,
                    super::form_components::load_full_name(e, name, file.addr())
                );
            }
            b"XNAM" => {
                let reaction = typed_call!(
                    crate::crt::FAMILY,
                    0x0040_1000,
                    crate::crt::crt_a::operator_new(e, 12u32)
                );
                typed_call!(
                    FAMILY,
                    0x0047_2890,
                    super::plugin_loading::read_sized_chunk(e, file.cast(), reaction, 12u32)
                );
                if typed_call!(
                    FAMILY,
                    0x0040_1680,
                    super::lifecycle::tes_file_get_b_must_endian_convert(e, file)
                ) != 0
                {
                    typed_call!(
                        FAMILY,
                        0x005a_6b10,
                        super::actor_forms::tesloadscreen_call_member_swap_word_in_place(
                            e, reaction
                        )
                    );
                }
                add_faction_item(e, form, reaction.addr(), true);
            }
            b"DATA" => faction_flags(e, form, file),
            b"RNAM" => {
                let block = typed_call!(
                    crate::crt::FAMILY,
                    0x0040_1000,
                    crate::crt::crt_a::operator_new(e, 0x1cu32)
                );
                rank = if block.is_null() {
                    0
                } else {
                    typed_call!(
                        FAMILY,
                        0x005f_cf10,
                        super::lifecycle::construct_15(e, block)
                    )
                    .addr()
                };
                add_faction_item(e, form, rank, false);
            }
            b"MNAM" | b"FNAM" if rank != 0 => {
                let name = if tag == u32::from_le_bytes(*b"MNAM") {
                    rank
                } else {
                    rank + 8
                };
                faction_text(e, file, 0, |e, text| {
                    typed_call!(
                        crate::magic::FAMILY,
                        0x0040_37f0,
                        crate::magic::effect_processing::bs_string_set(
                            e,
                            Ptr::new(name),
                            text,
                            0u32
                        )
                    );
                });
            }
            b"INAM" if rank != 0 => faction_text(e, file, 0, |e, text| {
                typed_call!(
                    FAMILY,
                    0x0048_9100,
                    super::lifecycle::tessoundfile_set_sound_file(e, Ptr::new(rank + 0x10), text)
                );
            }),
            b"WMI1" => {
                let id = e.with_stack(4, |e, slot| {
                    typed_call!(
                        FAMILY,
                        0x0047_27f0,
                        super::operations::tes_file_get_chunk_data(e, file, slot)
                    );
                    e.mem.u32(slot.addr())
                });
                if id != 0 {
                    e.mem.set_u32(base + 0x38, id);
                }
            }
            _ => {}
        }
        if !typed_call!(
            FAMILY,
            0x0047_26f0,
            super::components::tes_file_next_chunk(e, file)
        ) {
            break;
        }
    }
    true
}

// Typed from 006151f0
/// Try the requested sex first, then its counterpart if the texture lacks a path.
pub fn race_body_texture(e: &mut Engine, race: Ptr, sex: i32, part: i32) -> u32 {
    let index = typed_call!(FAMILY, 0x0061_5300, component_queries::get_step(e, part));
    if !(0..2).contains(&sex) || !(0..3).contains(&index) {
        return 0;
    }
    for variant in [sex, 1 - sex] {
        let texture = |e: &mut Engine| {
            typed_call!(
                FAMILY,
                0x0061_3a20,
                component_queries::tesrace_get_ptr_2(e, race, variant, index)
            )
            .addr()
        };
        if texture(e) == 0 {
            continue;
        }
        let candidate = texture(e);
        if typed_call!(
            FAMILY,
            0x0048_cee0,
            super::component_parts::string_part_length(e, candidate)
        ) != 0
        {
            return texture(e);
        }
    }
    0
}

// Typed from 00615330
pub fn set_race_text(e: &mut Engine, race: Ptr, text: u32) -> bool {
    replace_text(e, race.byte_add(0x50c), text)
}

/// Compare a stack copy so the source may alias the old field contents.
pub(super) fn replace_text(e: &mut Engine, field: Ptr, text: u32) -> bool {
    replace_text_buffer(e, field, text, true)
}

pub(super) fn replace_text_buffer(e: &mut Engine, field: Ptr, text: u32, aligned: bool) -> bool {
    use crate::magic;
    let size = typed_call!(
        FAMILY,
        0x0044_a670,
        super::debug_string::text_length(e, text)
    )
    .wrapping_add(1);
    let reserved = if aligned {
        size.wrapping_add(15) & !15
    } else {
        size
    };
    e.with_stack(reserved, |e, buf| {
        typed_call!(
            crate::crt::FAMILY,
            0x0040_6d30,
            crate::crt::game_wrappers::strcpy_s(e, buf, size, Ptr::new(text))
        );
        if typed_call!(
            magic::FAMILY,
            0x0040_8a80,
            magic::effect_setting::str_cmp(e, field, buf, true)
        ) == 0
        {
            return false;
        }
        typed_call!(
            magic::FAMILY,
            0x0040_37f0,
            magic::effect_processing::bs_string_set(e, field, buf, 0u32)
        );
        true
    })
}

// Typed from 00670430
pub fn copy_actor_value_info(e: &mut Engine, form: Ptr, source: Ptr) {
    e.vcall(form.addr(), 0x18, &[]);
    let other = typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(e, source.addr(), 0u32, 0x0118_3028u32, 0x0119_a554u32, 0u32)
    );
    if other == 0 {
        return;
    }
    let kind = e.mem.u32(other + 0x38);
    e.mem.set_u32(form.addr() + 0x38, kind);
    typed_call!(
        FAMILY,
        0x0050_1c10,
        super::lifecycle::query(e, form.byte_add(0x3c), other + 0x3c)
    );
    for offset in [0x44, 0x4c, 0x50, 0x54, 0x58] {
        let word = e.mem.u32(other + offset);
        e.mem.set_u32(form.addr() + offset, word);
    }
    let count = e.mem.i32(form.addr() + 0x58);
    for index in 0..15 {
        let offset = 0x5c + 4 * index;
        let value = if (index as i32) < count {
            e.mem.u32(other + offset)
        } else {
            0x4d
        };
        e.mem.set_u32(form.addr() + offset, value);
    }
    typed_call!(
        FAMILY,
        0x0048_51b0,
        super::tesform::copy_all_components(e, form.addr(), source.addr())
    );
}
