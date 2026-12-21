//! `fallout/ai/run_009b7a20`: a projectile class's constructor and destructor pair and its
//! per-frame node update: the deleting destructor (`009b7a20`), the constructors (`009b7af0`,
//! `009b7a50`), the destructor (`009b7bc0`), the flag test it asks (`009b7c90`), the nine-flag
//! set-up (`009b7cc0`, whose JIP seam at `0x9b7e14` stays), the node update (`009b7e40`) and the
//! global key getter (`009b7cb0`).
//!
//! **Native.** Calls between these functions are this family's typed calls; the base class's
//! constructor and destructor, the object getter, the flag tests and the exe's helpers are other
//! addresses' calls, and the node slots are called through the slot, as the exe calls them. The
//! leaves (`0043d450`, `006815c0`, `00416870`) are the leaf family's typed calls.
//!
//! **Threads and floats.** The amount comparisons are x87 compares of a loaded float against
//! the exe's double zero, and the size and scale of the node update are x87 products and a
//! quotient at the running thread's precision, stored as floats. Main and the AI threads run
//! it alike.

use super::FAMILY;
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::x87::{x87_add, x87_div, x87_m32, x87_store32};
use engine_core::{args, typed_call, Engine};

/// `004f15a0` (`thiscall`, `RET 4`).
const SET_KIND: u32 = 0x004f_15a0;
/// The class's two vtables (+0 and +0x18), set by the constructor and the destructor.
const VTABLE: u32 = 0x0108_fa44;
const SECOND_VTABLE: u32 = 0x0108_fa38;

// Typed from 009b7a20
/// Unnamed in the engine map (`thiscall`, `RET 4`): the scalar deleting destructor. Runs the
/// destructor [`destruct`] and, for bit 0 of `flags`, `operator delete` on `this`. Returns
/// `this`.
pub fn deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x009b_7bc0, destruct(e, this));
    if flags & 1 != 0 {
        typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, crate::word_as(this))
        );
    }
    this
}

// Typed from 009b7af0
#[allow(clippy::too_many_arguments)]
pub fn construct_with(
    e: &mut Engine,
    this: Ptr,
    first: u32,
    second: u32,
    third: u32,
    point_x: u32,
    point_y: u32,
    point_z: u32,
    first_float: f32,
    second_float: f32,
) -> Ptr {
    typed_call!(
        super::FAMILY,
        0x009b_bef0,
        super::projectile::fn_009bbef0(
            e,
            crate::word_as(this),
            crate::word_as(first),
            crate::word_as(second),
            crate::word_as(third),
            crate::word_as(point_x),
            crate::word_as(point_y),
            crate::word_as(point_z),
            crate::word_as(engine_core::x87::x87_quiet_bits(first_float.to_bits())),
            crate::word_as(engine_core::x87::x87_quiet_bits(second_float.to_bits()))
        )
    );
    let base = this.addr();
    e.mem.set_u32(base, VTABLE);
    e.mem.set_u32(base.wrapping_add(0x18), SECOND_VTABLE);
    e.call(SET_KIND, &args![this, 0x3du32]);
    e.mem.set_u32(base.wrapping_add(0x150), 0);
    e.mem.set_u8(base.wrapping_add(0x154), 0);
    e.mem.set_u32(base.wrapping_add(0x158), 0.0f32.to_bits());
    e.mem.set_u32(base.wrapping_add(0x15c), 0.0f32.to_bits());
    this
}

// Typed from 009b7bc0
/// Unnamed in the engine map (`thiscall`, no stack word): the destructor. Sets the vtables
/// `0108fa44` (+0) and `0108fa38` (+0x18); when [`flag_test`] on the base object
/// (`004181e0`) answers nonzero and `0043fcd0` gives a node, asks the node (vtable slot +0x9c)
/// for the entry keyed by the word [`global_key`] returns; with an entry, calls vtable slot
/// +0xe8 of the entry's owner (`009611e0`) with the entry. Last, the base destructor
/// `009bc470`.
pub fn destruct(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.mem.set_u32(base, VTABLE);
    e.mem.set_u32(base.wrapping_add(0x18), SECOND_VTABLE);
    let object = typed_call!(
        crate::extra_data::FAMILY,
        0x0041_81e0,
        crate::extra_data::access::save_form(e, crate::word_as(this))
    );
    if typed_call!(FAMILY, 0x009b_7c90, flag_test(e, Ptr::new(object))) & 0xff != 0
        && typed_call!(
            crate::dispatch::FAMILY,
            0x0043_fcd0,
            crate::dispatch::scene::reference_3d(e, crate::word_as(this))
        )
        .addr()
            != 0
    {
        let node = typed_call!(
            crate::dispatch::FAMILY,
            0x0043_fcd0,
            crate::dispatch::scene::reference_3d(e, crate::word_as(this))
        )
        .addr();
        let key = typed_call!(FAMILY, 0x009b_7cb0, global_key(e));
        let entry = e.vcall(node, 0x9c, &args![key]).u32();
        if entry != 0 {
            let owner = typed_call!(
                super::FAMILY,
                0x0096_11e0,
                super::actor_frame::word_at_18(e, crate::word_as(entry))
            );
            e.vcall(owner, 0xe8, &args![entry]);
        }
    }
    typed_call!(
        super::FAMILY,
        0x009b_c470,
        super::projectile::fn_009bc470(e, crate::word_as(this))
    );
}

// Typed from 009b7c90
pub fn flag_test(e: &mut Engine, this: Ptr) -> u32 {
    typed_call!(crate::forms::FAMILY, 0x004f_d420, crate::forms::methods::has_flags(e, crate::word_as(this), 0x100u32); registers this, 0x100u32).u32()
}

/// The object `0044ddc0` is called on (`011f2250`).
const STATE_OWNER: u32 = 0x011f_2250;
/// `004fdf60` (`thiscall`, no stack word; unit `fallout shared/bgsprojectile`).
const FIRST_TEST: u32 = 0x004f_df60;
/// `0.0` (`double`) the amount is compared with.
const ZERO_DOUBLE: u32 = 0x0101_2060;

// Typed from 009b7cc0
/// Unnamed in the engine map (`thiscall`, no stack word): sets nine flags through
/// `005de0a0(mask, value)`. With `first` the low byte `004fdf60` gives on the base object
/// (`004181e0`), `second` 0 when `0044ddc0` on `011f2250` answers 4 and otherwise the low
/// byte of `009a7f80` on the base object, and `positive` whether the amount `00966980`
/// gives on the base object is above the `double` at `01012060` (ordered): mask 0x10 gets
/// `first`, 1 and 8 get `second`, 0x20 `first && second`, 2 `!first && second`, 0x40
/// `positive && !second`, 0x100 gets 1, 0x8000 `second == 0`, 0x2000 `second`. Then
/// `009bda10`. At `0x9b7e14` JIP's O4 (`bProjImpactDmgFix`) may replace the 0x8000 call.
pub fn set_nine_flags(e: &mut Engine, this: Ptr) {
    let in_state_four =
        typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, STATE_OWNER)) == 4;
    let object = typed_call!(
        crate::extra_data::FAMILY,
        0x0041_81e0,
        crate::extra_data::access::save_form(e, crate::word_as(this))
    );
    let first = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004f_df60,
        crate::forms::bgsprojectile::fn_004fdf60(e, crate::word_as(object))
    ))
    .u8();
    let second = if in_state_four {
        0u8
    } else {
        let object = typed_call!(
            crate::extra_data::FAMILY,
            0x0041_81e0,
            crate::extra_data::access::save_form(e, crate::word_as(this))
        );
        u8::from(typed_call!(
            super::FAMILY,
            0x009a_7f80,
            super::combat_utilities::los::is_projectile_lobbed(e, crate::word_as(object))
        ))
    };
    let object = typed_call!(
        crate::extra_data::FAMILY,
        0x0041_81e0,
        crate::extra_data::access::save_form(e, crate::word_as(this))
    );
    let amount = f64::from(typed_call!(
        super::FAMILY,
        0x0096_6980,
        super::playercharacter_p3::fn_00966980(e, crate::word_as(object))
    ));
    let zero: f64 = e.global(ZERO_DOUBLE);
    let positive = amount > zero;
    let flags: [(u32, u32); 9] = [
        (0x10, u32::from(first)),
        (1, u32::from(second)),
        (8, u32::from(second)),
        (0x20, u32::from(first != 0 && second != 0)),
        (2, u32::from(first == 0 && second != 0)),
        (0x40, u32::from(positive && second == 0)),
        (0x100, 1),
        (0x8000, u32::from(second == 0)),
        (0x2000, u32::from(second)),
    ];
    for (mask, value) in flags {
        // 009b7e14: JIP's O4 (`bProjImpactDmgFix`) replaces the 0x8000 call: the seam sets
        // the flag only for a flagged projectile base and never clears it (words: the
        // projectile, the value). One load while JIP is not installed.
        if mask == 0x8000
            && e.jip_patches() & engine_core::extend::jip_patches::PROJ_IMPACT_DMG_FIX != 0
            && e.site(0x009b_7e14, &[this.addr(), value]).is_some()
        {
            continue;
        }
        typed_call!(crate::scripts::FAMILY, 0x005d_e0a0, crate::scripts::methods::tesscriptfunctions_clear_offset_2(e, crate::word_as(this), crate::word_as(mask), crate::word_as(value)); words this, mask, value);
    }
    typed_call!(
        super::FAMILY,
        0x009b_da10,
        super::projectile::fn_009bda10(e, crate::word_as(this))
    );
}

const NODE_TEST_KEY: u32 = 0x011f_4428;

// Typed from 009b7e40
pub fn update_node(e: &mut Engine, this: Ptr) {
    let node = e.vcall(this.addr(), 0x1d0, &args![]).u32();
    if node == 0 {
        return;
    }
    if u8::from(typed_call!(
        crate::draw_f::FAMILY,
        0x0043_b300,
        crate::draw_f::helpers::is_kind_of(e, crate::word_as(NODE_TEST_KEY), crate::word_as(node))
    )) == 0
    {
        return;
    }
    typed_call!(
        crate::scene::FAMILY,
        0x0045_0f90,
        crate::scene::trees::set_app_culled(e, crate::word_as(node), 0u8)
    );
    let object = typed_call!(
        crate::extra_data::FAMILY,
        0x0041_81e0,
        crate::extra_data::access::save_form(e, crate::word_as(this))
    );
    let amount = f64::from(typed_call!(
        crate::pathing::FAMILY,
        0x006a_78f0,
        crate::pathing::navmesh_search::center_radius(e, crate::word_as(object))
    ));
    let zero: f64 = e.global(ZERO_DOUBLE);
    if amount > zero {
        if typed_call!(
            crate::multibound::FAMILY,
            0x0045_bc00,
            crate::multibound::getters::node_child(e, crate::word_as(node), 0u32)
        ) != 0
        {
            let value = u32::from(typed_call!(crate::cell_refs::FAMILY, 0x0044_4d00, crate::cell_refs::methods::modelloader_get_offset_2(e, crate::word_as(this), 0x10u32); registers this, 0x10u32).u8());
            let child = typed_call!(
                crate::dispatch::FAMILY,
                0x0043_b4a0,
                crate::dispatch::scene::child(e, crate::word_as(node), 0u32)
            )
            .addr();
            typed_call!(
                crate::scene::FAMILY,
                0x0045_0f90,
                crate::scene::trees::set_app_culled(
                    e,
                    crate::word_as(child),
                    crate::word_as(value)
                )
            );
        }
        if typed_call!(
            crate::multibound::FAMILY,
            0x0045_bc00,
            crate::multibound::getters::node_child(e, crate::word_as(node), 1u32)
        ) != 0
        {
            let value = u32::from(typed_call!(crate::cell_refs::FAMILY, 0x0044_4d00, crate::cell_refs::methods::modelloader_get_offset_2(e, crate::word_as(this), 0x10u32); registers this, 0x10u32).u8() == 0);
            let child = typed_call!(
                crate::dispatch::FAMILY,
                0x0043_b4a0,
                crate::dispatch::scene::child(e, crate::word_as(node), 1u32)
            )
            .addr();
            typed_call!(
                crate::scene::FAMILY,
                0x0045_0f90,
                crate::scene::trees::set_app_culled(
                    e,
                    crate::word_as(child),
                    crate::word_as(value)
                )
            );
        }
    }
    if typed_call!(crate::cell_refs::FAMILY, 0x0044_4d00, crate::cell_refs::methods::modelloader_get_offset_2(e, crate::word_as(this), 0x10u32); registers this, 0x10u32).u8() == 0 {
        return;
    }
    // The frame below `EBP`: offsets are `0x58 - k` for the exe's `[EBP - k]`.
    e.with_stack(0x58, |e, frame| {
        let at = |k: u32| frame.addr().wrapping_add(0x58).wrapping_sub(k);
        let bound = typed_call!(leaf::FAMILY, 0x0043_d450, leaf::world_bound(e, node));
        for word in 0..4u32 {
            let value = e.mem.u32(bound.wrapping_add(4 * word));
            e.mem.set_u32(at(0x1c).wrapping_add(4 * word), value);
        }
        let center = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, at(0x1c)));
        let transform = typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_c490,
            crate::cell_refs::fields::modelloader_member_address_at_58(e, crate::word_as(node))
        )
        .addr();
        typed_call!(
            crate::pathing::FAMILY,
            0x0043_9ef0,
            crate::pathing::point::subtract(
                e,
                crate::word_as(transform),
                crate::word_as(at(0x28)),
                crate::word_as(center)
            )
        );
        let length = f64::from(typed_call!(
            crate::pathing::FAMILY,
            0x0045_7990,
            crate::pathing::point::length(e, crate::word_as(at(0x28)))
        ));
        let radius = typed_call!(
            crate::scripts::FAMILY,
            0x0084_d030,
            crate::scripts::run::float_at_c(e, crate::word_as(at(0x1c)))
        );
        let size = x87_store32(x87_add(radius, length));
        let divisor = f64::from(typed_call!(
            super::FAMILY,
            0x0096_69c0,
            super::playercharacter_p3::fn_009669c0(e, crate::word_as(this))
        ));
        let scale = x87_store32(x87_div(x87_m32(size), divisor));
        let point = typed_call!(
            leaf::FAMILY,
            0x0041_6870,
            leaf::point3_new(e, at(0x44), 0u32, size, 0u32)
        );
        let point_x = e.mem.u32(point);
        let point_y = e.mem.u32(point.wrapping_add(4));
        let point_z = e.mem.u32(point.wrapping_add(8));
        typed_call!(
            super::FAMILY,
            0x009b_f370,
            super::projectile::fn_009bf370(
                e,
                crate::word_as(this),
                crate::word_as(scale),
                crate::word_as(point_x),
                crate::word_as(point_y),
                crate::word_as(point_z)
            )
        );
        typed_call!(
            super::FAMILY,
            0x009b_f470,
            super::projectile::projectile_sync_3d_with_reference(e, crate::word_as(this), 0u8, 1u8)
        );
        typed_call!(
            crate::game_update::FAMILY,
            0x0043_d410,
            crate::game_update::frame::update_data_new(
                e,
                crate::word_as(at(0x38)),
                crate::word_as(0u32),
                0u8,
                0u8
            )
        );
        e.vcall(node, 0xb8, &args![at(0x38)]);
    });
    let limit = f64::from(typed_call!(
        crate::forms::FAMILY,
        0x0050_8070,
        crate::forms::fields::read_f32_at_110(e, crate::word_as(this))
    ));
    let elapsed = f64::from(typed_call!(
        super::FAMILY,
        0x0097_9260,
        super::fields::read_f32_at_d4(e, crate::word_as(this))
    ));
    if elapsed < limit {
        typed_call!(
            crate::scene::FAMILY,
            0x0045_0f90,
            crate::scene::trees::set_app_culled(e, crate::word_as(node), 1u8)
        );
    }
}

/// The word [`global_key`] returns (`0x011c6278`).
const GLOBAL_KEY: u32 = 0x011c_6278;

// Typed from 009b7a50
pub fn construct(e: &mut Engine, this: Ptr, flag: u8) -> Ptr {
    let p = this.addr();
    typed_call!(
        super::FAMILY,
        0x009b_bc70,
        super::projectile::projectile_ctor(e, crate::word_as(this), u32::from(flag))
    );
    e.mem.set_u32(p, VTABLE);
    e.mem.set_u32(p.wrapping_add(0x18), SECOND_VTABLE);
    e.call(SET_KIND, &args![this, 0x3du32]);
    e.mem.set_u32(p.wrapping_add(0x150), 0);
    e.mem.set_u8(p.wrapping_add(0x154), 0);
    e.mem.set_u32(p.wrapping_add(0x158), 0.0f32.to_bits());
    e.mem.set_u32(p.wrapping_add(0x15c), 0.0f32.to_bits());
    this
}

// Typed from 009b7cb0
/// Unnamed in the engine map (no words): the word at `0x011c6278`.
pub fn global_key(e: &mut Engine) -> u32 {
    e.mem.u32(GLOBAL_KEY)
}
