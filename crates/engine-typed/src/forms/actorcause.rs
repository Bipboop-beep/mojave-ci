//! The actor cause unit of `fallout shared` (batch forms-002): the `ActorCause` class (0x1c
//! bytes: the actor at +0, the witness list at +4, the origin at +8, the cause id at +0x14 and the
//! reference count at +0x18), its constructor and destructor, the cause list's save and load, and
//! the detection record the witnesses hold, each as the exe does it.
//!
//! **Native.** The field reads and writes are done in place, and calls inside this batch are
//! `typed_call!`s. The addresses outside it stay calls by address, exactly as the translation
//! makes them: the list functions (`008256d0`, `006815c0`, `00726070`, `0063f7b0`, `004702f0`,
//! `005ae3d0`, `00905330`, `00470470`, `0096a2d0`), the allocator (`00401000`, `00401030`), the
//! reference release (`004019a0`), the save/load buffer functions, the detection state's
//! save/load/init (`008d7070`, `008d7140`, `008d7220`), the game state test (`0042ce10`), the
//! float helpers (`004300a0`, `00435de0`), the form lookup and cast (`004839c0`, `00ec43fb`) and
//! `0047d3d0`.
//!
//! Threads: [`Threads::Both`](engine_core::typed::Threads): the loading threads run these too;
//! no float is computed here (the origin and the scale words are only moved), so no x87 maths is
//! needed.

use super::FAMILY;
use engine_core::typed::leaf;
use engine_core::x87::x87_quiet_bits;
use engine_core::{args, entry, typed_call, AbiFn, Engine, Ptr};

/// `ActorCause` (Xbox PDB) field offsets, 0x1c bytes on the PC.
const ACTOR: u32 = 0x00;
const WITNESSES: u32 = 0x04;
const ORIGIN: u32 = 0x08;
const CAUSE_ID: u32 = 0x14;
const REF_COUNT: u32 = 0x18;

/// The word saved before the cause list (the Xbox PDB has the static
/// `ActorCause::iActorCauseIDCounter`; not tied to this address).
const CAUSE_ID_COUNTER: u32 = 0x011d_60cc;
/// The list of causes `0066e6d0` saves and `0066df40` (the destructor body) removes from (the Xbox
/// PDB has the static `ActorCause::kCauseList`; not tied to this address).
const CAUSE_LIST: u32 = 0x011d_6124;
/// The global whose `0042ce10` test decides whether a cause without an id stays on the list.
const GAME_STATE: u32 = 0x011d_df38;
/// The zero point (`NiPoint3`, three words).
const ZERO_POINT: u32 = 0x011f_426c;
/// `FLT_MAX` (`float`); the constructor stores its negation.
const FLOAT_MAX: u32 = 0x0106_73a0;
/// `005ae3d0` (`thiscall`, `RET 4`): adds the item whose word is at the given address to the list.
const LIST_APPEND: u32 = 0x005a_e3d0;
/// The bytes of a detection record (`0066e440` allocates them for each witness).
const DETECTION_STATE_SIZE: u32 = 0x24;

fn at(this: u32, offset: u32) -> u32 {
    this.wrapping_add(offset)
}

// Typed from 0066df40
pub fn fn_0066df40(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(at(this.addr(), ACTOR), 0);
    loop {
        let witnesses = e.mem.u32(at(this.addr(), WITNESSES));
        if witnesses == 0
            || typed_call!(
                leaf::FAMILY,
                0x0082_56d0,
                leaf::both_words_zero(e, witnesses)
            )
        {
            break;
        }
        let witnesses = e.mem.u32(at(this.addr(), WITNESSES));
        let item_address = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, witnesses));
        let item = e.mem.u32(item_address);
        typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, crate::word_as(item))
        );
        let witnesses = e.mem.u32(at(this.addr(), WITNESSES));
        typed_call!(
            crate::sky::FAMILY,
            0x0063_f7b0,
            crate::sky::runs::pop_first_node(e, crate::word_as(witnesses))
        );
    }
    let witnesses = e.mem.u32(at(this.addr(), WITNESSES));
    if witnesses != 0 {
        typed_call!(
            crate::scene::FAMILY,
            0x0047_02f0,
            crate::scene::containers::list_delete(e, crate::word_as(witnesses), 1u32)
        );
    }
    e.mem.set_u32(at(this.addr(), WITNESSES), 0);
    let mut remove = true;
    let state = e.global::<u32>(GAME_STATE);
    if typed_call!(
        crate::extra_data::FAMILY,
        0x0042_ce10,
        crate::extra_data::classes::flag_2_of_244(e, crate::word_as(state))
    ) && e.mem.i32(at(this.addr(), CAUSE_ID)) == -1
    {
        remove = false;
    }
    if remove {
        e.with_stack(4, |e, slot| {
            e.mem.set_u32(slot.addr(), this.addr());
            engine_core::typed_call!(
                crate::ai::FAMILY,
                0x0090_5330,
                crate::ai::combat_behavior::remove_list_item_by_pointer(
                    e,
                    crate::word_as(CAUSE_LIST),
                    crate::word_as(slot)
                )
            );
        });
    }
}

// Typed from 0066e2b0
pub fn fn_0066e2b0(e: &mut Engine, this: Ptr) {
    let count = at(this.addr(), REF_COUNT);
    if engine_core::abi::RetVal::into_ret(typed_call!(
        crate::dispatch::FAMILY,
        0x0040_19a0,
        crate::dispatch::refs::decrement(e, crate::word_as(count))
    ))
    .u32()
        == 0
        && !this.is_null()
    {
        typed_call!(FAMILY, 0x0066_e300, fn_0066e300(e, this, 1));
    }
}

// Typed from 0066e300
pub fn fn_0066e300(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x0066_df40, fn_0066df40(e, this));
    if flags & 1 != 0 {
        typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, crate::word_as(this))
        );
    }
    this
}

// Typed from 0066e390
pub fn actor_cause_save_game(e: &mut Engine, this: Ptr, buffer: u32) {
    let base = this.addr();
    typed_call!(
        crate::save::FAMILY,
        0x0086_5e50,
        crate::save::savegame_buffer::save_bytes(
            e,
            crate::word_as(buffer),
            crate::word_as(base + ORIGIN),
            0xcu32,
            0u32
        )
    );
    typed_call!(
        crate::save::FAMILY,
        0x0086_5e50,
        crate::save::savegame_buffer::save_bytes(
            e,
            crate::word_as(buffer),
            crate::word_as(base + CAUSE_ID),
            4u32,
            0u32
        )
    );
    let actor = e.mem.u32(at(base, ACTOR));
    typed_call!(
        crate::save::FAMILY,
        0x0086_5df0,
        crate::save::refs::save_form_id(e, crate::word_as(buffer), crate::word_as(actor), 0u32)
    );
    let mut count = 0u32;
    let handle = typed_call!(
        crate::save::FAMILY,
        0x0086_5f20,
        crate::save::savegame_buffer::start_variable_value(e, crate::word_as(buffer))
    );
    let mut node = e.mem.u32(at(base, WITNESSES));
    while node != 0 {
        let item_address = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        let item = e.mem.u32(item_address);
        if item != 0 {
            engine_core::typed_call!(
                crate::ai::FAMILY,
                0x008d_7070,
                crate::ai::process_tasks::detection_state_save_game(
                    e,
                    crate::word_as(item),
                    crate::word_as(buffer)
                )
            );
            count = count.wrapping_add(1);
        }
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
    }
    typed_call!(
        crate::save::FAMILY,
        0x0086_5ff0,
        crate::save::savegame_buffer::finish_variable_value(
            e,
            crate::word_as(buffer),
            crate::word_as(count),
            crate::word_as(handle)
        )
    );
}

// Typed from 0066e590
pub fn fn_0066e590(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, base + 0xc));
    typed_call!(
        crate::forms::FAMILY,
        0x0043_00a0,
        crate::forms::lifecycle::initialize(e, crate::word_as(base + 0x18))
    );
    e.mem.set_u32(base, 0);
    e.mem.set_u32(base + 4, 0);
    e.mem.set_u8(base + 0x1e, 0);
    e.mem.set_u8(base + 0x1f, 1);
    e.mem.set_u32(base + 8, 0xffff_ff9c);
    for i in 0..3 {
        let word = e.global::<u32>(ZERO_POINT + 4 * i);
        e.mem.set_u32(base + 0xc + 4 * i, word);
    }
    let lowest = x87_quiet_bits(e.global::<u32>(FLOAT_MAX)) ^ 0x8000_0000;
    let stored = e.with_stack(4, |e, local| {
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_5de0,
            crate::cell_refs::methods::extradataobjects_construct(
                e,
                crate::word_as(local),
                crate::word_as(lowest)
            )
        );
        e.mem.u32(local.addr())
    });
    e.mem.set_u32(base + 0x18, stored);
    e.mem.set_u8(base + 0x1c, 0);
    e.mem.set_u8(base + 0x1d, 0);
    e.mem.set_u32(base + 0x20, 0xffff_ff9c);
    this
}

// Typed from 0066e6d0
pub fn actor_cause_save_actor_causes_list(e: &mut Engine, buffer: u32) {
    typed_call!(
        crate::save::FAMILY,
        0x0086_5e50,
        crate::save::savegame_buffer::save_bytes(
            e,
            crate::word_as(buffer),
            crate::word_as(CAUSE_ID_COUNTER),
            4u32,
            0u32
        )
    );
    let mut count = 0u32;
    let handle = typed_call!(
        crate::save::FAMILY,
        0x0086_5f20,
        crate::save::savegame_buffer::start_variable_value(e, crate::word_as(buffer))
    );
    let mut node = CAUSE_LIST;
    while node != 0 {
        let item_address = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        let item = e.mem.u32(item_address);
        if item != 0 {
            typed_call!(
                FAMILY,
                0x0066_e390,
                actor_cause_save_game(e, Ptr::new(item), buffer)
            );
            count = count.wrapping_add(1);
        }
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
    }
    typed_call!(
        crate::save::FAMILY,
        0x0086_5ff0,
        crate::save::savegame_buffer::finish_variable_value(
            e,
            crate::word_as(buffer),
            crate::word_as(count),
            crate::word_as(handle)
        )
    );
}

// Typed from 0066deb0
pub fn fn_0066deb0(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, base + ORIGIN));
    e.mem.set_u32(at(base, ACTOR), 0);
    e.mem.set_u32(at(base, WITNESSES), 0);
    for i in 0..3 {
        let word = e.global::<u32>(ZERO_POINT + 4 * i);
        e.mem.set_u32(base + ORIGIN + 4 * i, word);
    }
    e.mem.set_u32(at(base, REF_COUNT), 0);
    let id = e.global::<u32>(CAUSE_ID_COUNTER);
    e.mem.set_u32(at(base, CAUSE_ID), id);
    let next = e.global::<u32>(CAUSE_ID_COUNTER).wrapping_add(1);
    e.mem.set_u32(CAUSE_ID_COUNTER, next);
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), base);
        e.call(LIST_APPEND, &args![CAUSE_LIST, slot]);
    });
    this
}

// Typed from 0066e100
/// `ActorCause::ClearActor` (engine map), `cdecl`: for each cause of the cause list (until an
/// empty node) for which `005ca4f0` holds: when its actor (`00559450`) is `actor` it is reset
/// (`0066e200`); then the first of its witnesses (from the list at +4 by `00726070`, until a null
/// item) whose word +0 is `actor` is removed (`00905330`) and freed.
pub fn actor_cause_clear_actor(e: &mut Engine, actor: u32) {
    let mut node = CAUSE_LIST;
    while node != 0 && !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node)) {
        let item = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        let cause = e.mem.u32(item);
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
        if cause == 0
            || !typed_call!(
                crate::scripts::FAMILY,
                0x005c_a4f0,
                crate::scripts::commands::a::fn_005ca4f0(e, crate::word_as(cause))
            )
        {
            continue;
        }
        if typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, cause)) == actor {
            typed_call!(FAMILY, 0x0066_e200, fn_0066e200(e, Ptr::new(cause)));
        }
        let mut witness = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, cause));
        let mut done = false;
        while !done && witness != 0 {
            let item = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, witness));
            if e.mem.u32(item) == 0 {
                break;
            }
            let item = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, witness));
            let state = e.mem.u32(item);
            witness = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, witness));
            if e.mem.u32(state) == actor {
                e.with_stack(4, |e, slot| {
                    e.mem.set_u32(slot.addr(), state);
                    let list = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, cause));
                    engine_core::typed_call!(
                        crate::ai::FAMILY,
                        0x0090_5330,
                        crate::ai::combat_behavior::remove_list_item_by_pointer(
                            e,
                            crate::word_as(list),
                            crate::word_as(slot)
                        )
                    );
                    let state = e.mem.u32(slot.addr());
                    typed_call!(
                        crate::draw_f::FAMILY,
                        0x0040_1030,
                        crate::draw_f::memory::operator_delete(e, crate::word_as(state))
                    );
                });
                done = true;
            }
        }
    }
}

// Typed from 0066e200
pub fn fn_0066e200(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(at(this.addr(), ACTOR), 0);
    loop {
        let witnesses = e.mem.u32(at(this.addr(), WITNESSES));
        if witnesses == 0
            || typed_call!(
                leaf::FAMILY,
                0x0082_56d0,
                leaf::both_words_zero(e, witnesses)
            )
        {
            break;
        }
        let witnesses = e.mem.u32(at(this.addr(), WITNESSES));
        let item_address = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, witnesses));
        let item = e.mem.u32(item_address);
        typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, crate::word_as(item))
        );
        let witnesses = e.mem.u32(at(this.addr(), WITNESSES));
        typed_call!(
            crate::sky::FAMILY,
            0x0063_f7b0,
            crate::sky::runs::pop_first_node(e, crate::word_as(witnesses))
        );
    }
    let witnesses = e.mem.u32(at(this.addr(), WITNESSES));
    if witnesses != 0 {
        typed_call!(
            crate::scene::FAMILY,
            0x0047_02f0,
            crate::scene::containers::list_delete(e, crate::word_as(witnesses), 1u32)
        );
    }
    e.mem.set_u32(at(this.addr(), WITNESSES), 0);
    let base = this.addr();
    for i in 0..3 {
        let word = e.global::<u32>(ZERO_POINT + 4 * i);
        e.mem.set_u32(base + ORIGIN + 4 * i, word);
    }
}

// Typed from 0066e330
pub fn actor_cause_get_actor_cause_by_id(e: &mut Engine, id: i32) -> u32 {
    if id < 0 {
        return 0;
    }
    let mut node = CAUSE_LIST;
    while node != 0 {
        let item = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        let cause = e.mem.u32(item);
        if cause != 0 && e.mem.i32(at(cause, CAUSE_ID)) == id {
            return cause;
        }
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
    }
    0
}

// Typed from 0066e440
/// `ActorCause::LoadGame` (engine map), `RET 4`: the origin (12 bytes), the id (4) and the
/// actor's form id from `buffer`; then a variable-sized count. With a count, the witness list is
/// cleared (`00470470`) or made (8 bytes, `0096a2d0`; null when the allocation fails), and each
/// witness is a new detection record (0x24 bytes, [`fn_0066e590`]) loaded (`008d7140`) and added
/// to it (`005ae3d0`).
///
/// The exception-unwinding frame (`FS:[0]`) and the security-cookie word the exe pushes are not
/// translated.
pub fn actor_cause_load_game(e: &mut Engine, this: Ptr, buffer: u32) {
    load_game(e, this, buffer);
}

fn load_game(e: &mut Engine, this: Ptr, buffer: u32) {
    let base = this.addr();
    typed_call!(
        crate::save::FAMILY,
        0x0086_4980,
        crate::save::load_game_buffer::load_raw(
            e,
            crate::word_as(buffer),
            crate::word_as(base + ORIGIN),
            0xcu32
        )
    );
    typed_call!(
        crate::save::FAMILY,
        0x0086_4980,
        crate::save::load_game_buffer::load_raw(
            e,
            crate::word_as(buffer),
            crate::word_as(base + CAUSE_ID),
            4u32
        )
    );
    typed_call!(
        crate::save::FAMILY,
        0x0086_48e0,
        crate::save::load_game_buffer::load_form_id_into(
            e,
            crate::word_as(buffer),
            crate::word_as(this)
        )
    );
    let count = typed_call!(
        crate::save::FAMILY,
        0x0086_4a60,
        crate::save::load_game_buffer::load_variable(e, crate::word_as(buffer))
    );
    if count == 0 {
        return;
    }
    let witnesses = e.mem.u32(at(base, WITNESSES));
    if witnesses != 0 {
        typed_call!(
            crate::scene::FAMILY,
            0x0047_0470,
            crate::scene::containers::list_clear(e, crate::word_as(witnesses))
        );
    } else {
        let block = typed_call!(
            crate::crt::FAMILY,
            0x0040_1000,
            crate::crt::crt_a::operator_new(e, 8u32)
        )
        .addr();
        let list = if block == 0 {
            0
        } else {
            typed_call!(
                crate::ai::FAMILY,
                0x0096_a2d0,
                crate::ai::playercharacter_p4::fn_0096a2d0(e, crate::word_as(block))
            )
            .addr()
        };
        e.mem.set_u32(at(base, WITNESSES), list);
    }
    for _ in 0..count {
        let block = typed_call!(
            crate::crt::FAMILY,
            0x0040_1000,
            crate::crt::crt_a::operator_new(e, crate::word_as(DETECTION_STATE_SIZE))
        )
        .addr();
        let state = if block == 0 {
            0
        } else {
            typed_call!(FAMILY, 0x0066_e590, fn_0066e590(e, Ptr::new(block))).addr()
        };
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x008d_7140,
            crate::ai::process_tasks::detection_state_load_game(
                e,
                crate::word_as(state),
                crate::word_as(buffer)
            )
        );
        e.with_stack(4, |e, slot| {
            e.mem.set_u32(slot.addr(), state);
            let witnesses = e.mem.u32(at(base, WITNESSES));
            e.call(LIST_APPEND, &args![witnesses, slot]);
        });
    }
}

// Typed from 0066e640
pub fn actor_cause_init_load_game(e: &mut Engine, this: Ptr, _unused_1: u32) {
    let id = e.mem.u32(at(this.addr(), ACTOR));
    let actor = if id != 0 {
        let form = typed_call!(
            crate::forms::FAMILY,
            0x0048_39c0,
            crate::forms::tesform::form_by_id(e, crate::word_as(id))
        );
        typed_call!(
            crate::crt::FAMILY,
            0x00ec_43fb,
            crate::crt::rtti::rt_dyn_cast(
                e,
                crate::word_as(form),
                0u32,
                0x0118_3028u32,
                0x0118_46d4u32,
                0u32
            )
        )
    } else {
        0
    };
    e.mem.set_u32(at(this.addr(), ACTOR), actor);
    let mut node = e.mem.u32(at(this.addr(), WITNESSES));
    while node != 0 {
        let item = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        let state = e.mem.u32(item);
        if state != 0 {
            typed_call!(
                crate::ai::FAMILY,
                0x008d_7220,
                crate::ai::components::actor_update_type_actor(e, crate::word_as(state))
            );
        }
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
    }
}

// Typed from 0066e750
/// `ActorCause::LoadActorCausesList` (engine map), `cdecl`: the counter at `011d60cc` (4 bytes),
/// then a variable-sized count of new causes (0x1c bytes, [`fn_0066deb0`]; null when the
/// allocation fails), each loaded ([`actor_cause_load_game`]).
///
/// The exception-unwinding frame (`FS:[0]`) and the security-cookie word the exe pushes are not
/// translated.
pub fn actor_cause_load_actor_causes_list(e: &mut Engine, buffer: u32) {
    typed_call!(
        crate::save::FAMILY,
        0x0086_4980,
        crate::save::load_game_buffer::load_raw(
            e,
            crate::word_as(buffer),
            crate::word_as(CAUSE_ID_COUNTER),
            4u32
        )
    );
    let count = typed_call!(
        crate::save::FAMILY,
        0x0086_4a60,
        crate::save::load_game_buffer::load_variable(e, crate::word_as(buffer))
    );
    for _ in 0..count {
        let block = typed_call!(
            crate::crt::FAMILY,
            0x0040_1000,
            crate::crt::crt_a::operator_new(e, 0x1cu32)
        )
        .addr();
        let cause = if block == 0 {
            Ptr::NULL
        } else {
            typed_call!(FAMILY, 0x0066_deb0, fn_0066deb0(e, Ptr::new(block)))
        };
        typed_call!(
            crate::forms::FAMILY,
            0x0066_e440,
            crate::forms::actorcause::actor_cause_load_game(
                e,
                crate::word_as(cause),
                crate::word_as(buffer)
            )
        );
    }
}

// Typed from 0066e810
pub fn actor_cause_init_load_actor_causes_list(e: &mut Engine, word: u32) {
    let mut node = CAUSE_LIST;
    let mut previous = 0u32;
    while node != 0 && !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node)) {
        let item = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        let cause = e.mem.u32(item);
        let mut remove = false;
        if cause != 0 {
            let cause: Ptr = Ptr::new(cause);
            if i32::from(typed_call!(
                crate::forms::FAMILY,
                0x0047_d3d0,
                crate::forms::actor_base_data::base_disposition(e, crate::word_as(cause))
            )) > 0
            {
                typed_call!(
                    FAMILY,
                    0x0066_e640,
                    actor_cause_init_load_game(e, cause, word)
                );
            } else {
                e.mem.set_i32(at(cause.addr(), CAUSE_ID), -1);
                if !cause.is_null() {
                    typed_call!(FAMILY, 0x0066_e300, fn_0066e300(e, cause, 1));
                }
                remove = true;
            }
        } else {
            remove = true;
        }
        if remove {
            if previous != 0 {
                let item = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
                engine_core::typed_call!(
                    crate::ai::FAMILY,
                    0x0090_5330,
                    crate::ai::combat_behavior::remove_list_item_by_pointer(
                        e,
                        crate::word_as(previous),
                        crate::word_as(item)
                    )
                );
                node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, previous));
            } else {
                typed_call!(
                    crate::sky::FAMILY,
                    0x0063_f7b0,
                    crate::sky::runs::pop_first_node(e, crate::word_as(node))
                );
            }
        } else {
            previous = node;
            node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
        }
    }
}

/// This unit's functions, by exe address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0066_df40, fn_0066df40(Ptr)),
        entry!(0x0066_e2b0, fn_0066e2b0(Ptr)),
        entry!(0x0066_e300, fn_0066e300(Ptr, u32) -> Ptr),
        entry!(0x0066_e390, actor_cause_save_game(Ptr, u32)),
        entry!(0x0066_e590, fn_0066e590(Ptr) -> Ptr),
        entry!(0x0066_e6d0, actor_cause_save_actor_causes_list(u32)),
        entry!(0x0066_deb0, fn_0066deb0(Ptr) -> Ptr),
        entry!(0x0066_e100, actor_cause_clear_actor(u32)),
        entry!(0x0066_e200, fn_0066e200(Ptr)),
        entry!(0x0066_e330, actor_cause_get_actor_cause_by_id(i32) -> u32),
        entry!(0x0066_e440, actor_cause_load_game(Ptr, u32)),
        entry!(0x0066_e640, actor_cause_init_load_game(Ptr, u32)),
        entry!(0x0066_e750, actor_cause_load_actor_causes_list(u32)),
        entry!(0x0066_e810, actor_cause_init_load_actor_causes_list(u32)),
    ]
}
