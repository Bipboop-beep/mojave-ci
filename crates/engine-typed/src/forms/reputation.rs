//! Fame and infamy changes and JohnnyGuitar's reputation icon hooks.
use super::{component_queries, fields, FAMILY};
use crate::{ai, cell_refs, game_update, interface};
use engine_core::prelude::*;
use engine_core::x87::{x87_add, x87_load32, x87_m32, x87_quiet_bits, x87_store32, x87_sub};

pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0061_67d0,picture(Ptr)->u32),
        entry!(0x0061_6890,title(Ptr)->u32),
        entry!(0x0061_6a90,title_index(Ptr,i8)->u8),
        entry!(0x0061_5730, raise_points(Ptr, i32, f32)),
        entry!(0x0061_5a00, lower_points(Ptr, i32, f32)),
        entry!(0x0061_5c90, raise_by_level(Ptr, i32, i32)),
        entry!(0x0061_5fa0, lower_by_level(Ptr, i32, i32)),
    ]
}

#[derive(Clone, Copy)]
enum Amount {
    Points(f32),
    Setting(u32),
}

fn level_setting(level: i32) -> Option<Amount> {
    const SETTINGS: [u32; 5] = [
        0x011c_bc88,
        0x011c_bcc8,
        0x011c_ba70,
        0x011c_bc54,
        0x011c_bb70,
    ];
    SETTINGS
        .get(level.wrapping_sub(1) as usize)
        .copied()
        .map(Amount::Setting)
}

fn rank(e: &mut Engine, form: Ptr, which: i32) -> u8 {
    typed_call!(
        FAMILY,
        0x0061_6950,
        component_queries::tes_reputation_query_in_order(e, form, which)
    )
}

fn setting_text(e: &mut Engine, setting: u32) -> u32 {
    typed_call!(
        game_update::FAMILY,
        0x0040_3df0,
        game_update::readers::setting_string(e, setting)
    )
}

fn adjust(e: &mut Engine, form: Ptr, fame: bool, amount: Amount, raising: bool) {
    let operand = match amount {
        Amount::Points(value) => value.to_bits(),
        Amount::Setting(setting) => {
            let at = typed_call!(
                game_update::FAMILY,
                0x0040_3e20,
                game_update::readers::setting_float(e, setting)
            );
            e.mem.u32(at)
        }
    };
    let field = form.addr() + if fame { 0x44 } else { 0x48 };
    let old = x87_load32(e.mem.u32(field));
    let delta = x87_m32(operand);
    let result = if raising {
        x87_add(old, delta)
    } else {
        x87_sub(old, delta)
    };
    // The limit check sees the rounded single, including unordered results.
    e.mem.set_u32(field, x87_store32(result));
    let rounded = e.mem.u32(field);
    let value = x87_load32(rounded);
    let bits = if raising {
        let cap = e.mem.u32(form.addr() + 0x40);
        if x87_load32(cap) < value {
            cap
        } else {
            rounded
        }
    } else if value < e.global::<f64>(0x0101_2060) {
        0
    } else {
        rounded
    };
    e.mem.set_u32(field, x87_quiet_bits(bits));
}

fn notify_player(e: &mut Engine, form: Ptr) {
    let player = e.global::<u32>(0x011d_ea3c);
    if typed_call!(
        ai::FAMILY,
        0x0095_3c50,
        ai::actor_steps::player_in_combat(e, Ptr::new(player), 0u32)
    ) == 0
        && typed_call!(
            interface::FAMILY,
            0x0070_50d0,
            interface::interface_cpp::interface_in_dialog(e)
        ) == 0
    {
        e.call(0x0061_55f0, &args![form]);
    } else {
        let player = e.global::<u32>(0x011d_ea3c);
        typed_call!(
            FAMILY,
            0x0061_59e0,
            fields::write_u32_at_e0c(e, Ptr::new(player), form.addr())
        );
    }
}

struct Notice {
    line: u32,
    icon: u32,
    site: u32,
}

fn change(e: &mut Engine, form: Ptr, which: i32, amount: Amount, raising: bool, spec: Notice) {
    let fame = which == 1;
    e.with_stack(0x100, |e, buf| {
        let before = rank(e, form, which);
        adjust(e, form, fame, amount, raising);
        let line = setting_text(e, spec.line);
        let name = typed_call!(
            cell_refs::FAMILY,
            0x0040_8da0,
            cell_refs::methods::mapmarkerdata_get_offset(e, form.byte_add(0x18))
        );
        e.call(
            0x0040_6d00,
            &args![buf, 0xfau32, 0x0104_bb5cu32, name, line],
        );
        let changed = rank(e, form, i32::from(fame)) != before;
        if changed {
            e.mem
                .set_u32(form.addr() + 0x4c, u32::from(fame == raising));
        }
        let icon = e
            .site(spec.site, &[form.addr(), spec.icon])
            .unwrap_or_else(|| setting_text(e, spec.icon));
        let duration = x87_quiet_bits(e.global::<u32>(0x0101_62c0));
        e.call(0x0070_52f0, &args![buf, 0u32, icon, 0u32, duration, 0u32]);
        if changed {
            notify_player(e, form);
        }
    });
    e.vcall(form.addr(), 0x48, &args![2u32]);
}

// Typed from 00615730
pub fn raise_points(e: &mut Engine, form: Ptr, which: i32, points: f32) {
    let notice = if which == 1 {
        Notice {
            line: 0x011c_bac0,
            icon: 0x011c_bd5c,
            site: 0x0061_5855,
        }
    } else {
        Notice {
            line: 0x011c_ba58,
            icon: 0x011c_bad0,
            site: 0x0061_594c,
        }
    };
    change(e, form, which, Amount::Points(points), true, notice);
}

// Typed from 00615a00
pub fn lower_points(e: &mut Engine, form: Ptr, which: i32, points: f32) {
    let notice = if which == 1 {
        Notice {
            line: 0x011c_bb98,
            icon: 0x011c_bc34,
            site: 0x0061_5b19,
        }
    } else {
        Notice {
            line: 0x011c_ba94,
            icon: 0x011c_ba00,
            site: 0x0061_5c04,
        }
    };
    change(e, form, which, Amount::Points(points), false, notice);
}

// Typed from 00615c90
pub fn raise_by_level(e: &mut Engine, form: Ptr, which: i32, level: i32) {
    let Some(amount) = level_setting(level) else {
        return;
    };
    let notice = if which == 1 {
        Notice {
            line: 0x011c_bac0,
            icon: 0x011c_bd5c,
            site: 0x0061_5e06,
        }
    } else {
        Notice {
            line: 0x011c_ba58,
            icon: 0x011c_bad0,
            site: 0x0061_5f0b,
        }
    };
    change(e, form, which, amount, true, notice);
}

// Typed from 00615fa0
pub fn lower_by_level(e: &mut Engine, form: Ptr, which: i32, level: i32) {
    let Some(amount) = level_setting(level) else {
        return;
    };
    // The level variant uses the raised infamy icon when lowering infamy.
    let notice = if which == 1 {
        Notice {
            line: 0x011c_bb98,
            icon: 0x011c_bc34,
            site: 0x0061_610a,
        }
    } else {
        Notice {
            line: 0x011c_ba94,
            icon: 0x011c_bad0,
            site: 0x0061_6203,
        }
    };
    change(e, form, which, amount, false, notice);
}

const PICTURES: [u32; 16] = [
    0x011c_bbfc,
    0x011c_bbcc,
    0x011c_baec,
    0x011c_bd44,
    0x011c_bcf0,
    0x011c_ba4c,
    0x011c_bb4c,
    0x011c_bb8c,
    0x011c_bb80,
    0x011c_ba18,
    0x011c_bab0,
    0x011c_bd08,
    0x011c_bb40,
    0x011c_baa0,
    0x011c_ba64,
    0x011c_bd38,
];
const TITLES: [u32; 16] = [
    0x011c_bd94,
    0x011c_bba4,
    0x011c_bc94,
    0x011c_ba40,
    0x011c_bbe4,
    0x011c_bcd4,
    0x011c_bd18,
    0x011c_bc7c,
    0x011c_bb64,
    0x011c_bc28,
    0x011c_bb10,
    0x011c_bbbc,
    0x011c_bc1c,
    0x011c_bae0,
    0x011c_bd50,
    0x011c_bca0,
];

fn rank_string(e: &mut Engine, form: Ptr, table: &[u32; 16], size: u32) -> u32 {
    e.with_stack(size, |e, frame| {
        let first = frame.addr() + size - 0x48;
        for (i, &setting) in (0u32..).zip(table) {
            e.mem.set_u32(first + 4 * i, setting);
        }
        let fame = i32::from(rank(e, form, 1) as i8);
        let infamy = i32::from(rank(e, form, 0) as i8);
        let address = first.wrapping_add_signed(4 * fame + 16 * infamy);
        let setting = e.mem.u32(address);
        setting_text(e, setting)
    })
}

// Typed from 006167d0
pub fn picture(e: &mut Engine, form: Ptr) -> u32 {
    rank_string(e, form, &PICTURES, 0x4c)
}

// Typed from 00616890
pub fn title(e: &mut Engine, form: Ptr) -> u32 {
    rank_string(e, form, &TITLES, 0x50)
}

// Typed from 00616a90
pub fn title_index(e: &mut Engine, form: Ptr, category: i8) -> u8 {
    let fame = rank(e, form, 1);
    let infamy = rank(e, form, 0);
    match (category, fame, infamy) {
        (_, 0, 0) => 1,
        (0, 1, 1) => 3,
        (0, 3, 2) | (0, 2, 3) => 2,
        (0, 3, 3) => 5,
        (0, 2, 2) => 4,
        (1, 1, 0) | (2, 0, 1) => 4,
        (1, 2, 0) | (2, 0, 2) => 5,
        (1, 3, 0) | (2, 0, 3) => 6,
        (1, 2, 1) | (2, 1, 2) => 2,
        (1, 3, 1) | (2, 1, 3) => 3,
        _ => 0,
    }
}
