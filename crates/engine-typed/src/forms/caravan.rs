//! The caravan forms: `TESCaravanCard` (`0059a370` to `0059a670`, the unit `run_0059a370`) and
//! `TESCaravanDeck` (`0059bd50` to `0059bf90`, the unit `run_0059bd50`).
//!
//! `TESCaravanCard` is a form with two sub-objects at +0x9c and +0xa8 (their vtables' slots 0 and
//! 4 are reset and set by the card's two member passes) and an 8-byte block at +0xb4. The deck is
//! copied and compared through `TESForm`'s components and the item list at +0x24 (its head
//! `0059bb30`), with a word at +0x28. The six thunks move `this` back to a base sub-object and
//! jump to its function.
//!
//! **Native.** The card's constructor runs the base and member constructors by address, stores
//! the vtables and runs the member init pass (this family's). The destructor runs the reset pass,
//! then the member destructors, and the deleting destructors free on bit 0. The deck's copy and
//! compare call `TESForm`'s copy and compare of all components (this family's typed calls) and the
//! list helpers as the leaves they are. The thunks call their targets by address; the one that
//! reaches this unit's deleting destructor calls it as a typed call.
//!
//! **Which thread.** Main and the loaders' threads. Floats: none.

use super::{object, tesform, FAMILY};
use engine_core::typed::leaf;
use engine_core::{args, typed_call, Engine, Ptr};

/// `TESCaravanCard`'s vtables, stored at the start of its constructor and its destructor, by field
/// offset.
const CARD_VTABLES: [(u32, u32); 8] = [
    (0x00, 0x0103_478c),
    (0x30, 0x0103_4774),
    (0x3c, 0x0103_4750),
    (0x5c, 0x0103_4730),
    (0x68, 0x0103_471c),
    (0x78, 0x0103_46fc),
    (0x80, 0x0103_46e8),
    (0x8c, 0x0103_46d4),
];
/// The card's two sub-objects and the block its member passes clear.
const CARD_MEMBERS: [u32; 2] = [0x9c, 0xa8];
const CARD_BLOCK: u32 = 0xb4;
const CARD_BLOCK_SIZE: u32 = 8;
/// The vtable slots the card's two member passes call: 4 (release) and 0 (init).
const SLOT_RELEASE: u32 = 4;
const SLOT_INIT: u32 = 0;
const TESFORM_TYPE: u32 = 0x0118_3028;
const CARAVAN_DECK_TYPE: u32 = 0x0118_643c;
const LIST_COUNT: u32 = 0x005a_e380;

// Typed from 0059a370
/// `TESCaravanCard`'s constructor: the base and member constructors by address, the vtables, the
/// two sub-objects at +0x9c and +0xa8 made, the form type set to 0x73 and the member init pass.
/// Answers `this`.
pub fn card_construct(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    typed_call!(FAMILY, 0x0050_e820, object::bound_object_construct(e, base));
    typed_call!(
        crate::magic::FAMILY,
        0x0040_2d00,
        crate::magic::lifecycle::tes_full_name_construct(e, crate::word_as(base + 0x30))
    );
    typed_call!(
        crate::forms::FAMILY,
        0x0048_a3d0,
        crate::forms::component_parts::texture_swap_construct(e, crate::word_as(base + 0x3c))
    );
    typed_call!(
        crate::magic::FAMILY,
        0x0040_2c20,
        crate::magic::lifecycle::tes_icon_construct(e, crate::word_as(base + 0x5c))
    );
    typed_call!(
        crate::forms::FAMILY,
        0x0047_a130,
        crate::forms::lifecycle::bgs_message_icon_construct(e, crate::word_as(base + 0x68))
    );
    typed_call!(
        crate::forms::FAMILY,
        0x0048_e7a0,
        crate::forms::component_parts::value_form_construct(e, crate::word_as(base + 0x78))
    );
    typed_call!(
        crate::forms::FAMILY,
        0x0048_cc50,
        crate::forms::component_parts::scriptable_form_construct(e, crate::word_as(base + 0x80))
    );
    typed_call!(
        crate::forms::FAMILY,
        0x0047_b4f0,
        crate::forms::lifecycle::bgs_pickup_putdown_sounds_construct(
            e,
            crate::word_as(base + 0x8c)
        )
    );
    for (offset, vtable) in CARD_VTABLES {
        e.mem.set_u32(base + offset, vtable);
    }
    for member in CARD_MEMBERS {
        typed_call!(
            crate::forms::FAMILY,
            0x0048_e270,
            crate::forms::component_parts::texture_construct(e, crate::word_as(base + member))
        );
    }
    e.call(0x004f_15a0, &args![this, 0x73u32]);
    typed_call!(FAMILY, 0x0059_a670, card_init_members(e, this));
    this
}

/// Calls slot `slot` of the two sub-objects at +0x9c and +0xa8, then clears the 8-byte block at
/// +0xb4 (`00403d30`, cdecl).
fn members_pass(e: &mut Engine, this: Ptr, slot: u32) {
    let base = this.addr();
    for member in CARD_MEMBERS {
        e.vcall(base + member, slot, &args![]);
    }
    typed_call!(
        crate::crt::FAMILY,
        0x0040_3d30,
        crate::crt::mem::memset_wrapper(
            e,
            crate::word_as(base + CARD_BLOCK),
            crate::word_as(0u32),
            crate::word_as(CARD_BLOCK_SIZE)
        )
    );
}

// Typed from 0059a620
/// The card's member release: slot 4 of both sub-objects, then the block at +0xb4 cleared.
pub fn card_release_members(e: &mut Engine, this: Ptr) {
    members_pass(e, this, SLOT_RELEASE);
}

// Typed from 0059a670
/// The card's member init: slot 0 of both sub-objects, then the block at +0xb4 cleared.
pub fn card_init_members(e: &mut Engine, this: Ptr) {
    members_pass(e, this, SLOT_INIT);
}

// Typed from 0059a4f0
/// `TESCaravanCard`'s destructor: the vtables back, the member release pass, then the member and
/// base destructors in reverse order of construction.
pub fn card_destruct(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    for (offset, vtable) in CARD_VTABLES {
        e.mem.set_u32(base + offset, vtable);
    }
    typed_call!(FAMILY, 0x0059_a620, card_release_members(e, this));
    for member in [0xa8u32, 0x9c] {
        typed_call!(
            crate::forms::FAMILY,
            0x0048_e2e0,
            crate::forms::component_parts::texture_destruct(e, crate::word_as(base + member))
        );
    }
    typed_call!(
        crate::forms::FAMILY,
        0x0047_b520,
        crate::forms::lifecycle::bgs_pickup_putdown_sounds_destruct(e, crate::word_as(base + 0x8c))
    );
    typed_call!(
        crate::forms::FAMILY,
        0x0048_e7d0,
        crate::forms::component_parts::value_form_destruct(e, crate::word_as(base + 0x78))
    );
    typed_call!(
        crate::forms::FAMILY,
        0x0047_a1a0,
        crate::forms::lifecycle::bgs_message_icon_destruct(e, crate::word_as(base + 0x68))
    );
    typed_call!(
        crate::dispatch::FAMILY,
        0x0040_2c40,
        crate::dispatch::forward::forward_texture_destruct(e, crate::word_as(base + 0x5c))
    );
    typed_call!(
        crate::forms::FAMILY,
        0x0048_a490,
        crate::forms::operations::tes_model_texture_swap_destruct(e, crate::word_as(base + 0x3c))
    );
    typed_call!(
        crate::forms::FAMILY,
        0x0059_1300,
        crate::forms::fallout_shared::destruct_music_component(e, crate::word_as(base + 0x30))
    );
    typed_call!(FAMILY, 0x0050_e9f0, object::bound_object_destruct(e, base));
}

// Typed from 0059a4c0
/// `TESCaravanCard`'s scalar deleting destructor: the destructor, then the block freed when bit 0
/// of `flags` is set. Answers `this`.
pub fn card_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x0059_a4f0, card_destruct(e, this));
    if flags & 1 != 0 {
        typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, crate::word_as(this))
        );
    }
    this
}

/// Casts a `TESForm` to a `TESCaravanDeck` (`__RTDynamicCast`).
fn cast_to_deck(e: &mut Engine, form: u32) -> u32 {
    typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(form),
            0u32,
            crate::word_as(TESFORM_TYPE),
            crate::word_as(CARAVAN_DECK_TYPE),
            0u32
        )
    )
}

// Typed from 0059bd50
/// `TESCaravanDeck`'s copy from a form: nothing when the cast fails; otherwise the components
/// copied, the list at +0x24 emptied and refilled with the source's items, the word at +0x28
/// copied and the form type of the source set on this form.
pub fn deck_copy(e: &mut Engine, this: Ptr, form: u32) {
    let base = this.addr();
    let source = cast_to_deck(e, form);
    if source == 0 {
        return;
    }
    typed_call!(
        FAMILY,
        0x0048_51b0,
        tesform::copy_all_components(e, this.addr(), source)
    );
    loop {
        let list = e.mem.u32(base + 0x24);
        if list == 0 || typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, list)) {
            break;
        }
        typed_call!(
            crate::sky::FAMILY,
            0x0063_f7b0,
            crate::sky::runs::pop_first_node(e, crate::word_as(list))
        );
    }
    e.with_stack(4, |e, item| {
        let mut node = crate::forms::unplaced_a_005::read_word_24(e, source);
        while node != 0 {
            let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
            if e.mem.u32(slot) == 0 {
                break;
            }
            let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
            let value = e.mem.u32(slot);
            e.mem.set_u32(item.addr(), value);
            let list = e.mem.u32(base + 0x24);
            if list == 0 || typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, list)) {
                let list = e.mem.u32(base + 0x24);
                typed_call!(
                    crate::interface::FAMILY,
                    0x0072_6c60,
                    crate::interface::small_units::fn_00726c60(
                        e,
                        crate::word_as(list),
                        crate::word_as(item)
                    )
                );
            } else {
                let list = e.mem.u32(base + 0x24);
                crate::forms::unplaced_a_005::prepend(e, list, item);
            }
            node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
        }
    });
    let value = typed_call!(
        crate::forms::FAMILY,
        0x0046_10d0,
        crate::forms::unplaced_members::member_28(e, crate::word_as(source))
    );
    let word = e.mem.u32(value);
    e.mem.set_u32(base + 0x28, word);
    let id = u32::from(typed_call!(
        crate::dispatch::FAMILY,
        0x0040_1170,
        crate::dispatch::form_words::byte_at_4(e, crate::word_as(source))
    ));
    e.call(0x004f_15a0, &args![this, id]);
}

// Typed from 0059be50
/// Whether a `TESCaravanDeck` differs from a form: true when the cast fails or `TESForm`'s
/// components differ, when the lists' counts differ, when an item of the other's list is not in
/// this one, or when the 4 bytes at +0x28 differ.
pub fn deck_differs(e: &mut Engine, this: Ptr, form: u32) -> bool {
    let other = cast_to_deck(e, form);
    if other == 0 {
        return true;
    }
    if typed_call!(
        FAMILY,
        0x0048_5270,
        tesform::compare_all_components(e, this.addr(), other)
    ) != 0
    {
        return true;
    }
    let own_list = crate::forms::unplaced_a_005::read_word_24(e, this);
    let own_count = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::ai::FAMILY,
        0x005a_e380,
        crate::ai::vats::vats_get_count(e, crate::word_as(own_list))
    ))
    .u32();
    let other_list = crate::forms::unplaced_a_005::read_word_24(e, other);
    let other_count = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::ai::FAMILY,
        0x005a_e380,
        crate::ai::vats::vats_get_count(e, crate::word_as(other_list))
    ))
    .u32();
    if own_count != other_count {
        return true;
    }
    let mut node = crate::forms::unplaced_a_005::read_word_24(e, other);
    while node != 0 {
        let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        if e.mem.u32(slot) == 0 {
            break;
        }
        let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        let own_list = crate::forms::unplaced_a_005::read_word_24(e, this);
        if !engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::forms::FAMILY,
            0x005f_65d0,
            crate::forms::record_values::get_offset(
                e,
                crate::word_as(own_list),
                crate::word_as(slot)
            )
        ))
        .bool()
        {
            return true;
        }
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
    }
    let value = typed_call!(
        crate::forms::FAMILY,
        0x0046_10d0,
        crate::forms::unplaced_members::member_28(e, crate::word_as(other))
    );
    engine_core::abi::RetVal::into_ret(typed_call!(
        crate::crt::FAMILY,
        0x00ec_4835,
        crate::crt::mem::memcmp(
            e,
            crate::word_as(this.addr() + 0x28),
            crate::word_as(value),
            4u32
        )
    ))
    .u32()
        != 0
}

// Typed from 0059bf40
/// Thunk: `this` moved back by 0x3c, jumping to `0059af90` (a scalar deleting destructor).
pub fn card_base_deleting_destructor_thunk(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    typed_call!(
        crate::forms::FAMILY,
        0x0059_af90,
        crate::forms::destroy::tescaravan_scalar_deleting_destructor(
            e,
            crate::word_as(this.addr().wrapping_sub(0x3c)),
            crate::word_as(flags)
        )
    )
    .addr()
}

// Typed from 0059bf50
/// Thunk: `this` moved back by 0x78, jumping to `00616640`.
pub fn card_base_two_word_thunk(e: &mut Engine, this: Ptr, first: u32, second: u32) -> u32 {
    typed_call!(
        crate::forms::FAMILY,
        0x0061_6640,
        crate::forms::lifecycle::tesreputation_load_game(
            e,
            crate::word_as(this.addr().wrapping_sub(0x78)),
            crate::word_as(first),
            crate::word_as(second)
        )
    )
}

// Typed from 0059bf60
/// Thunk: `this` moved back by 0x78, jumping to `0059adb0`.
pub fn card_base_value_thunk(e: &mut Engine, this: Ptr, value: u32) -> u32 {
    typed_call!(
        crate::forms::FAMILY,
        0x0059_adb0,
        crate::forms::lifecycle::tescaravan_invoke_forward_target(
            e,
            crate::word_as(this.addr().wrapping_sub(0x78)),
            crate::word_as(value)
        ); registers this.addr().wrapping_sub(0x78), value)
    .u32()
}

// Typed from 0059bf70
/// Thunk: `this` moved back by 0x3c, jumping to this unit's scalar deleting destructor
/// (`0059a4c0`).
pub fn card_base_scalar_deleting_destructor_thunk(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    typed_call!(
        FAMILY,
        0x0059_a4c0,
        card_scalar_deleting_destructor(e, Ptr::new(this.addr().wrapping_sub(0x3c)), flags)
    )
    .addr()
}

// Typed from 0059bf80
/// Thunk: `this` moved back by 0x78, jumping to `005a7770`.
pub fn card_base_sum_thunk(e: &mut Engine, this: Ptr, value: u32) -> u32 {
    u32::from(typed_call!(
        crate::forms::FAMILY,
        0x005a_7770,
        crate::forms::load_screen::one_term_sum(
            e,
            crate::word_as(this.addr().wrapping_sub(0x78)),
            crate::word_as(value)
        )
    ))
}

// Typed from 0059bf90
/// Thunk: `this` moved back by 0x78, jumping to `0059b850`.
pub fn card_base_flag_thunk(e: &mut Engine, this: Ptr, value: u32) -> u32 {
    typed_call!(
        crate::forms::FAMILY,
        0x0059_b850,
        crate::forms::lifecycle::save_game_invoke_field_78(
            e,
            crate::word_as(this.addr().wrapping_sub(0x78)),
            crate::word_as(value)
        ); registers this.addr().wrapping_sub(0x78), value)
    .u32()
}
