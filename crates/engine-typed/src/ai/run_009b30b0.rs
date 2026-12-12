//! `fallout/ai/run_009b30b0`: flame and grenade projectile set-up and comparison: the value
//! comparison through slot 3 (`009b30b0`), that value's getter (`009b3100`), the constant 2
//! (`009b3120`), the deleting destructors of the flame projectile's base (`009b3130`) and of the
//! Havok object (`009b3490`), the `FlameProjectile` constructors (`009b3160`, `009b31f0`), its
//! flag set-up (`009b32b0`), its rotation and extent step (`009b3320`) and the impact list's
//! clear (`009b3400`).
//!
//! **Native.** The calls between these functions are this family's typed calls; everything
//! else is another address's call or a virtual call through a slot, as the exe makes it.
//!
//! **Threads and floats.** Most floats are moved or compared (a load that quiets a signalling
//! NaN, the extent's product, the translation's rotation product), done with the x87 steps of
//! the translation at the running thread's precision. Main and the AI threads run it alike.

use super::{run_009b36f0, run_009bb940, FAMILY};
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::x87::{x87_mul, x87_quiet, x87_quiet_bits, x87_store32};
use engine_core::{args, typed_call, Engine};

/// The getter `009b3100` reads through (`00560d30`): given the member at `this + 0x10` and an
/// index, it returns the address of a `float`.
const FLOAT_SLOT_GETTER: u32 = 0x0056_0d30;
/// `00622570`: called with the result object and a `bool` (one stack word).
const RESULT_FROM_BOOL: u32 = 0x0062_2570;
/// The `FlameProjectile` vtables (RTTI `.?AVFlameProjectile@@`): at `+0` and at `+0x18`.
const FLAME_VTABLE: u32 = 0x0108_f2f4;
const FLAME_SECOND_VTABLE: u32 = 0x0108_f2e8;
/// `004f15a0` (unnamed): `thiscall`, one word (`RET 4`), given 0x40.
const SET_KIND: u32 = 0x004f_15a0;
/// `005de0a0` (unnamed, `tesscriptfunctions` per the engine map): `thiscall`, two words
/// (`RET 8`): a flag mask and whether to set it.
const SET_FLAG: u32 = 0x005d_e0a0;
/// `NiMatrix3::Inverse` (`004b45b0`, Xbox PDB): `thiscall`, one word (`RET 4`).
const MATRIX_INVERSE: u32 = 0x004b_45b0;
/// `NiMatrix3::operator*` (`0043f8d0`, engine map `NiMatrix3::operatorP`): `thiscall`,
/// two words (`RET 8`).
const MATRIX_MULTIPLY: u32 = 0x0043_f8d0;
/// The `double` the extent is scaled by (`0x0106b9e8`, the float 0.9 widened).
const EXTENT_SCALE: u32 = 0x0106_b9e8;

// Typed from 009b30b0
/// Compares the values [`slot_3`] reads from `this` and from `other`: sets up `result` through
/// `00622570` with `other's > this's` (false when either is a NaN: `FCOMP`, then
/// `TEST AH,0x41`), and returns `result`. Two stack words (`result`, `other`), `RET 8`.
pub fn compare_slot_3(e: &mut Engine, this: Ptr, result: Ptr, other: Ptr) -> Ptr {
    let mine = f64::from(typed_call!(FAMILY, 0x009b_3100, slot_3(e, this)));
    let theirs = f64::from(typed_call!(FAMILY, 0x009b_3100, slot_3(e, other)));
    let greater = theirs > mine;
    e.call(RESULT_FROM_BOOL, &args![result, u32::from(greater)]);
    result
}

// Typed from 009b3100
pub fn slot_3(e: &mut Engine, this: Ptr) -> f32 {
    let slot = e
        .call(FLOAT_SLOT_GETTER, &args![this.byte_add(0x10), 3u32])
        .u32();
    x87_quiet(e.mem.f32(slot))
}

// Typed from 009b3120
/// A virtual that returns the constant 2 (`ECX` only, no stack words).
pub fn constant_two(_e: &mut Engine, _this: Ptr) -> u32 {
    2
}

// Typed from 009b3130
pub fn flame_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x009b_3f80, run_009b36f0::base_destruct(e, this));
    if flags & 1 != 0 {
        typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, crate::word_as(this))
        );
    }
    this
}

// Typed from 009b3490
pub fn havok_object_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x009b_b940, run_009bb940::release_object(e, this));
    if flags & 1 != 0 {
        typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, crate::word_as(this))
        );
    }
    this
}

/// The part both `FlameProjectile` constructors share after the base constructor: the two
/// vtables, `004f15a0` with 0x40, and 0.0 in the floats at `+0x150` and `+0x154`.
fn finish_construct(e: &mut Engine, this: Ptr) {
    let p = this.addr();
    e.mem.set_u32(p, FLAME_VTABLE);
    e.mem.set_u32(p.wrapping_add(0x18), FLAME_SECOND_VTABLE);
    e.call(SET_KIND, &args![this, 0x40u32]);
    e.mem.set_u32(p.wrapping_add(0x150), 0.0f32.to_bits());
    e.mem.set_u32(p.wrapping_add(0x154), 0.0f32.to_bits());
}

// Typed from 009b3160
/// `FlameProjectile`'s constructor (unnamed in the engine map; `thiscall`, `RET 4`):
/// `Projectile::Projectile` (`009bbc70`) with the byte `flag`, then its vtables and fields
/// ([`finish_construct`]). Returns `this`.
pub fn flame_construct(e: &mut Engine, this: Ptr, flag: u8) -> Ptr {
    typed_call!(
        FAMILY,
        0x009b_bc70,
        super::projectile::projectile_ctor(e, crate::word_as(this), u32::from(flag))
    );
    finish_construct(e, this);
    this
}

// Typed from 009b31f0
/// `FlameProjectile`'s other constructor (unnamed in the engine map; `thiscall`,
/// `RET 0x20`): the `Projectile` constructor `009bbef0` with the three words, the point
/// (three words, by value) and the two floats (copied through `FLD`/`FSTP`), then its
/// vtables and fields ([`finish_construct`]). Returns `this`.
#[allow(clippy::too_many_arguments)]
pub fn flame_construct_with(
    e: &mut Engine,
    this: Ptr,
    first: u32,
    second: u32,
    third: u32,
    point_x: u32,
    point_y: u32,
    point_z: u32,
    float_a: f32,
    float_b: f32,
) -> Ptr {
    typed_call!(
        FAMILY,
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
            crate::word_as(x87_quiet_bits(float_a.to_bits())),
            crate::word_as(x87_quiet_bits(float_b.to_bits()))
        )
    );
    finish_construct(e, this);
    this
}

// Typed from 009b32b0
pub fn flame_set_flags(e: &mut Engine, this: Ptr) {
    for (mask, set) in [
        (0x10u32, 0u32),
        (0x1, 0),
        (0x2, 0),
        (0x8, 1),
        (0x20, 0),
        (0x80, 1),
        (0x100, 1),
    ] {
        e.call(SET_FLAG, &args![this, mask, set]);
    }
    typed_call!(
        FAMILY,
        0x009b_da10,
        super::projectile::fn_009bda10(e, crate::word_as(this))
    );
}

// Typed from 009b3320
pub fn flame_update_rotation(e: &mut Engine, this: Ptr) {
    let p = this.addr();
    let node = e.vcall(p, 0x1d0, &[]).u32();
    if node == 0 {
        return;
    }
    let object = typed_call!(
        crate::setup::FAMILY,
        0x0087_4480,
        crate::setup::pass::word_fc(e, crate::word_as(this))
    );
    let source = e.vcall(object, 0x20c, &[]).u32();
    if source != 0 {
        e.with_stack(0x60, |e, frame| {
            let point = frame.addr();
            let inverse_out = frame.addr().wrapping_add(0xc);
            let product_out = frame.addr().wrapping_add(0x30);
            typed_call!(
                crate::game_update::FAMILY,
                0x0043_d410,
                crate::game_update::frame::update_data_new(
                    e,
                    crate::word_as(point),
                    crate::word_as(0.0f32.to_bits()),
                    0u8,
                    0u8
                )
            );
            e.vcall(node, 0xb8, &args![point]);
            let source_rotate = typed_call!(
                crate::forms::FAMILY,
                0x0046_1130,
                crate::forms::unplaced_members::member_68(e, crate::word_as(source))
            );
            let inverse = e
                .call(MATRIX_INVERSE, &args![source_rotate, inverse_out])
                .u32();
            let own = e.vcall(p, 0x1d0, &[]).u32();
            let own_rotate = typed_call!(
                crate::forms::FAMILY,
                0x0046_1130,
                crate::forms::unplaced_members::member_68(e, crate::word_as(own))
            );
            let product = e
                .call(MATRIX_MULTIPLY, &args![own_rotate, product_out, inverse])
                .u32();
            let words = e.mem.bytes(product, 0x24);
            e.mem.write(p.wrapping_add(0x94), &words);
        });
    }
    let extent = f64::from(typed_call!(
        FAMILY,
        0x009b_3da0,
        super::run_009b36f0::particle_size(e, crate::word_as(node))
    ));
    let scale = f64::from_bits(e.mem.u64(EXTENT_SCALE));
    e.mem
        .set_u32(p.wrapping_add(0x154), x87_store32(x87_mul(extent, scale)));
}

// Typed from 009b3400
/// Unnamed in the engine map (`ECX` only): clears the float at `+0x150`, empties the list
/// at `+0x88` (each item destroyed and freed through `009b3490` with 1, null items skipped;
/// `0063f7b0` drops the node), then `009c2ff0` and clears the byte at `+0x90`.
pub fn flame_clear_impacts(e: &mut Engine, this: Ptr) {
    let p = this.addr();
    e.mem.set_u32(p.wrapping_add(0x150), 0.0f32.to_bits());
    while !typed_call!(
        leaf::FAMILY,
        0x0082_56d0,
        leaf::both_words_zero(e, p.wrapping_add(0x88))
    ) {
        let slot = typed_call!(
            leaf::FAMILY,
            0x0068_15c0,
            leaf::same_word(e, p.wrapping_add(0x88))
        );
        let item = e.mem.u32(slot);
        if item != 0 {
            typed_call!(
                FAMILY,
                0x009b_3490,
                havok_object_scalar_deleting_destructor(e, Ptr::new(item), 1)
            );
        }
        typed_call!(
            crate::sky::FAMILY,
            0x0063_f7b0,
            crate::sky::runs::pop_first_node(e, crate::word_as(p.wrapping_add(0x88)))
        );
    }
    typed_call!(
        FAMILY,
        0x009c_2ff0,
        super::projectile::fn_009c2ff0(e, crate::word_as(this))
    );
    e.mem.set_u8(p.wrapping_add(0x90), 0);
}
