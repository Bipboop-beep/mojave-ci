//! `fallout/ai/run_008d10e0` (the Xbox PDB's source unit): the character listener arrow (its constructor, its destructor body and deleting destructor, its thunk to the destructor of the base at -0x410, its contact reset and its contact callback) and the player distance check controller's constructor, with the process list's empty and add steps. Runs on main and on the AI threads like the rest of the family; the contact code moves float vectors but computes no float itself.

use super::FAMILY;
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::{args, typed_call, Engine};

/// The process list the two list functions walk and change (a global `BSSimpleList`-shaped list
/// at `011dfe14`).
const PROCESS_LIST: u32 = 0x011d_fe14;

/// The listener's three vtables (at +0, +0x3E0 and +0x410) and the word holding its arrow
/// (+0x650).
const LISTENER_VTABLE: u32 = 0x0108_6684;
const LISTENER_VTABLE_2: u32 = 0x0108_6674;
const LISTENER_VTABLE_3: u32 = 0x0108_6658;
const LISTENER_ARROW: u32 = 0x650;
/// The player (`PlayerCharacter*`, read from this word).
const PLAYER: u32 = 0x011d_ea3c;
/// `004a3f10` (`thiscall(source)`): copies the 16-byte vector at the source to `this`;
/// `005532a0` (`thiscall`, four floats): fills the vector at `this`, returns `this`.
const VECTOR_COPY: u32 = 0x004a_3f10;

// Typed from 008d1160
/// A forwarder: it hands `this` to the character controller's destructor body (`00c705c0`).
pub fn destroy_listener(e: &mut Engine, this: Ptr) {
    typed_call!(
        crate::havok::FAMILY,
        0x00c7_05c0,
        crate::havok::character_controller::fn_00c705c0(e, crate::word_as(this))
    );
}

// Typed from 008d1550
/// Thunk: moves `this` back by 0x410 and calls `008d1130` (a scalar deleting destructor) with
/// `flags`; answers its result.
pub fn move_this_thunk(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    typed_call!(
        super::FAMILY,
        0x008d_1130,
        delete_listener(
            e,
            crate::word_as(this.addr().wrapping_sub(0x410)),
            crate::word_as(flags)
        )
    )
    .addr()
}

// Typed from 008d15b0
/// When `item` is not null, hands the address of its stack word to `00905330` on the process
/// list at `011dfe14`.
pub fn add_to_process_list(e: &mut Engine, item: u32) {
    if item != 0 {
        e.with_stack(4, |e, slot| {
            e.mem.set_u32(slot.addr(), item);
            engine_core::typed_call!(
                crate::ai::FAMILY,
                0x0090_5330,
                crate::ai::combat_behavior::remove_list_item_by_pointer(
                    e,
                    crate::word_as(PROCESS_LIST),
                    crate::word_as(slot)
                )
            );
        });
    }
}

// Typed from 008d10e0
/// The listener arrow's constructor: the base (`00c741e0` with `base_argument`), the three
/// vtables and the arrow. Returns `this`.
pub fn construct_listener(e: &mut Engine, this: Ptr, base_argument: u32, arrow: u32) -> Ptr {
    let at = this.addr();
    engine_core::typed_call!(crate::havok::FAMILY, 0x00c7_41e0, crate::havok::triangle_and_weapon_shapes::support_21_constructs_a_character_controller_sweep::constructs_a_character_controller(e,crate::word_as(this),crate::word_as(base_argument)));
    e.mem.set_u32(at, LISTENER_VTABLE);
    e.mem.set_u32(at + 0x3e0, LISTENER_VTABLE_2);
    e.mem.set_u32(at + 0x410, LISTENER_VTABLE_3);
    e.mem.set_u32(at + LISTENER_ARROW, arrow);
    this
}

// Typed from 008d1130
/// The listener's scalar deleting destructor: the destructor body (`008d1160`), then
/// `0087e9b0(this)` (cdecl) when bit 0 of `flags` is set. Returns `this`.
pub fn delete_listener(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x008d_1160, destroy_listener(e, this));
    if flags & 1 != 0 {
        typed_call!(
            super::FAMILY,
            0x0087_e9b0,
            super::actor_core::free_block(e, crate::word_as(this))
        );
    }
    this
}

/// The velocity reset of [`reset_contacts`] for one contact entry: the entry's second vector
/// (+0x10) takes the listener's linear velocity, the first the vector `(0, 0, 0, 1)` built in
/// `vector`.
fn reset_contact(e: &mut Engine, this: Ptr, entry: u32, vector: u32) {
    let velocity = typed_call!(
        crate::magic::FAMILY,
        0x0080_7080,
        crate::magic::bhk_character_listener_spell::bhk_character_proxy_get_hk_linear_velocity(
            e,
            crate::word_as(this)
        )
    );
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_3f10,
        crate::cell_refs::decal_picks::fn_004a3f10(
            e,
            crate::word_as(entry + 0x10),
            crate::word_as(velocity)
        )
    );
    let set = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0055_32a0,
        crate::cell_refs::cell_state::create_vector(
            e,
            crate::word_as(vector),
            crate::word_as(0.0f32),
            crate::word_as(0.0f32),
            crate::word_as(0.0f32),
            crate::word_as(1.0f32)
        )
    ))
    .u32();
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_3f10,
        crate::cell_refs::decal_picks::fn_004a3f10(e, crate::word_as(entry), crate::word_as(set))
    );
}

// Typed from 008d1180
/// Walks the contacts of `list` (count at +0x4C, 0x40-byte entries from +0x48; the bodies
/// through `00807770` on `source`). A body without an owning object (`004b59f0`) whose filter's
/// low bits are not 0x1E has its entry reset; a body owned by the reference `0089f4e0` gives for
/// the player has its entry reset and ends the walk.
pub fn reset_contacts(e: &mut Engine, this: Ptr, source: u32, list: u32) {
    let count = e.mem.i32(list + 0x4c);
    e.with_stack(0x44, |e, frame| {
        // The filter word and the two vectors.
        let filter = frame.addr();
        let vector = frame.addr() + 4;
        let mut index = 0i32;
        while index < count {
            let entry = (index as u32)
                .wrapping_mul(0x40)
                .wrapping_add(e.mem.u32(list + 0x48));
            let contact = typed_call!(
                crate::magic::FAMILY,
                0x0080_7770,
                crate::magic::telekinesis::element_at(
                    e,
                    crate::word_as(source),
                    crate::word_as(index)
                )
            );
            let body = e.mem.u32(contact + 0x48);
            let owner = typed_call!(
                crate::forms::FAMILY,
                0x004b_59f0,
                crate::forms::operations::globalfunc_query_in_order(e, crate::word_as(body))
            );
            let body = e.mem.u32(contact + 0x48);
            let word = typed_call!(
                crate::dispatch::FAMILY,
                0x0043_b540,
                crate::dispatch::scene::handle_3d(e, crate::word_as(body))
            );
            typed_call!(
                crate::dispatch::FAMILY,
                0x008c_71b0,
                crate::dispatch::refs::store_word(e, crate::word_as(filter), crate::word_as(word))
            );
            let low = typed_call!(
                crate::havok::FAMILY,
                0x0043_b4d0,
                crate::havok::filter::layer_of(e, crate::word_as(filter))
            );
            if owner == 0 {
                if low != 0x1e {
                    reset_contact(e, this, entry, vector);
                }
            } else {
                let body = e.mem.u32(contact + 0x48);
                let reference = typed_call!(
                    super::FAMILY,
                    0x009c_69e0,
                    super::run_009c6490::reference_of_collidable(e, crate::word_as(body))
                );
                if reference != 0 {
                    let player = e.mem.u32(PLAYER);
                    if reference
                        == typed_call!(
                            super::FAMILY,
                            0x0089_f4e0,
                            super::actor_p3::fn_0089f4e0(e, crate::word_as(player))
                        )
                    {
                        reset_contact(e, this, entry, vector);
                        return;
                    }
                }
            }
            index += 1;
        }
    });
}

// Typed from 008d12e0
/// The arrow's contact with `body` at `point` (normal `normal`), cdecl. For a body that
/// `004b5950` marks, the owner must be an `Actor` (`__RTDynamicCast`) whose slot 0x22C (with 0)
/// is false, whose process' slot 0x40C is 0 or 6, and whose slot 0x214 is neither 4 nor 9.
/// Bodies of `008cddb0`'s group and those owned by the player's reference (`0089f4e0`) are
/// ignored. The point and normal are copied (`00458620`, `004a3970`); group 1 makes a ground hit
/// (`008cc740`), an `Actor` that `008ace90` does not exclude an actor hit (`008cba30`), and
/// another owner a reference hit (`008cc730` with the owner and the object `004b5a80` gives for
/// the body's `004b59f0`).
pub fn contact_hit(e: &mut Engine, arrow: u32, body: u32, point: u32, normal: u32) {
    let reference = typed_call!(
        super::FAMILY,
        0x009c_69e0,
        super::run_009c6490::reference_of_collidable(e, crate::word_as(body))
    );
    let actor = e
        .call(
            0x00ec_43fb,
            &args![reference, 0u32, 0x0118_41ccu32, 0x0118_46d4u32, 0u32],
        )
        .u32();
    if typed_call!(
        crate::forms::FAMILY,
        0x004b_5950,
        crate::forms::operations::globalfunc_query_limit(e, crate::word_as(body))
    ) != 0
    {
        if actor == 0 || e.vcall(actor, 0x22c, &args![0u32]).bool() {
            return;
        }
        if typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor)) != 0 {
            let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
            if e.vcall(process, 0x40c, &[]).u32() != 0 {
                let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
                if e.vcall(process, 0x40c, &[]).u32() != 6 {
                    return;
                }
            }
        }
        if e.vcall(actor, 0x214, &[]).u32() == 4 || e.vcall(actor, 0x214, &[]).u32() == 9 {
            return;
        }
    }
    e.with_stack(0x28, |e, frame| {
        // The filter word, the normal and the point.
        let filter = frame.addr();
        let direction = frame.addr() + 4;
        let place = frame.addr() + 0x1c;
        let word = typed_call!(
            crate::dispatch::FAMILY,
            0x0043_b540,
            crate::dispatch::scene::handle_3d(e, crate::word_as(body))
        );
        typed_call!(
            crate::dispatch::FAMILY,
            0x008c_71b0,
            crate::dispatch::refs::store_word(e, crate::word_as(filter), crate::word_as(word))
        );
        let group = typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_3a20,
            crate::cell_refs::methods::bgsdecalmanager_get_shift(e, crate::word_as(filter))
        );
        if group
            == typed_call!(
                super::FAMILY,
                0x008c_ddb0,
                super::run_008caa70::cached_layer(e)
            )
        {
            return;
        }
        if reference != 0 {
            let player = e.mem.u32(PLAYER);
            if reference
                == typed_call!(
                    super::FAMILY,
                    0x0089_f4e0,
                    super::actor_p3::fn_0089f4e0(e, crate::word_as(player))
                )
            {
                return;
            }
        }
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, place));
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0045_8620,
            crate::cell_refs::tes_p2::fn_00458620(e, crate::word_as(place), crate::word_as(point))
        );
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, direction));
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_3970,
            crate::cell_refs::reference_lifecycle::bgsdecalmanager_initialize(
                e,
                crate::word_as(direction),
                crate::word_as(normal)
            )
        );
        if typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_3a20,
            crate::cell_refs::methods::bgsdecalmanager_get_shift(e, crate::word_as(filter))
        ) == 1
        {
            typed_call!(
                super::FAMILY,
                0x008c_c740,
                super::run_008caa70::hit_ground_record(
                    e,
                    crate::word_as(arrow),
                    crate::word_as(place),
                    crate::word_as(direction)
                )
            );
            return;
        }
        if reference == 0 {
            return;
        }
        if actor != 0
            && !(typed_call!(
                super::FAMILY,
                0x008a_ce90,
                super::actor_life_state::is_ghost(e, crate::word_as(actor))
            ) != 0)
        {
            typed_call!(
                super::FAMILY,
                0x008c_ba30,
                super::run_008caa70::hit_target(
                    e,
                    crate::word_as(arrow),
                    crate::word_as(place),
                    crate::word_as(direction),
                    crate::word_as(actor)
                )
            );
            return;
        }
        if actor == 0 {
            let owner = typed_call!(
                crate::forms::FAMILY,
                0x004b_59f0,
                crate::forms::operations::globalfunc_query_in_order(e, crate::word_as(body))
            );
            let object = typed_call!(
                crate::forms::FAMILY,
                0x004b_5a80,
                crate::forms::operations::globalfunc_query_3(e, crate::word_as(owner))
            );
            typed_call!(
                super::FAMILY,
                0x008c_c730,
                super::run_008caa70::nothing(
                    e,
                    crate::word_as(arrow),
                    crate::word_as(place),
                    crate::word_as(direction),
                    crate::word_as(reference),
                    crate::word_as(object)
                )
            );
        }
    });
}

// Typed from 008d14e0
/// The listener's contact callback: while its arrow is flying (state 0, `008ce390`) and not
/// tested out (`00440d80`), the contact goes to `008d12e0` with its body (+0x48), point
/// (`006815c0` on it) and normal (`00460140`).
pub fn arrow_contact(e: &mut Engine, this: Ptr, contact: u32) {
    let arrow = e.mem.u32(this.addr() + LISTENER_ARROW);
    if arrow == 0
        || typed_call!(
            super::FAMILY,
            0x008c_e390,
            super::run_008ce180::word_at_8c(e, crate::word_as(arrow))
        ) != 0
        || typed_call!(leaf::FAMILY, 0x0044_0d80, leaf::form_flag_20(e, arrow))
    {
        return;
    }
    let normal = typed_call!(
        crate::dispatch::FAMILY,
        0x0046_0140,
        crate::dispatch::refs::at_10(e, crate::word_as(contact))
    )
    .addr();
    let point = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, contact));
    let body = e.mem.u32(contact + 0x48);
    typed_call!(
        FAMILY,
        0x008d_12e0,
        contact_hit(e, arrow, body, point, normal)
    );
}

// Typed from 008d15d0
/// The `BSPlayerDistanceCheckController` constructor (RTTI of its vtable `010867fc`): the base
/// constructor `00a6d220`, the vtable, 0.0 at +0x34 and 0 at +0x38. Returns `this`.
pub fn construct_distance_controller(e: &mut Engine, this: Ptr) -> Ptr {
    let at = this.addr();
    engine_core::typed_call!(crate::nimain::FAMILY, 0x00a6_d220, crate::nimain::time_controller::construct(e, crate::word_as(this)); registers this);
    e.mem.set_u32(at, 0x0108_67fc);
    e.mem.set_u32(at + 0x34, 0.0f32.to_bits());
    e.mem.set_u32(at + 0x38, 0);
    this
}
