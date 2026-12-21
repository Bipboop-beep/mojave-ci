//! Weather list entries store a weather pointer, a chance and an optional global override.
use super::{
    actor_base_data::{node_item, node_next},
    image_modifier::copy_bytes,
    impact_records::truncate_low_word,
    models::allocate,
    FAMILY,
};
use crate::{ai, crt};
use engine_core::{prelude::*, typed::leaf};
const ENTRY_BYTES: u32 = 12;

fn append_entry(e: &mut Engine, list: Ptr, entry: u32) {
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), entry);
        typed_call!(
            ai::FAMILY,
            0x0090_5820,
            ai::actor_state::highprocess_update_operator_new(e, list, slot)
        );
    });
}

fn new_entry(e: &mut Engine) -> u32 {
    let block = allocate(e, ENTRY_BYTES);
    if block == 0 {
        0
    } else {
        typed_call!(
            FAMILY,
            0x0082_4340,
            super::lifecycle::weather_entry_construct(e, Ptr::new(block))
        )
        .addr()
    }
}
fn clear_entries(e: &mut Engine, list: Ptr) {
    typed_call!(FAMILY,0x0058_2780,super::record_values::tesweatherlist_invoke_operator_delete(e,list); inline);
}
// Typed from 005825a0
pub fn copy_list(e: &mut Engine, list: Ptr, source: u32, keep: u8) {
    if source == 0 {
        return;
    }
    if keep == 0 {
        clear_entries(e, list);
    }
    if typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, source)) {
        return;
    }
    let mut node = source;
    while node != 0 {
        let entry = new_entry(e);
        let original = node_item(e, node);
        copy_bytes(e, entry, original, ENTRY_BYTES);
        append_entry(e, list, entry);
        node = node_next(e, node);
    }
}

fn has_match(e: &mut Engine, node: u32, mut candidate: u32) -> bool {
    while candidate != 0 {
        let other = node_item(e, candidate);
        let item = node_item(e, node);
        let same = typed_call!(
            crt::FAMILY,
            0x00ec_4835,
            crt::mem::memcmp(e, item, other, ENTRY_BYTES)
        ) == 0;
        candidate = node_next(e, candidate);
        if same {
            return true;
        }
    }
    false
}

// Typed from 00582690
/// Each entry needs a match, but the same match can satisfy multiple entries.
pub fn differs(e: &mut Engine, list: Ptr, other: u32) -> bool {
    if other == 0 {
        return true;
    }
    if typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, list))
        && typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, other))
    {
        return false;
    }
    let count = |e: &mut Engine, head: u32| {
        engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::ai::FAMILY,
            0x005a_e380,
            crate::ai::vats::vats_get_count(e, crate::word_as(head))
        ))
        .u32()
    };
    if count(e, list.addr()) != count(e, other) {
        return true;
    }
    let mut node = list.addr();
    while node != 0 {
        if !has_match(e, node, other) {
            return true;
        }
        node = node_next(e, node);
    }
    false
}

fn chance(e: &mut Engine, entry: u32) -> u32 {
    let global = e.mem.u32(entry + 8);
    if global == 0 {
        e.mem.u32(entry + 4)
    } else {
        truncate_low_word(engine_core::typed_call!(crate::multibound::FAMILY, 0x0052_6ac0, crate::multibound::bsmultiboundcapsule::fn_00526ac0(e, crate::word_as(global)); registers global).f64())
    }
}

// Typed from 005827d0
pub fn choose_weather(e: &mut Engine, list: Ptr) -> u32 {
    let mut total = 0u32;
    let mut node = list.addr();
    while node != 0 {
        if node_item(e, node) != 0 {
            let entry = node_item(e, node);
            let uses_global = e.mem.u32(entry + 8) != 0;
            let current = node_item(e, node);
            let weight = if uses_global {
                chance(e, current)
            } else {
                e.mem.u32(current + 4)
            };
            total = total.wrapping_add(weight);
        }
        node = node_next(e, node);
    }
    if total == 0 {
        return 0;
    }
    let pick = typed_call!(FAMILY, 0x0048_7f50, super::leveled_list::random_number(e)) % total;
    // Read each chance again after the random call. The last visited entry is
    // the fallback if the weights changed and no interval contains the pick.
    let mut lower = 0u32;
    let mut entry = 0;
    node = list.addr();
    while node != 0 {
        entry = node_item(e, node);
        if entry != 0 {
            let weight = chance(e, entry);
            let end = lower.wrapping_add(weight);
            if weight != 0 && lower <= pick && pick <= end.wrapping_sub(1) {
                break;
            }
            lower = end;
        }
        node = node_next(e, node);
    }
    if entry == 0 {
        0
    } else {
        e.mem.u32(entry)
    }
}

fn new_array(e: &mut Engine, count: u32) -> u32 {
    let array = allocate(e, count.saturating_mul(ENTRY_BYTES));
    if array != 0 {
        typed_call!(
            crate::dispatch::FAMILY,
            0x0040_1050,
            crate::dispatch::math::construct_array(
                e,
                array,
                ENTRY_BYTES,
                i32::from_ne_bytes(count.to_ne_bytes()),
                0x0058_2570u32
            )
        );
    }
    array
}
fn array_at(array: u32, index: u32) -> u32 {
    array.wrapping_add(index.wrapping_mul(ENTRY_BYTES))
}
fn swap_entry(e: &mut Engine, entry: u32) {
    typed_call!(
        FAMILY,
        0x005a_6b10,
        super::actor_forms::tesloadscreen_call_member_swap_word_in_place(e, Ptr::new(entry))
    );
}
fn swap_array(e: &mut Engine, array: u32, count: u32) {
    if typed_call!(FAMILY, 0x0040_1500, super::fields::read_byte_order_flag(e)) != 0 {
        for i in 0..count {
            swap_entry(e, array_at(array, i));
        }
    }
}
fn entry_field(e: &mut Engine, node: u32, offset: u32) -> u32 {
    let item = node_item(e, node);
    e.mem.u32(item.wrapping_add(offset))
}
// Typed from 00582380
pub fn save_list(e: &mut Engine, list: Ptr, tag: u32) {
    let count = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::ai::FAMILY,
        0x005a_e380,
        crate::ai::vats::vats_get_count(e, crate::word_as(list))
    ))
    .u32();
    if count == 0 {
        return;
    }
    let array = new_array(e, count);
    let mut node = list.addr();
    let mut written = 0u32;
    while node != 0 {
        let at = array_at(array, written);
        let weather = entry_field(e, node, 0);
        let id = super::record_loaders::location_id(e, weather);
        e.mem.set_u32(at, id);
        let weight = entry_field(e, node, 4);
        e.mem.set_u32(at.wrapping_add(4), weight);
        let global = if entry_field(e, node, 8) == 0 {
            0
        } else {
            let form = entry_field(e, node, 8);
            super::record_loaders::location_id(e, form)
        };
        e.mem.set_u32(at.wrapping_add(8), global);
        written = written.wrapping_add(1);
        node = node_next(e, node);
    }
    swap_array(e, array, written);
    typed_call!(
        FAMILY,
        0x0048_5990,
        super::tesform::add_chunk_data(e, tag, array, written.wrapping_mul(ENTRY_BYTES))
    );
    swap_array(e, array, written);
    super::models::free(e, array);
}
fn resolve_id(e: &mut Engine, at: u32, kind: u32) -> u32 {
    let id = e.mem.u32(at);
    let form = typed_call!(FAMILY, 0x0048_39c0, super::tesform::form_by_id(e, id));
    super::ammunition::cast_form(e, form, kind)
}
fn compile_id(e: &mut Engine, at: u32, file: Ptr) {
    typed_call!(
        FAMILY,
        0x0048_5d50,
        super::tesform::add_compile_index(e, at, file.addr())
    );
}
fn load_entry(e: &mut Engine, list: Ptr, file: Ptr, at: u32, slot: Ptr) {
    if super::record_loaders::convert_endian(e, file) {
        swap_entry(e, at);
    }
    compile_id(e, at, file);
    let entry = new_entry(e);
    e.mem.set_u32(slot.addr(), entry);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x005a_e3d0,
        crate::forms::unplaced_a_005::creature_notes_misc::simple_list_prepend(
            e,
            crate::word_as(list),
            crate::word_as(slot)
        )
    );
    let head = node_item(e, list.addr());
    let weather = resolve_id(e, at, 0x0118_629c);
    e.mem.set_u32(head, weather);
    if e.mem.u32(head) == 0 {
        let id = e.mem.u32(at);
        e.call(0x005b_5e40, &args![0x0103_1858u32, id]);
    }
    let head = node_item(e, list.addr());
    e.mem.set_u32(head + 4, e.mem.u32(at + 4));
    compile_id(e, at + 8, file);
    let global = resolve_id(e, at + 8, 0x0118_3ad4);
    let head = node_item(e, list.addr());
    e.mem.set_u32(head + 8, global);
}
// Typed from 00582940
pub fn load_list(e: &mut Engine, list: Ptr, file: Ptr, owner: Ptr) {
    if file.is_null() || list.is_null() || owner.is_null() {
        return;
    }
    let count = super::record_loaders::size_of_chunk(e, file) / ENTRY_BYTES;
    if count == 0 {
        return;
    }
    clear_entries(e, list);
    let array = new_array(e, count);
    if !typed_call!(
        FAMILY,
        0x0047_2890,
        super::plugin_loading::read_sized_chunk(
            e,
            crate::word_as(file),
            Ptr::new(array),
            count * ENTRY_BYTES
        )
    ) {
        let id = super::record_loaders::location_id(e, owner.addr());
        e.call(0x005b_5e40, &args![0x0103_18b4u32, id]);
    }
    e.with_stack(4, |e, slot| {
        for i in 0..count {
            load_entry(e, list, file, array_at(array, i), slot);
        }
    });
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0083_fd60,
        crate::dispatch::unplaced_b_g1::vats_camera::bs_simple_list_sort(
            e,
            crate::word_as(list),
            crate::word_as(0x0058_2be0u32)
        )
    );
    super::models::free(e, array);
}

pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0058_2380, save_list(Ptr, u32)),
        entry!(0x0058_25a0, copy_list(Ptr, u32, u8)),
        entry!(0x0058_2690,differs(Ptr,u32)->bool),
        entry!(0x0058_27d0,choose_weather(Ptr)->u32),
        entry!(0x0058_2940, load_list(Ptr, Ptr, Ptr)),
    ]
}
