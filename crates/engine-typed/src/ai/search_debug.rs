//! Combat search diagnostics, including the group's progress through its search area.
use super::{combat_behavior, combat_groups, combat_procedures, lifecycle, operations, FAMILY};
use crate::{cell_refs, dispatch, forms, game_update, pathing};
use engine_core::{
    args, entry,
    typed::leaf,
    typed_call,
    x87::{x87_load32, x87_mul},
    AbiFn, Engine, Ptr,
};

fn group_timer(e: &mut Engine, group: Ptr) -> Ptr {
    typed_call!(
        dispatch::FAMILY,
        0x009d_9f40,
        dispatch::scene::part_e0(e, group)
    )
}
fn started(e: &mut Engine, at: Ptr) -> f64 {
    typed_call!(
        pathing::FAMILY,
        0x006a_7f50,
        pathing::search::first_float(e, at.cast())
    )
}
fn duration(e: &mut Engine, at: Ptr) -> f64 {
    typed_call!(
        pathing::FAMILY,
        0x006b_9130,
        pathing::search::second_float(e, at.cast())
    )
}
fn outside_area(e: &mut Engine, group: Ptr, actor: Ptr, looking: Ptr) -> bool {
    let timer = group_timer(e, group);
    let area_start = started(e, timer);
    if started(e, looking).partial_cmp(&area_start) != Some(std::cmp::Ordering::Greater) {
        return false;
    }
    let space = e.with_stack(16, |e, out| {
        let loc = typed_call!(
            FAMILY,
            0x009d_9f60,
            combat_groups::combatproceduresearch_initialize_offset(e, group, out); inline
        );
        typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, loc.addr()))
    });
    space
        != typed_call!(
            cell_refs::FAMILY,
            0x0057_5ca0,
            cell_refs::components::tes_object_refr_get_space(e, actor)
        )
}

// Typed from 009d9fd0
pub fn display(e: &mut Engine, p: Ptr, printer: Ptr, x: u32, y: u32) {
    let actor = typed_call!(
        FAMILY,
        0x0099_6de0,
        operations::combat_procedure_get_attacker(e, p)
    );
    let controller = Ptr::new(e.mem.u32(p.addr() + 4));
    let group = Ptr::new(typed_call!(
        forms::FAMILY,
        0x004f_b070,
        forms::bgs_explosion::word_at_80(e, controller)
    ));
    let print = |e: &mut Engine, text: u32| {
        e.vcall(printer.addr(), 0x14, &args![x, y, text]);
    };
    let state = e.mem.u32(p.addr() + 16);
    match state {
        0 => print(e, INITIALIZING_TEXT),
        1 | 8 => {
            print(
                e,
                if state == 1 {
                    INVESTIGATING_TEXT
                } else {
                    MOVING_TO_SEARCH_CENTER_TEXT
                },
            );
            let at = p.addr() + 0x2c;
            let [c, b, a] = [8, 4, 0].map(|off| {
                let point = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, at));
                x87_load32(e.mem.u32(point + off))
            });
            e.vcall(printer.addr(), 0x14, &args![x, y, POINT_FORMAT, a, b, c]);
            let space = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, at));
            let name = e.vcall(space, 0x130, &[]).u32();
            e.vcall(printer.addr(), 0x14, &args![x, y, SPACE_FORMAT, name]);
        }
        2 => {
            print(e, SEARCHING_DOOR_TEXT);
            let slot = p.addr() + 0x3c;
            if e.mem.u32(slot) != 0 {
                // The position callback can replace the door between coordinates.
                let mut coord = |off| {
                    let door = e.mem.u32(slot);
                    let pos = e.vcall(door, 0x1f4, &[]).u32();
                    x87_load32(e.mem.u32(pos + off))
                };
                let [c, b, a] = [8u32, 4, 0].map(&mut coord);
                let door = e.mem.u32(slot);
                let name = e.vcall(door, 0x130, &[]).u32();
                e.vcall(
                    printer.addr(),
                    0x14,
                    &args![x, y, DOOR_FORMAT, name, a, b, c],
                );
            }
        }
        3 => print(e, SEARCHING_TEXT),
        4..=7 => {
            let labels = [
                LOOKING_DOOR_FADE_TEXT,
                LOOKING_DOOR_TEXT,
                LOOKING_TEXT,
                LOOKING_AROUND_NEW_SPACE_TEXT,
            ];
            print(e, labels[(state - 4) as usize]);
            let looking = p.byte_add(0x1c);
            let total = duration(e, looking);
            let since = f64::from(super::combat_procedures::component_time_stamp_age(
                e, looking,
            ));
            e.vcall(
                printer.addr(),
                0x14,
                &args![x, y, LOOKING_TIMER_FORMAT, since, total],
            );
            if state == 7 && outside_area(e, group, Ptr::new(actor), looking) {
                let at = group_timer(e, group);
                let total = duration(e, at);
                let at = group_timer(e, group);
                let since = f64::from(super::combat_procedures::component_time_stamp_age(e, at));
                e.vcall(
                    printer.addr(),
                    0x14,
                    &args![x, y, SEARCH_AREA_TIMER_FORMAT, since, total],
                );
            }
        }
        _ => {}
    }
    let travelled = typed_call!(
        FAMILY,
        0x009d_a570,
        combat_procedures::combatproceduresearch_query_offset(e, group); inline
    );
    if f64::from(travelled) >= e.mem.f64(0x0101_2060) {
        let total = e.with_stack(4, |e, out| {
            let stamp = typed_call!(
                FAMILY,
                0x009d_a550,
                lifecycle::combatproceduresearch_initialize_field_e8(e, group, out)
            );
            typed_call!(
                FAMILY,
                0x0097_fa90,
                combat_behavior::combatcontroller_query_elapsed_limit(e, stamp)
            )
        });
        let percent = x87_mul(f64::from(travelled), e.mem.f64(0x0101_7a40));
        let area = typed_call!(
            game_update::FAMILY,
            0x0094_42a0,
            game_update::player_steps::float_10c(e, group.addr())
        );
        let count = typed_call!(
            cell_refs::FAMILY,
            0x0045_8400,
            cell_refs::tes_p2::fn_00458400(e, group)
        );
        e.vcall(
            printer.addr(),
            0x14,
            &args![
                x,
                y,
                SEARCH_SUMMARY_FORMAT,
                count,
                f64::from(area),
                percent,
                f64::from(total)
            ],
        );
    }
}
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![entry!(0x009d_9fd0, display(Ptr, Ptr, u32, u32))]
}
const INITIALIZING_TEXT: u32 = 0x0109_0b68;
const INVESTIGATING_TEXT: u32 = 0x0109_2078;
const POINT_FORMAT: u32 = 0x0109_205c;
const SPACE_FORMAT: u32 = 0x0108_cfe4;
const SEARCHING_DOOR_TEXT: u32 = 0x0109_204c;
const DOOR_FORMAT: u32 = 0x0109_202c;
const SEARCHING_TEXT: u32 = 0x0109_2020;
const LOOKING_DOOR_FADE_TEXT: u32 = 0x0109_200c;
const LOOKING_TIMER_FORMAT: u32 = 0x0109_1ff0;
const LOOKING_DOOR_TEXT: u32 = 0x0109_1fe0;
const LOOKING_TEXT: u32 = 0x0109_1fd8;
const LOOKING_AROUND_NEW_SPACE_TEXT: u32 = 0x0109_1fb0;
const SEARCH_AREA_TIMER_FORMAT: u32 = 0x0109_1f88;
const MOVING_TO_SEARCH_CENTER_TEXT: u32 = 0x0109_1f60;
const SEARCH_SUMMARY_FORMAT: u32 = 0x0109_1f40;
