//! Challenge filtering, progress notifications and completion.
use super::{
    component_parts, component_queries, components, fields, globals, methods, operations,
    record_values, run_005e, FAMILY,
};
use crate::{ai, cell_refs, game_update, pathing, scripts};
use engine_core::prelude::*;
use engine_core::typed::leaf;

pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x005f_5630, copy_challenge(Ptr, u32)),
        entry!(0x005f_56b0, challenge_differs(Ptr,u32)->bool),
        entry!(0x005f_5950,count_event(i32,u32,u32,u32,u16,u16,u16)->bool),
        entry!(0x005f_6110,count_form(u32,u32)->bool),
    ]
}
fn kind(e: &mut Engine, form: Ptr) -> u32 {
    typed_call!(
        pathing::FAMILY,
        0x006a_1b60,
        pathing::navmesh::info_mesh(e, form.cast())
    )
}
fn repeatable(e: &mut Engine, form: Ptr) -> bool {
    typed_call!(FAMILY, 0x005f_5f60, methods::get_offset_14(e, form)) != 0
}
fn eligible(e: &mut Engine, form: Ptr) -> bool {
    if typed_call!(FAMILY, 0x005a_6150, globals::flag_2(e, form)) != 0 && !repeatable(e, form) {
        return false;
    }
    typed_call!(FAMILY, 0x005f_5930, methods::get_offset_13(e, form)) == 0
        || typed_call!(
            scripts::FAMILY,
            0x005a_60d0,
            scripts::conditions_p2b::fn_005a60d0(e, form)
        ) != 0
}

fn contains(e: &mut Engine, owner: u32, value: u32) -> bool {
    if owner == 0 {
        return true;
    }
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), value);
        let list = typed_call!(
            scripts::FAMILY,
            0x0050_0940,
            scripts::run::plus_18(e, Ptr::new(owner))
        );
        typed_call!(FAMILY, 0x005f_65d0, record_values::list_contains(e, Ptr::new(list), slot); inline)
    })
}
fn value_a(e: &mut Engine, form: Ptr) -> u16 {
    typed_call!(FAMILY, 0x005f_5fa0, fields::read_u16_at_64(e, form))
}
fn value_b(e: &mut Engine, form: Ptr) -> u16 {
    typed_call!(FAMILY, 0x005f_5fc0, fields::read_u16_at_66(e, form))
}
fn value_c(e: &mut Engine, form: Ptr) -> u16 {
    typed_call!(FAMILY, 0x005f_5fe0, fields::read_u16_at_68(e, form))
}
struct Event {
    kind: i32,
    first: u32,
    second: u32,
    values: [u16; 3],
}
impl Event {
    fn matches(&self, e: &mut Engine, form: Ptr) -> bool {
        if challenge_first(e, form) != 0 {
            if self.first == 0 {
                return false;
            }
            match self.kind {
                0 | 9 | 10 => {
                    let owner = challenge_first(e, form);
                    if !contains(e, owner, self.first) {
                        return false;
                    }
                }
                1 | 3..=8 | 12 if self.first != challenge_first(e, form) => return false,
                _ => {}
            }
        }
        if challenge_second(e, form) != 0 {
            if self.second == 0 {
                return false;
            }
            if matches!(self.kind, 0..=4 | 8) {
                let owner = challenge_second(e, form);
                if !contains(e, owner, self.second) {
                    return false;
                }
            }
        }
        // The three numeric checks all execute, even after an earlier mismatch.
        let [a, b, c] = self.values;
        let first = if value_a(e, form) != 0 {
            let wanted = value_a(e, form);
            a != 0 && a == wanted
        } else {
            kind(e, form) != 11 || a == value_a(e, form)
        };
        let second = if value_b(e, form) != 0 {
            let wanted = value_b(e, form);
            b != 0 && b == wanted
        } else {
            kind(e, form) != 3 || b <= 1
        };
        let third = if value_c(e, form) != 0 {
            let wanted = value_c(e, form);
            c != 0 && c == wanted
        } else {
            true
        };
        first && second && third
    }
}

fn progress(e: &mut Engine, form: Ptr) -> u32 {
    typed_call!(FAMILY, 0x005e_3fa0, run_005e::explosion_id(e, form))
}
fn target(e: &mut Engine, form: Ptr) -> u32 {
    typed_call!(
        ai::FAMILY,
        0x0062_86d0,
        ai::methods::low_process_get_number_of_items_activated(e, form)
    ) as u32
}
fn interval(e: &mut Engine, form: Ptr) -> u32 {
    typed_call!(FAMILY, 0x005f_5f80, fields::read_u32_at_60_2(e, form))
}
fn name(e: &mut Engine, form: Ptr) -> u32 {
    typed_call!(
        cell_refs::FAMILY,
        0x0040_8da0,
        cell_refs::methods::mapmarkerdata_get_offset(e, form.byte_add(0x18))
    )
}
fn description(e: &mut Engine, form: Ptr) -> u32 {
    e.vcall(form.addr() + 0x24, 0x10, &args![0u32, 0x4353_4544u32])
        .u32()
}
fn notify(e: &mut Engine, form: Ptr, complete: bool) {
    if name(e, form) == 0 || description(e, form) == 0 {
        return;
    }
    let switch = typed_call!(
        game_update::FAMILY,
        0x0040_8d60,
        game_update::readers::setting_byte(e, 0x011c_b4d4u32)
    );
    if e.mem.u8(switch) == 0 {
        return;
    }
    let text = description(e, form);
    let goal = target(e, form);
    let amount = if complete {
        target(e, form)
    } else {
        progress(e, form)
    };
    e.with_stack(0x200, |e, buffer| {
        let title = name(e, form);
        e.call(
            0x0040_6d00,
            &args![buffer, 0x200u32, 0x0104_8a9cu32, title, amount, goal, text],
        );
        let icon = typed_call!(
            FAMILY,
            0x0048_e730,
            component_parts::form_texture_path(e, form.addr(), 0u32)
        );
        let time = engine_core::x87::x87_quiet_bits(e.global::<u32>(0x0101_62c0));
        e.call(0x0070_52f0, &args![buffer, 0u32, icon, 0u32, time, 0u32]);
    });
    if complete {
        typed_call!(
            crate::interface::FAMILY,
            0x0070_6f30,
            crate::interface::interface_cpp_p2::interface_play_menu_sound(e, 0x15u32)
        );
    }
}

fn add_progress(e: &mut Engine, form: Ptr, amount: u32) {
    typed_call!(
        FAMILY,
        0x005f_60e0,
        operations::update_offset_2(e, form, amount)
    );
}

/// Returns true for a completed challenge that must be removed after traversal.
fn advance(e: &mut Engine, form: Ptr, amount: u32) -> bool {
    add_progress(e, form, amount);
    if (progress(e, form) as i32) < target(e, form) as i32 {
        let mut count = progress(e, form) as i32;
        let step = if interval(e, form) == 0 {
            100
        } else {
            interval(e, form) as i32
        };
        while count >= 0 {
            if count == 0 {
                notify(e, form, false);
            }
            count = count.wrapping_sub(step);
        }
        return false;
    }
    let script_field = form.addr() + 0x2c;
    if typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, script_field)) != 0 {
        let player = e.global::<u32>(0x011d_ea3c);
        let script = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, script_field));
        typed_call!(
            scripts::FAMILY,
            0x005a_c340,
            scripts::run::run_effect_start(e, Ptr::new(script), player, 0u32)
        );
    }
    if kind(e, form) != 11 || value_a(e, form) != 0x1b {
        typed_call!(
            FAMILY,
            0x004d_5c60,
            operations::misc_stat_manager_increment(e, 0x1bi32)
        );
    }
    notify(e, form, true);
    if repeatable(e, form) && typed_call!(FAMILY, 0x005f_60c0, fields::read_u32_at_70(e, form)) == 0
    {
        let excess = progress(e, form).wrapping_sub(target(e, form));
        typed_call!(FAMILY, 0x005f_5820, fields::write_u32_at_6c(e, form));
        typed_call!(FAMILY, 0x005f_6060, components::clear_5(e, form, 1u8));
        add_progress(e, form, excess);
        false
    } else {
        typed_call!(FAMILY, 0x005f_6000, components::clear_4(e, form, 1u8));
        true
    }
}

fn visit(e: &mut Engine, index: u32, amount: u32, accept: impl Fn(&mut Engine, Ptr) -> bool) {
    let mut node = 0x011c_b3e0 + 8 * index;
    let mut rebuild = false;
    while node != 0 {
        let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        let form = Ptr::new(e.mem.u32(slot));
        if !form.is_null() && eligible(e, form) && accept(e, form) {
            rebuild |= advance(e, form, amount);
        }
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
    }
    if rebuild {
        typed_call!(FAMILY, 0x005f_5880, component_queries::initialize_globals(e); inline);
    }
}

// Typed from 005f5950
#[allow(clippy::too_many_arguments)]
pub fn count_event(
    e: &mut Engine,
    kind: i32,
    amount: u32,
    first: u32,
    second: u32,
    a: u16,
    b: u16,
    c: u16,
) -> bool {
    if !(0..14).contains(&kind) {
        return false;
    }
    let event = Event {
        kind,
        first,
        second,
        values: [a, b, c],
    };
    visit(e, kind as u32, amount, |e, form| event.matches(e, form));
    true
}

// Typed from 005f6110
pub fn count_form(e: &mut Engine, form: u32, amount: u32) -> bool {
    visit(e, 13, amount, |e, challenge| {
        typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, form))
            == typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, challenge))
    });
    true
}

fn challenge_first(e: &mut Engine, form: Ptr) -> u32 {
    typed_call!(FAMILY, 0x004f_d3a0, super::fields::read_u32_at_74(e, form))
}

fn challenge_second(e: &mut Engine, form: Ptr) -> u32 {
    typed_call!(
        crate::magic::FAMILY,
        0x0040_7820,
        crate::magic::effect_setting::effect_shader(e, form.cast())
    )
}

fn challenge(e: &mut Engine, form: u32) -> Ptr {
    Ptr::new(super::components::component_checked_cast(
        e,
        form,
        0x0118_3028,
        0x0118_64c8,
    ))
}

// Typed from 005f5630
/// Copy the challenge payload from the adjusted pointer. Component copy uses the original form.
pub fn copy_challenge(e: &mut Engine, this: Ptr, source: u32) {
    let other = challenge(e, source);
    if other.is_null() {
        return;
    }
    typed_call!(
        crate::crt::FAMILY,
        0x0040_1460,
        crate::crt::mem::memcpy_wrapper(e, this.byte_add(0x54), other.byte_add(0x54), 0x18u32)
    );
    let first = challenge_first(e, other);
    typed_call!(
        FAMILY,
        0x004f_ebb0,
        super::fields::bgstalkingactivator_write_u32_at_74(e, this, first)
    );
    let second = challenge_second(e, other);
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0044_2a80,
        crate::cell_refs::fields::modelloader_write_u32_at_78(e, this, second)
    );
    typed_call!(
        FAMILY,
        0x0048_51b0,
        super::tesform::copy_all_components(e, this.addr(), source)
    );
}

// Typed from 005f56b0
pub fn challenge_differs(e: &mut Engine, this: Ptr, form: u32) -> bool {
    let other = challenge(e, form);
    if other.is_null() {
        return true;
    }
    let data = typed_call!(
        FAMILY,
        0x005f_5760,
        super::fields::member_address_at_54(e, other)
    );
    typed_call!(
        crate::crt::FAMILY,
        0x00ec_4835,
        crate::crt::mem::memcmp(e, this.addr() + 0x54, data.addr(), 0x18u32)
    ) != 0
        || challenge_second(e, this) != challenge_second(e, other)
        || challenge_first(e, this) != challenge_first(e, other)
        || typed_call!(
            FAMILY,
            0x0048_5270,
            super::tesform::compare_all_components(e, this.addr(), other.addr())
        ) != 0
}
