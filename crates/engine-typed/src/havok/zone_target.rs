//! `fallout shared/havok/bgszonetargetlistener`: the zone target listener, its entry list and the
//! derived zone entry. The listener keeps a list of target entries at +0x14 and a current one at
//! +0x14 of its own; entries are looked up by key, built in front of the list, walked and released.
//!
//! **Threads.** Havok's listeners are made, used and destroyed on the main thread:
//! `Threads::Main`. **Floats.** None.

use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::{args, typed_call, Engine};

use super::{run_0061fba0, FAMILY};

/// The listener's vtable (RTTI `.?AVBGSZoneTargetListener@@`).
const ZONE_LISTENER_VTABLE: u32 = 0x0104_d9e0;
/// The derived zone entry's vtable.
const ZONE_ENTRY_DERIVED_VTABLE: u32 = 0x0104_d9d8;

// Typed from 00620130
/// `BGSZoneTargetListener::RemoveTarget` (Xbox PDB): `thiscall`, `RET 4`. With a non-null target,
/// walks the node chain that starts at the listener's +4 list (`00726070`) and hands every node,
/// with the target, to `006206d0`; the next node is fetched (`00620180`) before the node is
/// handed over.
pub fn remove_target(e: &mut Engine, this: Ptr, target: Ptr) {
    if target.is_null() {
        return;
    }
    let mut node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, this));
    while node != 0 {
        let next = typed_call!(FAMILY, 0x0062_0180, next_target(e, Ptr::new(node)));
        typed_call!(
            FAMILY,
            0x0062_06d0,
            detach_target(e, this, Ptr::new(node), target)
        );
        node = next;
    }
}

// Typed from 0061ff30
/// Unnamed. `thiscall`, `RET 4`. With a non-null target: asks the target's member at +0x10
/// (`006207a0`) about the pointer `*(this + 0x14) + 0x10` (null when the listener has none),
/// stores the answer minus 0x10 (or null) back at `this + 0x14` and hands the target to
/// `0087e9b0`.
pub fn set_current_target(e: &mut Engine, this: Ptr, target: Ptr) {
    if target.is_null() {
        return;
    }
    let current = e.mem.u32(this.addr().wrapping_add(0x14));
    let key = if current == 0 {
        0
    } else {
        current.wrapping_add(0x10)
    };
    let embedded = Ptr::new(target.addr().wrapping_add(0x10));
    let found = typed_call!(FAMILY, 0x0062_07a0, unlink_target(e, embedded, key));
    let updated = if found == 0 {
        0
    } else {
        found.wrapping_sub(0x10)
    };
    e.mem.set_u32(this.addr().wrapping_add(0x14), updated);
    typed_call!(
        crate::ai::FAMILY,
        0x0087_e9b0,
        crate::ai::actor_core::free_block(e, crate::word_as(target))
    );
}

// Typed from 00620110
/// Stores the listener's vtable at +0 and hands `this` to `006201c0`, which clears the list.
pub fn listener_destructor_body(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), ZONE_LISTENER_VTABLE);
    typed_call!(FAMILY, 0x0062_01c0, clear_targets(e, this));
}

/// The shared body of `0061fc70` and `0061fd70`: looks the key up in the entry list at
/// `this + 0x14` (when the list is not null) and, when nothing is found, builds a new entry
/// (`derived` picks the constructor), fills it, links it in front of the previous head and makes
/// it the new head. Answers the entry found or built.
fn zone_entry_add_target_with(
    e: &mut Engine,
    this: Ptr,
    derived: bool,
    key: u32,
    second: u32,
    third: u32,
) -> u32 {
    let mut found = if e.mem.u32(this.addr().wrapping_add(0x14)) == 0 {
        0
    } else {
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0057_b730,
            crate::cell_refs::operations::tesobjectrefr_query_offset_5(
                e,
                crate::word_as(this),
                crate::word_as(key)
            )
        )
    };
    if found == 0 {
        let block = typed_call!(
            crate::cell_refs::FAMILY,
            0x0055_3300,
            crate::cell_refs::operations::tesobjectcell_query_argument_1(e, 0x50u32)
        );
        let entry = if block == 0 {
            0
        } else if derived {
            typed_call!(
                FAMILY,
                0x0061_fe70,
                zone_entry_derived_construct(e, Ptr::new(block), key, second)
            )
            .addr()
        } else {
            typed_call!(
                FAMILY,
                0x0061_fba0,
                run_0061fba0::target_entry_construct(e, Ptr::new(block), key, second)
            )
            .addr()
        };
        found = entry;
        typed_call!(
            FAMILY,
            0x0062_0760,
            update_link_flags(e, Ptr::new(entry.wrapping_add(0x10)), third, true)
        );
        let head = e.mem.u32(this.addr().wrapping_add(0x14));
        let previous = if head == 0 {
            0
        } else {
            head.wrapping_add(0x10)
        };
        typed_call!(
            crate::ai::FAMILY,
            0x006e_cd40,
            crate::ai::fields::combatprocedureattackmelee_write_u32_at_4(
                e,
                crate::word_as(entry.wrapping_add(0x10)),
                crate::word_as(previous)
            )
        );
        e.mem.set_u32(this.addr().wrapping_add(0x14), entry);
    }
    found
}

// Typed from 0061fc70
pub fn zone_entry_add_target(e: &mut Engine, this: Ptr, key: u32, second: u32, third: u32) -> u32 {
    zone_entry_add_target_with(e, this, false, key, second, third)
}

// Typed from 0061fd70
/// Unnamed: the body of `0061fc70` with the derived entry constructor (`0061fe70`) in place of
/// `0061fba0`. `thiscall`, `RET 0xC`.
pub fn zone_entry_add_target_derived(
    e: &mut Engine,
    this: Ptr,
    key: u32,
    second: u32,
    third: u32,
) -> u32 {
    zone_entry_add_target_with(e, this, true, key, second, third)
}

// Typed from 0061fe70
pub fn zone_entry_derived_construct(e: &mut Engine, this: Ptr, key: u32, second: u32) -> Ptr {
    typed_call!(
        FAMILY,
        0x0061_fba0,
        run_0061fba0::target_entry_construct(e, this, key, second)
    );
    e.mem.set_u32(this.addr(), ZONE_ENTRY_DERIVED_VTABLE);
    this
}

// Typed from 0061fea0
/// Unnamed. `fastcall` (`this` in `ECX`), plain `RET`. Walks the entries from `this + 0x14`:
/// takes each entry's following one (`0061fef0`) before handing the entry to `0087e9b0`, then
/// clears `this + 0x14`.
pub fn release_entries(e: &mut Engine, this: Ptr) {
    let mut node = e.mem.u32(this.addr().wrapping_add(0x14));
    while node != 0 {
        let next = typed_call!(FAMILY, 0x0061_fef0, next_entry(e, Ptr::new(node)));
        typed_call!(
            crate::ai::FAMILY,
            0x0087_e9b0,
            crate::ai::actor_core::free_block(e, crate::word_as(node))
        );
        node = next;
    }
    e.mem.set_u32(this.addr().wrapping_add(0x14), 0);
}

// Typed from 0061fef0
/// Unnamed (the decompiler's library match `UMSFreeVirtualProcessorRoot::SchedulerProxy` is not
/// its body). `thiscall`, plain `RET`. Asks `00726070` on `this + 0x10` and answers its result
/// minus 0x10, or null when it is null.
pub fn next_entry(e: &mut Engine, this: Ptr) -> u32 {
    let step = typed_call!(
        leaf::FAMILY,
        0x0072_6070,
        leaf::word_at_4(e, this.addr().wrapping_add(0x10))
    );
    if step == 0 {
        0
    } else {
        step.wrapping_sub(0x10)
    }
}

// Typed from 0061ffb0
pub fn listener_construct(e: &mut Engine, this: Ptr) -> Ptr {
    e.mem.set_u32(this.addr(), ZONE_LISTENER_VTABLE);
    e.mem.set_u32(this.addr().wrapping_add(4), 0);
    this
}

// Typed from 0061ffe0
pub fn small_entry_create(e: &mut Engine, _this: Ptr, key: u32, second: u32) -> u32 {
    let block = typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, 0x18u32)
    )
    .addr();
    if block == 0 {
        0
    } else {
        typed_call!(
            FAMILY,
            0x0061_fc10,
            run_0061fba0::zone_entry_construct(e, Ptr::new(block), key, second)
        )
        .addr()
    }
}

// Typed from 00620060
pub fn create_target_entry(e: &mut Engine, _this: Ptr, key: u32, second: u32) -> u32 {
    let block = typed_call!(
        crate::cell_refs::FAMILY,
        0x0055_3300,
        crate::cell_refs::operations::tesobjectcell_query_argument_1(e, 0x50u32)
    );
    if block == 0 {
        0
    } else {
        typed_call!(
            FAMILY,
            0x0061_fba0,
            run_0061fba0::target_entry_construct(e, Ptr::new(block), key, second)
        )
        .addr()
    }
}

// Typed from 006200e0
pub fn listener_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x0062_0110, listener_destructor_body(e, this));
    if flags & 1 != 0 {
        typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, crate::word_as(this))
        );
    }
    this
}

// Typed from 006201c0
/// Unnamed. `fastcall`, plain `RET`. Walks the nodes from `this + 4`: takes each node's
/// successor (`00620180`) and then destroys the node with `00620230` (flag 1), then clears
/// `this + 4`.
pub fn clear_targets(e: &mut Engine, this: Ptr) {
    let mut node = e.mem.u32(this.addr().wrapping_add(4));
    while node != 0 {
        let next = typed_call!(FAMILY, 0x0062_0180, next_target(e, Ptr::new(node)));
        // The exe tests the node again before destroying it; it is never null here.
        if node != 0 {
            typed_call!(FAMILY, 0x0062_0230, delete_zone_entry(e, Ptr::new(node), 1));
        }
        node = next;
    }
    e.mem.set_u32(this.addr().wrapping_add(4), 0);
}

// The embedded list starts one word into each entry. A null link stays null
// when translating between the two representations.
fn entry_from_link(link: u32) -> u32 {
    match link {
        0 => 0,
        address => address.wrapping_sub(4),
    }
}

// Typed from 00620810
pub fn find_link(e: &mut Engine, start: Ptr, key: u32) -> u32 {
    let mut at = start.addr();
    while at != 0 {
        let current = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, at));
        if current == key {
            return at;
        }
        at = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, at));
    }
    0
}

// Typed from 00620300
pub fn find_target_entry(e: &mut Engine, entry: Ptr, key: u32) -> u32 {
    let link = Ptr::new(entry.addr().wrapping_add(4));
    entry_from_link(typed_call!(FAMILY, 0x0062_0810, find_link(e, link, key)))
}

// Typed from 00620260
pub fn ensure_target_entry(e: &mut Engine, listener: Ptr, source: u32, key: u32) -> u32 {
    let slot = listener.addr().wrapping_add(4);
    let initial = Ptr::new(e.mem.u32(slot));
    if !initial.is_null() {
        let existing = typed_call!(FAMILY, 0x0062_0300, find_target_entry(e, initial, key));
        if existing != 0 {
            return existing;
        }
    }
    let entry = e.vcall(listener.addr(), 4, &args![source, key]).u32();
    // Creation can change the head, so link against the current list.
    let previous = match e.mem.u32(slot) {
        0 => 0,
        head => head.wrapping_add(4),
    };
    let member = Ptr::new(entry.wrapping_add(4));
    typed_call!(
        crate::ai::FAMILY,
        0x006e_cd40,
        crate::ai::fields::combatprocedureattackmelee_write_u32_at_4(e, member, previous)
    );
    e.mem.set_u32(slot, entry);
    entry
}

// Typed from 006205c0
pub fn assign_target_member(e: &mut Engine, entry: Ptr, value: u32) {
    let member = entry.addr().wrapping_add(32);
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_3f10,
        crate::cell_refs::decal_picks::fn_004a3f10(
            e,
            crate::word_as(member),
            crate::word_as(value)
        )
    );
}

// Typed from 00620720
pub fn initialize_link(e: &mut Engine, link: Ptr, key: u32, payload: u32) -> Ptr {
    for (offset, value) in [(12, key), (8, payload), (0, 0), (4, 0)] {
        e.mem.set_u32(link.addr().wrapping_add(offset), value);
    }
    link
}

// Typed from 00620760
pub fn update_link_flags(e: &mut Engine, link: Ptr, mask: u32, enabled: bool) {
    let current = e.mem.u32(link.addr());
    let updated = if enabled {
        current | mask
    } else {
        current & !mask
    };
    e.mem.set_u32(link.addr(), updated);
}

fn following_link(e: &mut Engine, address: u32) -> u32 {
    typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, address))
}

// Typed from 006207a0
pub fn unlink_target(e: &mut Engine, link: Ptr, head: u32) -> u32 {
    if head == link.addr() {
        return following_link(e, head);
    }
    let mut previous = head;
    while previous != 0 {
        let candidate = following_link(e, previous);
        if candidate == link.addr() {
            let successor = following_link(e, candidate);
            typed_call!(
                crate::ai::FAMILY,
                0x006e_cd40,
                crate::ai::fields::combatprocedureattackmelee_write_u32_at_4(
                    e,
                    Ptr::new(previous),
                    successor
                )
            );
            break;
        }
        previous = candidate;
    }
    head
}

// Typed from 00620180
pub fn next_target(e: &mut Engine, current: Ptr) -> u32 {
    entry_from_link(following_link(e, current.addr().wrapping_add(4)))
}

// Typed from 00620230
pub fn delete_zone_entry(e: &mut Engine, entry: Ptr, flags: u32) -> Ptr {
    typed_call!(
        FAMILY,
        0x0061_fc50,
        run_0061fba0::zone_entry_destroy(e, entry)
    );
    if flags & 1 != 0 {
        typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, entry)
        );
    }
    entry
}

// Typed from 006205e0
pub fn discard_target(e: &mut Engine, owner: Ptr, entry: u32) {
    if entry == 0 {
        return;
    }
    let slot = owner.addr().wrapping_add(4);
    let first = match e.mem.u32(slot) {
        0 => 0,
        address => address.wrapping_add(4),
    };
    let member = Ptr::new(entry.wrapping_add(4));
    let remaining = typed_call!(FAMILY, 0x0062_07a0, unlink_target(e, member, first));
    e.mem.set_u32(slot, entry_from_link(remaining));
    typed_call!(
        FAMILY,
        0x0062_0230,
        delete_zone_entry(e, Ptr::new(entry), 1)
    );
}

fn has_targets(e: &mut Engine, node: Ptr) -> bool {
    typed_call!(
        crate::scene::FAMILY,
        0x0082_5c00,
        crate::scene::frame::word_at_14(e, node)
    ) != 0
}

// Typed from 006206d0
pub fn detach_target(e: &mut Engine, owner: Ptr, node: Ptr, target: Ptr) {
    if target.is_null() {
        return;
    }
    if has_targets(e, node) {
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0057_b700,
            crate::cell_refs::operations::tesobjectrefr_invoke_in_order_3(e, node, target.addr())
        );
    }
    // The notification may have consumed the last target.
    if !has_targets(e, node) {
        typed_call!(FAMILY, 0x0062_05e0, discard_target(e, owner, node.addr()));
    }
}

// Typed from 00620680
pub fn detach_by_key(e: &mut Engine, owner: Ptr, key: u32, target: u32) -> u32 {
    let first = Ptr::new(e.mem.u32(owner.addr().wrapping_add(4)));
    if first.is_null() {
        return 0;
    }
    let entry = typed_call!(FAMILY, 0x0062_0300, find_target_entry(e, first, key));
    if entry != 0 {
        typed_call!(
            FAMILY,
            0x0062_06d0,
            detach_target(e, owner, Ptr::new(entry), Ptr::new(target))
        );
    }
    entry
}

// Typed from 006205a0
pub fn material_index(e: &mut Engine, shape: Ptr) -> u32 {
    let packed = e.mem.u32(shape.addr().wrapping_add(16));
    packed & 31
}

fn collision_refs(e: &mut Engine, pair: u32) -> [(u32, u32); 2] {
    let bodies = [
        e.mem.u32(pair.wrapping_add(32)),
        e.mem.u32(pair.wrapping_add(72)),
    ];
    let objects = bodies.map(|body| {
        typed_call!(
            crate::forms::FAMILY,
            0x004b_5820,
            crate::forms::file_records::get_av_object_for_collidable(e, Ptr::new(body))
        )
    });
    let refs = objects.map(|object| {
        typed_call!(
            crate::scene::FAMILY,
            0x0056_f930,
            crate::scene::helpers::reference_for_3d(e, object)
        )
    });
    [(refs[0], bodies[0]), (refs[1], bodies[1])]
}

fn pair_material(e: &mut Engine, contact: Ptr, pair: u32) -> Option<u32> {
    let parent = typed_call!(
        crate::forms::FAMILY,
        0x004b_5a80,
        crate::forms::operations::globalfunc_query_3(e, contact)
    );
    if parent == 0 {
        return None;
    }
    let owner = typed_call!(
        crate::scene::FAMILY,
        0x004a_e6a0,
        crate::scene::containers::proxy_list_count(e, Ptr::new(parent))
    );
    if owner == 0 {
        return None;
    }
    let source = e.vcall(owner, 0xcc, &[]).u32();
    let index = e.mem.u32(pair.wrapping_add(76));
    Some(if source == 0 || index == u32::MAX {
        typed_call!(FAMILY, 0x0062_05a0, material_index(e, Ptr::new(owner)))
    } else {
        e.vcall(source, 0xe0, &args![index]).u32()
    })
}

fn initialize_contact(e: &mut Engine, pair: Ptr, zone: u32, target: Ptr) {
    let data = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, pair));
    typed_call!(FAMILY, 0x0062_05c0, assign_target_member(e, target, data));
    let key = typed_call!(
        leaf::FAMILY,
        0x0044_ddc0,
        leaf::word_at_8(e, zone.wrapping_add(4))
    );
    let contact = Ptr::new(typed_call!(
        crate::forms::FAMILY,
        0x004b_59f0,
        crate::forms::operations::globalfunc_query_in_order(e, Ptr::new(key))
    ));
    e.with_stack(128, |e, frame| {
        // The aligned local vector is 0x50 bytes below the saved frame pointer.
        let aligned = (frame.addr() + 0x7f) & !15;
        let vector = aligned - 0x50;
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, vector));
        e.mem.set_u32(vector - 4, 36);
        if contact.is_null() {
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0053_8f40,
                crate::cell_refs::tesland::fn_00538f40(e, vector)
            );
        } else {
            let velocity = typed_call!(
                crate::collision::FAMILY,
                0x0056_0dc0,
                crate::collision::body::linear_velocity_of(e, contact)
            );
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x004a_3f10,
                crate::cell_refs::decal_picks::fn_004a3f10(
                    e,
                    crate::word_as(vector),
                    crate::word_as(velocity)
                )
            );
            if let Some(material) = pair_material(e, contact, pair.addr()) {
                typed_call!(
                    crate::task_queue::FAMILY,
                    0x0087_ce80,
                    crate::task_queue::interface::fn_0087ce80(e, target, material)
                );
            }
        }
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_d300,
            crate::cell_refs::havok_members::cinfo_set_position(e, target, Ptr::new(vector))
        );
    });
}

// Typed from 00620340
pub fn register_contact(
    e: &mut Engine,
    listener: Ptr,
    pair: Ptr,
    source: u32,
    destination: u32,
    flags: u32,
    derived: bool,
) -> u32 {
    let contacts = collision_refs(e, pair.addr());
    let body_for = |reference| {
        contacts
            .iter()
            .find(|(id, _)| *id == reference)
            .map_or(0, |(_, body)| *body)
    };
    let source_body = body_for(source);
    let target_body = body_for(destination);
    let zone = typed_call!(
        FAMILY,
        0x0062_0260,
        ensure_target_entry(e, listener, source, source_body)
    );
    if zone != 0 {
        let item = if derived {
            typed_call!(
                FAMILY,
                0x0061_fd70,
                zone_entry_add_target_derived(e, Ptr::new(zone), destination, target_body, flags)
            )
        } else {
            e.vcall(zone, 0, &args![destination, target_body, flags])
                .u32()
        };
        if item != 0 {
            initialize_contact(e, pair, zone, Ptr::new(item));
        }
    }
    zone
}
