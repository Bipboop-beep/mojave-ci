//! Spell and leveled spell lists on actor bases.
use super::{
    actor_base_data::{node_item, node_next},
    ammunition::cast_form,
    record_loaders::location_id,
    tesform, FAMILY,
};
use crate::{ai, animation, cell_refs, crt, extra_data, interface, save};
use engine_core::{prelude::*, typed::leaf};
const PLAYER: u32 = 0x011d_ea3c;
const SPELL: u32 = 0x0118_3060;
const LEVELED: u32 = 0x0118_7818;
fn spells(e: &mut Engine, owner: Ptr) -> u32 {
    super::actor_inventory::container_list_head(e, owner.addr())
}
fn leveled(e: &mut Engine, owner: Ptr) -> u32 {
    typed_call!(
        animation::FAMILY,
        0x0048_d150,
        animation::transform::rotate_of(e, owner)
    )
    .addr()
}
fn empty(e: &mut Engine, head: u32) {
    while head != 0 && node_item(e, head) != 0 {
        super::land_records::remove_head(e, head);
    }
}
// Typed from 0048d0f0
pub fn clear(e: &mut Engine, owner: Ptr) {
    let first = spells(e, owner);
    empty(e, first);
    let second = leveled(e, owner);
    empty(e, second);
}
fn contains(e: &mut Engine, head: u32, slot: Ptr) -> bool {
    typed_call!(
        FAMILY,
        0x005f_65d0,
        super::record_values::list_contains(e, Ptr::new(head), slot)
    )
}
fn player_base(e: &mut Engine) -> u32 {
    let player = e.global(PLAYER);
    typed_call!(
        extra_data::FAMILY,
        0x0041_81e0,
        extra_data::access::save_form(e, player)
    )
}
fn learned(e: &mut Engine, spell: u32) {
    let player: u32 = e.global(PLAYER);
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0094_c6c0,
        crate::ai::player_character_p2::player_character_spell_learned(
            e,
            crate::word_as(player),
            crate::word_as(spell)
        )
    );
}
// Typed from 0048d170
pub fn add(e: &mut Engine, owner: Ptr, spell: u32) -> bool {
    if spell == 0 {
        return false;
    }
    let added = e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), spell);
        let list = spells(e, owner);
        if contains(e, list, slot) {
            return None;
        }
        let list = spells(e, owner);
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x005a_e3d0,
            crate::forms::unplaced_a_005::creature_notes_misc::simple_list_prepend(
                e,
                crate::word_as(list),
                crate::word_as(slot)
            )
        );
        Some(e.mem.u32(slot.addr()))
    });
    let Some(added) = added else { return false };
    let base = player_base(e);
    let player_list = if base == 0 { 0 } else { base + 0x7c };
    if owner.addr() == player_list {
        let handler = Ptr::new(e.global(0x011c_3f2c));
        if typed_call!(
            cell_refs::FAMILY,
            0x0045_16b0,
            cell_refs::fields::tes_data_handler_read_u8_at_61a(e, handler)
        ) == 0
        {
            learned(e, added);
        }
    }
    true
}
fn discard(e: &mut Engine, node: u32, previous: u32, id: u32) -> u32 {
    if node_next(e, node) == 0 && previous != 0 {
        e.with_stack(4, |e, slot| {
            e.mem.set_u32(slot.addr(), id);
            typed_call!(
                ai::FAMILY,
                0x0090_5330,
                ai::combat_behavior::remove_list_item_by_pointer(e, Ptr::new(previous), slot)
            );
        });
        node_next(e, previous)
    } else {
        super::land_records::remove_head(e, node);
        node
    }
}
fn warn_missing(e: &mut Engine, owner: u32, id: u32) {
    if owner == 0 {
        e.call(0x005b_5e40, &args![0x0101_d648u32, id]);
    } else if e.call(0x0047_4cb0, &args![owner]).u32() != 0 {
        let name = e.vcall(owner, 0x130, &[]).u32();
        e.call(0x005b_5e40, &args![0x0101_d6d8u32, id, name]);
    } else {
        let key = location_id(e, owner);
        e.call(0x005b_5e40, &args![0x0101_d690u32, id, key]);
    }
}
fn assign(e: &mut Engine, list: Ptr, node: u32, spell: u32) {
    let stored = e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), spell);
        typed_call!(
            interface::FAMILY,
            0x0072_6c60,
            interface::small_units::fn_00726c60(e, Ptr::new(node), slot.addr())
        );
        e.mem.u32(slot.addr())
    });
    let base = typed_call!(
        crt::FAMILY,
        0x00ec_43fb,
        crt::rtti::rt_dyn_cast(e, list.addr(), 0u32, 0x0118_6ba4u32, 0x0118_46e8u32, 0u32)
    );
    if base != 0 && base == player_base(e) {
        learned(e, stored)
    }
}
// Typed from 0048d400
pub fn resolve(e: &mut Engine, list: Ptr, owner: u32) {
    let mut previous = 0;
    let mut node = spells(e, list);
    let file = if owner == 0 {
        0
    } else {
        typed_call!(FAMILY, 0x0048_4e60, tesform::get_file(e, owner, -1))
    };
    while node != 0 && node_item(e, node) != 0 {
        let at = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        let (id, form) = e.with_stack(4, |e, slot| {
            e.mem.set_u32(slot.addr(), e.mem.u32(at));
            typed_call!(
                FAMILY,
                0x0048_5d50,
                tesform::add_compile_index(e, slot.addr(), file)
            );
            let id = e.mem.u32(slot.addr());
            (
                id,
                typed_call!(FAMILY, 0x0048_39c0, tesform::form_by_id(e, id)),
            )
        });
        if form == 0 {
            node = discard(e, node, previous, id);
            warn_missing(e, owner, id);
            continue;
        }
        let spell = cast_form(e, form, SPELL);
        let level = cast_form(e, form, LEVELED);
        if spell != 0 {
            assign(e, list, node, spell);
            previous = node;
            node = node_next(e, node);
        } else {
            node = discard(e, node, previous, id);
            if level != 0 {
                typed_call!(
                    FAMILY,
                    0x0048_d210,
                    super::inventory_updates::tes_spell_list_add_spell_ov2(e, list, level)
                );
            }
        }
    }
}
fn write_list(e: &mut Engine, buffer: Ptr, mut node: u32) {
    let start = typed_call!(
        save::FAMILY,
        0x0086_5f20,
        save::savegame_buffer::start_variable_value(e, buffer)
    );
    let mut count = 0u32;
    while node != 0 {
        let item = node_item(e, node);
        if item != 0 {
            typed_call!(
                save::FAMILY,
                0x0086_5df0,
                save::refs::save_form_id(e, buffer, Ptr::new(item), 0u32)
            );
            count += 1;
        }
        node = node_next(e, node);
    }
    typed_call!(
        save::FAMILY,
        0x0086_5ff0,
        save::savegame_buffer::finish_variable_value(e, buffer, count, start)
    );
}
// Typed from 0048e040
pub fn save_buffer(e: &mut Engine, list: Ptr, buffer: u32) {
    let enabled = e.with_stack(4, |e, slot| {
        let flags = typed_call!(
            extra_data::FAMILY,
            0x0042_8110,
            extra_data::classes::save_kind_to(e, buffer, slot.addr())
        );
        typed_call!(
            extra_data::FAMILY,
            0x0042_80f0,
            extra_data::classes::has_any(e, flags, 0x10u32)
        )
    });
    if enabled {
        for offset in [4, 12] {
            write_list(e, Ptr::new(buffer), list.addr() + offset);
        }
    }
}
use super::old_save::{
    begin_read, blocks, diagnostic, game, loading_record, lookup, position, read, report, reports,
    write_block,
};
const SOURCE: u32 = 0x0101_d720;
// Typed from 0048d8f0
pub fn old_size(e: &mut Engine, list: Ptr, flags: u32) -> u16 {
    if flags & 16 == 0 {
        return 0;
    }
    let mut size: u16 = if blocks(e) { 8 } else { 2 };
    for offset in [4, 12] {
        let head = list.addr().wrapping_add(offset);
        let count = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::ai::FAMILY,
            0x005a_e380,
            crate::ai::vats::vats_get_count(e, crate::word_as(head))
        ))
        .u16();
        size = size.wrapping_add(count.wrapping_mul(4));
    }
    if reports(e) {
        report(e, SOURCE, u32::from(size), 0x51b, 0x0101_2cb0, 0x0101_2c78)
    }
    size
}
fn emit_ids(e: &mut Engine, mut node: u32, slot: Ptr) -> u16 {
    let mut count = 0u16;
    while node != 0 {
        let form = node_item(e, node);
        if form != 0 {
            let id = location_id(e, form);
            e.mem.set_u32(slot.addr(), id);
            let save = game(e);
            typed_call!(
                FAMILY,
                0x0085_7a10,
                super::record_streams::tes_save_load_game_save_numeric_id(e, save, slot, 4u32)
            );
            count = count.wrapping_add(1);
        }
        node = node_next(e, node);
    }
    count
}
// Typed from 0048da20
pub fn save_old(e: &mut Engine, list: Ptr, flags: u32) {
    if flags & 16 == 0 {
        return;
    }
    write_block(e, SOURCE, 0x54f, |e, _, slot| {
        let first = spells(e, list);
        let count = emit_ids(e, first, slot);
        let second = leveled(e, list);
        count.wrapping_add(emit_ids(e, second, slot))
    });
}
fn version(e: &mut Engine) -> u8 {
    let save = game(e);
    super::initial_data::version(e, save)
}
fn load_id(e: &mut Engine, list: Ptr, id: Ptr) {
    let save = game(e);
    typed_call!(
        FAMILY,
        0x0085_7aa0,
        super::actor_forms::tes_save_load_game_load_numeric_id(e, save, id, 4u32)
    );
    let lookup_as = |e: &mut Engine, kind: u32| {
        let form = lookup(e, id.addr());
        cast_form(e, form, kind)
    };
    let spell = lookup_as(e, SPELL);
    e.mem.set_u32(id.addr() + 4, spell);
    let level = lookup_as(e, LEVELED);
    e.mem.set_u32(id.addr() + 8, level);
    if spell != 0 {
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x005a_e3d0,
            crate::forms::unplaced_a_005::creature_notes_misc::simple_list_prepend(
                e,
                crate::word_as(list.addr().wrapping_add(4)),
                crate::word_as(id.byte_add(4))
            )
        );
    } else if level != 0 {
        let head = list.addr().wrapping_add(12);
        let slot = id.byte_add(8);
        if version(e) >= 0x47 || !contains(e, head, slot) {
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x005a_e3d0,
                crate::forms::unplaced_a_005::creature_notes_misc::simple_list_prepend(
                    e,
                    crate::word_as(head),
                    crate::word_as(slot)
                )
            );
        }
    } else {
        let key = e.mem.u32(id.addr());
        e.call(0x005b_5e40, &args![0x0101_d764u32, key]);
    }
}
fn check_size(e: &mut Engine, frame: Ptr, start: u32) {
    let now = position(e);
    let record = loading_record(e);
    let form = if record == 0 { 0 } else { lookup(e, record) };
    let expected = |e: &Engine| start.wrapping_add(u32::from(e.mem.u16(frame.addr())));
    let formats = match now.cmp(&expected(e)) {
        std::cmp::Ordering::Equal => return,
        std::cmp::Ordering::Less => [0x0101_5440, 0x0101_5500],
        std::cmp::Ordering::Greater => [0x0101_54a0, 0x0101_5588],
    };
    if record == 0 {
        let ver = u32::from(version(e));
        let delta = now.abs_diff(expected(e));
        e.call(
            0x005b_5e40,
            &args![formats[0], delta, SOURCE, 0x57fu32, ver],
        );
    } else {
        let delta = now.abs_diff(expected(e));
        diagnostic(SOURCE, e, record, form, formats, 0x57f, Some(delta));
    }
}
// Typed from 0048dca0
pub fn load_old(e: &mut Engine, list: Ptr, flags: u32, _unused: u32) {
    if flags & 16 == 0 {
        return;
    }
    e.with_stack(24, |e, frame| {
        let start = begin_read(e, frame, SOURCE, 0x55b);
        for offset in [4, 12] {
            let head = Ptr::new(list.addr().wrapping_add(offset));
            typed_call!(
                crate::scene::FAMILY,
                0x0047_0470,
                crate::scene::containers::list_clear(e, head)
            );
        }
        let count = frame.byte_add(8);
        read(e, count, 2);
        let mut index = 0u32;
        while index < u32::from(e.mem.u16(count.addr())) {
            load_id(e, list, frame.byte_add(12));
            index += 1;
        }
        if blocks(e) {
            check_size(e, frame, start);
        }
    });
}
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0048_d0f0, clear(Ptr)),
        entry!(0x0048_d170,add(Ptr,u32)->bool),
        entry!(0x0048_d400, resolve(Ptr, u32)),
        entry!(0x0048_d8f0,old_size(Ptr,u32)->u16),
        entry!(0x0048_da20, save_old(Ptr, u32)),
        entry!(0x0048_dca0, load_old(Ptr, u32, u32)),
        entry!(0x0048_e040, save_buffer(Ptr, u32)),
    ]
}
