//! Native conversions for the non-pathing files of batch `unplaced-a-011` (`run_0076b6a0`,
//! `run_0076baa0`, `run_007acb30`, `run_007b52a0`, `run_007b5370`, `run_007cb330`, `run_007d6e60`,
//! and `run_007d6e90`): hacking-menu chain nodes, `HUDMainMenu` and `StartMenu` constructors,
//! HUD sorted-list helpers, deleting destructor, string uppercasing, doubly-linked list
//! helpers, a global byte getter, and a virtual slot `+0x14` forwarder.
//!
//! **Threads and floats.** Part of the `dispatch` family (`Threads::Both`). None of these 20
//! functions performs floating-point arithmetic (the two menu constructors only store literal
//! `0.0f32` words).

use super::{forward, menu_lifetime, refs, tile_graph, FAMILY};
use crate::{ai, animation, cell_refs, crt, extra_data, forms, game_update, interface, scene};
use engine_core::typed::leaf;
use engine_core::{args, entry, typed_call, AbiFn, Engine, Ptr};

const HUD_SORTED_LIST: u32 = 0x011d_970c;
const HUD_COMPARE: u32 = 0x0076_bb00;
const HUD_MAIN_MENU_VTABLE: u32 = 0x0107_2df4;
const HUD_TIMER_OBJECT: u32 = 0x011f_6394;
const HUD_START_SAMPLE: u32 = 0x011d_96ac;
const TES_SINGLETON_011D8A38: u32 = 0x011d_8a38;
const START_MENU_VTABLE: u32 = 0x0107_6d1c;
const ENABLED_TRAIT_STR: u32 = 0x0107_0244;
const START_MENU_GLOBAL: u32 = 0x011d_aab4;
const GLOBAL_FLAG_011A0294: u32 = 0x011a_0294;

// Typed from 0076b6a0
/// Pushes a copy of `this` onto the linked chain at `+0x0c` before assigning `other` (`thiscall`),
/// skipping entirely when `other`'s first word is zero and skipping the node allocation when
/// `0076a3b0(this, 0)` returns false.
pub fn hacking_chain_push_and_assign(e: &mut Engine, this: Ptr, other: Ptr) {
    if typed_call!(FAMILY, 0x0076_b780, first_word_equals(e, other, 0u32)) {
        return;
    }
    if typed_call!(
        interface::FAMILY,
        0x0076_a3b0,
        interface::methods::hackingmenu_get(e, this, 0u32)
    ) {
        let block = typed_call!(
            crt::FAMILY,
            0x0040_1000,
            crt::crt_a::operator_new(e, 0x10u32)
        );
        let node = if !block.is_null() {
            typed_call!(
                FAMILY,
                0x0076_b900,
                chain_node_copy_construct(e, block, this.addr())
            )
            .addr()
        } else {
            0
        };
        let head = e.mem.u32(this.addr().wrapping_add(0xc));
        e.mem.set_u32(node.wrapping_add(0xc), head);
        e.mem.set_u32(this.addr().wrapping_add(0xc), node);
    }
    typed_call!(
        extra_data::FAMILY,
        0x0041_8900,
        extra_data::access::sound_handle_copy(e, this.addr(), other.addr())
    );
}

// Typed from 0076b780
/// Returns `true` when `value` equals the first dword at `this` (`00559450`) (`thiscall`).
pub fn first_word_equals(e: &mut Engine, this: Ptr, value: u32) -> bool {
    value == typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, this))
}

// Typed from 0076b7a0
/// Tears down the singly-linked chain rooted at `this + 0x0c` by unlinking and deleting each node
/// (`0076b870(node, 1)`), then resets `this` from a default-constructed 0x0c-byte local (`thiscall`).
pub fn chain_node_clear(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    while e.mem.u32(base.wrapping_add(0xc)) != 0 {
        let head = e.mem.u32(base.wrapping_add(0xc));
        let next = e.mem.u32(head.wrapping_add(0xc));
        e.mem.set_u32(head.wrapping_add(0xc), 0);
        let current = e.mem.u32(base.wrapping_add(0xc));
        if current != 0 {
            typed_call!(
                FAMILY,
                0x0076_b870,
                chain_node_deleting_destructor(e, Ptr::new(current), 1u32)
            );
        }
        e.mem.set_u32(base.wrapping_add(0xc), next);
    }
    e.with_stack(0xc, |e, local| {
        let built = typed_call!(
            cell_refs::FAMILY,
            0x0057_bd10,
            cell_refs::lifecycle::tesobjectrefr_initialize_field_4(e, local, 0u32)
        );
        typed_call!(
            extra_data::FAMILY,
            0x0041_8900,
            extra_data::access::sound_handle_copy(e, base, built.addr())
        );
        typed_call!(FAMILY, 0x0048_3710, refs::nothing_1(e, local.addr()));
    });
}

// Typed from 0076b870
/// Scalar deleting destructor for a chain node (`thiscall`): runs `0076b8a0`, then deletes `this`
/// when bit 0 of `flags` is set.
pub fn chain_node_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x0076_b8a0, chain_node_destruct(e, this));
    if flags & 1 != 0 {
        typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, crate::word_as(this))
        );
    }
    this
}

// Typed from 0076b8a0
/// Destroys a chain node (`thiscall`): clears its chain via `0076b7a0`, then calls the empty base
/// destructor `00483710`.
pub fn chain_node_destruct(e: &mut Engine, this: Ptr) {
    typed_call!(FAMILY, 0x0076_b7a0, chain_node_clear(e, this));
    typed_call!(FAMILY, 0x0048_3710, refs::nothing_1(e, this.addr()));
}

// Typed from 0076b900
/// Copy-constructs a chain node (`thiscall`): copies payload from `source` via `00418900` and
/// clears the next link at `+0x0c`.
pub fn chain_node_copy_construct(e: &mut Engine, this: Ptr, source: u32) -> Ptr {
    typed_call!(
        extra_data::FAMILY,
        0x0041_8900,
        extra_data::access::sound_handle_copy(e, this.addr(), source)
    );
    e.mem.set_u32(this.addr().wrapping_add(0xc), 0);
    this
}

// Typed from 0076b930
/// Default-constructs a chain node (`thiscall`): runs `0057bd10(this, 0)` and zeroes `+0x0c`.
pub fn chain_node_construct(e: &mut Engine, this: Ptr) -> Ptr {
    typed_call!(
        cell_refs::FAMILY,
        0x0057_bd10,
        cell_refs::lifecycle::tesobjectrefr_initialize_field_4(e, this, 0u32)
    );
    e.mem.set_u32(this.addr().wrapping_add(0xc), 0);
    this
}

// Typed from 0076baa0
/// Inserts `element` into the HUD list at `011d970c` via `005ae3d0`, then sorts it with
/// `0076bb00` (`cdecl`).
pub fn hud_list_insert_alt_and_sort(e: &mut Engine, element: u32) {
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), element);
        typed_call!(
            crate::forms::FAMILY,
            0x005a_e3d0,
            crate::forms::unplaced_a_005::creature_notes_misc::simple_list_prepend(
                e,
                Ptr::new(HUD_SORTED_LIST),
                slot
            )
        );
    });
    typed_call!(
        FAMILY,
        0x0083_fd60,
        super::unplaced_b_g1::vats_camera::bs_simple_list_sort(
            e,
            Ptr::new(HUD_SORTED_LIST),
            HUD_COMPARE
        )
    );
}

// Typed from 0076bad0
/// Inserts `element` into the HUD list at `011d970c` via `00905820`, then sorts it with
/// `0076bb00` (`cdecl`).
pub fn hud_list_insert_and_sort(e: &mut Engine, element: u32) {
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), element);
        typed_call!(
            ai::FAMILY,
            0x0090_5820,
            ai::actor_state::highprocess_update_operator_new(e, Ptr::new(HUD_SORTED_LIST), slot)
        );
    });
    typed_call!(
        FAMILY,
        0x0083_fd60,
        super::unplaced_b_g1::vats_camera::bs_simple_list_sort(
            e,
            Ptr::new(HUD_SORTED_LIST),
            HUD_COMPARE
        )
    );
}

// Typed from 0076bb00
/// Compares two HUD list entries by their signed 32-bit field at `+0x214`, returning `1`, `-1`,
/// or `0` (`cdecl`).
pub fn hud_list_compare(e: &mut Engine, first: Ptr, second: Ptr) -> i32 {
    let a = e.mem.i32(first.addr().wrapping_add(0x214));
    let b = e.mem.i32(second.addr().wrapping_add(0x214));
    if a > b {
        1
    } else if a < b {
        -1
    } else {
        0
    }
}

// Typed from 0076bb40
/// Constructs `HUDMainMenu` (`thiscall`): initializes `Menu`, installs vtable `01072df4`,
/// constructs embedded members, zeroes `0x158` bytes at `+0x28`, samples the timer twice, sets
/// the visibility mask at `+0x1c0`, and initializes scalar fields.
pub fn hud_main_menu_construct(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    typed_call!(
        FAMILY,
        0x00a1_c4a0,
        menu_lifetime::construct(e, crate::word_as(base))
    );
    e.mem.set_u32(base, HUD_MAIN_MENU_VTABLE);
    typed_call!(
        ai::FAMILY,
        0x0096_a2d0,
        ai::playercharacter_p4::fn_0096a2d0(e, Ptr::new(base.wrapping_add(0x18c)))
    );
    typed_call!(
        interface::FAMILY,
        0x0077_f970,
        interface::components::hudmainmenu_construct(e, Ptr::new(base.wrapping_add(0x198)))
    );
    typed_call!(
        extra_data::FAMILY,
        0x0041_a250,
        extra_data::access::sound_handle_init(e, base.wrapping_add(0x1ac))
    );
    typed_call!(
        leaf::FAMILY,
        0x0068_15c0,
        leaf::same_word(e, base.wrapping_add(0x1c8))
    );
    typed_call!(
        FAMILY,
        0x0076_bda0,
        hud_member_construct(e, Ptr::new(base.wrapping_add(0x224)))
    );
    for offset in [0x258u32, 0x264, 0x26c] {
        typed_call!(
            ai::FAMILY,
            0x0096_a2d0,
            ai::playercharacter_p4::fn_0096a2d0(e, Ptr::new(base.wrapping_add(offset)))
        );
    }
    typed_call!(
        crt::FAMILY,
        0x0040_3d30,
        crt::mem::memset_wrapper(e, Ptr::new(base.wrapping_add(0x28)), 0i32, 0x158u32)
    );
    e.mem.set_u32(base.wrapping_add(0x184), 0);
    e.mem.set_u32(base.wrapping_add(0x188), 0);
    e.mem.set_u32(base.wrapping_add(0x1b8), 0);
    e.mem.set_u32(base.wrapping_add(0x21c), 0);
    e.mem.set_u32(base.wrapping_add(0x244), 0);
    let first_sample = typed_call!(
        scene::FAMILY,
        0x0082_5c00,
        scene::frame::word_at_14(e, Ptr::new(HUD_TIMER_OBJECT))
    );
    e.mem.set_u32(base.wrapping_add(0x248), first_sample);
    e.mem.set_u32(base.wrapping_add(0x24c), u32::MAX);
    e.mem.set_u32(base.wrapping_add(0x250), u32::MAX);
    let extra = typed_call!(
        cell_refs::FAMILY,
        0x0045_4af0,
        cell_refs::tes::fn_00454af0(e, TES_SINGLETON_011D8A38)
    );
    let mask = if extra != 0 { 0x40 } else { 0 } | 0x0001_ffbf;
    e.mem.set_u32(base.wrapping_add(0x1c0), mask);
    e.mem.set_u32(base.wrapping_add(0x1c4), 4);
    e.mem.set_u8(base.wrapping_add(0x254), 0);
    let second_sample = typed_call!(
        scene::FAMILY,
        0x0082_5c00,
        scene::frame::word_at_14(e, Ptr::new(HUD_TIMER_OBJECT))
    );
    e.mem.set_u32(HUD_START_SAMPLE, second_sample);
    e.mem.set_u8(base.wrapping_add(0x1fc), 0);
    e.mem.set_u32(base.wrapping_add(0x200), 0);
    e.mem.set_u32(base.wrapping_add(0x274), 0);
    e.mem.set_u8(base.wrapping_add(0x204), 0);
    e.mem.set_u32(base.wrapping_add(0x194), 0);
    e.mem.set_u32(base.wrapping_add(0x1a8), 0);
    e.mem.set_u8(base.wrapping_add(0x205), 0);
    e.mem.set_u8(base.wrapping_add(0x260), 0);
    e.mem.set_u8(base.wrapping_add(0x261), 0);
    e.mem.set_u32(base.wrapping_add(0x20c), 0);
    this
}

// Typed from 0076bda0
/// Constructs the `HUDMainMenu` member at `+0x224` (`thiscall`): reads the tick/thread word via
/// `00457fe0`, passes it to `00aa50f0(this, value)`, and returns `this`.
pub fn hud_member_construct(e: &mut Engine, this: Ptr) -> Ptr {
    let value = typed_call!(
        game_update::FAMILY,
        0x0045_7fe0,
        game_update::readers::ticks(e)
    );
    typed_call!(
        crate::bs_core::FAMILY,
        0x00aa_50f0,
        crate::bs_core::timer_state::fn_00aa50f0(e, this, value)
    );
    this
}

// Typed from 007acb30
/// Scalar deleting destructor (`thiscall`): runs `007fed10` on `this`, then deletes `this` when
/// bit 0 of `flags` is set.
pub fn rendered_race_sex_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(
        interface::FAMILY,
        0x007f_ed10,
        interface::menu_navigation::fo_rendered_menu_race_sex_destruct(e, this)
    );
    if flags & 1 != 0 {
        typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, crate::word_as(this))
        );
    }
    this
}

// Typed from 007b52a0
/// Converts a non-null `BSStringT` buffer at `this + 0` to uppercase in place via `00730490`
/// (`_strupr_s` wrapper) using capacity `u16_at_4 + 1` (`thiscall`).
pub fn bs_string_to_upper(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    if e.mem.u32(base) != 0 {
        let len_plus_one = u32::from(e.mem.u16(base.wrapping_add(4))).wrapping_add(1);
        let ptr = e.mem.u32(base);
        typed_call!(
            interface::FAMILY,
            0x0073_0490,
            interface::barter_menu::fn_00730490(e, ptr, len_plus_one)
        );
    }
}

// Typed from 007b5300
/// Returns the dword at `node + 4`, or 0 when `node` is null (`thiscall`, unused `this`).
pub fn list_node_item(e: &mut Engine, _unused_this: Ptr, node: Ptr) -> u32 {
    if node.is_null() {
        0
    } else {
        e.mem.u32(node.addr().wrapping_add(4))
    }
}

// Typed from 007b5370
/// Returns the address of the tail node's item field (`*(this + 4) + 8`) (`thiscall`).
pub fn list_tail_item_ptr(e: &mut Engine, this: Ptr) -> u32 {
    e.mem.u32(this.addr().wrapping_add(4)).wrapping_add(8)
}

// Typed from 007b5390
/// Pops the head node of a doubly-linked list (`head` at `+0`, `tail` at `+4`, `count` at `+8`),
/// clears the new head's `prev` link (or `tail` if empty), frees the popped node via `004a49e0`,
/// decrements `count`, and returns the node's item word (`thiscall`).
pub fn list_pop_head(e: &mut Engine, this: Ptr) -> u32 {
    let list = this.addr();
    let head = e.mem.u32(list);
    let next = e.mem.u32(e.mem.u32(list));
    e.mem.set_u32(list, next);
    if e.mem.u32(list) != 0 {
        let new_head = e.mem.u32(list);
        e.mem.set_u32(new_head.wrapping_add(4), 0);
    } else {
        e.mem.set_u32(list.wrapping_add(4), 0);
    }
    let item = e.mem.u32(head.wrapping_add(8));
    typed_call!(
        forms::FAMILY,
        0x004a_49e0,
        forms::methods::update_list_free_node(e, this, head)
    );
    let count = e.mem.u32(list.wrapping_add(8)).wrapping_sub(1);
    e.mem.set_u32(list.wrapping_add(8), count);
    item
}

// Typed from 007cb330
/// Constructs `StartMenu` (`thiscall`): initializes `Menu`, sets vtable `01076d1c`, constructs its
/// seven embedded list/member fields, registers `"_enabled"` at `+0x1d0`, zeroes `0x5c` bytes at
/// `+0x28`, initializes scalar fields and global `011daab4`, and invokes `0070bbe0` on `BSAudio`.
pub fn start_menu_construct(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    typed_call!(
        FAMILY,
        0x00a1_c4a0,
        menu_lifetime::construct(e, crate::word_as(base))
    );
    e.mem.set_u32(base, START_MENU_VTABLE);
    for offset in [0x84u32, 0xb4, 0xe4, 0x114] {
        typed_call!(
            interface::FAMILY,
            0x007c_b540,
            interface::lifecycle::startmenu_option_list_box(e, Ptr::new(base.wrapping_add(offset)))
        );
    }
    typed_call!(
        interface::FAMILY,
        0x0076_42f0,
        interface::lifecycle::dialogmenu_construct(e, Ptr::new(base.wrapping_add(0x144)))
    );
    typed_call!(
        interface::FAMILY,
        0x007d_7c60,
        interface::components::list_box_file_entry_construct(e, Ptr::new(base.wrapping_add(0x174)))
    );
    typed_call!(
        animation::FAMILY,
        0x0063_3c90,
        animation::queued::pointer_init(e, Ptr::new(base.wrapping_add(0x1b8)), Ptr::new(0))
    );
    let trait_id = typed_call!(
        FAMILY,
        0x00a0_0940,
        tile_graph::add_user_trait(e, Ptr::new(ENABLED_TRAIT_STR), -1i32)
    );
    e.mem.set_u32(
        base.wrapping_add(0x1d0),
        u32::from_ne_bytes(trait_id.to_ne_bytes()),
    );
    typed_call!(
        crt::FAMILY,
        0x0040_3d30,
        crt::mem::memset_wrapper(e, Ptr::new(base.wrapping_add(0x28)), 0i32, 0x5cu32)
    );
    e.mem.set_u32(base.wrapping_add(0x1a8), 0);
    e.mem.set_u32(base.wrapping_add(0x1a4), 0);
    e.mem.set_u32(base.wrapping_add(0x1ac), 0);
    e.mem.set_u32(base.wrapping_add(0x1b0), 0);
    e.mem.set_u32(base.wrapping_add(0x1c4), 0);
    e.mem.set_u32(base.wrapping_add(0x1c0), 0);
    e.mem.set_u32(base.wrapping_add(0x1bc), 0);
    e.mem.set_u32(base.wrapping_add(0x1c8), 0xff);
    e.mem.set_u32(base.wrapping_add(0x1cc), 0);
    e.mem.set_u32(START_MENU_GLOBAL, 0);
    e.mem.set_u32(base.wrapping_add(0x1b4), 0);
    let audio = typed_call!(
        game_update::FAMILY,
        0x0045_3a70,
        game_update::readers::audio(e)
    );
    typed_call!(FAMILY, 0x0070_bbe0, forward::forward_13(e, Ptr::new(audio)));
    this
}

// Typed from 007d6e60
/// Reads the global flag byte at `011a0294` (`cdecl`).
pub fn global_flag_011a0294(e: &mut Engine) -> u8 {
    e.global(GLOBAL_FLAG_011A0294)
}

// Typed from 007d6e90
/// Dispatches virtual slot `+0x14` on `this` with `(0, 0)` and returns its dword result
/// (`thiscall`).
pub fn vcall_slot_14_zero_zero(e: &mut Engine, this: Ptr) -> u32 {
    e.vcall(this.addr(), 0x14, &args![0u32, 0u32]).u32()
}

/// Native entries for the non-pathing functions of batch `unplaced-a-011`.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0076_b6a0, hacking_chain_push_and_assign(Ptr, Ptr)),
        entry!(0x0076_b780, first_word_equals(Ptr, u32) -> bool),
        entry!(0x0076_b7a0, chain_node_clear(Ptr)),
        entry!(0x0076_b870, chain_node_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x0076_b8a0, chain_node_destruct(Ptr)),
        entry!(0x0076_b900, chain_node_copy_construct(Ptr, u32) -> Ptr),
        entry!(0x0076_b930, chain_node_construct(Ptr) -> Ptr),
        entry!(0x0076_baa0, hud_list_insert_alt_and_sort(u32)),
        entry!(0x0076_bad0, hud_list_insert_and_sort(u32)),
        entry!(0x0076_bb00, hud_list_compare(Ptr, Ptr) -> i32),
        entry!(0x0076_bb40, hud_main_menu_construct(Ptr) -> Ptr),
        entry!(0x0076_bda0, hud_member_construct(Ptr) -> Ptr),
        entry!(0x007a_cb30, rendered_race_sex_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x007b_52a0, bs_string_to_upper(Ptr)),
        entry!(0x007b_5300, list_node_item(Ptr, Ptr) -> u32),
        entry!(0x007b_5370, list_tail_item_ptr(Ptr) -> u32),
        entry!(0x007b_5390, list_pop_head(Ptr) -> u32),
        entry!(0x007c_b330, start_menu_construct(Ptr) -> Ptr),
        entry!(0x007d_6e60, global_flag_011a0294() -> u8),
        entry!(0x007d_6e90, vcall_slot_14_zero_zero(Ptr) -> u32),
    ]
}
