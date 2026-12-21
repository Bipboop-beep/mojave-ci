//! Faction ranks, change records and reciprocal reactions.
use super::{actor_base_data::node_next as next, unplaced_members::item};
use super::{actor_forms, file_records, lifecycle, methods, tesform, FAMILY};
use crate::{ai, crt, dispatch, magic, main_unit, multibound, pathing, save};
use engine_core::prelude::*;
use engine_core::typed::leaf;

pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x005f_d000,different(Ptr,Ptr)->bool),
        entry!(0x005f_d210, copy_faction(Ptr, Ptr)),
        entry!(0x005f_d730, load_changes(Ptr, Ptr)),
        entry!(0x005f_d850, check_reactions()),
    ]
}
fn as_faction(e: &mut Engine, other: Ptr) -> Ptr {
    Ptr::new(typed_call!(
        crt::FAMILY,
        0x00ec_43fb,
        crt::rtti::rt_dyn_cast(e, other.addr(), 0u32, 0x0118_3028u32, 0x0118_4704u32, 0u32)
    ))
}
fn data(e: &mut Engine, form: Ptr) -> u32 {
    typed_call!(
        pathing::FAMILY,
        0x006a_9540,
        pathing::search::at_34(e, form)
    )
}
fn reputation(e: &mut Engine, form: Ptr) -> u32 {
    typed_call!(
        ai::FAMILY,
        0x009e_32d0,
        ai::fields::detailedactorpathhandler_read_u32_at_38(e, form)
    )
}
fn ranks(e: &mut Engine, form: Ptr) -> u32 {
    typed_call!(
        multibound::FAMILY,
        0x005a_8080,
        multibound::getters::address_3c(e, form)
    )
}
pub(super) fn occupied(e: &mut Engine, node: u32) -> bool {
    node != 0 && !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node))
}
fn title_differs(e: &mut Engine, a: u32, b: u32) -> bool {
    let length = |e: &mut Engine, address| {
        typed_call!(
            magic::FAMILY,
            0x0040_48e0,
            magic::methods::effectitem_query_offset(e, Ptr::new(address))
        )
    };
    if length(e, a) == 0 && length(e, b) == 0 {
        return false;
    }
    if length(e, a) != length(e, b) {
        return true;
    }
    let text = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, b));
    typed_call!(
        magic::FAMILY,
        0x0040_8a80,
        magic::effect_setting::str_cmp(e, Ptr::new(a), Ptr::new(text), false)
    ) != 0
}
// Typed from 005fd000
pub fn different(e: &mut Engine, form: Ptr, other: Ptr) -> bool {
    let source = as_faction(e, other);
    if source.is_null()
        || typed_call!(
            FAMILY,
            0x0048_5270,
            tesform::compare_all_components(e, form.addr(), source.addr())
        ) != 0
    {
        return true;
    }
    let bytes = data(e, source);
    if typed_call!(
        crt::FAMILY,
        0x00ec_4835,
        crt::mem::memcmp(e, form.addr() + 0x34, bytes, 4u32)
    ) != 0
    {
        return true;
    }
    let rep = reputation(e, source);
    if e.mem.u32(form.addr() + 0x38) != rep {
        return true;
    }
    let mut mine = ranks(e, form);
    let mut theirs = ranks(e, source);
    while occupied(e, mine) {
        if theirs == 0 || item(e, theirs) == 0 {
            return true;
        }
        let a = item(e, mine);
        let b = item(e, theirs);
        if title_differs(e, a, b)
            || title_differs(e, a + 8, b + 8)
            || e.vcall(a + 0x10, 0xc, &args![b + 0x10]).u8() != 0
        {
            return true;
        }
        mine = next(e, mine);
        theirs = next(e, theirs);
    }
    occupied(e, theirs)
}

fn copy_rank(e: &mut Engine, destination: u32, source: u32) {
    let block = typed_call!(
        crt::FAMILY,
        0x0040_1000,
        crt::crt_a::operator_new(e, 0x1cu32)
    );
    let rank = if block.is_null() {
        Ptr::NULL
    } else {
        typed_call!(FAMILY, 0x005f_cf10, lifecycle::construct_15(e, block))
    };
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), rank.addr());
        for offset in [0, 8] {
            let title = item(e, source) + offset;
            let text = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, title));
            typed_call!(
                magic::FAMILY,
                0x0040_37f0,
                magic::effect_processing::bs_string_set(
                    e,
                    rank.byte_add(offset),
                    Ptr::new(text),
                    0u32
                )
            );
        }
        let from = item(e, source);
        e.vcall(rank.addr().wrapping_add(0x10), 8, &args![from + 0x10]);
        typed_call!(
            ai::FAMILY,
            0x0090_5820,
            ai::actor_state::highprocess_update_operator_new(e, Ptr::new(destination), slot)
        );
    });
}
// Typed from 005fd210
pub fn copy_faction(e: &mut Engine, form: Ptr, other: Ptr) {
    let source = as_faction(e, other);
    if source.is_null() {
        return;
    }
    typed_call!(
        FAMILY,
        0x0048_51b0,
        tesform::copy_all_components(e, form.addr(), other.addr())
    );
    let bytes = data(e, source);
    typed_call!(
        crt::FAMILY,
        0x0040_1460,
        crt::mem::memcpy_wrapper(e, form.byte_add(0x34), Ptr::new(bytes), 4u32)
    );
    let rep = reputation(e, source);
    typed_call!(
        magic::FAMILY,
        0x0040_e500,
        magic::fields::spellitem_write_u32_at_38(e, form, rep)
    );
    typed_call!(FAMILY, 0x005f_c860, actor_forms::invoke_rank_list(e, form));
    let mut mine = ranks(e, form);
    let mut theirs = ranks(e, source);
    while occupied(e, theirs) {
        copy_rank(e, mine, theirs);
        if next(e, mine) != 0 {
            mine = next(e, mine);
        }
        theirs = next(e, theirs);
    }
}

// Typed from 005fd730
pub fn load_changes(e: &mut Engine, form: Ptr, buffer: Ptr) {
    typed_call!(
        FAMILY,
        0x0048_4da0,
        tesform::read_flags(e, form.addr(), buffer.addr())
    );
    typed_call!(
        FAMILY,
        0x0048_ca90,
        file_records::tes_reaction_form_load_game_ov2(e, form.byte_add(0x24), buffer)
    );
    let read = |e: &mut Engine, offset| {
        typed_call!(
            save::FAMILY,
            0x0086_4980,
            save::load_game_buffer::load_raw(e, buffer, form.byte_add(offset), 4u32)
        )
    };
    if super::component_queries::component_change_flags_have(e, buffer, 2) {
        read(e, 0x34);
    }
    if super::component_queries::component_change_flags_have(e, buffer, 0x8000_0000) {
        read(e, 0x44);
        read(e, 0x48);
    }
}

fn check_pair(e: &mut Engine, faction: u32, reaction: u32) {
    let other = e.mem.u32(reaction);
    if other==0 || typed_call!(dispatch::FAMILY,0x0040_1170,dispatch::form_words::byte_at_4(e,Ptr::new(other)); registers other).u32()!=8{return;}
    if !matches!(e.mem.u32(reaction + 8), 2 | 3) {
        return;
    }
    let reciprocal = typed_call!(
        dispatch::FAMILY,
        0x0048_c1b0,
        dispatch::refs::reaction(e, Ptr::new(other + 0x24), faction)
    );
    if matches!(reciprocal, 2 | 3) {
        return;
    }
    // Resolve the names and IDs in push order before reversing the arguments.
    let id = |e: &mut Engine, form: u32| {
        typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, form))
    };
    let name = |e: &mut Engine, form| e.vcall(form, 0x130, &[]).u32();
    let mut args = [
        id(e, faction),
        name(e, faction),
        name(e, faction),
        name(e, other),
        id(e, faction),
        name(e, faction),
        id(e, other),
        name(e, other),
        id(e, other),
        name(e, other),
        id(e, faction),
        name(e, faction),
        0x0104_9a18,
    ];
    args.reverse();
    e.call(0x005b_5e40, &args);
    typed_call!(
        FAMILY,
        0x005f_d430,
        methods::tesfaction_invoke_offset(e, Ptr::new(other), faction, 3u32)
    );
}
// Typed from 005fd850
pub fn check_reactions(e: &mut Engine) {
    let handler: u32 = e.global(0x011c_3f2c);
    let mut node = typed_call!(
        main_unit::FAMILY,
        0x0087_1a30,
        main_unit::main_p2::fn_00871a30(e, Ptr::new(handler))
    )
    .addr();
    while node != 0 {
        let faction = item(e, node);
        if faction != 0 {
            let mut link = engine_core::typed_call!(
                engine_core::typed::shared::FAMILY,
                0x0071_7e50,
                engine_core::typed::shared::address_plus_4(e, crate::word_as(faction + 0x24))
            );
            while link != 0 {
                let reaction = item(e, link);
                if reaction != 0 {
                    check_pair(e, faction, reaction);
                }
                link = next(e, link);
            }
        }
        node = next(e, node);
    }
}
