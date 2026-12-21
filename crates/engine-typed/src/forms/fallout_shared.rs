//! The `fallout shared` units of batches forms-028 (`run_0051b5f0` to `run_0057e9c0`) and
//! forms-029 (`run_00590d00`, the message form, `BGSMusicType` and `BGSRadiationStage`): the
//! shared code of the form classes (constructors, destructors, copy and compare operators,
//! thunks, float helpers, the terrain LOD manager's point placement), each as its translation
//! does it.
//!
//! The functions stay registered at their exe addresses; the translations' plain Rust calls
//! between them became calls by address, so every caller reaches the native version.
//!
//! Threads: [`Threads::Both`](engine_core::typed::Threads): the loading threads run these too,
//! so the float maths is the exe's x87 maths (`x87::*`), each result stored as the `f32` the exe
//! stores. No function here converts a float to an integer by a Rust cast: the ones the exe does
//! through `_ftol2` call it by address, the others use `x87::fistp_chop`.
//!
//! The message, music and radiation functions of forms-029 move floats through the x87 stack as
//! the exe does (`x87_quiet_bits` at each store), compare them as `x87_load32` gives them, and
//! convert none to an integer.

use super::actor_base::cast_form;
use engine_core::typed::leaf;
use engine_core::x87::{
    x87_add, x87_div, x87_load32, x87_m32, x87_mul, x87_quiet, x87_quiet_bits, x87_store32, x87_sub,
};
use engine_core::{args, entry, typed_call, Engine};

fn at(this: u32, offset: u32) -> u32 {
    this.wrapping_add(offset)
}

/// An integer's bits as an unsigned word.
fn unsigned(word: i32) -> u32 {
    u32::from_ne_bytes(word.to_ne_bytes())
}

/// The low byte of a word (the exe stores a byte of a wider value).
#[allow(clippy::cast_possible_truncation)]
fn low_byte(word: u32) -> u8 {
    word as u8
}

/// A float rounded to the `f32` the exe stores (the x87's extended result narrowed once).
#[allow(clippy::cast_possible_truncation)]
fn narrow(value: f64) -> f32 {
    value as f32
}

// ---------------------------------------------------------------------------
// run_0051b5f0
// ---------------------------------------------------------------------------

const TYPE_TES_FORM: u32 = 0x0118_3028;
const TYPE_TES_OBJECT_STAT: u32 = 0x0118_6568;

/// `form` cast to `TESObjectSTAT`, or 0.
fn cast_to_stat(e: &mut Engine, form: u32) -> u32 {
    typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(form),
            0u32,
            crate::word_as(TYPE_TES_FORM),
            crate::word_as(TYPE_TES_OBJECT_STAT),
            0u32
        )
    )
}

// Typed from 0051b5f0
pub fn copy_from(e: &mut Engine, this: u32, source: u32) {
    let other = cast_to_stat(e, source);
    if other == 0 {
        return;
    }
    let word = e.mem.u32(at(other, 0x54));
    e.mem.set_u32(at(this, 0x54), word);
    typed_call!(
        crate::forms::FAMILY,
        0x0048_51b0,
        crate::forms::tesform::copy_all_components(e, crate::word_as(this), crate::word_as(other))
    );
    let byte = e.mem.u8(at(other, 0x50));
    e.mem.set_u8(at(this, 0x50), byte);
}

// Typed from 0051b650
pub fn differs_from(e: &mut Engine, this: u32, form: u32) -> bool {
    let other = cast_to_stat(e, form);
    if other == 0 {
        return true;
    }
    if (typed_call!(
        crate::forms::FAMILY,
        0x0048_5270,
        crate::forms::tesform::compare_all_components(
            e,
            crate::word_as(this),
            crate::word_as(other)
        )
    ) != 0)
    {
        return true;
    }
    if e.mem.u8(at(this, 0x50)) != e.mem.u8(at(other, 0x50)) {
        return true;
    }
    e.mem.u32(at(this, 0x54)) != e.mem.u32(at(other, 0x54))
}

// Typed from 0051b6d0
/// Thunk: moves `this` back by 0x30 and jumps to the deleting destructor `0051b1d0`
/// (`run_0051af50.rs`), passing its stack word on; returns what it returns.
pub fn thunk_to_deleting_destructor_1(e: &mut Engine, this: u32, flags: u32) -> u32 {
    typed_call!(
        crate::forms::FAMILY,
        0x0051_b1d0,
        crate::forms::destroy::scalar_deleting_destructor_46(
            e,
            crate::word_as(this.wrapping_sub(0x30)),
            crate::word_as(flags)
        )
    )
    .addr()
}

// Typed from 0051b6e0
/// Constructor of the form `CreateFormOfType` makes for form type 0x25 (0x94 bytes): the base
/// and component constructors by address, the vtables, the form type, then the six floats (five
/// copied from globals, two 1.0s), the word 0x80 and the two words from `011f4980`.
pub fn construct_tree(e: &mut Engine, this: u32) -> u32 {
    typed_call!(
        crate::forms::FAMILY,
        0x0050_f7a0,
        crate::forms::object::bound_tree_object_construct(e, crate::word_as(this))
    );
    typed_call!(
        crate::forms::FAMILY,
        0x0051_b930,
        crate::forms::fallout_shared::construct_member_30(e, crate::word_as(at(this, 0x30)))
    );
    typed_call!(
        crate::forms::FAMILY,
        0x0051_b970,
        crate::forms::fallout_shared::construct_member_48(e, crate::word_as(at(this, 0x48)))
    );
    typed_call!(
        crate::forms::FAMILY,
        0x0047_5350,
        crate::forms::lifecycle::bgs_destructible_object_form_construct(
            e,
            crate::word_as(at(this, 0x54))
        )
    );
    e.mem.set_u32(this, 0x0102_bc94);
    e.mem.set_u32(at(this, 0x30), 0x0102_bc6c);
    e.mem.set_u32(at(this, 0x48), 0x0102_bc4c);
    e.mem.set_u32(at(this, 0x54), 0x0102_bc38);
    typed_call!(
        crate::forms::FAMILY,
        0x0047_4790,
        crate::forms::operations::tesfile_construct(e, crate::word_as(at(this, 0x5c)), 0u32, 1u32)
    );
    typed_call!(
        leaf::FAMILY,
        0x0068_15c0,
        leaf::same_word(e, at(this, 0x8c))
    );
    e.call(0x004f_15a0, &args![this, 0x25u32]);
    for (offset, global) in [
        (0x6c, 0x0101_84f4),
        (0x70, 0x0101_712c),
        (0x74, 0x0102_bc30),
        (0x78, 0x0101_6248),
        (0x7c, 0x0101_8238),
    ] {
        let value = e.global::<f32>(global);
        e.mem.set_f32(at(this, offset), value);
    }
    e.mem.set_f32(at(this, 0x84), 1.0);
    e.mem.set_f32(at(this, 0x88), 1.0);
    e.mem.set_u32(at(this, 0x80), 0x80);
    let first = e.global::<u32>(0x011f_4980);
    e.mem.set_u32(at(this, 0x8c), first);
    let second = e.global::<u32>(0x011f_4984);
    e.mem.set_u32(at(this, 0x90), second);
    this
}

// Typed from 0051b990
/// A forwarder: hands `this` to `00402c40`, which forwards it to `0048e2e0`; returns nothing.
pub fn forward_to_tree_base(e: &mut Engine, this: u32) {
    typed_call!(
        crate::dispatch::FAMILY,
        0x0040_2c40,
        crate::dispatch::forward::forward_texture_destruct(e, crate::word_as(this))
    );
}

// Typed from 0051b930
/// Constructor of the component at +0x30: the base constructor `00488f50`, then the vtable
/// `0102be70`. Answers `this`.
pub fn construct_member_30(e: &mut Engine, this: u32) -> u32 {
    typed_call!(
        crate::forms::FAMILY,
        0x0048_8f50,
        crate::forms::component_parts::model_construct(e, crate::word_as(this))
    );
    e.mem.set_u32(this, 0x0102_be70);
    this
}

// Typed from 0051b970
/// Constructor of the component at +0x48: the base constructor `0051b9b0`, then the vtable
/// `0102be94`. Answers `this`.
pub fn construct_member_48(e: &mut Engine, this: u32) -> u32 {
    typed_call!(
        crate::forms::FAMILY,
        0x0051_b9b0,
        crate::forms::fallout_shared::construct_texture_1024(e, crate::word_as(this))
    );
    e.mem.set_u32(this, 0x0102_be94);
    this
}

// Typed from 0051b860
/// The `float` at +0x70 (`FLD dword`, so a signalling NaN comes out quiet).
pub fn float_70(e: &mut Engine, this: u32) -> f32 {
    x87_quiet(e.mem.f32(at(this, 0x70)))
}

// Typed from 0051b9b0
/// A constructor (`ECX`, no stack words): the base constructor `0048e270`, then the vtable
/// `0102beb4` (RTTI `.?AVTESTexture1024@@`). Answers `this`.
pub fn construct_texture_1024(e: &mut Engine, this: u32) -> u32 {
    typed_call!(
        crate::forms::FAMILY,
        0x0048_e270,
        crate::forms::component_parts::texture_construct(e, crate::word_as(this))
    );
    e.mem.set_u32(this, 0x0102_beb4);
    this
}

// Typed from 0051b840
/// A folded setter: stores the stack float at +0x6c (`FLD`/`FSTP`, so a signalling NaN is
/// stored quiet).
pub fn set_float_6c(e: &mut Engine, this: u32, value: f32) {
    e.mem.set_f32(at(this, 0x6c), x87_quiet(value));
}

// Typed from 0051b8c0
/// A folded setter: stores the stack float at +0x84 (quieted as `FLD`/`FSTP` does).
pub fn set_float_84(e: &mut Engine, this: u32, value: f32) {
    e.mem.set_f32(at(this, 0x84), x87_quiet(value));
}

// Typed from 0051b8e0
/// A folded getter: the `float` at +0x88 (`FLD dword`).
pub fn float_88(e: &mut Engine, this: u32) -> f32 {
    x87_quiet(e.mem.f32(at(this, 0x88)))
}

// Typed from 0051b950
/// Hands `this` to `00489070` (the `TESModelTree` component's destructor).
pub fn destroy_member_30(e: &mut Engine, this: u32) {
    typed_call!(
        crate::forms::FAMILY,
        0x0048_9070,
        crate::forms::operations::tes_model_destruct(e, crate::word_as(this))
    );
}

// Typed from 0051b9d0
/// The `TESObjectTREE` destructor: stores the four vtables, then destroys the members and
/// bases last first (`00483710` on `this`, the seed array, +0x54, +0x48, +0x30, `0050f7f0`).
pub fn destruct_tree(e: &mut Engine, this: u32) {
    e.mem.set_u32(this, 0x0102_bc94);
    e.mem.set_u32(at(this, 0x30), 0x0102_bc6c);
    e.mem.set_u32(at(this, 0x48), 0x0102_bc4c);
    e.mem.set_u32(at(this, 0x54), 0x0102_bc38);
    typed_call!(
        crate::dispatch::FAMILY,
        0x0048_3710,
        crate::dispatch::refs::nothing_1(e, crate::word_as(this))
    );
    typed_call!(
        crate::forms::FAMILY,
        0x0047_3f00,
        crate::forms::operations::tesfile_destruct(e, crate::word_as(at(this, 0x5c)))
    );
    typed_call!(
        crate::forms::FAMILY,
        0x0047_5380,
        crate::forms::lifecycle::bgs_destructible_object_form_destruct(
            e,
            crate::word_as(at(this, 0x54))
        )
    );
    typed_call!(
        crate::forms::FAMILY,
        0x0051_b990,
        crate::forms::fallout_shared::forward_to_tree_base(e, crate::word_as(at(this, 0x48)))
    );
    typed_call!(
        crate::forms::FAMILY,
        0x0051_b950,
        crate::forms::fallout_shared::destroy_member_30(e, crate::word_as(at(this, 0x30)))
    );
    typed_call!(
        crate::forms::FAMILY,
        0x0050_f7f0,
        crate::forms::object::bound_tree_object_destruct(e, crate::word_as(this))
    );
}

// Typed from 0051b900
/// The `TESObjectTREE` scalar deleting destructor: the destructor, then `operator delete` of
/// `this` when bit 0 of `flags` is set. Answers `this`.
pub fn deleting_destruct_tree(e: &mut Engine, this: u32, flags: u32) -> u32 {
    typed_call!(
        crate::forms::FAMILY,
        0x0051_b9d0,
        crate::forms::fallout_shared::destruct_tree(e, crate::word_as(this))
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

// Typed from 0051bb80
/// `TESObjectTREE`'s `InitItem` slot: unless form flag 8 is set, the destructible component
/// (+0x54) resolves and form flag 8 is set.
pub fn init_item(e: &mut Engine, this: u32) {
    if typed_call!(
        crate::dispatch::FAMILY,
        0x0040_13e0,
        crate::dispatch::form_words::flag_8(e, crate::word_as(this))
    ) {
        return;
    }
    {
        let arg0 = at(this, 0x54);
        let arg1 = this;
        engine_core::typed_call!(crate::forms::FAMILY, 0x0047_8be0, crate::forms::impact_records::bgs_destructible_object_form_init_item(e, crate::word_as(arg0), crate::word_as(arg1)); registers arg0, arg1)
    };
    typed_call!(
        crate::forms::FAMILY,
        0x0048_4ab0,
        crate::forms::tesform::set_flag_8(e, crate::word_as(this), true)
    );
}

// Typed from 0051ba90
/// `TESObjectTREE`'s `GetIndexForSeed` slot: the first index of the seed array (+0x5c, its
/// count re-read each step) whose element is `seed`, as a byte; 0xff when none is.
pub fn seed_index(e: &mut Engine, this: u32, seed: u32) -> u8 {
    let seeds = at(this, 0x5c);
    let mut index = 0u32;
    while index
        < u32::from(typed_call!(
            crate::dispatch::FAMILY,
            0x0065_8930,
            crate::dispatch::scene::array_size(e, crate::word_as(seeds))
        ))
    {
        let element = typed_call!(
            leaf::FAMILY,
            0x0087_7a30,
            leaf::array_element(e, seeds, index)
        );
        if e.mem.u32(element) == seed {
            return low_byte(index);
        }
        index += 1;
    }
    0xff
}

// Typed from 0051baf0
/// `TESObjectTREE`'s `GetSeedAtIndex` slot: for index 0xff or an empty seed array, the answer of
/// vtable slot +0x190; otherwise the seed at the index (taken modulo the count when it is not
/// below it, as a byte), read through `00877a30`.
pub fn seed_at(e: &mut Engine, this: u32, index: u8) -> u32 {
    let seeds = at(this, 0x5c);
    if index == 0xff
        || u32::from(typed_call!(
            crate::dispatch::FAMILY,
            0x0065_8930,
            crate::dispatch::scene::array_size(e, crate::word_as(seeds))
        )) == 0
    {
        return e.vcall(this, 0x190, &args![]).u32();
    }
    let mut index = index;
    if u32::from(index)
        >= u32::from(typed_call!(
            crate::dispatch::FAMILY,
            0x0065_8930,
            crate::dispatch::scene::array_size(e, crate::word_as(seeds))
        ))
    {
        let count = u32::from(typed_call!(
            crate::dispatch::FAMILY,
            0x0065_8930,
            crate::dispatch::scene::array_size(e, crate::word_as(seeds))
        ));
        index = low_byte(u32::from(index) % count);
    }
    let element = typed_call!(
        leaf::FAMILY,
        0x0087_7a30,
        leaf::array_element(e, seeds, u32::from(index))
    );
    e.mem.u32(element)
}

// Typed from 0051b830
/// No map name (`thiscall`): answers 0x400.
pub fn answer_400(_e: &mut Engine, _this: u32) -> u32 {
    0x400
}

// Typed from 0051b880
/// No map name (`thiscall`): the integer at +0x80 loaded into `ST0` (`FILD`, exact).
pub fn count_as_float(e: &mut Engine, this: u32) -> f64 {
    f64::from(e.mem.i32(at(this, 0x80)))
}

// Typed from 0051b8a0
/// No map name (`thiscall`, one `float`, `RET 4`): stores `value` truncated by `_ftol2` at +0x80.
pub fn set_count_from_float(e: &mut Engine, this: u32, value: f32) {
    let loaded = x87_load32(value.to_bits());
    let whole = engine_core::abi::RetVal::into_ret(typed_call!(
        crate::crt::FAMILY,
        0x00ec_62c0,
        crate::crt::math::ftol2_sse(e, loaded)
    ))
    .u32();
    e.mem.set_u32(at(this, 0x80), whole);
}

// ---------------------------------------------------------------------------
// run_0051d740
// ---------------------------------------------------------------------------

// Typed from 0051d760
/// Thunk: moves `this` back by 0x30 and jumps to `0051b900`, passing its stack word on.
pub fn thunk_to_tree_deleting_destructor(e: &mut Engine, this: u32, flags: u32) -> u32 {
    typed_call!(
        crate::forms::FAMILY,
        0x0051_b900,
        crate::forms::fallout_shared::deleting_destruct_tree(
            e,
            crate::word_as(this.wrapping_sub(0x30)),
            crate::word_as(flags)
        )
    )
}

// Typed from 0051d770
/// Constructor of `TESObjectWEAP` (form type 0x28, 0x388 bytes): the base and component
/// constructors by address, the vtables at +0 and in each component, then `0051ddf0`.
pub fn construct_weapon(e: &mut Engine, this: u32) -> u32 {
    typed_call!(
        crate::forms::FAMILY,
        0x0050_e820,
        crate::forms::object::bound_object_construct(e, crate::word_as(this))
    );
    typed_call!(
        crate::magic::FAMILY,
        0x0040_2d00,
        crate::magic::lifecycle::tes_full_name_construct(e, crate::word_as(at(this, 0x30)))
    );
    typed_call!(
        crate::forms::FAMILY,
        0x0048_a3d0,
        crate::forms::component_parts::texture_swap_construct(e, crate::word_as(at(this, 0x3c)))
    );
    typed_call!(
        crate::magic::FAMILY,
        0x0040_2c20,
        crate::magic::lifecycle::tes_icon_construct(e, crate::word_as(at(this, 0x5c)))
    );
    typed_call!(
        crate::forms::FAMILY,
        0x0048_cc50,
        crate::forms::component_parts::scriptable_form_construct(e, crate::word_as(at(this, 0x68)))
    );
    typed_call!(
        crate::forms::FAMILY,
        0x0048_30a0,
        crate::forms::component_members::construct_enchantable(e, crate::word_as(at(this, 0x74)))
    );
    typed_call!(
        crate::forms::FAMILY,
        0x0048_e7a0,
        crate::forms::component_parts::value_form_construct(e, crate::word_as(at(this, 0x84)))
    );
    typed_call!(
        crate::forms::FAMILY,
        0x0048_eac0,
        crate::forms::component_parts::weight_form_construct(e, crate::word_as(at(this, 0x8c)))
    );
    typed_call!(
        crate::forms::FAMILY,
        0x0048_71d0,
        crate::forms::form_components::construct_health_form(e, crate::word_as(at(this, 0x94)))
    );
    typed_call!(
        crate::forms::FAMILY,
        0x0047_fdc0,
        crate::forms::component_members::construct_attack_damage(e, crate::word_as(at(this, 0x9c)))
    );
    typed_call!(
        crate::forms::FAMILY,
        0x0047_48f0,
        crate::forms::lifecycle::bgs_ammo_form_construct(e, crate::word_as(at(this, 0xa4)))
    );
    typed_call!(
        crate::forms::FAMILY,
        0x0047_50b0,
        crate::forms::lifecycle::bgs_clip_rounds_form_construct(e, crate::word_as(at(this, 0xac)))
    );
    typed_call!(
        crate::forms::FAMILY,
        0x0047_5350,
        crate::forms::lifecycle::bgs_destructible_object_form_construct(
            e,
            crate::word_as(at(this, 0xb4))
        )
    );
    typed_call!(
        crate::forms::FAMILY,
        0x0047_b850,
        crate::forms::lifecycle::bgs_repair_item_list_construct(e, crate::word_as(at(this, 0xbc)))
    );
    typed_call!(
        crate::forms::FAMILY,
        0x0047_9320,
        crate::forms::lifecycle::bgs_equip_type_construct(e, crate::word_as(at(this, 0xc4)))
    );
    typed_call!(
        crate::forms::FAMILY,
        0x004f_9d90,
        crate::forms::lifecycle::bgs_preloadable_construct(e, crate::word_as(at(this, 0xcc)))
    );
    typed_call!(
        crate::forms::FAMILY,
        0x0047_a130,
        crate::forms::lifecycle::bgs_message_icon_construct(e, crate::word_as(at(this, 0xd0)))
    );
    typed_call!(
        crate::forms::FAMILY,
        0x0047_4d10,
        crate::forms::lifecycle::base_form_component_construct(e, crate::word_as(at(this, 0xe0)))
    );
    typed_call!(
        crate::forms::FAMILY,
        0x0047_b4f0,
        crate::forms::lifecycle::bgs_pickup_putdown_sounds_construct(
            e,
            crate::word_as(at(this, 0xe8))
        )
    );
    for (offset, vtable) in [
        (0x00, 0x0102_c51c),
        (0x30, 0x0102_c504),
        (0x3c, 0x0102_c4e0),
        (0x5c, 0x0102_c4c0),
        (0x68, 0x0102_c4ac),
        (0x74, 0x0102_c494),
        (0x84, 0x0102_c474),
        (0x8c, 0x0102_c460),
        (0x94, 0x0102_c448),
        (0x9c, 0x0102_c430),
        (0xa4, 0x0102_c41c),
        (0xac, 0x0102_c408),
        (0xb4, 0x0102_c3f4),
        (0xbc, 0x0102_c3e0),
        (0xc4, 0x0102_c3cc),
        (0xcc, 0x0102_c3b4),
        (0xd0, 0x0102_c3a0),
        (0xe0, 0x0102_c38c),
        (0xe8, 0x0102_c378),
    ] {
        e.mem.set_u32(at(this, offset), vtable);
    }
    for offset in [0x1d0, 0x1e8, 0x200] {
        typed_call!(
            crate::forms::FAMILY,
            0x0048_8f50,
            crate::forms::component_parts::model_construct(e, crate::word_as(at(this, offset)))
        );
    }
    for offset in [0x270, 0x290, 0x2b0, 0x2d0, 0x2f0, 0x310, 0x330] {
        typed_call!(
            crate::forms::FAMILY,
            0x0048_a3d0,
            crate::forms::component_parts::texture_swap_construct(
                e,
                crate::word_as(at(this, offset))
            )
        );
    }
    for offset in [0x35c, 0x368] {
        typed_call!(
            crate::magic::FAMILY,
            0x0040_37b0,
            crate::magic::lifecycle::calendar_get_date_string(e, crate::word_as(at(this, offset)))
        );
    }
    e.call(0x004f_15a0, &args![this, 0x28u32]);
    typed_call!(
        crate::forms::FAMILY,
        0x0051_ddf0,
        crate::forms::fallout_shared::init_weapon_defaults(e, crate::word_as(this))
    );
    this
}

// Typed from 0051ddf0
/// Start values of `TESObjectWEAP`: clears 0xcc bytes at +0xf4, stores the default fields, runs
/// virtual slot 0 of the ten components, sets the current spell to 2 and the byte at +0x384
/// when `0051e2a0` answers 0xc4 or more (signed).
pub fn init_weapon_defaults(e: &mut Engine, this: u32) {
    typed_call!(
        crate::crt::FAMILY,
        0x0040_3d30,
        crate::crt::mem::memset_wrapper(
            e,
            crate::word_as(at(this, 0xf4)),
            crate::word_as(0u32),
            0xccu32
        )
    );
    e.mem.set_u8(at(this, 0x102), 1);
    copy_float(e, 0x0101_712c, at(this, 0x134));
    e.mem.set_f32(at(this, 0x104), 0.0);
    copy_float(e, 0x0101_7b78, at(this, 0x108));
    e.mem.set_f32(at(this, 0x10c), 1.0);
    e.mem.set_u8(at(this, 0x11c), 5);
    e.mem.set_u8(at(this, 0x103), 0);
    e.mem.set_u8(at(this, 0x11d), 0xff);
    e.mem.set_u8(at(this, 0x101), 0xff);
    e.mem.set_u32(at(this, 0x118), 0);
    e.mem.set_u8(at(this, 0x11e), 1);
    copy_float(e, 0x0101_3d84, at(this, 0x120));
    copy_float(e, 0x0101_3970, at(this, 0x124));
    e.mem.set_u32(at(this, 0x128), 0);
    e.mem.set_f32(at(this, 0x138), 0.0);
    copy_float(e, 0x0101_6248, at(this, 0x13c));
    e.mem.set_f32(at(this, 0x140), 1.0);
    copy_float(e, 0x0102_6994, at(this, 0x144));
    e.mem.set_f32(at(this, 0x148), 1.0);
    e.mem.set_u32(at(this, 0x15c), 0x2d);
    e.mem.set_f32(at(this, 0x168), 1.0);
    e.mem.set_f32(at(this, 0x170), 0.0);
    e.mem.set_u32(at(this, 0x16c), 0xffff_ffff);
    copy_float(e, 0x0101_e2bc, at(this, 0x174));
    copy_float(e, 0x0101_6248, at(this, 0x178));
    e.mem.set_u32(at(this, 0x19c), 0);
    e.mem.set_u32(at(this, 0x1bc), 0);
    for offset in [0x18c, 0x190, 0x194, 0x1ac, 0x1b0, 0x1b4] {
        e.mem.set_f32(at(this, offset), 0.0);
    }
    e.mem.set_f32(at(this, 0x1a8), 1.0);
    e.mem.set_u8(at(this, 0x198), 0xff);
    e.mem.set_u8(at(this, 0x1a1), 0xff);
    e.mem.set_u8(at(this, 0x1a0), 0xff);
    e.mem.set_u16(at(this, 0x1c0), 0);
    e.mem.set_f32(at(this, 0x1c4), 1.0);
    e.mem.set_u8(at(this, 0x1c8), 1);
    e.mem.set_u32(at(this, 0x1cc), 0);
    for offset in [0x374, 0x378, 0x370, 0x37c] {
        e.mem.set_u32(at(this, offset), 0);
    }
    e.mem.set_u8(at(this, 0x380), 1);
    e.mem.set_u8(at(this, 0x381), 0);
    for offset in (0x218..=0x26c).step_by(4) {
        e.mem.set_u32(at(this, offset), 0);
    }
    for offset in [0x350, 0x354, 0x358] {
        e.mem.set_u32(at(this, offset), 0);
    }
    for offset in [
        0x1d0, 0x1e8, 0x200, 0x270, 0x290, 0x2b0, 0x2d0, 0x2f0, 0x310, 0x330,
    ] {
        e.vcall(at(this, offset), 0, &args![]);
    }
    typed_call!(
        crate::magic::FAMILY,
        0x0041_fd00,
        crate::magic::fields::non_actor_magic_caster_set_current_spell(
            e,
            crate::word_as(at(this, 0x74)),
            2u32
        )
    );
    e.mem.set_u32(at(this, 0x364), 1);
    e.mem.set_u8(at(this, 0x384), 0);
    let value = typed_call!(
        crate::forms::FAMILY,
        0x0051_e2a0,
        crate::forms::fallout_shared::weapon_byte_plus_b1(e, crate::word_as(this), 0u8)
    );
    if value >= 0xc4 {
        e.mem.set_u8(at(this, 0x384), 1);
    }
}

/// `FLD dword [source]` then `FSTP dword [destination]`.
fn copy_float(e: &mut Engine, source: u32, destination: u32) {
    let value = x87_quiet(e.global::<f32>(source));
    e.mem.set_f32(destination, value);
}

// Typed from 0051dad0
/// Scalar deleting destructor shape: runs the destructor body `0051db00` on `this`, then frees
/// `this` with `00401030` when bit 0 of `flags` is set. Returns `this`.
pub fn deleting_destruct_weapon(e: &mut Engine, this: u32, flags: u32) -> u32 {
    typed_call!(
        crate::forms::FAMILY,
        0x0051_db00,
        crate::forms::fallout_shared::destruct_weapon(e, crate::word_as(this))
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

// Typed from 0051e2a0
/// `0xB1` plus one of the weapon's bytes: with `alternate` false the byte at +0x103
/// (zero-extended); otherwise the signed byte at +0x1A1, unless that byte sign-extended equals
/// 0xFF, when the byte at +0x103 again.
pub fn weapon_byte_plus_b1(e: &mut Engine, this: u32, alternate: u8) -> i32 {
    if alternate == 0 {
        return i32::from(e.mem.u8(at(this, 0x103))) + 0xb1;
    }
    let signed = i32::from(e.mem.u8(at(this, 0x1a1)) as i8);
    if signed == 0xff {
        i32::from(e.mem.u8(at(this, 0x103))) + 0xb1
    } else {
        signed + 0xb1
    }
}

// Typed from 0051e300
/// Clears the weapon's ten model components (vtable slot 4 of each at +0x1D0 .. +0x330) and
/// empties the two strings at +0x35C and +0x368 (`004037f0` with 0, 0).
pub fn clear_weapon_components(e: &mut Engine, this: u32) {
    for offset in [
        0x1d0, 0x1e8, 0x200, 0x270, 0x290, 0x2b0, 0x2d0, 0x2f0, 0x310, 0x330,
    ] {
        e.vcall(at(this, offset), 4, &[]);
    }
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_37f0,
        crate::magic::effect_processing::bs_string_set(
            e,
            crate::word_as(at(this, 0x35c)),
            crate::word_as(0u32),
            crate::word_as(0u32)
        )
    );
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0040_37f0,
        crate::magic::effect_processing::bs_string_set(
            e,
            crate::word_as(at(this, 0x368)),
            crate::word_as(0u32),
            crate::word_as(0u32)
        )
    );
}

// Typed from 0051db00
/// `TESObjectWEAP`'s destructor body: stores the class's 19 vtables, clears the components,
/// then destroys the members and bases last to first by address and finally `0050e9f0`.
pub fn destruct_weapon(e: &mut Engine, this: u32) {
    for (offset, vtable) in [
        (0x00, 0x0102_c51c),
        (0x30, 0x0102_c504),
        (0x3c, 0x0102_c4e0),
        (0x5c, 0x0102_c4c0),
        (0x68, 0x0102_c4ac),
        (0x74, 0x0102_c494),
        (0x84, 0x0102_c474),
        (0x8c, 0x0102_c460),
        (0x94, 0x0102_c448),
        (0x9c, 0x0102_c430),
        (0xa4, 0x0102_c41c),
        (0xac, 0x0102_c408),
        (0xb4, 0x0102_c3f4),
        (0xbc, 0x0102_c3e0),
        (0xc4, 0x0102_c3cc),
        (0xcc, 0x0102_c3b4),
        (0xd0, 0x0102_c3a0),
        (0xe0, 0x0102_c38c),
        (0xe8, 0x0102_c378),
    ] {
        e.mem.set_u32(at(this, offset), vtable);
    }
    typed_call!(
        crate::forms::FAMILY,
        0x0051_e300,
        crate::forms::fallout_shared::clear_weapon_components(e, crate::word_as(this))
    );
    const MODEL_PATHS: [u32; 2] = [0x368, 0x35c];
    for offset in MODEL_PATHS {
        typed_call!(
            crate::magic::FAMILY,
            0x0040_37d0,
            crate::magic::lifecycle::destruct(e, engine_core::Ptr::new(at(this, offset)))
        );
    }
    const MODELS: [u32; 7] = [0x330, 0x310, 0x2f0, 0x2d0, 0x2b0, 0x290, 0x270];
    const ICONS: [u32; 3] = [0x200, 0x1e8, 0x1d0];
    for offset in MODELS {
        typed_call!(
            crate::forms::FAMILY,
            0x0048_a490,
            crate::forms::operations::tes_model_texture_swap_destruct(
                e,
                crate::word_as(at(this, offset))
            )
        );
    }
    for offset in ICONS {
        typed_call!(
            crate::forms::FAMILY,
            0x0048_9070,
            crate::forms::operations::tes_model_destruct(e, crate::word_as(at(this, offset)))
        );
    }
    const PICKUP_PUTDOWN_SOUNDS_OFFSET: u32 = 0xe8;
    typed_call!(
        super::FAMILY,
        0x0047_b520,
        super::lifecycle::bgs_pickup_putdown_sounds_destruct(
            e,
            engine_core::Ptr::new(at(this, PICKUP_PUTDOWN_SOUNDS_OFFSET))
        )
    );
    const BASE_FORM_COMPONENT_OFFSET: u32 = 0xe0;
    typed_call!(
        super::FAMILY,
        0x0047_4d40,
        super::lifecycle::base_form_component_destruct(
            e,
            engine_core::Ptr::new(at(this, BASE_FORM_COMPONENT_OFFSET))
        )
    );
    const MESSAGE_ICON_OFFSET: u32 = 0xd0;
    typed_call!(
        super::FAMILY,
        0x0047_a1a0,
        super::lifecycle::bgs_message_icon_destruct(
            e,
            engine_core::Ptr::new(at(this, MESSAGE_ICON_OFFSET))
        )
    );
    const REPAIR_ITEM_LIST_OFFSET: u32 = 0xbc;
    typed_call!(
        super::FAMILY,
        0x0047_b880,
        super::lifecycle::bgs_repair_item_list_destruct(
            e,
            engine_core::Ptr::new(at(this, REPAIR_ITEM_LIST_OFFSET))
        )
    );
    const DESTRUCTIBLE_OBJECT_FORM_OFFSET: u32 = 0xb4;
    typed_call!(
        super::FAMILY,
        0x0047_5380,
        super::lifecycle::bgs_destructible_object_form_destruct(
            e,
            engine_core::Ptr::new(at(this, DESTRUCTIBLE_OBJECT_FORM_OFFSET))
        )
    );
    const CLIP_ROUNDS_FORM_OFFSET: u32 = 0xac;
    typed_call!(
        super::FAMILY,
        0x0047_50e0,
        super::lifecycle::bgs_clip_rounds_form_destruct(
            e,
            engine_core::Ptr::new(at(this, CLIP_ROUNDS_FORM_OFFSET))
        )
    );
    typed_call!(
        super::FAMILY,
        0x0047_fdf0,
        super::component_members::destruct_attack_damage(e, at(this, 0x9c))
    );
    typed_call!(
        super::FAMILY,
        0x0048_7200,
        super::form_components::destruct_health_form(e, at(this, 0x94))
    );
    typed_call!(
        super::FAMILY,
        0x0048_eaf0,
        super::component_parts::weight_form_destruct(e, at(this, 0x8c))
    );
    typed_call!(
        super::FAMILY,
        0x0048_e7d0,
        super::component_parts::value_form_destruct(e, at(this, 0x84))
    );
    typed_call!(
        crate::dispatch::FAMILY,
        0x0040_2c40,
        crate::dispatch::forward::forward_texture_destruct(e, crate::word_as(at(this, 0x5c)))
    );
    typed_call!(
        crate::forms::FAMILY,
        0x0048_a490,
        crate::forms::operations::tes_model_texture_swap_destruct(
            e,
            crate::word_as(at(this, 0x3c))
        )
    );
    typed_call!(
        crate::forms::FAMILY,
        0x0059_1300,
        crate::forms::fallout_shared::destruct_music_component(e, crate::word_as(at(this, 0x30)))
    );
    typed_call!(
        crate::forms::FAMILY,
        0x0050_e9f0,
        crate::forms::object::bound_object_destruct(e, crate::word_as(this))
    );
}

// Typed from 0051dab0
/// No map name: the name pointer the table at `0118a870` holds for the signed byte at +0xF4
/// (`MOVSX`, so a negative byte reads before the table).
pub fn weapon_name(e: &mut Engine, this: u32) -> u32 {
    let index = i32::from(e.mem.u8(at(this, 0xf4)) as i8);
    e.mem
        .u32(0x0118_a870u32.wrapping_add((index as u32).wrapping_mul(4)))
}

/// The word `0057d090` answers.
pub const WORD_SOURCE: u32 = 0x011c_6224;

// ---------------------------------------------------------------------------
// run_00525a90
// ---------------------------------------------------------------------------

// ---------------------------------------------------------------------------
// run_00525c00
// ---------------------------------------------------------------------------

// Typed from 00525c00
/// Thunk: moves `this` back by 0x3c and jumps to `0051dad0`, passing its stack word on.
pub fn thunk_to_weapon_deleting_destructor(e: &mut Engine, this: u32, flags: u32) -> u32 {
    typed_call!(
        crate::forms::FAMILY,
        0x0051_dad0,
        crate::forms::fallout_shared::deleting_destruct_weapon(
            e,
            crate::word_as(this.wrapping_sub(0x3c)),
            crate::word_as(flags)
        )
    )
}

// Typed from 00525c10
/// Thunk: moves `this` back by 0x84 and jumps to `00523080` with its stack word.
pub fn thunk_to_3080(e: &mut Engine, this: u32, argument: u32) {
    typed_call!(
        crate::forms::FAMILY,
        0x0052_3080,
        crate::forms::lifecycle::tes_form_invoke_form_save_game(
            e,
            crate::word_as(this.wrapping_sub(0x84)),
            crate::word_as(argument)
        )
    );
}

// Typed from 00525c20
/// Thunk: moves `this` back by 0x84 and jumps to `00523020` with its stack word; answers its `AX`.
pub fn thunk_to_3020(e: &mut Engine, this: u32, argument: u32) -> u16 {
    typed_call!(
        crate::forms::FAMILY,
        0x0052_3020,
        crate::forms::methods::tes_value_form_query_form_get_save_size(
            e,
            crate::word_as(this.wrapping_sub(0x84)),
            crate::word_as(argument)
        )
    )
}

// Typed from 00525c30
/// Thunk: moves `this` back by 0x84 and jumps to `005230b0` with its two stack words.
pub fn thunk_to_30b0(e: &mut Engine, this: u32, first: u32, second: u32) {
    typed_call!(
        crate::forms::FAMILY,
        0x0052_30b0,
        crate::forms::lifecycle::tes_form_invoke_form_load_game(
            e,
            crate::word_as(this.wrapping_sub(0x84)),
            crate::word_as(first),
            crate::word_as(second)
        )
    );
}

// ---------------------------------------------------------------------------
// run_00528cb0
// ---------------------------------------------------------------------------

// Typed from 00528cb0
/// Stores `target` in the pointer slot `this` and, when it is not null, runs `0092c870` on it.
/// Returns `this`.
pub fn store_counted(e: &mut Engine, this: u32, target: u32) -> u32 {
    e.mem.set_u32(this, target);
    if e.mem.u32(this) != 0 {
        let stored = e.mem.u32(this);
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0092_c870,
            crate::cell_refs::queue::add_ref(e, crate::word_as(stored))
        );
    }
    this
}

// ---------------------------------------------------------------------------
// run_00528e10
// ---------------------------------------------------------------------------

// Typed from 00528e10
/// `LockFreeMap<unsigned int, NiPointer<ExteriorCellLoaderTask>>`'s scalar deleting destructor:
/// the destructor (`00528be0`), then `operator delete` when bit 0 of `flags` is set. Returns
/// `this`.
pub fn deleting_destruct_map(e: &mut Engine, this: u32, flags: u32) -> u32 {
    typed_call!(
        crate::lockfree::FAMILY,
        0x0052_8be0,
        crate::lockfree::map::destroy_cell_task_map(e, crate::word_as(this))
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

// Typed from 00529000
pub fn clear_hazard_slots(e: &mut Engine, this: u32) {
    for offset in [4, 8, 0xc] {
        let slot = e.mem.u32(at(this, offset));
        e.mem.set_u32(slot, 0);
    }
}

// ---------------------------------------------------------------------------
// run_0052a980
// ---------------------------------------------------------------------------

/// `sprintf_s`-style formatter (`00406d00`, `cdecl`: buffer, size, format, ...) and `"  Temp"`.
const FORMAT: u32 = 0x0040_6d00;
const TEMP_TEXT: u32 = 0x0102_d5a8;

// Typed from 0052a980
/// Writes `"  Temp"` into `buffer` (0x800 bytes) through the formatter `00406d00`; answers the
/// formatter's `EAX`.
pub fn format_temp(e: &mut Engine, _this: u32, buffer: u32) -> u32 {
    e.call(FORMAT, &args![buffer, 0x800u32, TEMP_TEXT]).u32()
}

// Typed from 0052a9b0
/// Appends `item` to a singly linked list (item at +0, next at +4; `this` is the first node),
/// unless `00822510` on `item` answers true. It walks to the last node; when that node holds an
/// item it allocates an 8-byte node, builds it (`006317f0`) and links it after the last one (a
/// failed allocation links null); otherwise it stores the item there (`006e5cc0`).
pub fn append_item(e: &mut Engine, this: u32, item: u32) {
    if engine_core::abi::RetVal::into_ret(typed_call!(
        crate::scene::FAMILY,
        0x0082_2510,
        crate::scene::frame::word_equals(e, crate::word_as(item), 0u32)
    ))
    .bool()
    {
        return;
    }
    let mut last = this;
    while e.mem.u32(at(last, 4)) != 0 {
        last = e.mem.u32(at(last, 4));
    }
    if typed_call!(
        crate::forms::FAMILY,
        0x0052_aa80,
        crate::forms::fallout_shared::word_differs(e, crate::word_as(last), 0u32)
    ) {
        let node = typed_call!(
            crate::crt::FAMILY,
            0x0040_1000,
            crate::crt::crt_a::operator_new(e, 8u32)
        )
        .addr();
        let built = if node == 0 {
            0
        } else {
            typed_call!(
                crate::env::FAMILY,
                0x0063_17f0,
                crate::env::water::construct_link(e, crate::word_as(node), item)
            )
            .addr()
        };
        e.mem.set_u32(at(last, 4), built);
    } else {
        typed_call!(
            crate::ai::FAMILY,
            0x006e_5cc0,
            crate::ai::movement::ni_pointer_assign(e, crate::word_as(last), crate::word_as(item))
        );
    }
}

// Typed from 0052aa80
/// Whether the word at `this` differs from `value`.
pub fn word_differs(e: &mut Engine, this: u32, value: u32) -> bool {
    e.mem.u32(this) != value
}

// Typed from 0052aaa0
/// Constructor of `TESClimate` (form type 0x36, 0x58 bytes): the base and component
/// constructors by address, the vtable `0102d5c4`, the form type, then `0052ac20`.
pub fn construct_climate(e: &mut Engine, this: u32) -> u32 {
    typed_call!(
        crate::forms::FAMILY,
        0x0048_3370,
        crate::forms::tesform::construct(e, crate::word_as(this))
    );
    e.mem.set_u32(this, 0x0102_d5c4);
    typed_call!(
        crate::forms::FAMILY,
        0x0048_8f50,
        crate::forms::component_parts::model_construct(e, crate::word_as(at(this, 0x18)))
    );
    typed_call!(
        crate::forms::FAMILY,
        0x0058_22c0,
        crate::forms::lifecycle::construct_11(e, crate::word_as(at(this, 0x30)))
    );
    e.call(
        0x00ec_782f,
        &args![at(this, 0x38), 0xc, 0x2, 0x0048_e270, 0x0048_e2e0],
    );
    e.call(0x004f_15a0, &args![this, 0x36u32]);
    typed_call!(
        crate::forms::FAMILY,
        0x0052_ac20,
        crate::forms::fallout_shared::init_climate(e, crate::word_as(this))
    );
    this
}

// Typed from 0052ab50
/// Scalar deleting destructor of `TESClimate`: the destructor `0052ab80`, then the object freed
/// when bit 0 of `flags` is set. Returns `this`.
pub fn deleting_destruct_climate(e: &mut Engine, this: u32, flags: u32) -> u32 {
    typed_call!(
        crate::forms::FAMILY,
        0x0052_ab80,
        crate::forms::fallout_shared::destruct_climate(e, crate::word_as(this))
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

// Typed from 0052ab80
/// Destructor of `TESClimate`: stores the vtable, runs `00483710` on the object, destroys the two
/// 12-byte elements at +0x38 (`00ec5fce` with `0048e2e0`) and the components at +0x30
/// (`00582320`) and +0x18 (`00489070`), then the `TESForm` base destructor (`00483630`).
pub fn destruct_climate(e: &mut Engine, this: u32) {
    e.mem.set_u32(this, 0x0102_d5c4);
    typed_call!(
        crate::dispatch::FAMILY,
        0x0048_3710,
        crate::dispatch::refs::nothing_1(e, crate::word_as(this))
    );
    typed_call!(
        crate::crt::FAMILY,
        0x00ec_5fce,
        crate::crt::runtime::eh_vector_destructor_iterator(
            e,
            crate::word_as(at(this, 0x38)),
            0xcu32,
            crate::word_as(0x2u32),
            0x0048_e2e0u32
        )
    );
    typed_call!(
        crate::forms::FAMILY,
        0x0058_2320,
        crate::forms::lifecycle::destruct_18(e, crate::word_as(at(this, 0x30)))
    );
    typed_call!(
        crate::forms::FAMILY,
        0x0048_9070,
        crate::forms::operations::tes_model_destruct(e, crate::word_as(at(this, 0x18)))
    );
    typed_call!(
        crate::forms::FAMILY,
        0x0048_3630,
        crate::forms::tesform::destructor(e, crate::word_as(this))
    );
}

// Typed from 0052ac20
pub fn init_climate(e: &mut Engine, this: u32) {
    typed_call!(
        crate::crt::FAMILY,
        0x0040_3d30,
        crate::crt::mem::memset_wrapper(
            e,
            crate::word_as(at(this, 0x50)),
            crate::word_as(0u32),
            6u32
        )
    );
    typed_call!(
        crate::forms::FAMILY,
        0x0052_ac50,
        crate::forms::fallout_shared::set_climate_flag_bits(e, crate::word_as(this), 3u32)
    );
}

// Typed from 0052ac50
pub fn set_climate_flag_bits(e: &mut Engine, this: u32, value: u32) {
    let kept = u32::from(e.mem.u8(at(this, 0x55))) & 0xc0;
    let bits = engine_core::abi::RetVal::into_ret(typed_call!(
        crate::forms::FAMILY,
        0x004a_8f20,
        crate::forms::methods::object_get_2(
            e,
            crate::word_as(value),
            crate::word_as(0xffff_ff3fu32)
        )
    ))
    .u32();
    e.mem.set_u8(at(this, 0x55), low_byte(kept | bits));
}

// ---------------------------------------------------------------------------
// run_0052b6a0
// ---------------------------------------------------------------------------

/// Where one field of the image space's defaults comes from.
enum Source {
    /// A float global the value is copied from (`FLD dword [global]`).
    Global(u32),
    /// `FLD1`.
    One,
    /// `FLDZ`.
    Zero,
}

/// The stores of `0052b780`, in the exe's order.
const IMAGE_SPACE_DEFAULTS: [(u32, Source); 32] = [
    (0x18, Source::Global(0x0101_6248)),
    (0x1c, Source::Global(0x0101_8f98)),
    (0x24, Source::One),
    (0x28, Source::One),
    (0x2c, Source::One),
    (0x30, Source::Global(0x0102_2154)),
    (0x34, Source::Global(0x0102_212c)),
    (0x38, Source::One),
    (0x3c, Source::Zero),
    (0x40, Source::Zero),
    (0x44, Source::Global(0x0101_6088)),
    (0x48, Source::Global(0x0101_6088)),
    (0x4c, Source::One),
    (0x20, Source::One),
    (0x54, Source::Global(0x0102_1c9c)),
    (0x5c, Source::Global(0x0101_df44)),
    (0x58, Source::Global(0x0101_8238)),
    (0x60, Source::Global(0x0101_6248)),
    (0x64, Source::Global(0x0101_6248)),
    (0x68, Source::Global(0x0102_d934)),
    (0x78, Source::Global(0x0101_84f4)),
    (0x6c, Source::Global(0x0102_d930)),
    (0x70, Source::Global(0x0101_6248)),
    (0x74, Source::Global(0x0102_d92c)),
    (0x88, Source::One),
    (0x80, Source::Global(0x0101_6248)),
    (0x84, Source::One),
    (0x7c, Source::One),
    (0x98, Source::Zero),
    (0x8c, Source::One),
    (0x90, Source::One),
    (0x94, Source::One),
];

// Typed from 0052b780
/// The default image space values `GenerateDefaultObjects` sets on the interior and exterior
/// default image spaces: each float of the data from +0x18 to +0x98 (except +0x50) gets 1.0, 0.0
/// or a copy of a float global (the copies quiet a signalling NaN), in the exe's order.
pub fn set_image_space_defaults(e: &mut Engine, this: u32) {
    for (offset, source) in IMAGE_SPACE_DEFAULTS.iter() {
        let bits = match source {
            Source::Global(global) => x87_quiet_bits(e.global::<u32>(*global)),
            Source::One => 0x3f80_0000,
            Source::Zero => 0,
        };
        e.mem.set_u32(at(this, *offset), bits);
    }
}

/// `__RTDynamicCast` from `.?AVTESForm@@` (`01183028`) to `.?AVTESImageSpace@@` (`01184154`).
const TYPE_TES_IMAGE_SPACE: u32 = 0x0118_4154;
/// The size of the block at +0x18 the copy and the comparison cover.
const DATA_SIZE: u32 = 0x98;

/// `form` cast to `TESImageSpace`, or 0.
fn cast_to_image_space(e: &mut Engine, form: u32) -> u32 {
    typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(form),
            0u32,
            crate::word_as(TYPE_TES_FORM),
            crate::word_as(TYPE_TES_IMAGE_SPACE),
            0u32
        )
    )
}

// Typed from 0052b6a0
/// No map name (`thiscall`, one word, `RET 4`; a copy): when `source` casts to
/// `TESImageSpace`, `TESForm::CopyAllComponents` with the cast form, then its 0x98 bytes at
/// +0x18 copied to `this + 0x18`.
pub fn copy_image_space(e: &mut Engine, this: u32, source: u32) {
    let other = cast_to_image_space(e, source);
    if other == 0 {
        return;
    }
    typed_call!(
        crate::forms::FAMILY,
        0x0048_51b0,
        crate::forms::tesform::copy_all_components(e, crate::word_as(this), crate::word_as(other))
    );
    typed_call!(
        crate::crt::FAMILY,
        0x0040_1460,
        crate::crt::mem::memcpy_wrapper(
            e,
            crate::word_as(at(this, 0x18)),
            crate::word_as(at(other, 0x18)),
            crate::word_as(DATA_SIZE)
        )
    );
}

// Typed from 0052b700
pub fn image_space_differs(e: &mut Engine, this: u32, form: u32) -> bool {
    let other = cast_to_image_space(e, form);
    if other == 0 {
        return true;
    }
    if (typed_call!(
        crate::forms::FAMILY,
        0x0048_5270,
        crate::forms::tesform::compare_all_components(
            e,
            crate::word_as(this),
            crate::word_as(other)
        )
    ) != 0)
    {
        return true;
    }
    engine_core::abi::RetVal::into_ret(typed_call!(
        crate::crt::FAMILY,
        0x00ec_4835,
        crate::crt::mem::memcmp(
            e,
            crate::word_as(at(this, 0x18)),
            crate::word_as(at(other, 0x18)),
            crate::word_as(DATA_SIZE)
        )
    ))
    .u32()
        != 0
}

// ---------------------------------------------------------------------------
// run_00531720
// ---------------------------------------------------------------------------

/// The upper clamp of the first single value, and the float both halves of a point get.
const FIRST_VALUE_LIMIT: u32 = 0x0101_8f98;
const POINT_HALF: u32 = 0x0101_6248;
/// `004a4f40` (the answer object and a float): scales the object into the answer.
const SPELL_ARGUMENT: u32 = 0x0102_1d84;
/// The address `00532ff0` answers.
const MODIFIER_DEFAULT: u32 = 0x011c_9750;
const SET_COLOR_A: u32 = 0x00b8_b540;
const SET_COLOR_B: u32 = 0x00b8_b610;
/// The two-float point operators: `004e8880` (`this - other`) and `004dfe30` (`this + other`).
const POINT2_SUBTRACT: u32 = 0x004e_8880;
const POINT2_ADD: u32 = 0x004d_fe30;
/// The `double` 0.5 the position is compared with.
const HALF_DOUBLE: u32 = 0x0101_1588;

/// The single interpolators `00532220` blends, and the frame slot of each blended value.
const BLENDED_SINGLES: [(u32, u32); 8] = [
    (0x504, 0x0c),
    (0x51c, 0x68),
    (0x57c, 0x64),
    (0x594, 0x70),
    (0x5ac, 0x84),
    (0x5c4, 0x90),
    (0x5dc, 0x60),
    (0x5f4, 0x28),
];

/// `value * scale` (`FLD; FMUL dword`), stored as a float and passed on (`FSTP; FLD; FSTP`).
fn scaled(e: &Engine, at: u32, scale: u32) -> u32 {
    x87_quiet_bits(x87_store32(x87_mul(
        x87_load32(e.mem.u32(at)),
        x87_m32(scale),
    )))
}

/// `(theirs - mine) * position + mine` (`FLD; FSUB; FMUL; FADD; FSTP`, all `float` memory
/// operands), stored as a float.
fn blend(theirs: u32, mine: u32, position: u32) -> u32 {
    let difference = x87_sub(x87_load32(theirs), x87_m32(mine));
    x87_store32(x87_add(
        x87_mul(difference, x87_m32(position)),
        x87_m32(mine),
    ))
}

// Typed from 00532220
/// Sets the image-space manager's values to a blend of two modifiers' interpolators (each asked
/// at time 0; a null modifier is `00532ff0`'s object). The strength is
/// `(end - start) * position + start`. The 21 pairs, blended, go to `00b8cb30` with the
/// strength; the colours at +0x534 and +0x558 are blended and their alpha times the strength
/// clamped to 0..1, to `00b8b540`/`00b8b610`. Of the singles the first eight and the last are
/// blended, those at +0x60c and +0x624 are read from both. The first, times the strength and
/// clamped to 0..`[01018f98]`, goes to `00b8af10`; the second times the strength to
/// `00b8afb0`. Each modifier's point is its object's world bound when its byte at +0xe8 is set
/// and it has an object, else its point at +0xec; the blended point goes to `00b8b000` with the
/// third single times the strength and four more. The pair point likewise goes to
/// `00b8b0d0` with the eighth single times the strength, the byte at +0x101 of the first
/// modifier when the position is below 0.5 (else of the second, also for a NaN position) and 0.
/// The last value goes to `00b8af60`.
#[allow(clippy::too_many_arguments)]
pub fn blend_modifiers(
    e: &mut Engine,
    position: u32,
    first: u32,
    second: u32,
    start: u32,
    end: u32,
    first_object: u32,
    second_object: u32,
) {
    let mut first = first;
    if first == 0 {
        first = typed_call!(
            crate::forms::FAMILY,
            0x0053_2ff0,
            crate::forms::fallout_shared::modifier_default(e)
        );
    }
    let mut second = second;
    if second == 0 {
        second = typed_call!(
            crate::forms::FAMILY,
            0x0053_2ff0,
            crate::forms::fallout_shared::modifier_default(e)
        );
    }
    e.with_stack(0x170, |e, base| {
        let base = base.addr();
        let slot = |below: u32| base + 0x170 - below;
        let t_at = slot(0x74);
        e.mem.set_u32(t_at, x87_store32(0.0));
        let manager = typed_call!(
            crate::game_update::FAMILY,
            0x004e_3270,
            crate::game_update::image_space::image_space_manager(e)
        );
        let strength = x87_store32(x87_add(
            x87_mul(x87_sub(x87_load32(end), x87_m32(start)), x87_m32(position)),
            x87_m32(start),
        ));
        e.mem.set_u32(slot(0x6c), strength);
        let mine_at = slot(0xc0);
        let theirs_at = slot(0xbc);
        let buffer = slot(0x30);
        for index in 0..0x15u32 {
            for half in 0..2u32 {
                let offset = 0x114 + index * 0x30 + half * 0x18;
                let t = x87_quiet_bits(e.mem.u32(t_at));
                e.vcall(first + offset, 0x9c, &args![t, 0u32, mine_at]);
                let t = x87_quiet_bits(e.mem.u32(t_at));
                e.vcall(second + offset, 0x9c, &args![t, 0u32, theirs_at]);
                let value = blend(e.mem.u32(theirs_at), e.mem.u32(mine_at), position);
                e.mem.set_u32(buffer + 4 * half, value);
            }
            if index <= 0xd {
                let strength = x87_quiet_bits(e.mem.u32(slot(0x6c)));
                typed_call!(
                    crate::game_update::FAMILY,
                    0x00b8_cb30,
                    crate::game_update::image_space::manager_set_table(
                        e,
                        crate::word_as(manager),
                        1u32,
                        crate::word_as(index),
                        crate::word_as(buffer),
                        crate::word_as(strength)
                    )
                );
            }
            if (0xe..=0x10).contains(&index) {
                let strength = x87_quiet_bits(e.mem.u32(slot(0x6c)));
                typed_call!(
                    crate::game_update::FAMILY,
                    0x00b8_cb30,
                    crate::game_update::image_space::manager_set_table(
                        e,
                        crate::word_as(manager),
                        0u32,
                        crate::word_as(index - 0xe),
                        crate::word_as(buffer),
                        crate::word_as(strength)
                    )
                );
            }
            if (0x11..=0x14).contains(&index) {
                let strength = x87_quiet_bits(e.mem.u32(slot(0x6c)));
                typed_call!(
                    crate::game_update::FAMILY,
                    0x00b8_cb30,
                    crate::game_update::image_space::manager_set_table(
                        e,
                        crate::word_as(manager),
                        3u32,
                        crate::word_as(index - 0x11),
                        crate::word_as(buffer),
                        crate::word_as(strength)
                    )
                );
            }
        }
        let zero = x87_store32(0.0);
        let color = slot(0x20);
        let mine_color = slot(0x54);
        let their_color = slot(0xb0);
        for at in [color, mine_color, their_color] {
            typed_call!(
                crate::extra_data::FAMILY,
                0x0041_4430,
                crate::extra_data::records::color_new(
                    e,
                    crate::word_as(at),
                    crate::word_as(zero),
                    crate::word_as(zero),
                    crate::word_as(zero),
                    crate::word_as(zero)
                )
            );
        }
        for (offset, setter, temporaries) in [
            (0x534u32, SET_COLOR_A, [0xd0u32, 0xe0, 0xf0]),
            (0x558, SET_COLOR_B, [0x100, 0x110, 0x120]),
        ] {
            let t = x87_quiet_bits(e.mem.u32(t_at));
            e.vcall(first + offset, 0x90, &args![t, 0u32, mine_color]);
            let t = x87_quiet_bits(e.mem.u32(t_at));
            e.vcall(second + offset, 0x90, &args![t, 0u32, their_color]);
            let difference = e
                .call(
                    0x0053_2ec0,
                    &args![their_color, slot(temporaries[0]), mine_color],
                )
                .u32();
            let scaled_difference = e
                .call(
                    0x0053_2f40,
                    &args![slot(temporaries[1]), x87_quiet_bits(position), difference],
                )
                .u32();
            let sum = e
                .call(
                    0x0053_2e40,
                    &args![mine_color, slot(temporaries[2]), scaled_difference],
                )
                .u32();
            for word in 0..4 {
                let value = e.mem.u32(sum + 4 * word);
                e.mem.set_u32(color + 4 * word, value);
            }
            let alpha = slot(0x14);
            let product = x87_mul(x87_load32(e.mem.u32(alpha)), x87_m32(e.mem.u32(slot(0x6c))));
            e.mem.set_u32(alpha, x87_store32(product));
            typed_call!(
                crate::game_update::FAMILY,
                0x0053_30e0,
                crate::game_update::image_space::clamp(
                    e,
                    crate::word_as(alpha),
                    crate::word_as(x87_store32(0.0)),
                    crate::word_as(x87_store32(1.0))
                )
            );
            if setter == SET_COLOR_A {
                typed_call!(
                    crate::game_update::FAMILY,
                    0x00b8_b540,
                    crate::game_update::image_space::manager_weigh_color(
                        e,
                        manager,
                        engine_core::Ptr::new(color)
                    )
                );
            } else {
                typed_call!(
                    crate::game_update::FAMILY,
                    0x00b8_b610,
                    crate::game_update::image_space::manager_weigh_color_b(
                        e,
                        manager,
                        engine_core::Ptr::new(color)
                    )
                );
            }
        }
        let mine_single = slot(0x94);
        let their_single = slot(0x10);
        let single = |e: &mut Engine, offset: u32, mine: u32, theirs: u32| {
            let t = x87_quiet_bits(e.mem.u32(t_at));
            e.vcall(first + offset, 0x9c, &args![t, 0u32, mine]);
            let t = x87_quiet_bits(e.mem.u32(t_at));
            e.vcall(second + offset, 0x9c, &args![t, 0u32, theirs]);
        };
        for (offset, target) in BLENDED_SINGLES {
            single(e, offset, mine_single, their_single);
            let value = blend(e.mem.u32(their_single), e.mem.u32(mine_single), position);
            e.mem.set_u32(slot(target), value);
        }
        single(e, 0x60c, slot(0x24), slot(0x80));
        single(e, 0x624, slot(0x44), slot(0x9c));
        single(e, 0x63c, mine_single, their_single);
        let value = blend(e.mem.u32(their_single), e.mem.u32(mine_single), position);
        e.mem.set_u32(slot(0xa0), value);
        let first_value = slot(0xc);
        let product = x87_mul(
            x87_load32(e.mem.u32(first_value)),
            x87_m32(e.mem.u32(slot(0x6c))),
        );
        e.mem.set_u32(first_value, x87_store32(product));
        let limit = x87_quiet_bits(e.mem.u32(FIRST_VALUE_LIMIT));
        typed_call!(
            crate::game_update::FAMILY,
            0x0053_30e0,
            crate::game_update::image_space::clamp(
                e,
                crate::word_as(first_value),
                crate::word_as(x87_store32(0.0)),
                crate::word_as(limit)
            )
        );
        let value = x87_quiet_bits(e.mem.u32(first_value));
        typed_call!(
            crate::game_update::FAMILY,
            0x00b8_af10,
            crate::game_update::image_space::manager_keep_larger_25c(
                e,
                crate::word_as(manager),
                crate::word_as(value)
            )
        );
        let value = scaled(e, slot(0x68), e.mem.u32(slot(0x6c)));
        typed_call!(
            crate::game_update::FAMILY,
            0x00b8_afb0,
            crate::game_update::image_space::manager_keep_larger_264(
                e,
                crate::word_as(manager),
                crate::word_as(value)
            )
        );
        // The blended point.
        let mine_point = slot(0x40);
        let their_point = slot(0x5c);
        for at in [mine_point, their_point] {
            let half = x87_quiet_bits(e.mem.u32(POINT_HALF));
            typed_call!(
                crate::dispatch::FAMILY,
                0x0045_2dc0,
                crate::dispatch::math::point2_new(
                    e,
                    crate::word_as(at),
                    crate::word_as(half),
                    crate::word_as(half)
                )
            );
        }
        let point = slot(0x8c);
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, point));
        if e.mem.u8(first + 0xe8) != 0 && first_object != 0 {
            e.vcall(first_object, 0xbc, &args![]);
            let bound = typed_call!(
                leaf::FAMILY,
                0x0043_d450,
                leaf::world_bound(e, first_object)
            );
            engine_core::typed_call!(
                crate::shader::FAMILY,
                0x00b8_b1c0,
                crate::shader::image_manager::project(
                    e,
                    crate::word_as(manager),
                    crate::word_as(bound),
                    crate::word_as(mine_point)
                )
            );
        }
        if e.mem.u8(second + 0xe8) != 0 && second_object != 0 {
            // The exe calls slot 0xbc of the first object here.
            e.vcall(first_object, 0xbc, &args![]);
            let bound = typed_call!(
                leaf::FAMILY,
                0x0043_d450,
                leaf::world_bound(e, second_object)
            );
            engine_core::typed_call!(
                crate::shader::FAMILY,
                0x00b8_b1c0,
                crate::shader::image_manager::project(
                    e,
                    crate::word_as(manager),
                    crate::word_as(bound),
                    crate::word_as(their_point)
                )
            );
        }
        for (modifier, at) in [(first, mine_point), (second, their_point)] {
            if e.mem.u8(modifier + 0xe8) == 0 {
                let x = e.mem.u32(modifier + 0xec);
                let y = e.mem.u32(modifier + 0xf0);
                e.mem.set_u32(at, x);
                e.mem.set_u32(at + 4, y);
            }
        }
        let difference = e
            .call(
                POINT2_SUBTRACT,
                &args![their_point, slot(0x128), mine_point],
            )
            .u32();
        let scaled_difference = e
            .call(
                0x0053_2fd0,
                &args![slot(0x130), x87_quiet_bits(position), difference],
            )
            .u32();
        let sum = e
            .call(
                POINT2_ADD,
                &args![mine_point, slot(0x138), scaled_difference],
            )
            .u32();
        let x = e.mem.u32(sum);
        let y = e.mem.u32(sum + 4);
        e.mem.set_u32(point, x);
        e.mem.set_u32(point + 4, y);
        let group = [
            scaled(e, slot(0x64), e.mem.u32(slot(0x6c))),
            x87_quiet_bits(e.mem.u32(slot(0x70))),
            x87_quiet_bits(e.mem.u32(slot(0x84))),
            x87_quiet_bits(e.mem.u32(slot(0x90))),
            x87_quiet_bits(e.mem.u32(slot(0x60))),
        ];
        typed_call!(
            crate::game_update::FAMILY,
            0x00b8_b000,
            crate::game_update::image_space::manager_radial_blur(
                e,
                crate::word_as(manager),
                crate::word_as(group[0]),
                crate::word_as(group[1]),
                crate::word_as(group[2]),
                crate::word_as(group[3]),
                crate::word_as(group[4]),
                crate::word_as(point)
            )
        );
        // The blended pair point.
        let mine_pair = slot(0x38);
        let their_pair = slot(0x8);
        for at in [mine_pair, their_pair] {
            typed_call!(
                crate::dispatch::FAMILY,
                0x0045_2dc0,
                crate::dispatch::math::point2_new(
                    e,
                    crate::word_as(at),
                    crate::word_as(zero),
                    crate::word_as(zero)
                )
            );
        }
        let pair = slot(0x7c);
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, pair));
        if e.mem.u8(first + 0x100) != 0 && first_object != 0 {
            e.vcall(first_object, 0xbc, &args![]);
            let bound = typed_call!(
                leaf::FAMILY,
                0x0043_d450,
                leaf::world_bound(e, first_object)
            );
            engine_core::typed_call!(
                crate::shader::FAMILY,
                0x00b8_bb70,
                crate::shader::image_manager::set_distance(
                    e,
                    crate::word_as(manager),
                    crate::word_as(bound),
                    crate::word_as(mine_pair)
                )
            );
        }
        if e.mem.u8(second + 0x100) != 0 && second_object != 0 {
            e.vcall(second_object, 0xbc, &args![]);
            let bound = typed_call!(
                leaf::FAMILY,
                0x0043_d450,
                leaf::world_bound(e, second_object)
            );
            engine_core::typed_call!(
                crate::shader::FAMILY,
                0x00b8_bb70,
                crate::shader::image_manager::set_distance(
                    e,
                    crate::word_as(manager),
                    crate::word_as(bound),
                    crate::word_as(their_pair)
                )
            );
        }
        for (modifier, at, x_slot, y_slot, temporary) in [
            (first, mine_pair, 0x24u32, 0x44u32, 0x140u32),
            (second, their_pair, 0x80, 0x9c, 0x148),
        ] {
            if e.mem.u8(modifier + 0x100) == 0 {
                let y = x87_quiet_bits(e.mem.u32(slot(y_slot)));
                let x = x87_quiet_bits(e.mem.u32(slot(x_slot)));
                let made = typed_call!(
                    crate::dispatch::FAMILY,
                    0x0045_2dc0,
                    crate::dispatch::math::point2_new(
                        e,
                        crate::word_as(slot(temporary)),
                        crate::word_as(x),
                        crate::word_as(y)
                    )
                )
                .addr();
                let x = e.mem.u32(made);
                let y = e.mem.u32(made + 4);
                e.mem.set_u32(at, x);
                e.mem.set_u32(at + 4, y);
            }
        }
        let difference = e
            .call(POINT2_SUBTRACT, &args![their_pair, slot(0x150), mine_pair])
            .u32();
        let scaled_difference = e
            .call(
                0x0053_2fd0,
                &args![slot(0x158), x87_quiet_bits(position), difference],
            )
            .u32();
        let sum = e
            .call(
                POINT2_ADD,
                &args![mine_pair, slot(0x160), scaled_difference],
            )
            .u32();
        let x = e.mem.u32(sum);
        let y = e.mem.u32(sum + 4);
        e.mem.set_u32(pair, x);
        e.mem.set_u32(pair + 4, y);
        // FCOMP double [01011588]; TEST AH,5; JP: the second modifier's
        // byte unless the position is below 0.5 (ordered).
        let flag = if x87_load32(position) < e.global::<f64>(HALF_DOUBLE) {
            e.mem.u8(first + 0x101)
        } else {
            e.mem.u8(second + 0x101)
        };
        e.mem.set_u8(slot(0x169), flag);
        let value = scaled(e, slot(0x28), e.mem.u32(slot(0x6c)));
        let low = x87_quiet_bits(e.mem.u32(pair));
        let high = x87_quiet_bits(e.mem.u32(pair + 4));
        typed_call!(
            crate::game_update::FAMILY,
            0x00b8_b0d0,
            crate::game_update::image_space::manager_dof(
                e,
                crate::word_as(manager),
                crate::word_as(value),
                u32::from(flag),
                crate::word_as(zero),
                crate::word_as(low),
                crate::word_as(high)
            )
        );
        let last = x87_quiet_bits(e.mem.u32(slot(0xa0)));
        typed_call!(
            crate::game_update::FAMILY,
            0x00b8_af60,
            crate::game_update::image_space::manager_keep_larger_2f0(
                e,
                crate::word_as(manager),
                crate::word_as(last)
            )
        );
    });
}

// Typed from 00532e40
/// `answer = this + other` for four floats (`this` copied first, each sum through the x87
/// stack). Answers `answer`.
pub fn add_four(e: &mut Engine, this: u32, answer: u32, other: u32) -> u32 {
    for word in 0..4u32 {
        let at = 4 * word;
        let sum = x87_add(
            x87_load32(e.mem.u32(this + at)),
            x87_m32(e.mem.u32(other + at)),
        );
        e.mem.set_u32(answer + at, x87_store32(sum));
    }
    answer
}

// Typed from 00532ec0
/// `answer = this - other` for four floats, as `00532e40` does the sum. Answers `answer`.
pub fn subtract_four(e: &mut Engine, this: u32, answer: u32, other: u32) -> u32 {
    for word in 0..4u32 {
        let at = 4 * word;
        let difference = x87_sub(
            x87_load32(e.mem.u32(this + at)),
            x87_m32(e.mem.u32(other + at)),
        );
        e.mem.set_u32(answer + at, x87_store32(difference));
    }
    answer
}

// Typed from 00532f60
/// `answer = this * scale` for four floats (`this` copied first). Answers `answer`.
pub fn multiply_four(e: &mut Engine, this: u32, answer: u32, scale: u32) -> u32 {
    for word in 0..4u32 {
        let at = 4 * word;
        let product = x87_mul(x87_load32(e.mem.u32(this + at)), x87_m32(scale));
        e.mem.set_u32(answer + at, x87_store32(product));
    }
    answer
}

// Typed from 00532f40
/// The `scale * value` operator: `00532f60` on `value` (the float copied through the x87 stack).
/// Answers `answer`.
pub fn scale_four(e: &mut Engine, answer: u32, scale: u32, value: u32) -> u32 {
    typed_call!(
        crate::forms::FAMILY,
        0x0053_2f60,
        crate::forms::fallout_shared::multiply_four(
            e,
            crate::word_as(value),
            crate::word_as(answer),
            crate::word_as(x87_quiet_bits(scale))
        )
    );
    answer
}

// Typed from 00532fd0
/// The same operator for another class, `004a4f40` on `value`. Answers `answer`.
pub fn scale_four_into(e: &mut Engine, answer: u32, scale: u32, value: u32) -> u32 {
    typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_4f40,
        crate::cell_refs::reference_updates::bgsprimitive_initialize_offset(
            e,
            crate::word_as(value),
            crate::word_as(answer),
            crate::word_as(x87_quiet_bits(scale))
        )
    );
    answer
}

// Typed from 00532ff0
/// No argument: the address `011c9750`.
pub fn modifier_default(_e: &mut Engine) -> u32 {
    MODIFIER_DEFAULT
}

// Typed from 005330a0
/// The object's own slot `0x14`, the byte at +0x20 set, then `004f5d90` on the object at +0x700
/// with the float at `01021d84`.
pub fn reset_modifier(e: &mut Engine, this: u32) {
    e.vcall(this, 0x14, &[]);
    e.mem.set_u8(at(this, 0x20), 1);
    let value = x87_quiet_bits(e.mem.u32(SPELL_ARGUMENT));
    let target = e.mem.u32(at(this, 0x700));
    typed_call!(
        crate::forms::FAMILY,
        0x004f_5d90,
        crate::forms::region::set_second_float(e, crate::word_as(target), crate::word_as(value))
    );
}

// Typed from 00533000
/// Three out pointers: when `00559450` on the member at +0x10 answers an object, `00533060` on it
/// with the three pointers; otherwise the two words and the byte are cleared and the answer is 0.
pub fn read_member_outputs(e: &mut Engine, this: u32, first: u32, second: u32, flag: u32) -> u32 {
    let member = at(this, 0x10);
    if typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, member)) == 0 {
        e.mem.set_u32(first, 0);
        e.mem.set_u32(second, 0);
        e.mem.set_u8(flag, 0);
        return 0;
    }
    let object = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, member));
    typed_call!(
        crate::forms::FAMILY,
        0x0053_3060,
        crate::forms::fallout_shared::member_outputs(
            e,
            crate::word_as(object),
            crate::word_as(first),
            crate::word_as(second),
            crate::word_as(flag)
        )
    )
}

// Typed from 00533060
/// Stores the word at +8 in `first`, the word at +0x10 in `second` and the byte at +0x14 in
/// `flag`; answers the word at +0xC.
pub fn member_outputs(e: &mut Engine, this: u32, first: u32, second: u32, flag: u32) -> u32 {
    let word = e.mem.u32(at(this, 8));
    e.mem.set_u32(first, word);
    let word = e.mem.u32(at(this, 0x10));
    e.mem.set_u32(second, word);
    let byte = e.mem.u8(at(this, 0x14));
    e.mem.set_u8(flag, byte);
    e.mem.u32(at(this, 0xc))
}

// ---------------------------------------------------------------------------
// run_00540b70, run_00540c20, run_00541570
// ---------------------------------------------------------------------------

// Typed from 00540b70
/// Releases a buffer through `allocator`: `0062a120(this)`; when bit 31 of the word at +8 is
/// clear, `00540c20(allocator, buffer, capacity)` with the capacity from `0062a100`. Then the
/// buffer word is cleared and the word at +8 becomes `0x80000000`.
pub fn release_buffer(e: &mut Engine, this: u32, allocator: u32) {
    typed_call!(
        crate::havok::FAMILY,
        0x0062_a120,
        crate::havok::arrays::clear_words(e, crate::word_as(this))
    );
    if e.mem.u32(at(this, 8)) & 0x8000_0000 == 0 {
        let capacity = typed_call!(
            crate::havok::FAMILY,
            0x0062_a100,
            crate::havok::arrays::word_capacity(e, crate::word_as(this))
        );
        let buffer = e.mem.u32(this);
        typed_call!(
            crate::forms::FAMILY,
            0x0054_0c20,
            crate::forms::fallout_shared::release_slot(
                e,
                crate::word_as(allocator),
                crate::word_as(buffer),
                crate::word_as(capacity)
            )
        );
    }
    e.mem.set_u32(this, 0);
    e.mem.set_u32(at(this, 8), 0x8000_0000);
}

// Typed from 00540c20
/// Calls `this`'s virtual slot +0x10 with `first` and `second`.
pub fn release_slot(e: &mut Engine, this: u32, first: u32, second: u32) {
    e.vcall(this, 0x10, &args![first, second]);
}

// Typed from 00541570
/// A byte getter: the byte at +0x1C, zero-extended.
pub fn byte_1c(e: &mut Engine, this: u32) -> u32 {
    u32::from(e.mem.u8(at(this, 0x1c)))
}

// Typed from 00541590
/// A byte getter: the byte at +0x1F.
pub fn byte_1f(e: &mut Engine, this: u32) -> u8 {
    e.mem.u8(at(this, 0x1f))
}

// ---------------------------------------------------------------------------
// run_0055a240, run_00555be0
// ---------------------------------------------------------------------------

const CLOSE_HANDLE: u32 = 0x00fd_f07c;

// Typed from 0055a290
/// A forwarder: hands `this` to `0055a2b0`; returns nothing.
pub fn forward_to_member_destructor(e: &mut Engine, this: u32) {
    typed_call!(
        crate::forms::FAMILY,
        0x0055_a2b0,
        crate::forms::fallout_shared::destruct_member_8(e, crate::word_as(this))
    );
}

// Typed from 0055a240
/// A scalar deleting destructor: the destructor body (`0055a290`), then `00401030(this)` when
/// bit 0 of `flags` is set. Returns `this`.
pub fn deleting_destructor(e: &mut Engine, this: u32, flags: u32) -> u32 {
    typed_call!(
        crate::forms::FAMILY,
        0x0055_a290,
        crate::forms::fallout_shared::forward_to_member_destructor(e, crate::word_as(this))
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

// Typed from 0055a270
/// A constructor: `0054acf0` on the member at +8. Returns `this`.
pub fn construct_member(e: &mut Engine, this: u32) -> u32 {
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0054_acf0,
        crate::cell_refs::lifecycle::tesobjectcell_initialize(e, crate::word_as(at(this, 8)))
    );
    this
}

// Typed from 0055a2b0
/// The destructor of the member at +8 (`006208d0`, `CameraCaster::~CameraCaster`).
pub fn destruct_member_8(e: &mut Engine, this: u32) {
    typed_call!(
        crate::havok::FAMILY,
        0x0062_08d0,
        crate::havok::camera_caster::camera_caster_release(e, crate::word_as(at(this, 8)))
    );
}

// Typed from 0055a2d0
/// Closes the handle at +4 (`CloseHandle`).
pub fn close_handle_4(e: &mut Engine, this: u32) {
    let handle = e.mem.u32(at(this, 4));
    e.call(CLOSE_HANDLE, &args![handle]);
}

/// The position of the last seen-data update and the guard word of its one-time initialisation.
/// The player character pointer and JIP MiniMap's seam at this function's first byte.
/// `FLT_MAX` (a `float`), `0.0` and `4096.0` (doubles), and the float setting of the seen distance.
const ZERO: u32 = 0x0101_2060;
const SEEN_DISTANCE_SETTING: u32 = 0x011c_a094;

// Typed from 00556850
/// Whether bit 0 of the byte at +0x25 of the cell is set.
pub fn cell_skip_flag(e: &mut Engine, this: u32) -> bool {
    e.mem.u8(at(this, 0x25)) & 1 != 0
}

// Typed from 00555be0
/// Clears the seen data of the reference's extra data (`004610d0`, then
/// `ExtraDataList::SetSeenData(0)`), clears bit 0 of the byte at +0x25 and calls its own slot
/// +0x4C with 0x80000000.
pub fn clear_seen_data(e: &mut Engine, this: u32) {
    let extra = typed_call!(
        crate::forms::FAMILY,
        0x0046_10d0,
        crate::forms::unplaced_members::member_28(e, crate::word_as(this))
    );
    typed_call!(
        crate::extra_data::FAMILY,
        0x0042_1940,
        crate::extra_data::followers::set_seen_data(e, crate::word_as(extra), 0u32)
    );
    let where_at = at(this, 0x25);
    let byte = e.mem.u8(where_at) & 0xfe;
    e.mem.set_u8(where_at, byte);
    e.vcall(this, 0x4c, &args![0x8000_0000u32]);
}

/// `00406d90` of the float word `bits` (pushed after `FLD`).
fn float_to_int(e: &mut Engine, bits: u32) -> i32 {
    typed_call!(
        crate::crt::FAMILY,
        0x0040_6d90,
        crate::crt::game_wrappers::round_to_int(e, crate::word_as(x87_quiet_bits(bits)))
    )
}

/// `FILD dword`, `FSTP dword`: an integer as a float word.
fn int_to_float(value: i32) -> u32 {
    x87_store32(f64::from(value))
}

/// The seen distance (the float setting at `011ca094`) as an `x87_m32` operand.
fn seen_distance(e: &mut Engine) -> f64 {
    let value = typed_call!(
        crate::game_update::FAMILY,
        0x0040_3e20,
        crate::game_update::readers::setting_float(e, crate::word_as(SEEN_DISTANCE_SETTING))
    );
    x87_m32(e.mem.u32(value))
}

/// The step toward a neighbouring cell along one axis: -1 when `position` is within the seen
/// distance of the low edge, 1 when it is within it of the high edge (the exe's compares, NaN
/// included), else 0.
fn edge_step(e: &mut Engine, position: u32, low: u32, high: u32) -> i32 {
    let below = x87_sub(x87_load32(position), seen_distance(e));
    let low = x87_load32(low);
    if !(low < below || low.is_nan() || below.is_nan()) {
        return -1;
    }
    let above = x87_add(x87_load32(position), seen_distance(e));
    let high = x87_load32(high);
    i32::from(high <= above)
}

/// The center of seen section `(x, y)` (`(x << 12) + 0x800`) as a float word.
fn section_center(value: i32) -> u32 {
    int_to_float(value.wrapping_shl(12).wrapping_add(0x800))
}

/// Builds the point `(x, y, z)` with the `NiPoint3` constructor on the temporary and copies it
/// to `out`.
fn build_point(e: &mut Engine, temporary: u32, out: u32, x: u32, y: u32, z: u32) {
    let point = typed_call!(
        leaf::FAMILY,
        0x0041_6870,
        leaf::point3_new(e, temporary, x, y, x87_quiet_bits(z))
    );
    for i in 0..3 {
        let word = e.mem.u32(point + 4 * i);
        e.mem.set_u32(out + 4 * i, word);
    }
}

// Typed from 00555f60
/// Updates the cell's seen data from `position` (`RET 4`).
pub fn update_cell_seen_data(e: &mut Engine, this: u32, position: u32) {
    let cell = this;
    if !typed_call!(
        crate::game_update::FAMILY,
        0x0042_5fd0,
        crate::game_update::frame::cell_is_interior(e, crate::word_as(cell))
    ) {
        if typed_call!(
            crate::forms::FAMILY,
            0x0055_6850,
            crate::forms::fallout_shared::cell_skip_flag(e, crate::word_as(cell))
        ) {
            return;
        }
        let mut seen = typed_call!(
            crate::extra_data::FAMILY,
            0x0055_5bc0,
            crate::extra_data::more_setters::seen_data_at_28(e, crate::word_as(cell))
        );
        if seen == 0 {
            let block = typed_call!(
                crate::crt::FAMILY,
                0x0040_1000,
                crate::crt::crt_a::operator_new(e, 0x24u32)
            )
            .addr();
            seen = if block != 0 {
                typed_call!(
                    crate::main_unit::FAMILY,
                    0x0087_9940,
                    crate::main_unit::misc_018::fn_00879940(e, crate::word_as(block))
                )
                .addr()
            } else {
                0
            };
            let extra = typed_call!(
                crate::forms::FAMILY,
                0x0046_10d0,
                crate::forms::unplaced_members::member_28(e, crate::word_as(cell))
            );
            typed_call!(
                crate::extra_data::FAMILY,
                0x0042_1940,
                crate::extra_data::followers::set_seen_data(
                    e,
                    crate::word_as(extra),
                    crate::word_as(seen)
                )
            );
            e.vcall(cell, 0x48, &args![0x8000_0000u32]);
        }
        let z = e.mem.u32(position + 8);
        e.with_stack(0xc, |e, corner| {
            let y = typed_call!(
                crate::game_update::FAMILY,
                0x0054_4c60,
                crate::game_update::frame::cell_grid_y(e, crate::word_as(cell))
            );
            let y = int_to_float(y.wrapping_shl(12));
            let x = typed_call!(
                crate::game_update::FAMILY,
                0x0054_4c30,
                crate::game_update::frame::cell_grid_x(e, crate::word_as(cell))
            );
            let x = int_to_float(x.wrapping_shl(12));
            typed_call!(
                leaf::FAMILY,
                0x0041_6870,
                leaf::point3_new(e, corner, x, y, x87_quiet_bits(z))
            );
            if typed_call!(
                crate::dispatch::FAMILY,
                0x0087_9ad0,
                crate::dispatch::misc_018::fn_00879ad0(
                    e,
                    crate::word_as(seen),
                    crate::word_as(position),
                    crate::word_as(corner)
                )
            ) {
                typed_call!(
                    crate::forms::FAMILY,
                    0x0055_5be0,
                    crate::forms::fallout_shared::clear_seen_data(e, crate::word_as(cell))
                );
                typed_call!(crate::cell_refs::FAMILY, 0x0054_4440, crate::cell_refs::methods::tesobjectcell_clear_c_cell_game_flags(e, crate::word_as(cell), true); words cell, 1u32);
            }
        });
        return;
    }
    e.with_stack(0xd0, |e, locals| {
        let local_position = locals.addr();
        let cells = local_position + 0xc;
        let points = local_position + 0x30;
        let temporary = local_position + 0x9c;
        let low = local_position + 0xa8;
        let high = local_position + 0xb0;
        for i in 0..3 {
            let word = e.mem.u32(position + 4 * i);
            e.mem.set_u32(local_position + 4 * i, word);
        }
        let rotation = engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0055_5ad0, crate::cell_refs::reference_streams::tesobjectcell_query_cell_is_interior(e, crate::word_as(cell)); registers cell).f64();
        if rotation != e.global::<f64>(ZERO) {
            typed_call!(crate::cell_refs::FAMILY, 0x0055_5b10, crate::cell_refs::reference_queries::tes_object_cell_adjust_coord_for_north_rotation(e, crate::word_as(cell), crate::word_as(position), crate::word_as(local_position), crate::word_as(1u32)));
            typed_call!(
                crate::dispatch::FAMILY,
                0x0040_1050,
                crate::dispatch::math::construct_array(
                    e,
                    crate::word_as(points),
                    0xcu32,
                    crate::word_as(9u32),
                    crate::word_as(0x0068_15c0)
                )
            );
            typed_call!(
                crate::crt::FAMILY,
                0x0040_3d30,
                crate::crt::mem::memset_wrapper(
                    e,
                    crate::word_as(cells),
                    crate::word_as(0u32),
                    0x24u32
                )
            );
            typed_call!(
                crate::crt::FAMILY,
                0x0040_3d30,
                crate::crt::mem::memset_wrapper(
                    e,
                    crate::word_as(points),
                    crate::word_as(0u32),
                    0x6cu32
                )
            );
            let x_bits = e.mem.u32(local_position);
            let section_x = float_to_int(e, x_bits).wrapping_sub(0x800) >> 12;
            let y_bits = e.mem.u32(local_position + 4);
            let section_y = float_to_int(e, y_bits).wrapping_sub(0x800) >> 12;
            let mut count = 0u32;
            for dx in -1i32..=1 {
                for dy in -1i32..=1 {
                    let x = section_x.wrapping_add(dx);
                    let y = section_y.wrapping_add(dy);
                    let section = engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0055_6ef0, crate::cell_refs::reference_streams::tes_object_cell_get_int_seen_section(e, crate::word_as(cell), crate::word_as(x), crate::word_as(y), crate::word_as(1u32))).addr();
                    e.mem.set_u32(cells + 4 * count, section);
                    let z = e.mem.u32(local_position + 8);
                    build_point(
                        e,
                        temporary,
                        points + 0xc * count,
                        section_center(x),
                        section_center(y),
                        z,
                    );
                    count += 1;
                }
            }
            for index in 0..9 {
                let section = e.mem.u32(cells + 4 * index);
                if section == 0 {
                    break;
                }
                typed_call!(
                    crate::dispatch::FAMILY,
                    0x0087_9ad0,
                    crate::dispatch::misc_018::fn_00879ad0(
                        e,
                        crate::word_as(section),
                        crate::word_as(local_position),
                        crate::word_as(points + 0xc * index)
                    )
                );
            }
            return;
        }
        typed_call!(
            crate::dispatch::FAMILY,
            0x0040_1050,
            crate::dispatch::math::construct_array(
                e,
                crate::word_as(points),
                0xcu32,
                crate::word_as(4u32),
                crate::word_as(0x0068_15c0)
            )
        );
        typed_call!(
            crate::crt::FAMILY,
            0x0040_3d30,
            crate::crt::mem::memset_wrapper(
                e,
                crate::word_as(cells),
                crate::word_as(0u32),
                0x10u32
            )
        );
        typed_call!(
            crate::crt::FAMILY,
            0x0040_3d30,
            crate::crt::mem::memset_wrapper(
                e,
                crate::word_as(points),
                crate::word_as(0u32),
                0x30u32
            )
        );
        let x_bits = e.mem.u32(local_position);
        let section_x = float_to_int(e, x_bits).wrapping_sub(0x800) >> 12;
        let y_bits = e.mem.u32(local_position + 4);
        let section_y = float_to_int(e, y_bits).wrapping_sub(0x800) >> 12;
        let section = e
            .call(0x0055_6ef0, &args![cell, section_x, section_y, 1u32])
            .u32();
        e.mem.set_u32(cells, section);
        let z = e.mem.u32(local_position + 8);
        build_point(
            e,
            temporary,
            points,
            section_center(section_x),
            section_center(section_y),
            z,
        );
        typed_call!(
            crate::dispatch::FAMILY,
            0x0045_2dc0,
            crate::dispatch::math::point2_new(
                e,
                crate::word_as(low),
                crate::word_as(section_center(section_x)),
                crate::word_as(section_center(section_y))
            )
        );
        typed_call!(
            crate::dispatch::FAMILY,
            0x0045_2dc0,
            crate::dispatch::math::point2_new(
                e,
                crate::word_as(high),
                crate::word_as(section_center(section_x.wrapping_add(0x1000))),
                crate::word_as(section_center(section_y.wrapping_add(0x1000)))
            )
        );
        let (x, low_x, high_x) = (e.mem.u32(local_position), e.mem.u32(low), e.mem.u32(high));
        let step_x = edge_step(e, x, low_x, high_x);
        let (y, low_y, high_y) = (
            e.mem.u32(local_position + 4),
            e.mem.u32(low + 4),
            e.mem.u32(high + 4),
        );
        let step_y = edge_step(e, y, low_y, high_y);
        let mut count = 1u32;
        let neighbours = [
            (step_x != 0, step_x, 0),
            (step_y != 0, 0, step_y),
            (step_x != 0 && step_y != 0, step_x, step_y),
        ];
        for (wanted, dx, dy) in neighbours {
            if !wanted {
                continue;
            }
            let x = section_x.wrapping_add(dx);
            let y = section_y.wrapping_add(dy);
            let z = e.mem.u32(local_position + 8);
            build_point(
                e,
                temporary,
                points + 0xc * count,
                section_center(x),
                section_center(y),
                z,
            );
            let section = engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0055_6ef0, crate::cell_refs::reference_streams::tes_object_cell_get_int_seen_section(e, crate::word_as(cell), crate::word_as(x), crate::word_as(y), crate::word_as(1u32))).addr();
            e.mem.set_u32(cells + 4 * count, section);
            count += 1;
        }
        for index in 0..4 {
            let section = e.mem.u32(cells + 4 * index);
            if section == 0 {
                break;
            }
            typed_call!(
                crate::dispatch::FAMILY,
                0x0087_9ad0,
                crate::dispatch::misc_018::fn_00879ad0(
                    e,
                    crate::word_as(section),
                    crate::word_as(local_position),
                    crate::word_as(points + 0xc * index)
                )
            );
        }
    });
}

// ---------------------------------------------------------------------------
// run_00564e00, run_00565090
// ---------------------------------------------------------------------------

/// The extra data type these functions handle, and the callees that work on it.
const EXTRA_TYPE: u32 = 0x92;

// Typed from 00564e00
/// True when the object at +0x20 exists and has bit 0x8000 set in its word at +8.
pub fn related_flagged(e: &mut Engine, this: u32) -> bool {
    let mut result = false;
    if typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, this)) != 0 {
        let related = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, this));
        if typed_call!(
            crate::forms::FAMILY,
            0x0056_4e40,
            crate::forms::fallout_shared::flag_8000(e, crate::word_as(related))
        ) {
            result = true;
        }
    }
    result
}

// Typed from 00564e40
/// Bit 0x8000 of the word at +8.
pub fn flag_8000(e: &mut Engine, this: u32) -> bool {
    e.mem.u32(at(this, 8)) & 0x8000 != 0
}

// Typed from 00564e60
/// True when bit 0x8000 is set in the word at +8 (`0044ddc0`), or when the object at +0x20
/// exists and has it set in its word at +8.
pub fn flag_8000_or_related(e: &mut Engine, this: u32) -> bool {
    let flags = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, this));
    if flags & 0x8000 != 0 {
        return true;
    }
    if typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, this)) != 0 {
        let related = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, this));
        if typed_call!(
            crate::forms::FAMILY,
            0x0056_4e40,
            crate::forms::fallout_shared::flag_8000(e, crate::word_as(related))
        ) {
            return true;
        }
    }
    false
}

// Typed from 00564eb0
/// Sets (`set` non-zero) or clears bit 0x8000 of the word at +8 and stores it back (`00403550`).
pub fn set_flag_8000(e: &mut Engine, this: u32, set: u8) {
    let mut flags = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, this));
    if set != 0 {
        flags |= 0x8000;
    } else {
        flags &= 0xffff_7fff;
    }
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0040_3550,
        crate::cell_refs::extra_list::set_next(e, crate::word_as(this), crate::word_as(flags))
    );
}

// Typed from 00564f00
/// True when the object has the extra data 0x92 and bit 1 of its flags is set.
pub fn extra_flag_2(e: &mut Engine, this: u32) -> bool {
    let extra = typed_call!(
        crate::dispatch::FAMILY,
        0x0052_7080,
        crate::dispatch::loaded_refs::extra_data_lookup(
            e,
            crate::word_as(this),
            crate::word_as(EXTRA_TYPE)
        )
    );
    if extra != 0 {
        let flags = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, extra));
        if flags & 2 != 0 {
            return true;
        }
    }
    false
}

// Typed from 00564f40
/// Sets (`set` non-zero) or clears bit 1 in the flags of the object's extra data 0x92. The extra
/// data is created and added when it is missing and `set` is exactly 1. When it exists: its
/// flags are updated (`0041fd00`), it is removed again when they become zero (`00410140`), and
/// the object's virtual slot 0x48 is called with 0x80000000.
pub fn set_extra_flag_2(e: &mut Engine, this: u32, set: u8) {
    let mut extra = typed_call!(
        crate::dispatch::FAMILY,
        0x0052_7080,
        crate::dispatch::loaded_refs::extra_data_lookup(
            e,
            crate::word_as(this),
            crate::word_as(EXTRA_TYPE)
        )
    );
    if set == 1 && extra == 0 {
        let block = typed_call!(
            crate::crt::FAMILY,
            0x0040_1000,
            crate::crt::crt_a::operator_new(e, 0x14u32)
        )
        .addr();
        let created = if block != 0 {
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0041_1e40,
                crate::cell_refs::extra_list::type_92_new(e, crate::word_as(block))
            )
        } else {
            0
        };
        let list = typed_call!(
            crate::scripts::FAMILY,
            0x005d_43c0,
            crate::scripts::fields::tesscriptfunctions_member_address_at_44(
                e,
                crate::word_as(this)
            )
        );
        extra = typed_call!(
            crate::cell_refs::FAMILY,
            0x0040_ff60,
            crate::cell_refs::extra_list::add_extra(
                e,
                crate::word_as(list),
                crate::word_as(created)
            )
        );
    }
    if extra != 0 {
        let mut flags = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, extra));
        if set != 0 {
            flags |= 2;
        } else {
            flags &= 0xffff_fffd;
        }
        typed_call!(
            crate::magic::FAMILY,
            0x0041_fd00,
            crate::magic::fields::non_actor_magic_caster_set_current_spell(
                e,
                crate::word_as(extra),
                crate::word_as(flags)
            )
        );
        if flags == 0 {
            let list = typed_call!(
                crate::scripts::FAMILY,
                0x005d_43c0,
                crate::scripts::fields::tesscriptfunctions_member_address_at_44(
                    e,
                    crate::word_as(this)
                )
            );
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0041_0140,
                crate::cell_refs::extra_list::remove_extra_of_type(
                    e,
                    crate::word_as(list),
                    crate::word_as(EXTRA_TYPE)
                )
            );
        }
        e.vcall(this, 0x48, &args![0x8000_0000u32]);
    }
}

// Typed from 00565090
/// Whether the reference has the type-0x92 extra data with flag 8 set.
pub fn extra_flag_8(e: &mut Engine, this: u32) -> bool {
    let extra = typed_call!(
        crate::dispatch::FAMILY,
        0x0052_7080,
        crate::dispatch::loaded_refs::extra_data_lookup(
            e,
            crate::word_as(this),
            crate::word_as(EXTRA_TYPE)
        )
    );
    extra != 0 && typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, extra)) & 8 != 0
}

// Typed from 005651e0
/// Whether flag 0x80000 of the form's flags (`0044ddc0`) is set.
pub fn form_flag_80000(e: &mut Engine, this: u32) -> bool {
    typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, this)) & 0x0008_0000 != 0
}

// Typed from 005650d0
/// Sets (`set` non-zero) or clears flag 8 of the reference's type-0x92 extra data, creating it
/// (0x14 bytes, `00411e40`, added to the extra list) when `set` is exactly 1 and it is missing,
/// and removing it once its flags are 0; then vtable +0x48 with 0x80000000.
pub fn set_extra_flag_8(e: &mut Engine, this: u32, set: u8) {
    let mut extra = typed_call!(
        crate::dispatch::FAMILY,
        0x0052_7080,
        crate::dispatch::loaded_refs::extra_data_lookup(
            e,
            crate::word_as(this),
            crate::word_as(EXTRA_TYPE)
        )
    );
    if set == 1 && extra == 0 {
        let block = typed_call!(
            crate::crt::FAMILY,
            0x0040_1000,
            crate::crt::crt_a::operator_new(e, 0x14u32)
        )
        .addr();
        let data = if block != 0 {
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0041_1e40,
                crate::cell_refs::extra_list::type_92_new(e, crate::word_as(block))
            )
        } else {
            0
        };
        let list = typed_call!(
            crate::scripts::FAMILY,
            0x005d_43c0,
            crate::scripts::fields::tesscriptfunctions_member_address_at_44(
                e,
                crate::word_as(this)
            )
        );
        extra = typed_call!(
            crate::cell_refs::FAMILY,
            0x0040_ff60,
            crate::cell_refs::extra_list::add_extra(e, crate::word_as(list), crate::word_as(data))
        );
    }
    if extra != 0 {
        let mut flags = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, extra));
        if set != 0 {
            flags |= 8;
        } else {
            flags &= 0xffff_fff7;
        }
        typed_call!(
            crate::magic::FAMILY,
            0x0041_fd00,
            crate::magic::fields::non_actor_magic_caster_set_current_spell(
                e,
                crate::word_as(extra),
                crate::word_as(flags)
            )
        );
        if flags == 0 {
            let list = typed_call!(
                crate::scripts::FAMILY,
                0x005d_43c0,
                crate::scripts::fields::tesscriptfunctions_member_address_at_44(
                    e,
                    crate::word_as(this)
                )
            );
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0041_0140,
                crate::cell_refs::extra_list::remove_extra_of_type(
                    e,
                    crate::word_as(list),
                    crate::word_as(EXTRA_TYPE)
                )
            );
        }
        e.vcall(this, 0x48, &args![0x8000_0000u32]);
    }
}

// ---------------------------------------------------------------------------
// run_0057cb20, run_0057cbe0
// ---------------------------------------------------------------------------

// Typed from 0057cb20
/// Releases a Havok-style array: `00626870` on it, then, unless the capacity word at +8 has its
/// 0x80000000 (do not free) bit, its data (+0) goes back to `allocator` through `0057cc10` with
/// the capacity `0062a100` gives. The data becomes 0 and the capacity word 0x80000000.
pub fn release_havok_array(e: &mut Engine, this: u32, allocator: u32) {
    typed_call!(
        crate::havok::FAMILY,
        0x0062_6870,
        crate::havok::bodies::clear_count(e, crate::word_as(this))
    );
    if e.mem.u32(at(this, 8)) & 0x8000_0000 == 0 {
        let size = typed_call!(
            crate::havok::FAMILY,
            0x0062_a100,
            crate::havok::arrays::word_capacity(e, crate::word_as(this))
        );
        let data = e.mem.u32(this);
        typed_call!(
            crate::forms::FAMILY,
            0x0057_cc10,
            crate::forms::fallout_shared::free_block(
                e,
                crate::word_as(allocator),
                crate::word_as(data),
                crate::word_as(size)
            )
        );
    }
    e.mem.set_u32(this, 0);
    e.mem.set_u32(at(this, 8), 0x8000_0000);
}

/// The word `0057ce60` answers (`011c9f6c`), the two floats `0057ce70` stores (`01200500`,
/// `01200504`), the user count `0057cd10` raises and `0057ce90` lowers (`011ca444`) and the two
/// blocks the first user makes and the last one frees (`011ca43c`, `011ca440`).
const SIZE_WORD: u32 = 0x011c_9f6c;
const FLOAT_PAIR: u32 = 0x0120_0500;
const USER_COUNT: u32 = 0x011c_a444;
const ELEMENT_BLOCK: u32 = 0x011c_a43c;
const WORD_BLOCK: u32 = 0x011c_a440;
/// The objects `0057cd10` asks: `0043d4d0` on `011ca524` (the divisor word) and `00403e20` on
/// `011ca510` and `011ca48c` (each answers a float).
const DIVISOR_OWNER: u32 = 0x011c_a524;
const FIRST_FLOAT_OWNER: u32 = 0x011c_a510;
const SECOND_FLOAT_OWNER: u32 = 0x011c_a48c;
const ELEMENT_CONSTRUCTOR: u32 = 0x0068_15c0;

// Typed from 0057cc10
/// The object's own slot 0x10 with `(block, count * 8)` (an allocator's free of `count` 8-byte
/// elements).
pub fn free_block(e: &mut Engine, this: u32, block: u32, count: u32) {
    e.vcall(this, 0x10, &args![block, count << 3]);
}

// Typed from 0057cc40
/// The list's `RemoveTail` for items held by value (`RET 4`: the answer object): unlinks the
/// tail node (head +0, tail +4, count +8; a node's next +0, previous +4, item +8), copies its
/// item into a local (`00559a40`), frees the node (`004a4930`), counts one fewer, copies the
/// local into the answer object, destroys the local (`0045cec0`) and answers the answer
/// object.
pub fn remove_tail(e: &mut Engine, this: u32, answer: u32) -> u32 {
    let list = this;
    let node = e.mem.u32(list + 4);
    let previous = e.mem.u32(e.mem.u32(list + 4) + 4);
    e.mem.set_u32(list + 4, previous);
    if e.mem.u32(list + 4) == 0 {
        e.mem.set_u32(list, 0);
    } else {
        let tail = e.mem.u32(list + 4);
        e.mem.set_u32(tail, 0);
    }
    e.with_stack(4, |e, local| {
        typed_call!(
            crate::scene::FAMILY,
            0x0055_9a40,
            crate::scene::helpers::pointer_copy(
                e,
                crate::word_as(local),
                crate::word_as(node.wrapping_add(8))
            )
        );
        typed_call!(
            crate::forms::FAMILY,
            0x004a_4930,
            crate::forms::lifecycle::ni_pointer_invoke_ni_pointer_assign(
                e,
                crate::word_as(this),
                crate::word_as(node)
            )
        );
        let count = e.mem.u32(list + 8).wrapping_sub(1);
        e.mem.set_u32(list + 8, count);
        typed_call!(
            crate::scene::FAMILY,
            0x0055_9a40,
            crate::scene::helpers::pointer_copy(e, crate::word_as(answer), crate::word_as(local))
        );
        typed_call!(
            crate::dispatch::FAMILY,
            0x0045_cec0,
            crate::dispatch::refs::release_held(e, crate::word_as(local))
        );
    });
    answer
}

// Typed from 0057ce60
/// No argument: the word at `011c9f6c`.
pub fn size_word(e: &mut Engine) -> u32 {
    e.mem.u32(SIZE_WORD)
}

// Typed from 0057ce70
/// Two floats as their bits: stores them at `01200500` and `01200504` through the x87 stack.
pub fn set_float_pair(e: &mut Engine, first: u32, second: u32) {
    e.mem.set_u32(FLOAT_PAIR, x87_quiet_bits(first));
    e.mem.set_u32(FLOAT_PAIR + 4, x87_quiet_bits(second));
}

// Typed from 0057ce90
/// One user fewer; the last one frees the two blocks (`00401030`) and clears their pointers.
pub fn release_user(e: &mut Engine, _this: u32) {
    let users = e.mem.u32(USER_COUNT).wrapping_sub(1);
    e.mem.set_u32(USER_COUNT, users);
    if users != 0 {
        return;
    }
    for slot in [ELEMENT_BLOCK, WORD_BLOCK] {
        let block = e.mem.u32(slot);
        if block != 0 {
            typed_call!(
                crate::draw_f::FAMILY,
                0x0040_1030,
                crate::draw_f::memory::operator_delete(e, crate::word_as(block))
            );
            e.mem.set_u32(slot, 0);
        }
    }
}

/// `MUL` by `size` with the compiler's overflow guard: 0xffffffff when the product does not fit
/// in 32 bits.
#[allow(clippy::cast_possible_truncation)]
fn guarded_bytes(count: u32, size: u32) -> u32 {
    let product = u64::from(count) * u64::from(size);
    if product > u64::from(u32::MAX) {
        0xffff_ffff
    } else {
        product as u32
    }
}

// Typed from 0057cd10
/// One user more. The first user makes the two blocks when missing: with
/// `n = (word(011c9f6c) << 8) / divisor` (signed), `n * n` 12-byte elements and `n * n` words.
/// Then `0057ce70` gets the floats behind `00403e20` on `011ca48c` and on `011ca510`.
pub fn make_user(e: &mut Engine, this: u32) -> u32 {
    if e.mem.u32(USER_COUNT) == 0 {
        let size = typed_call!(
            crate::forms::FAMILY,
            0x0057_ce60,
            crate::forms::fallout_shared::size_word(e)
        );
        let scaled = size.wrapping_shl(8) as i32;
        let divisor_at = typed_call!(
            crate::multibound::FAMILY,
            0x0043_d4d0,
            crate::multibound::getters::setting_value(e, crate::word_as(DIVISOR_OWNER))
        );
        let side = scaled / e.mem.i32(divisor_at);
        let cells = side.wrapping_mul(side) as u32;
        if e.mem.u32(ELEMENT_BLOCK) == 0 {
            let block = typed_call!(
                crate::crt::FAMILY,
                0x0040_1000,
                crate::crt::crt_a::operator_new(e, crate::word_as(guarded_bytes(cells, 0xc)))
            )
            .addr();
            let elements = if block == 0 {
                0
            } else {
                typed_call!(
                    crate::dispatch::FAMILY,
                    0x0040_1050,
                    crate::dispatch::math::construct_array(
                        e,
                        crate::word_as(block),
                        0xcu32,
                        crate::word_as(cells),
                        crate::word_as(ELEMENT_CONSTRUCTOR)
                    )
                );
                block
            };
            e.mem.set_u32(ELEMENT_BLOCK, elements);
        }
        if e.mem.u32(WORD_BLOCK) == 0 {
            let block = typed_call!(
                crate::crt::FAMILY,
                0x0040_1000,
                crate::crt::crt_a::operator_new(e, crate::word_as(guarded_bytes(cells, 4)))
            )
            .addr();
            e.mem.set_u32(WORD_BLOCK, block);
        }
    }
    let users = e.mem.u32(USER_COUNT).wrapping_add(1);
    e.mem.set_u32(USER_COUNT, users);
    let first = typed_call!(
        crate::game_update::FAMILY,
        0x0040_3e20,
        crate::game_update::readers::setting_float(e, crate::word_as(FIRST_FLOAT_OWNER))
    );
    let second_word = x87_quiet_bits(e.mem.u32(first));
    let second = typed_call!(
        crate::game_update::FAMILY,
        0x0040_3e20,
        crate::game_update::readers::setting_float(e, crate::word_as(SECOND_FLOAT_OWNER))
    );
    let first_word = x87_quiet_bits(e.mem.u32(second));
    typed_call!(
        crate::forms::FAMILY,
        0x0057_ce70,
        crate::forms::fallout_shared::set_float_pair(
            e,
            crate::word_as(first_word),
            crate::word_as(second_word)
        )
    );
    this
}

// ---------------------------------------------------------------------------
// run_0057d090: the terrain LOD manager
// ---------------------------------------------------------------------------

/// `EBP + offset` of a frame.
fn at_signed(this: u32, offset: i32) -> u32 {
    this.wrapping_add_signed(offset)
}

pub(crate) fn copy_words(e: &mut Engine, to: u32, from: u32, words: u32) {
    for i in 0..words {
        let w = e.mem.u32(from + 4 * i);
        e.mem.set_u32(to + 4 * i, w);
    }
}

/// `a < b` is false: what an x87 compare whose flag test treats unordered like "not below"
/// answers (NaN included).
fn not_below(a: f64, b: f64) -> bool {
    a.partial_cmp(&b) != Some(std::cmp::Ordering::Less)
}

/// `a > b` is false, NaN included.
fn not_above(a: f64, b: f64) -> bool {
    a.partial_cmp(&b) != Some(std::cmp::Ordering::Greater)
}

/// `FISTP qword` with the rounding control set to truncate: the integer indefinite value for
/// NaN and out-of-range values.
fn truncate_to_i64(value: f64) -> i64 {
    engine_core::x87::fistp_chop64(value)
}

/// The low half of a word (the exe stores a `u16`/`i32` of a wider value).
#[allow(clippy::cast_possible_truncation)]
fn low_16(word: i32) -> u16 {
    word as u16
}

#[allow(clippy::cast_possible_truncation)]
fn low_32(word: i64) -> i32 {
    word as i32
}

const SOURCE_FILE: u32 = 0x0103_10d8;
/// A bool setting's value pointer (`00408d60`) and a float setting's (`00403e20`).
/// The settings `0057d0a0` reads (static objects).
/// The byte flags `0057d0a0` tests, the byte it copies a setting into, and the scene node.
/// `0057d4f0` returns at once while this byte is set.
const SKIP_FLAG: u32 = 0x011c_a534;
/// The point and shade buffers `0057de00` fills and the per-quad limit divisor's object.
const POINT_BUFFER: u32 = 0x011c_a43c;
const SHADE_BUFFER: u32 = 0x011c_a440;
const DENSITY_SOURCE: u32 = 0x011c_a524;
/// The table of `0057e960`: a period float (`011ca4bc`), 512.0 and 512 floats (`011f4ae0`).
const TABLE_PERIOD: u32 = 0x011c_a4bc;
const TABLE_SIZE: u32 = 0x0102_8338;
const TABLE: u32 = 0x011f_4ae0;
/// `double` constants.
const HALF: u32 = 0x0101_1588;
const THREE_QUARTERS: u32 = 0x0101_de30;
const DEGREES_TO_RADIANS: u32 = 0x0102_3128;
const QUAD_HALF_SIZE: u32 = 0x0102_31d8;
const THREE: u32 = 0x0102_1928;
const FRACTION_EPSILON: u32 = 0x0103_1148;
const CHANCE_SCALE: u32 = 0x0103_1140;
const NORMAL_LIMIT: u32 = 0x0103_0ec0;
const RED_WEIGHT: u32 = 0x0103_1138;
const GREEN_WEIGHT: u32 = 0x0103_1130;
const BLUE_WEIGHT: u32 = 0x0103_1128;
/// The `float` a normal component is clamped to.
const NORMAL_CLAMP: u32 = 0x0101_45a8;
/// The `TES` pointer.
const TES_POINTER: u32 = 0x011d_ea10;

/// `_ftol2` on a value in ST0 (the leading `f64` argument of `0057d090`'s unit).
fn ftol(e: &mut Engine, value: f64) -> i32 {
    engine_core::abi::RetVal::into_ret(typed_call!(
        crate::crt::FAMILY,
        0x00ec_62c0,
        crate::crt::math::ftol2_sse(e, value)
    ))
    .i32()
}

// Typed from 0057d4f0
/// Places the points of one cell (nothing while the byte `0x011c_a534` is set; nothing without
/// a world space or land). It builds a view frustum from the camera's field of view and the
/// camera frustum's near and far planes, then for each of the four quads with an object
/// measures the distance from the position to the object's bound minus its radius. When the
/// quad is visible and `range` is greater than that distance, every point of the quad grid goes
/// to `0057de00` with the properties of its form; otherwise each grid point's key goes to
/// `00b61370`. `00470470` runs after each quad.
#[allow(clippy::too_many_arguments)]
pub fn place_cell(
    e: &mut Engine,
    cell: u32,
    root: u32,
    x: u32,
    y: u32,
    z: u32,
    dir_x: u32,
    dir_y: u32,
    dir_z: u32,
    near: f32,
    range: f32,
    angle_bias: f32,
) {
    if e.global::<u8>(SKIP_FLAG) != 0 {
        return;
    }
    e.with_stack(0x240, |e, frame| {
        let ebp = frame.addr() + 0x200;
        let words = [
            cell,
            root,
            x,
            y,
            z,
            dir_x,
            dir_y,
            dir_z,
            near.to_bits(),
            range.to_bits(),
            angle_bias.to_bits(),
        ];
        for (i, w) in (0u32..).zip(words.iter()) {
            e.mem.set_u32(ebp + 8 + 4 * i, *w);
        }
        place_cell_points(e, ebp);
    });
}

/// The body of `0057d4f0` on its frame.
fn place_cell_points(e: &mut Engine, ebp: u32) {
    let cell = e.mem.u32(ebp + 8);
    let list = at_signed(ebp, -0x178);
    typed_call!(
        crate::ai::FAMILY,
        0x0096_a2d0,
        crate::ai::playercharacter_p4::fn_0096a2d0(e, crate::word_as(list))
    );
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0053_a510,
        crate::cell_refs::reference_lifecycle::coord_data_construct(
            e,
            crate::word_as(at_signed(ebp, -0x94))
        )
    );
    let mut stack_count = 0u16;
    let mut upper_byte = 0u8;
    let mut lower_byte = 0u8;
    let mut kind = 8u32;
    let point = at_signed(ebp, -0x148);
    typed_call!(
        leaf::FAMILY,
        0x0068_15c0,
        leaf::same_word(e, at_signed(ebp, -0x40))
    );
    typed_call!(
        leaf::FAMILY,
        0x0068_15c0,
        leaf::same_word(e, at_signed(ebp, -0x15c))
    );
    typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, point));
    let start = engine_core::abi::RetVal::into_ret(typed_call!(
        crate::forms::FAMILY,
        0x0057_ce60,
        crate::forms::fallout_shared::size_word(e)
    ))
    .i32();
    let step = start << 1;
    if cell == 0
        || typed_call!(
            crate::cell_refs::FAMILY,
            0x0054_ddd0,
            crate::cell_refs::cell_members::world_space(e, crate::word_as(cell))
        ) == 0
        || engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0054_6fb0,
            crate::cell_refs::reference_lifecycle::tes_object_cell_get_land(
                e,
                crate::word_as(cell)
            )
        )
        .addr()
            == 0
    {
        typed_call!(
            crate::scene::FAMILY,
            0x0046_ffb0,
            crate::scene::containers::list_destruct(e, crate::word_as(list))
        );
        return;
    }
    let water = narrow(typed_call!(crate::cell_refs::FAMILY, 0x0054_71e0, crate::cell_refs::reference_updates::tes_object_cell_get_water_height(e, crate::word_as(cell)); registers cell).f64());
    let land = engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0054_6fb0,
        crate::cell_refs::reference_lifecycle::tes_object_cell_get_land(e, crate::word_as(cell))
    )
    .addr();
    let grid_x = engine_core::abi::RetVal::into_ret(typed_call!(
        crate::game_update::FAMILY,
        0x0054_4c30,
        crate::game_update::frame::cell_grid_x(e, crate::word_as(cell))
    ))
    .u32();
    let grid_y = engine_core::abi::RetVal::into_ret(typed_call!(
        crate::game_update::FAMILY,
        0x0054_4c60,
        crate::game_update::frame::cell_grid_y(e, crate::word_as(cell))
    ))
    .u32();
    e.mem.set_f32(ebp + 0x24, 0.0);
    typed_call!(
        crate::dispatch::FAMILY,
        0x004a_0c10,
        crate::dispatch::math::normalize(e, crate::word_as(ebp + 0x1c))
    );
    let bias = f64::from(e.mem.f32(ebp + 0x30));
    e.mem.set_f32(ebp + 0x30, narrow(bias + bias));

    let frustum = at_signed(ebp, -0x28);
    typed_call!(
        crate::culling::FAMILY,
        0x00a7_1b70,
        crate::culling::camera::frustum_new(e, crate::word_as(frustum), 0u32)
    );
    let renderer = typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_c4b0,
        crate::cell_refs::fields::model_loader_renderer(e)
    );
    let width = narrow(f64::from(typed_call!(
        crate::scene::FAMILY,
        0x004d_ee70,
        crate::scene::frame::renderer_height(e, crate::word_as(renderer))
    )));
    let renderer = typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_c4b0,
        crate::cell_refs::fields::model_loader_renderer(e)
    );
    let height = narrow(f64::from(typed_call!(
        crate::scene::FAMILY,
        0x004d_ee10,
        crate::scene::frame::renderer_width(e, crate::word_as(renderer))
    )));
    let ratio = f64::from(width) / f64::from(height);
    let aspect = narrow(ratio);
    let scale = narrow(e.global::<f64>(THREE_QUARTERS) / ratio);
    let camera = typed_call!(
        crate::game_update::FAMILY,
        0x0045_c670,
        crate::game_update::readers::world_root(e)
    );
    let fov = f64::from(typed_call!(
        crate::ai::FAMILY,
        0x0099_e040,
        crate::ai::fields::combatstate_read_f32_at_bc(e, crate::word_as(camera))
    ));
    let angle = narrow(
        fov * e.global::<f64>(DEGREES_TO_RADIANS) * e.global::<f64>(HALF)
            + f64::from(e.mem.f32(ebp + 0x30)),
    );
    let t = f64::from(typed_call!(
        crate::forms::FAMILY,
        0x0057_dd70,
        crate::forms::fallout_shared::sqrt_estimate(e, crate::word_as(x87_quiet(angle)))
    ));
    e.mem.set_f32(frustum, narrow(-t * f64::from(scale)));
    let t = f64::from(typed_call!(
        crate::forms::FAMILY,
        0x0057_dd70,
        crate::forms::fallout_shared::sqrt_estimate(e, crate::word_as(x87_quiet(angle)))
    ));
    e.mem.set_f32(frustum + 4, narrow(t * f64::from(scale)));
    let t = f64::from(typed_call!(
        crate::forms::FAMILY,
        0x0057_dd70,
        crate::forms::fallout_shared::sqrt_estimate(e, crate::word_as(x87_quiet(angle)))
    ));
    e.mem.set_f32(
        frustum + 0xc,
        narrow(-t * f64::from(aspect) * f64::from(scale)),
    );
    let t = f64::from(typed_call!(
        crate::forms::FAMILY,
        0x0057_dd70,
        crate::forms::fallout_shared::sqrt_estimate(e, crate::word_as(x87_quiet(angle)))
    ));
    e.mem.set_f32(
        frustum + 8,
        narrow(t * f64::from(aspect) * f64::from(scale)),
    );
    let camera = typed_call!(
        crate::game_update::FAMILY,
        0x0045_c670,
        crate::game_update::readers::world_root(e)
    );
    let node = typed_call!(
        crate::multibound::FAMILY,
        0x0066_29f0,
        crate::multibound::getters::multibound_of(e, crate::word_as(camera))
    );
    let source = typed_call!(
        crate::draw::FAMILY,
        0x0045_bbe0,
        crate::draw::packet::camera_port(e, crate::word_as(node))
    );
    let copy = at_signed(ebp, -0x128);
    copy_words(e, copy, source, 7);
    let far_plane = x87_quiet(e.mem.f32(copy + 0x14));
    e.mem.set_f32(frustum + 0x14, far_plane);
    let near_plane = x87_quiet(e.mem.f32(copy + 0x10));
    e.mem.set_f32(frustum + 0x10, near_plane);
    let planes = at_signed(ebp, -0x10c);
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0045_c620,
        crate::cell_refs::tes_p2::ni_frustum_planes_ni_frustum_planes(e, crate::word_as(planes))
    );
    let camera = typed_call!(
        crate::game_update::FAMILY,
        0x0045_c670,
        crate::game_update::readers::world_root(e)
    );
    let node = typed_call!(
        crate::multibound::FAMILY,
        0x0066_29f0,
        crate::multibound::getters::multibound_of(e, crate::word_as(camera))
    );
    let transform = typed_call!(
        crate::forms::FAMILY,
        0x0046_1130,
        crate::forms::unplaced_members::member_68(e, crate::word_as(node))
    );
    typed_call!(
        crate::culling::FAMILY,
        0x00a7_4e10,
        crate::culling::planes::frustum_planes_set(
            e,
            crate::word_as(planes),
            crate::word_as(frustum),
            crate::word_as(transform)
        )
    );

    for quad in 0..4u32 {
        let object = typed_call!(
            crate::game_update::FAMILY,
            0x0045_c9a0,
            crate::game_update::cells::quadrant_node(e, crate::word_as(cell), crate::word_as(quad))
        );
        if object != 0 {
            engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0053_b450,
                crate::cell_refs::world_terrain::vertex_world_position(
                    e,
                    crate::word_as(land),
                    crate::word_as(at_signed(ebp, -0x198)),
                    crate::word_as(0u32),
                    crate::word_as(0u32),
                    crate::word_as(0u32),
                    crate::word_as(0u32)
                )
            ));
            let bound_copy = at_signed(ebp, -0x18c);
            let bound = typed_call!(leaf::FAMILY, 0x0043_d450, leaf::world_bound(e, object));
            copy_words(e, bound_copy, bound, 4);
            copy_words(e, at_signed(ebp, -0x1a4), 0x011f_426c, 3);
            let center = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, bound_copy));
            let difference = typed_call!(
                crate::pathing::FAMILY,
                0x0043_9ef0,
                crate::pathing::point::subtract(
                    e,
                    crate::word_as(ebp + 0x10),
                    crate::word_as(at_signed(ebp, -0x1d8)),
                    crate::word_as(center)
                )
            )
            .addr();
            let length = f64::from(typed_call!(
                crate::pathing::FAMILY,
                0x0045_7990,
                crate::pathing::point::length(e, crate::word_as(difference))
            ));
            let radius = typed_call!(
                crate::scripts::FAMILY,
                0x0084_d030,
                crate::scripts::run::float_at_c(e, crate::word_as(bound_copy))
            );
            let gap = narrow(length - radius);
            let children = typed_call!(
                crate::multibound::FAMILY,
                0x0045_6fc0,
                crate::multibound::getters::cell_child(e, crate::word_as(cell), 2u32)
            );
            let child = typed_call!(
                crate::dispatch::FAMILY,
                0x0043_b4a0,
                crate::dispatch::scene::child(e, crate::word_as(children), crate::word_as(quad))
            )
            .addr();
            let data = typed_call!(
                crate::multibound::FAMILY,
                0x0066_29f0,
                crate::multibound::getters::multibound_of(e, crate::word_as(child))
            );
            let geometry = typed_call!(
                crate::dispatch::FAMILY,
                0x0043_b230,
                crate::dispatch::scene::first_controller(e, crate::word_as(data))
            )
            .addr();
            let geometry_kind =
                typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, geometry));
            let data = typed_call!(
                crate::multibound::FAMILY,
                0x0066_29f0,
                crate::multibound::getters::multibound_of(e, crate::word_as(child))
            );
            let geometry = typed_call!(
                crate::dispatch::FAMILY,
                0x0043_b230,
                crate::dispatch::scene::first_controller(e, crate::word_as(data))
            )
            .addr();
            let visible = e.vcall(geometry, 0x9c, &args![planes]).bool();
            let candidate = geometry_kind == 1 || geometry_kind == 0 || visible;
            let range = e.mem.f32(ebp + 0x2c);
            if candidate && f64::from(range) > f64::from(gap) {
                let mut a = start;
                while a < 0x10 {
                    let mut b = start;
                    while b < 0x10 {
                        let index = b.wrapping_mul(0x11).wrapping_add(a);
                        let vertex = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                            crate::cell_refs::FAMILY,
                            0x0053_b450,
                            crate::cell_refs::world_terrain::vertex_world_position(
                                e,
                                crate::word_as(land),
                                crate::word_as(at_signed(ebp, -0x1e4)),
                                crate::word_as(quad & 0xff),
                                crate::word_as(index & 0xffff),
                                crate::word_as(0u32),
                                crate::word_as(0u32)
                            )
                        ))
                        .u32();
                        copy_words(e, point, vertex, 3);
                        let point_z = x87_quiet(e.mem.f32(ebp + 0x18));
                        e.mem.set_f32(point + 8, point_z);
                        shift_to_quad_center(e, point);
                        let key = typed_call!(
                            crate::forms::FAMILY,
                            0x0057_ddb0,
                            crate::forms::fallout_shared::point_key(e, crate::word_as(point))
                        );
                        let entries = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                            crate::cell_refs::FAMILY,
                            0x0053_ca80,
                            crate::cell_refs::world_terrain::lookup_grass_record(
                                e,
                                crate::word_as(land),
                                crate::word_as(quad),
                                crate::word_as(index)
                            )
                        ))
                        .u32();
                        let mut k = 0u32;
                        loop {
                            if entries == 0 {
                                break;
                            }
                            let entry = e.mem.u32(entries.wrapping_add(k * 4));
                            if entry == 0 || k >= 0x10 {
                                break;
                            }
                            let entry = e.mem.u32(entries.wrapping_add(k * 4));
                            if e.mem.u32(entry) == 0 {
                                break;
                            }
                            let entry = e.mem.u32(entries.wrapping_add(k * 4));
                            if entry != 0 {
                                let item = e.mem.u32(entry + 4);
                                if !engine_core::typed_call!(
                                    crate::shader::FAMILY,
                                    0x00b6_17b0,
                                    crate::shader::grass::contains(e, item, key)
                                ) {
                                    let entry = e.mem.u32(entries.wrapping_add(k * 4));
                                    let item = e.mem.u32(entry + 4);
                                    let form = typed_call!(
                                        crate::forms::FAMILY,
                                        0x0048_39c0,
                                        crate::forms::tesform::form_by_id(e, crate::word_as(item))
                                    );
                                    if form != 0 {
                                        stack_count = e.vcall(form, 0x1a0, &args![]).u16();
                                        kind = e.vcall(form, 0x1a8, &args![]).u32();
                                        lower_byte = e.vcall(form, 0x190, &args![]).u8();
                                        upper_byte = e.vcall(form, 0x188, &args![]).u8();
                                    }
                                    let entry = e.mem.u32(entries.wrapping_add(k * 4));
                                    let [root, px, py, pz] =
                                        [0xc, 0x10, 0x14, 0x18].map(|off| e.mem.u32(ebp + off));
                                    let near = x87_quiet(e.mem.f32(ebp + 0x28));
                                    let range = x87_quiet(e.mem.f32(ebp + 0x2c));
                                    typed_call!(
                                        crate::forms::FAMILY,
                                        0x0057_de00,
                                        crate::forms::fallout_shared::scatter_points_entry(
                                            e,
                                            crate::word_as(grid_x),
                                            crate::word_as(grid_y),
                                            crate::word_as(quad),
                                            crate::word_as(land),
                                            crate::word_as(key),
                                            crate::word_as(point),
                                            crate::word_as(root),
                                            crate::word_as(px),
                                            crate::word_as(py),
                                            crate::word_as(pz),
                                            crate::word_as(entry),
                                            crate::word_as(entry.wrapping_add(0x20)),
                                            crate::word_as(near),
                                            crate::word_as(range),
                                            crate::word_as(u32::from(stack_count)),
                                            crate::word_as(kind),
                                            crate::word_as(x87_quiet(water)),
                                            crate::word_as(u32::from(upper_byte)),
                                            crate::word_as(u32::from(lower_byte))
                                        )
                                    );
                                }
                            }
                            k += 1;
                        }
                        b = b.wrapping_add(step);
                    }
                    a = a.wrapping_add(step);
                }
            } else {
                let mut a = start;
                while a < 0x10 {
                    let mut b = start;
                    while b < 0x10 {
                        let index = b.wrapping_mul(0x11).wrapping_add(a);
                        let vertex = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                            crate::cell_refs::FAMILY,
                            0x0053_b450,
                            crate::cell_refs::world_terrain::vertex_world_position(
                                e,
                                crate::word_as(land),
                                crate::word_as(at_signed(ebp, -0x1f0)),
                                crate::word_as(quad & 0xff),
                                crate::word_as(index & 0xffff),
                                crate::word_as(0u32),
                                crate::word_as(0u32)
                            )
                        ))
                        .u32();
                        copy_words(e, point, vertex, 3);
                        shift_to_quad_center(e, point);
                        let key = typed_call!(
                            crate::forms::FAMILY,
                            0x0057_ddb0,
                            crate::forms::fallout_shared::point_key(e, crate::word_as(point))
                        );
                        engine_core::typed_call!(
                            crate::shader::FAMILY,
                            0x00b6_1370,
                            crate::shader::grass::remove_key(e, key)
                        );
                        b = b.wrapping_add(step);
                    }
                    a = a.wrapping_add(step);
                }
            }
        }
        typed_call!(
            crate::scene::FAMILY,
            0x0047_0470,
            crate::scene::containers::list_clear(e, crate::word_as(list))
        );
    }
    typed_call!(
        crate::scene::FAMILY,
        0x0046_ffb0,
        crate::scene::containers::list_destruct(e, crate::word_as(list))
    );
}

/// Moves a grid point's x and y by -256 (the `double` at `0x0102_31d8`).
fn shift_to_quad_center(e: &mut Engine, point: u32) {
    let half = e.global::<f64>(QUAD_HALF_SIZE);
    let value = narrow(f64::from(e.mem.f32(point)) - half);
    e.mem.set_f32(point, value);
    let value = narrow(f64::from(e.mem.f32(point + 4)) - half);
    e.mem.set_f32(point + 4, value);
}

// Typed from 0057dd70
/// `0057dd90` of `value`, its `float` result passed on in ST0.
pub fn sqrt_estimate(e: &mut Engine, value: f32) -> f32 {
    typed_call!(
        crate::forms::FAMILY,
        0x0057_dd90,
        crate::forms::fallout_shared::sqrt_rounded(e, crate::word_as(x87_quiet(value)))
    )
}

// Typed from 0057dd90
/// `00eca590` of `value` widened to `double`, rounded to `float`.
pub fn sqrt_rounded(e: &mut Engine, value: f32) -> f32 {
    narrow(typed_call!(
        crate::crt::FAMILY,
        0x00ec_a590,
        crate::crt::trig::tan(e, f64::from(x87_quiet(value)))
    ))
}

// Typed from 0057ddb0
pub fn point_key(e: &mut Engine, point: u32) -> u32 {
    let x = x87_quiet(e.mem.f32(point));
    let value = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::draw_f::FAMILY,
        0x0040_4040,
        crate::draw_f::helpers::float_floor(e, crate::word_as(x))
    ))
    .f64();
    let high = ftol(e, value);
    let y = x87_quiet(e.mem.f32(point + 4));
    let value = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::draw_f::FAMILY,
        0x0040_4040,
        crate::draw_f::helpers::float_floor(e, crate::word_as(y))
    ))
    .f64();
    let low = ftol(e, value);
    (unsigned(high) << 16) | (unsigned(low) & 0xffff)
}

// Typed from 0057de00
/// Scatters the points of one grid entry (the guard names the terrain LOD manager's source). Nothing
/// happens when `00b61940(entry, key)` answers true or `005394a0` on the land answers false.
/// The bounds are `0057e960` of `upper_byte` and `lower_byte` degrees. It divides the span
/// (`0057ce60` << 8) into `span / entry+8` steps (at most the span divided by the word
/// `0043d4d0` returns), and for each step position: interpolates a chance from the 3x3 floats at
/// `heights`, rolls `00944460(0, 0x7fff)` against it, jitters the position (scaled by
/// `entry+8`, snapped by `00404040`), gets its height (`004572e0`) and keeps it when the `kind`
/// test against `water` and `stack_count` passes and the normal's z lies between the bounds. A
/// kept point is offset by half its normal (each component clamped below `0x0101_45a8`) and
/// stored in the buffer at `0x011c_a43c` with a brightness in the buffer at `0x011c_a440`. The
/// points kept go to `00b62de0`.
#[allow(clippy::too_many_arguments)]
pub fn scatter_points_entry(
    e: &mut Engine,
    grid_x: u32,
    grid_y: u32,
    _unused_3: u32,
    land: u32,
    key: u32,
    point: u32,
    root: u32,
    x: u32,
    y: u32,
    z: u32,
    entry: u32,
    heights: u32,
    _unused_13: f32,
    range: f32,
    stack_count: u16,
    kind: u32,
    water: f32,
    upper_byte: u8,
    lower_byte: u8,
) {
    e.with_stack(0x200, |e, frame| {
        let ebp = frame.addr() + 0x1a8;
        let words = [
            grid_x,
            grid_y,
            _unused_3,
            land,
            key,
            point,
            root,
            x,
            y,
            z,
            entry,
            heights,
            _unused_13.to_bits(),
            range.to_bits(),
            u32::from(stack_count),
            kind,
            water.to_bits(),
            u32::from(upper_byte),
            u32::from(lower_byte),
        ];
        for (i, w) in (0u32..).zip(words.iter()) {
            e.mem.set_u32(ebp + 8 + 4 * i, *w);
        }
        let guard = at_signed(ebp, -0x24);
        typed_call!(
            crate::scene::FAMILY,
            0x0040_4eb0,
            crate::scene::helpers::scope_enter(
                e,
                crate::word_as(guard),
                0x1cu32,
                1u8,
                crate::word_as(SOURCE_FILE),
                0x20au32
            )
        );
        let holder = at_signed(ebp, -0x90);
        typed_call!(
            crate::animation::FAMILY,
            0x0063_3c90,
            crate::animation::queued::pointer_init(
                e,
                crate::word_as(holder),
                engine_core::Ptr::new(0)
            )
        );
        scatter_points(e, ebp);
        typed_call!(
            crate::dispatch::FAMILY,
            0x0045_cec0,
            crate::dispatch::refs::release_held(e, crate::word_as(holder))
        );
        typed_call!(
            crate::scene::FAMILY,
            0x0040_4ee0,
            crate::scene::helpers::scope_leave(e, crate::word_as(guard))
        );
    });
}

/// The body of `0057de00` on its frame, between the holder's construction and destruction.
fn scatter_points(e: &mut Engine, ebp: u32) {
    typed_call!(
        leaf::FAMILY,
        0x0068_15c0,
        leaf::same_word(e, at_signed(ebp, -0x20))
    );
    let degrees = e.global::<f64>(DEGREES_TO_RADIANS);
    let upper_angle = narrow(f64::from(e.mem.u8(ebp + 0x4c)) * degrees);
    let upper = typed_call!(
        crate::forms::FAMILY,
        0x0057_e960,
        crate::forms::fallout_shared::table_value(e, crate::word_as(x87_quiet(upper_angle)))
    );
    let lower_angle = narrow(f64::from(e.mem.u8(ebp + 0x50)) * degrees);
    let lower = typed_call!(
        crate::forms::FAMILY,
        0x0057_e960,
        crate::forms::fallout_shared::table_value(e, crate::word_as(x87_quiet(lower_angle)))
    );
    let range = f64::from(e.mem.f32(ebp + 0x3c));
    e.mem.set_f32(ebp + 0x3c, narrow(range * range));
    let key = e.mem.u32(ebp + 0x18);
    let land = e.mem.u32(ebp + 0x14);
    let entry = e.mem.u32(ebp + 0x30);
    let known = engine_core::typed_call!(
        crate::shader::FAMILY,
        0x00b6_1940,
        crate::shader::grass::contains_object(e, entry, key)
    );
    if known
        || !typed_call!(
            crate::cell_refs::FAMILY,
            0x0053_94a0,
            crate::cell_refs::tesland::fn_005394a0(e, crate::word_as(land))
        )
    {
        return;
    }
    let span = (engine_core::abi::RetVal::into_ret(typed_call!(
        crate::forms::FAMILY,
        0x0057_ce60,
        crate::forms::fallout_shared::size_word(e)
    ))
    .i32()
        << 8) as f32;
    let spacing = e.mem.f32(entry + 8);
    let mut steps = low_16(ftol(e, f64::from(span) / f64::from(spacing)));
    let total = engine_core::abi::RetVal::into_ret(typed_call!(
        crate::forms::FAMILY,
        0x0057_ce60,
        crate::forms::fallout_shared::size_word(e)
    ))
    .i32()
        << 8;
    let divisor = typed_call!(
        crate::multibound::FAMILY,
        0x0043_d4d0,
        crate::multibound::getters::setting_value(e, crate::word_as(DENSITY_SOURCE))
    );
    let limit = low_16(total / e.mem.i32(divisor));
    if steps > limit {
        steps = limit;
    }
    let land_data = at_signed(ebp, -0x74);
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0053_a510,
        crate::cell_refs::reference_lifecycle::coord_data_construct(e, crate::word_as(land_data))
    );
    let mut count = 0u16;
    let position = at_signed(ebp, -0xac);
    let height = at_signed(ebp, -0xe0);
    let normal = at_signed(ebp, -0x104);
    let surface = at_signed(ebp, -0xd8);
    let colour = at_signed(ebp, -0xf8);
    for r in 0..i32::from(steps) {
        for c in 0..i32::from(steps) {
            let n = f64::from(steps);
            let along_y = narrow(f64::from(c) * (f64::from(span) / n));
            let along_x = narrow(f64::from(r) * (f64::from(span) / n));
            let offset = typed_call!(
                leaf::FAMILY,
                0x0041_6870,
                leaf::point3_new(
                    e,
                    at_signed(ebp, -0x11c),
                    x87_quiet(along_x),
                    x87_quiet(along_y),
                    0.0f32
                )
            );
            let base_point = e.mem.u32(ebp + 0x1c);
            typed_call!(
                crate::pathing::FAMILY,
                0x0043_9e90,
                crate::pathing::point::add(
                    e,
                    crate::word_as(base_point),
                    crate::word_as(position),
                    crate::word_as(offset)
                )
            );
            let three = e.global::<f64>(THREE);
            let mut v = narrow(f64::from(c) * (three / n));
            let mut u = narrow(f64::from(r) * (three / n));
            let col = typed_call!(
                crate::crt::FAMILY,
                0x0040_6d90,
                crate::crt::game_wrappers::round_to_int(e, crate::word_as(x87_quiet(u)))
            );
            let row = typed_call!(
                crate::crt::FAMILY,
                0x0040_6d90,
                crate::crt::game_wrappers::round_to_int(e, crate::word_as(x87_quiet(v)))
            );
            u = narrow(f64::from(u) - f64::from(col));
            v = narrow(f64::from(v) - f64::from(row));
            let chance = interpolate_chance(e, ebp, row, col, u, v);
            let chance = low_32(truncate_to_i64(
                f64::from(chance) * e.global::<f64>(CHANCE_SCALE),
            ));
            if chance == 0 {
                continue;
            }
            let roll = typed_call!(
                crate::ai::FAMILY,
                0x0094_4460,
                crate::ai::operations::playercharacter_query_in_order(
                    e,
                    crate::word_as(0u32),
                    crate::word_as(0x7fffu32)
                )
            );
            if roll >= chance {
                continue;
            }
            e.mem.set_f32(height, 0.0);
            let jitter = narrow(e.call(0x004d_fea0, &args![]).f64());
            let px = narrow(
                f64::from(jitter) * f64::from(e.mem.f32(entry + 8))
                    + f64::from(e.mem.f32(position)),
            );
            e.mem.set_f32(position, px);
            let jitter = narrow(e.call(0x004d_fea0, &args![]).f64());
            let py = narrow(
                f64::from(jitter) * f64::from(e.mem.f32(entry + 8))
                    + f64::from(e.mem.f32(position + 4)),
            );
            e.mem.set_f32(position + 4, py);
            let px = x87_quiet(e.mem.f32(position));
            let px = narrow(
                engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                    crate::draw_f::FAMILY,
                    0x0040_4040,
                    crate::draw_f::helpers::float_floor(e, crate::word_as(px))
                ))
                .f64(),
            );
            e.mem.set_f32(position, px);
            let py = x87_quiet(e.mem.f32(position + 4));
            let py = narrow(
                engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                    crate::draw_f::FAMILY,
                    0x0040_4040,
                    crate::draw_f::helpers::float_floor(e, crate::word_as(py))
                ))
                .f64(),
            );
            e.mem.set_f32(position + 4, py);
            e.mem.set_f32(position + 8, 0.0);
            let on_land = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0053_b550,
                crate::cell_refs::world_terrain::get_coord_data(
                    e,
                    crate::word_as(land),
                    crate::word_as(land_data),
                    crate::word_as(position),
                    crate::word_as(0u32)
                )
            ; words land, land_data, position, 0u32))
            .bool();
            let tes = e.global::<u32>(TES_POINTER);
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0045_72e0,
                crate::cell_refs::tes::fn_004572e0(
                    e,
                    crate::word_as(tes),
                    crate::word_as(position),
                    crate::word_as(height)
                )
            );
            if !passes_kind_test(e, ebp, e.mem.f32(height)) {
                continue;
            }

            typed_call!(
                crate::pathing::FAMILY,
                0x0043_9ef0,
                crate::pathing::point::subtract(
                    e,
                    crate::word_as(position),
                    crate::word_as(at_signed(ebp, -0x110)),
                    crate::word_as(ebp + 0x24)
                )
            );
            let h = x87_quiet(e.mem.f32(height));
            let pz = narrow(
                engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                    crate::draw_f::FAMILY,
                    0x0040_4040,
                    crate::draw_f::helpers::float_floor(e, crate::word_as(h))
                ))
                .f64(),
            );
            e.mem.set_f32(position + 8, pz);
            typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, normal));
            typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, surface));
            if on_land {
                engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0053_caf0,
                    crate::cell_refs::world_terrain::vertex_position_and_normal(
                        e,
                        crate::word_as(land),
                        crate::word_as(land_data),
                        crate::word_as(normal),
                        crate::word_as(surface)
                    )
                ));
            } else {
                let tes = e.global::<u32>(TES_POINTER);
                typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0045_73f0,
                    crate::cell_refs::tes::fn_004573f0(
                        e,
                        crate::word_as(tes),
                        crate::word_as(position),
                        crate::word_as(normal),
                        crate::word_as(surface)
                    )
                );
            }
            let entry = e.mem.u32(ebp + 0x30);
            if e.mem.u8(entry + 0x1e) != 0 && e.mem.u8(entry + 0x1c) != 0 {
                copy_words(e, normal, surface, 3);
            } else if e.mem.u8(entry + 0x1e) != 0 && e.mem.u8(entry + 0x1c) == 0 {
                let sum = typed_call!(
                    crate::pathing::FAMILY,
                    0x0043_9e90,
                    crate::pathing::point::add(
                        e,
                        crate::word_as(normal),
                        crate::word_as(at_signed(ebp, -0x128)),
                        crate::word_as(surface)
                    )
                )
                .addr();
                copy_words(e, normal, sum, 3);
                typed_call!(
                    crate::dispatch::FAMILY,
                    0x004a_0c10,
                    crate::dispatch::math::normalize(e, crate::word_as(normal))
                );
            }
            let normal_z = f64::from(e.mem.f32(normal + 8));
            if f64::from(lower) > normal_z || f64::from(upper) < normal_z {
                continue;
            }
            let half = e.global::<f64>(HALF);
            let ceiling = e.global::<f64>(NORMAL_LIMIT);
            for i in 0..3 {
                let slot = normal + 4 * i;
                let value = narrow(f64::from(e.mem.f32(slot)) * half + half);
                e.mem.set_f32(slot, value);
                // TEST AH,1; JNZ: NaN keeps its value (0057e715).
                if f64::from(e.mem.f32(slot)) >= ceiling {
                    let clamp = x87_quiet(e.global::<f32>(NORMAL_CLAMP));
                    e.mem.set_f32(slot, clamp);
                }
            }
            for i in 0..3 {
                let value = narrow(
                    f64::from(e.mem.f32(position + 4 * i)) + f64::from(e.mem.f32(normal + 4 * i)),
                );
                e.mem.set_f32(position + 4 * i, value);
            }
            typed_call!(
                crate::extra_data::FAMILY,
                0x0041_4430,
                crate::extra_data::records::color_new(
                    e,
                    crate::word_as(colour),
                    0.0f32,
                    0.0f32,
                    0.0f32,
                    0.0f32
                )
            );
            if on_land {
                typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0053_fa10,
                    crate::cell_refs::methods::tesland_test_quadrant(
                        e,
                        crate::word_as(land),
                        crate::word_as(land_data),
                        crate::word_as(colour)
                    )
                );
            } else {
                let tes = e.global::<u32>(TES_POINTER);
                typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0045_7520,
                    crate::cell_refs::tes::fn_00457520(
                        e,
                        crate::word_as(tes),
                        crate::word_as(position),
                        crate::word_as(colour)
                    )
                );
            }
            let brightness = narrow(
                f64::from(e.mem.f32(colour)) * e.global::<f64>(RED_WEIGHT)
                    + f64::from(e.mem.f32(colour + 4)) * e.global::<f64>(GREEN_WEIGHT)
                    + f64::from(e.mem.f32(colour + 8)) * e.global::<f64>(BLUE_WEIGHT),
            );
            let moved = typed_call!(
                crate::pathing::FAMILY,
                0x0043_9ef0,
                crate::pathing::point::subtract(
                    e,
                    crate::word_as(position),
                    crate::word_as(at_signed(ebp, -0x134)),
                    crate::word_as(ebp + 0x24)
                )
            )
            .addr();
            copy_words(e, at_signed(ebp, -0x110), moved, 3);
            let points = e.global::<u32>(POINT_BUFFER);
            copy_words(e, points.wrapping_add(u32::from(count) * 0xc), position, 3);
            let shades = e.global::<u32>(SHADE_BUFFER);
            e.mem.set_f32(
                shades.wrapping_add(u32::from(count) * 4),
                x87_quiet(brightness),
            );
            count = count.wrapping_add(1);
        }
    }
    if count != 0 {
        let points = e.global::<u32>(POINT_BUFFER);
        let shades = e.global::<u32>(SHADE_BUFFER);
        let [first, second, root, entry] = [0x8, 0xc, 0x20, 0x30].map(|off| e.mem.u32(ebp + off));
        engine_core::typed_call!(
            crate::shader::FAMILY,
            0x00b6_2de0,
            crate::shader::pass_storage::allocate_pass(
                e,
                crate::word_as(key),
                crate::word_as(first),
                crate::word_as(second),
                crate::word_as(root),
                crate::word_as(entry),
                crate::word_as(points),
                crate::word_as(shades),
                crate::word_as(u32::from(count))
            )
        );
    }
}

/// The bilinear chance of `0057de00` from the 3x3 floats at `heights` (`EBP + 0x34`): row `row`,
/// column `col`, fractions `u` (column) and `v` (row); a neighbour is read only when its
/// fraction exceeds 0.01, and the last row and column repeat themselves.
fn interpolate_chance(e: &mut Engine, ebp: u32, row: i32, col: i32, u: f32, v: f32) -> f32 {
    let heights = e.mem.u32(ebp + 0x34);
    let read = |e: &Engine, index: i32, extra: u32| {
        x87_quiet(
            e.mem.f32(
                heights
                    .wrapping_add((index as u32).wrapping_mul(4))
                    .wrapping_add(extra),
            ),
        )
    };
    let here = row.wrapping_mul(3).wrapping_add(col);
    let below = row.wrapping_add(1).wrapping_mul(3).wrapping_add(col);
    let epsilon = e.global::<f64>(FRACTION_EPSILON);
    let h00 = read(e, here, 0);
    let mut h10 = 0.0f32;
    let mut h11 = 0.0f32;
    let mut h01 = 0.0f32;
    if f64::from(u) > epsilon {
        h10 = if col < 2 {
            read(e, here, 4)
        } else {
            read(e, here, 0)
        };
        if f64::from(v) > epsilon {
            h11 = if row < 2 {
                if col < 2 {
                    read(e, below, 4)
                } else {
                    read(e, below, 0)
                }
            } else if col < 2 {
                read(e, here, 4)
            } else {
                read(e, here, 0)
            };
        }
    }
    if f64::from(v) > epsilon {
        h01 = if row < 2 {
            read(e, below, 0)
        } else {
            read(e, here, 0)
        };
    }
    let (u, v) = (f64::from(u), f64::from(v));
    let top = (1.0 - u) * f64::from(h00) + f64::from(h10) * u;
    let bottom = (1.0 - u) * f64::from(h01) + f64::from(h11) * u;
    narrow(top * (1.0 - v) + bottom * v)
}

/// The `kind` test of `0057de00` on the height `h` against `water` (`EBP + 0x48`) and the depth
/// `stack_count` (`EBP + 0x40`); NaN comparisons fall as the flag tests do.
fn passes_kind_test(e: &mut Engine, ebp: u32, h: f32) -> bool {
    let water = f64::from(e.mem.f32(ebp + 0x48));
    let depth = f64::from(e.mem.u16(ebp + 0x40));
    let h = f64::from(h);
    match e.mem.u32(ebp + 0x44) {
        0 => not_below(h, water - depth),
        1 => not_above(water, h) && not_above(h, water + depth),
        2 => not_above(h, water - depth),
        3 => not_below(water, h) && not_below(h, water - depth),
        4 => not_below(h, water + depth) || not_above(h, water - depth),
        5 => not_above(h, water + depth) && not_below(h, water - depth),
        _ => true,
    }
}

// Typed from 0057e960
/// Table lookup: `angle * (512.0 / period)` truncated (`_ftol2`), masked to 0..512, indexes the
/// 512 floats at `0x011f_4ae0`.
pub fn table_value(e: &mut Engine, angle: f32) -> f32 {
    let scale = x87_div(e.global(TABLE_SIZE), x87_load32(e.global(TABLE_PERIOD)));
    let index = unsigned(ftol(e, x87_mul(scale, x87_m32(angle.to_bits())))) & 0x1ff;
    x87_quiet(e.global::<f32>(TABLE + index * 4))
}

// ---------------------------------------------------------------------------
// run_0057e9c0
// ---------------------------------------------------------------------------

/// Where one field of the water shader data's defaults comes from.
enum WaterSource {
    /// `FLD dword [addr]`: a `float` constant of the exe, copied.
    Constant(u32),
    /// `FLD1`.
    One,
    /// `FLDZ`.
    Zero,
    /// `MOV dword`: a colour word.
    Word(u32),
}

/// The stores of `0057e9c0`, in the exe's order: (offset, value).
const WATER_DEFAULTS: &[(u32, WaterSource)] = &[
    (0x00, WaterSource::Constant(0x0101_e2bc)),
    (0x04, WaterSource::Constant(0x0102_49d8)),
    (0x08, WaterSource::Constant(0x0101_6248)),
    (0x0c, WaterSource::One),
    (0x10, WaterSource::Constant(0x0101_b268)),
    (0x14, WaterSource::Constant(0x0101_6248)),
    (0x18, WaterSource::Constant(0x0103_13d4)),
    (0x1c, WaterSource::Zero),
    (0x20, WaterSource::Zero),
    (0x24, WaterSource::Zero),
    (0x84, WaterSource::One),
    (0x90, WaterSource::Zero),
    (0x94, WaterSource::Constant(0x0101_3974)),
    (0x8c, WaterSource::One),
    (0x28, WaterSource::Word(0x0080_8000)),
    (0x2c, WaterSource::Word(0x0019_0000)),
    (0x30, WaterSource::Word(0x00ff_ffff)),
    (0x38, WaterSource::Constant(0x0101_e2bc)),
    (0x3c, WaterSource::Constant(0x0101_8180)),
    (0x40, WaterSource::Constant(0x0102_31a4)),
    (0x44, WaterSource::Constant(0x0101_62c0)),
    (0x48, WaterSource::Constant(0x0101_3ea4)),
    (0x4c, WaterSource::Constant(0x0102_31a8)),
    (0x50, WaterSource::Constant(0x0101_8180)),
    (0x54, WaterSource::Constant(0x0102_31a4)),
    (0x58, WaterSource::Constant(0x0101_7b78)),
    (0x5c, WaterSource::Constant(0x0101_81bc)),
    (0x7c, WaterSource::Zero),
    (0x80, WaterSource::Zero),
    (0x60, WaterSource::One),
    (0x88, WaterSource::Constant(0x0101_3d84)),
    (0xac, WaterSource::Constant(0x0101_6410)),
    (0xb0, WaterSource::Constant(0x0101_6410)),
    (0xb4, WaterSource::Constant(0x0101_6410)),
    (0x98, WaterSource::Constant(0x0101_b2d0)),
    (0x9c, WaterSource::Constant(0x0101_6410)),
    (0xa0, WaterSource::One),
    (0xa4, WaterSource::Constant(0x0102_2958)),
    (0xa8, WaterSource::One),
];

// Typed from 0057e9c0
/// The defaults of a `WaterShaderData` (the 0xC4-byte block at `TESWaterForm` +0x84): wind,
/// waves, sun, fog and noise floats copied from the exe's `float` constants or 1.0 / 0.0, and
/// the shallow, deep and reflection colours (0x808000, 0x190000, 0xFFFFFF). The fields at
/// +0x34, +0x64..+0x78 and +0xB8..+0xC0 are not written. Each constant is an `FLD`/`FSTP` copy.
pub fn water_shader_defaults(e: &mut Engine, this: u32) {
    for &(offset, ref source) in WATER_DEFAULTS {
        let bits = match *source {
            WaterSource::Constant(addr) => x87_quiet_bits(e.global::<u32>(addr)),
            WaterSource::One => 0x3f80_0000,
            WaterSource::Zero => 0,
            WaterSource::Word(word) => word,
        };
        e.mem.set_u32(at(this, offset), bits);
    }
}

// ---------------------------------------------------------------------------
// run_0057d090 (the small ones; the big terrain functions are above with their unit)
// ---------------------------------------------------------------------------

// Typed from 0057d090
/// The word at `0x011c_6224`.
pub fn word_source(e: &mut Engine) -> u32 {
    e.global::<u32>(WORD_SOURCE)
}

// ---------------------------------------------------------------------------
// run_00590d00: the message form, BGSMusicType and BGSRadiationStage (forms-029)
// ---------------------------------------------------------------------------

const MSG_CONDITIONS_DIFFER: u32 = 0x0068_0b70;
const LIST_COUNT: u32 = 0x005a_e380;
const LIST_ADD: u32 = 0x005a_e3d0;

/// The music type's formatter calls: `sprintf_s` (`00406d00`, `cdecl`), the path format at
/// `0101dcc4`, the music folder at `01033acc`, `".mp3"` (`01033ad8`), the concatenation format
/// at `0101996c` and the source file name.
const SPRINTF_S: u32 = 0x0040_6d00;
const PATH_FORMAT: u32 = 0x0101_dcc4;
const MUSIC_FOLDER: u32 = 0x0103_3acc;
const CONCAT_FORMAT: u32 = 0x0101_996c;
const MP3_EXTENSION: u32 = 0x0103_3ad8;
const MUSIC_TYPE_SOURCE: u32 = 0x0103_3ae0;

const TYPE_SPELL_ITEM: u32 = 0x0118_3060;

const CHUNK_EDID: u32 = 0x4449_4445;
const CHUNK_OBND: u32 = 0x444e_424f;
const CHUNK_FNAM: u32 = 0x4d41_4e46;
const CHUNK_ANAM: u32 = 0x4d41_4e41;
const CHUNK_DATA: u32 = 0x4154_4144;

/// The radiation stages sorted by threshold: the count (a word, rebuilt from a byte when a stage
/// is added) and the array of stage pointers.
const RADIATION_STAGE_COUNT: u32 = 0x011c_a87c;
const RADIATION_STAGES: u32 = 0x011c_a880;
/// Allocates an array of `n` pointers (`004024e0`, `cdecl`, one word).

/// The music type's and radiation stage's type descriptors: `.?AVBGSMusicType@@`
/// (`011840fc`) and `.?AVBGSRadiationStage@@` (`01186180`).
const TYPE_MUSIC_TYPE: u32 = 0x0118_40fc;
const TYPE_RADIATION_STAGE: u32 = 0x0118_6180;

// Typed from 00590d00
/// Whether bit 0 of the flag word at +0x38 of `this` is set: a message box rather than a plain
/// message.
pub fn message_flag_0(e: &mut Engine, this: u32) -> bool {
    e.mem.u32(at(this, 0x38)) & 1 != 0
}

// Typed from 00591200
/// Constructor of the form `CreateFormOfType` makes for form type 0x66 (0x34 bytes): the base
/// constructor `00483370`, the component at +0x18 (`005912d0`), the vtables `0103397c` and
/// `01033964`, the member at +0x28 (`0096a2d0`), the form type, and the float at `0103395c`
/// copied to +0x24.
pub fn construct_music_type(e: &mut Engine, this: u32) -> u32 {
    typed_call!(
        crate::forms::FAMILY,
        0x0048_3370,
        crate::forms::tesform::construct(e, crate::word_as(this))
    );
    typed_call!(
        crate::forms::FAMILY,
        0x0059_12d0,
        crate::forms::fallout_shared::construct_music_component(e, crate::word_as(at(this, 0x18)))
    );
    e.mem.set_u32(this, 0x0103_397c);
    e.mem.set_u32(at(this, 0x18), 0x0103_3964);
    typed_call!(
        crate::ai::FAMILY,
        0x0096_a2d0,
        crate::ai::playercharacter_p4::fn_0096a2d0(e, crate::word_as(at(this, 0x28)))
    );
    e.call(0x004f_15a0, &args![this, 0x66u32]);
    let value = e.global::<f32>(0x0103_395c);
    e.mem.set_f32(at(this, 0x24), value);
    this
}

// Typed from 00591b70
/// Constructor of the form `CreateFormOfType` makes for form type 0x5a (0x20 bytes): the base
/// constructor `00483370`, the vtable `01033b34`, the component at +0x18 (`004019f0`), the form
/// type, and `00401b20` on the form.
pub fn construct_radiation_stage(e: &mut Engine, this: u32) -> u32 {
    construct_threshold(e, this, 0x0103_3b34, 0x5a)
}

fn construct_threshold(e: &mut Engine, this: u32, vtable: u32, kind: u32) -> u32 {
    typed_call!(
        super::FAMILY,
        0x0048_3370,
        super::tesform::construct(e, this)
    );
    e.mem.set_u32(this, vtable);
    typed_call!(
        super::FAMILY,
        0x0040_19f0,
        init_threshold_pair(e, at(this, 0x18))
    );
    e.call(0x004f_15a0, &args![this, kind]);
    typed_call!(super::FAMILY, 0x0040_1b20, reset_threshold(e, this));
    this
}

// Typed from 005912d0
/// Constructor of the component at +0x18 of `BGSMusicType`: `00402d30` on the object, the vtable
/// `01033ab8`, and `004037b0` on the string at +0x4. Returns `this`.
pub fn construct_music_component(e: &mut Engine, this: u32) -> u32 {
    typed_call!(
        crate::forms::FAMILY,
        0x0040_2d30,
        crate::forms::fields::construct_base_component(e, crate::word_as(this))
    );
    e.mem.set_u32(this, 0x0103_3ab8);
    typed_call!(
        crate::magic::FAMILY,
        0x0040_37b0,
        crate::magic::lifecycle::calendar_get_date_string(e, crate::word_as(at(this, 4)))
    );
    this
}

// Typed from 00591140
/// Scalar deleting destructor shape: runs the destructor body `00591170` on `this`, then frees
/// `this` with `00401030` when bit 0 of `flags` is set. Returns `this`.
pub fn deleting_destruct_music_component(e: &mut Engine, this: u32, flags: u32) -> u32 {
    typed_call!(
        crate::forms::FAMILY,
        0x0059_1170,
        crate::forms::fallout_shared::destruct_message_items(e, crate::word_as(this))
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

// Typed from 005912a0
/// Scalar deleting destructor shape: runs the destructor body `00591320` on `this`, then frees
/// `this` with `00401030` when bit 0 of `flags` is set. Returns `this`.
pub fn deleting_destruct_music_type(e: &mut Engine, this: u32, flags: u32) -> u32 {
    typed_call!(
        crate::forms::FAMILY,
        0x0059_1320,
        crate::forms::fallout_shared::destruct_music_type(e, crate::word_as(this))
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

// Typed from 00591bf0
/// Scalar deleting destructor shape: runs the destructor body `00591c20` on `this`, then frees
/// `this` with `00401030` when bit 0 of `flags` is set. Returns `this`.
pub fn deleting_destruct_radiation_stage(e: &mut Engine, this: u32, flags: u32) -> u32 {
    typed_call!(
        crate::forms::FAMILY,
        0x0059_1c20,
        crate::forms::fallout_shared::destruct_radiation_stage(e, crate::word_as(this))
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

// Typed from 00590ed0
/// Whether bit 1 of the flag word at +0x38 of `this` is set (the message form's flags, as
/// `00590d00` reads bit 0).
pub fn message_flag_1(e: &mut Engine, this: u32) -> bool {
    e.mem.u32(at(this, 0x38)) & 2 != 0
}

// Typed from 005910d0
pub fn clear_message_items(e: &mut Engine, this: u32) {
    let list = at(this, 0x30);
    while !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, list)) {
        let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, list));
        let item = e.mem.u32(slot);
        typed_call!(
            crate::sky::FAMILY,
            0x0063_f7b0,
            crate::sky::runs::pop_first_node(e, crate::word_as(list))
        );
        if item != 0 {
            typed_call!(
                crate::forms::FAMILY,
                0x0059_1140,
                crate::forms::fallout_shared::deleting_destruct_music_component(
                    e,
                    crate::word_as(item),
                    1u32
                )
            );
        }
    }
}

// Typed from 00591170
pub fn destruct_message_items(e: &mut Engine, this: u32) {
    typed_call!(
        crate::forms::FAMILY,
        0x0068_08b0,
        crate::forms::conditions::destruct(e, crate::word_as(at(this, 8)))
    );
    typed_call!(
        crate::magic::FAMILY,
        0x0040_37d0,
        crate::magic::lifecycle::destruct(e, crate::word_as(this))
    );
}

// Typed from 005911d0
pub fn add_message_item(e: &mut Engine, this: u32, item: u32) {
    if item != 0 {
        e.with_stack(4, |e, slot| {
            e.mem.set_u32(slot.addr(), item);
            engine_core::typed_call!(
                crate::ai::FAMILY,
                0x0090_5820,
                crate::ai::actor_state::highprocess_update_operator_new(
                    e,
                    crate::word_as(at(this, 0x30)),
                    crate::word_as(slot.addr())
                )
            );
        });
    }
}

// Typed from 00591300
/// Destructor body of the `BGSMusicType` component at +0x18: the string destructor `004037d0`
/// on its `+0x4`.
pub fn destruct_music_component(e: &mut Engine, this: u32) {
    typed_call!(
        crate::magic::FAMILY,
        0x0040_37d0,
        crate::magic::lifecycle::destruct(e, crate::word_as(at(this, 4)))
    );
}

// Typed from 00591320
/// Destructor body of `BGSMusicType`: puts back the vtables, deletes the file names
/// (`005913b0`), destroys the list at +0x28 (`0046ffb0`) and the component at +0x18
/// (`00591300`), then the `TESForm` destructor (`00483630`).
pub fn destruct_music_type(e: &mut Engine, this: u32) {
    e.mem.set_u32(this, 0x0103_397c);
    e.mem.set_u32(at(this, 0x18), 0x0103_3964);
    typed_call!(
        crate::forms::FAMILY,
        0x0059_13b0,
        crate::forms::fallout_shared::clear_music_files(e, crate::word_as(this))
    );
    typed_call!(
        crate::scene::FAMILY,
        0x0046_ffb0,
        crate::scene::containers::list_destruct(e, crate::word_as(at(this, 0x28)))
    );
    typed_call!(
        crate::forms::FAMILY,
        0x0059_1300,
        crate::forms::fallout_shared::destruct_music_component(e, crate::word_as(at(this, 0x18)))
    );
    typed_call!(
        crate::forms::FAMILY,
        0x0048_3630,
        crate::forms::tesform::destructor(e, crate::word_as(this))
    );
}

// Typed from 005913b0
pub fn clear_music_files(e: &mut Engine, this: u32) {
    let list = at(this, 0x28);
    while !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, list)) {
        let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, list));
        let item = e.mem.u32(slot);
        typed_call!(
            crate::sky::FAMILY,
            0x0063_f7b0,
            crate::sky::runs::pop_first_node(e, crate::word_as(list))
        );
        typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, crate::word_as(item))
        );
    }
}

// Typed from 00591410
/// `BGSMusicType`'s `InitItem`: unless `004013e0` answers true, with a file name longer than two
/// characters either collects the folder's files (`005917b0`, when the name ends in `'\'`) or
/// sets the name to the music folder followed by the name (the component's vtable +0x10); then
/// `+0x30` is a
/// random index into the list at +0x28 (0 when it is empty), and `00484ab0(1)`.
pub fn music_init_item(e: &mut Engine, this: u32) {
    if typed_call!(
        crate::dispatch::FAMILY,
        0x0040_13e0,
        crate::dispatch::form_words::flag_8(e, crate::word_as(this))
    ) {
        return;
    }
    let name = at(this, 0x18);
    if typed_call!(
        crate::forms::FAMILY,
        0x0048_cee0,
        crate::forms::component_parts::string_part_length(e, crate::word_as(name))
    ) > 2
    {
        let text = typed_call!(
            crate::cell_refs::FAMILY,
            0x0040_8da0,
            crate::cell_refs::methods::mapmarkerdata_get_offset(e, crate::word_as(name))
        );
        let length = typed_call!(
            crate::forms::FAMILY,
            0x0048_cee0,
            crate::forms::component_parts::string_part_length(e, crate::word_as(name))
        );
        if e.mem.u8(text.wrapping_add(length).wrapping_sub(1)) == 0x5c {
            typed_call!(
                crate::forms::FAMILY,
                0x0059_17b0,
                crate::forms::fallout_shared::music_scan_folder(e, crate::word_as(this))
            );
        } else {
            let text = typed_call!(
                crate::cell_refs::FAMILY,
                0x0040_8da0,
                crate::cell_refs::methods::mapmarkerdata_get_offset(e, crate::word_as(name))
            );
            e.with_stack(0x104, |e, path| {
                e.call(
                    SPRINTF_S,
                    &args![path.addr(), 0x104u32, PATH_FORMAT, MUSIC_FOLDER, text],
                );
                e.vcall(name, 0x10, &args![path.addr()]);
            });
        }
    }
    let list = at(this, 0x28);
    let index = if typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, list)) {
        0
    } else {
        let count = e.call(LIST_COUNT, &args![list]).u32();
        engine_core::abi::RetVal::into_ret(typed_call!(
            crate::ai::FAMILY,
            0x0094_4460,
            crate::ai::operations::playercharacter_query_in_order(
                e,
                crate::word_as(0u32),
                crate::word_as(count.wrapping_sub(1))
            )
        ))
        .u32()
    };
    e.mem.set_u32(at(this, 0x30), index);
    typed_call!(
        crate::forms::FAMILY,
        0x0048_4ab0,
        crate::forms::tesform::set_flag_8(e, crate::word_as(this), true)
    );
}

// Typed from 00591550
/// `BGSMusicType`'s record reader (`RET 4`: the `TESFile`): `TESForm::LoadForm`, `00484ab0(0)`,
/// then each chunk: `EDID` (vtable +0x134 with the text), `OBND` (vtable +0xE0 with the file),
/// `FNAM` (the file name, through the component's vtable +0x10) and `ANAM` (the float at +0x24,
/// 0.0 before the read). Returns true.
pub fn music_load(e: &mut Engine, this: u32, file: u32) -> bool {
    typed_call!(
        crate::forms::FAMILY,
        0x0048_5110,
        crate::forms::tesform::load_form(e, crate::word_as(this), crate::word_as(file))
    );
    typed_call!(
        crate::forms::FAMILY,
        0x0048_4ab0,
        crate::forms::tesform::set_flag_8(e, crate::word_as(this), false)
    );
    loop {
        let chunk = typed_call!(
            crate::forms::FAMILY,
            0x0047_26b0,
            crate::forms::operations::tes_file_get_tes_chunk(e, crate::word_as(file))
        );
        if chunk == 0 {
            break;
        }
        match chunk {
            CHUNK_ANAM => {
                let value = e.with_stack(4, |e, slot| {
                    e.mem.set_f32(slot.addr(), 0.0);
                    typed_call!(
                        crate::forms::FAMILY,
                        0x0047_27f0,
                        crate::forms::operations::tes_file_get_chunk_data(
                            e,
                            crate::word_as(file),
                            crate::word_as(slot.addr())
                        )
                    );
                    e.mem.f32(slot.addr())
                });
                e.mem.set_f32(at(this, 0x24), x87_quiet(value));
            }
            CHUNK_EDID => {
                let size = typed_call!(
                    crate::forms::FAMILY,
                    0x0040_1660,
                    crate::forms::records::get_tes_file_m_actual_chunk_size(
                        e,
                        crate::word_as(file)
                    )
                );
                e.with_stack((size.wrapping_add(15) & !15).max(16), |e, text| {
                    engine_core::typed_call!(crate::forms::FAMILY, 0x0047_2890, crate::forms::plugin_loading::read_sized_chunk(e, crate::word_as(file), crate::word_as(text.addr()), crate::word_as(0x200u32)); registers file, text.addr(), 0x200u32);
                    e.vcall(this, 0x134, &args![text.addr()]);
                });
            }
            CHUNK_OBND => {
                e.vcall(this, 0xe0, &args![file]);
            }
            CHUNK_FNAM => {
                let size = typed_call!(
                    crate::forms::FAMILY,
                    0x0040_1660,
                    crate::forms::records::get_tes_file_m_actual_chunk_size(
                        e,
                        crate::word_as(file)
                    )
                );
                e.with_stack((size.wrapping_add(15) & !15).max(16), |e, text| {
                    engine_core::typed_call!(crate::forms::FAMILY, 0x0047_2890, crate::forms::plugin_loading::read_sized_chunk(e, crate::word_as(file), crate::word_as(text.addr()), crate::word_as(0u32)); registers file, text.addr(), 0u32);
                    e.vcall(at(this, 0x18), 0x10, &args![text.addr()]);
                });
            }
            _ => {}
        }
        if !typed_call!(
            crate::forms::FAMILY,
            0x0047_26f0,
            crate::forms::components::tes_file_next_chunk(e, crate::word_as(file))
        ) {
            break;
        }
    }
    true
}

// Typed from 005917b0
/// `BGSMusicType`'s folder scan: under a memory scope (`00404eb0` with 0xB, 1, the source file
/// name and line 0x160), walks the music folder plus the name with the directory walker
/// (`00b00820`, next
/// `00b00720` until it finishes or fails) and, for each entry `00591a20` does not reject whose
/// name (`00436aa0`) has the extension `".mp3"` (`_splitpath_s` `00462d40`, `_stricmp`
/// `00404dc0`), adds a new file entry (`00591a00` on 0x104 allocated bytes, with
/// `"<folder><name>"`) to the list at +0x28.
pub fn music_scan_folder(e: &mut Engine, this: u32) {
    let scope = e.mem.alloc(4);
    let folder = e.mem.alloc(0x104);
    let full = e.mem.alloc(0x104);
    let extension = e.mem.alloc(0x104);
    let walker = e.mem.alloc(0x258);
    let finished = e.mem.alloc(4);
    let new_item = e.mem.alloc(4);
    typed_call!(
        crate::scene::FAMILY,
        0x0040_4eb0,
        crate::scene::helpers::scope_enter(
            e,
            crate::word_as(scope),
            0xbu32,
            1u8,
            crate::word_as(MUSIC_TYPE_SOURCE),
            0x160u32
        )
    );
    let name = typed_call!(
        crate::cell_refs::FAMILY,
        0x0040_8da0,
        crate::cell_refs::methods::mapmarkerdata_get_offset(e, crate::word_as(at(this, 0x18)))
    );
    e.call(
        SPRINTF_S,
        &args![folder, 0x104u32, PATH_FORMAT, MUSIC_FOLDER, name],
    );
    let wanted = MP3_EXTENSION;
    e.mem.set_u8(finished, 0);
    engine_core::typed_call!(
        crate::archives::FAMILY,
        0x00b0_0820,
        crate::archives::file_cache::construct_search(
            e,
            crate::word_as(walker),
            crate::word_as(folder)
        )
    );
    let mut status = engine_core::typed_call!(
        crate::archives::FAMILY,
        0x00b0_0720,
        crate::archives::file_cache::next_file(e, crate::word_as(walker), crate::word_as(finished))
    );
    while e.mem.u8(finished) == 0 && status == 0 {
        if !typed_call!(
            crate::forms::FAMILY,
            0x0059_1a20,
            crate::forms::fallout_shared::file_entry_rejected(e, crate::word_as(walker))
        ) && typed_call!(
            crate::dispatch::FAMILY,
            0x0043_6aa0,
            crate::dispatch::refs::position(e, crate::word_as(walker))
        )
        .addr()
            != 0
        {
            let file_name = typed_call!(
                crate::dispatch::FAMILY,
                0x0043_6aa0,
                crate::dispatch::refs::position(e, crate::word_as(walker))
            )
            .addr();
            typed_call!(
                crate::forms::FAMILY,
                0x0046_2d40,
                crate::forms::components::tesdatahandler_query_split_path_s(
                    e,
                    crate::word_as(file_name),
                    engine_core::Ptr::new(0),
                    0u32,
                    engine_core::Ptr::new(0),
                    0u32,
                    engine_core::Ptr::new(0),
                    0u32,
                    crate::word_as(extension),
                    0x104u32
                )
            );
            if e.call(0x0040_4dc0, &args![extension, wanted]).u32() == 0 {
                let file_name = typed_call!(
                    crate::dispatch::FAMILY,
                    0x0043_6aa0,
                    crate::dispatch::refs::position(e, crate::word_as(walker))
                )
                .addr();
                e.call(
                    SPRINTF_S,
                    &args![full, 0x104u32, CONCAT_FORMAT, folder, file_name],
                );
                let block = typed_call!(
                    crate::crt::FAMILY,
                    0x0040_1000,
                    crate::crt::crt_a::operator_new(e, 0x104u32)
                )
                .addr();
                let item = if block == 0 {
                    0
                } else {
                    typed_call!(
                        crate::forms::FAMILY,
                        0x0059_1a00,
                        crate::forms::fallout_shared::construct_file_entry(
                            e,
                            crate::word_as(block),
                            crate::word_as(full)
                        )
                    )
                };
                e.mem.set_u32(new_item, item);
                e.call(LIST_ADD, &args![at(this, 0x28), new_item]);
            }
        }
        status = engine_core::typed_call!(
            crate::archives::FAMILY,
            0x00b0_0720,
            crate::archives::file_cache::next_file(
                e,
                crate::word_as(walker),
                crate::word_as(finished)
            )
        );
    }
    engine_core::typed_call!(
        crate::archives::FAMILY,
        0x00b0_0860,
        crate::archives::file_cache::destroy_search(e, crate::word_as(walker))
    );
    typed_call!(
        crate::scene::FAMILY,
        0x0040_4ee0,
        crate::scene::helpers::scope_leave(e, crate::word_as(scope))
    );
    for block in [scope, folder, full, extension, walker, finished, new_item] {
        e.mem.free(block);
    }
}

// Typed from 00591a40
/// `BGSMusicType`'s file to play: the component's name when the list at +0x28 is empty with a
/// count of 0; the only entry when there is one; otherwise a random entry (`00944460(0, count)`)
/// that differs from the last one kept at +0x30 (a repeat of a non-zero index becomes 0, a
/// repeat of 0 becomes 1), falling back to the name when the walk runs off the list or lands on
/// an empty slot.
pub fn music_file_to_play(e: &mut Engine, this: u32) -> u32 {
    let list = at(this, 0x28);
    let count = e.call(LIST_COUNT, &args![list]).u32();
    if typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, list)) && count == 0 {
        return typed_call!(
            crate::cell_refs::FAMILY,
            0x0040_8da0,
            crate::cell_refs::methods::mapmarkerdata_get_offset(e, crate::word_as(at(this, 0x18)))
        );
    }
    if count == 1 {
        let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, list));
        return e.mem.u32(slot);
    }
    let mut node = list;
    let count = e.call(LIST_COUNT, &args![list]).u32();
    let mut index = engine_core::abi::RetVal::into_ret(typed_call!(
        crate::ai::FAMILY,
        0x0094_4460,
        crate::ai::operations::playercharacter_query_in_order(
            e,
            crate::word_as(0u32),
            crate::word_as(count)
        )
    ))
    .u32();
    let last = e.mem.u32(at(this, 0x30));
    if last != 0 && last == index {
        index = 0;
        e.mem.set_u32(at(this, 0x30), index);
    } else if last == 0 && last == index {
        index = 1;
        e.mem.set_u32(at(this, 0x30), index);
    } else {
        e.mem.set_u32(at(this, 0x30), index);
    }
    while node != 0 {
        let before = index;
        index = index.wrapping_sub(1);
        if before == 0 {
            break;
        }
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
    }
    if node != 0 {
        let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        if e.mem.u32(slot) != 0 {
            let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
            return e.mem.u32(slot);
        }
    }
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0040_8da0,
        crate::cell_refs::methods::mapmarkerdata_get_offset(e, crate::word_as(at(this, 0x18)))
    )
}

// Typed from 00591c20
/// Destructor body of `BGSRadiationStage`: puts back the vtable, takes the stage out of the
/// sorted stage list (`00591c80`), then the `TESForm` destructor (`00483630`).
pub fn destruct_radiation_stage(e: &mut Engine, this: u32) {
    e.mem.set_u32(this, 0x0103_3b34);
    typed_call!(
        crate::forms::FAMILY,
        0x0059_1c80,
        crate::forms::fallout_shared::remove_radiation_stage_from_list(e, crate::word_as(this))
    );
    typed_call!(
        crate::forms::FAMILY,
        0x0048_3630,
        crate::forms::tesform::destructor(e, crate::word_as(this))
    );
}

// Typed from 00591c80
/// Takes the radiation stage `this` out of the sorted stage list (`00592110`).
pub fn remove_radiation_stage_from_list(e: &mut Engine, this: u32) {
    typed_call!(
        crate::forms::FAMILY,
        0x0059_2110,
        crate::forms::fallout_shared::remove_radiation_stage(e, crate::word_as(this))
    );
}

// Typed from 00591ca0
/// `BGSRadiationStage`'s `InitItem`: unless `004013e0` answers true, resolves the effect's form
/// id (`00441110`; the id adjusted to the stage's file, looked up and cast to `SpellItem`) and
/// sets it (`0050f9a0`, given the cast, null when not found), then `00484ab0(1)` and puts the
/// stage into the sorted stage list (`00592010`).
pub fn radiation_stage_init_item(e: &mut Engine, this: u32) {
    if typed_call!(
        crate::dispatch::FAMILY,
        0x0040_13e0,
        crate::dispatch::form_words::flag_8(e, crate::word_as(this))
    ) {
        return;
    }
    let id = typed_call!(
        crate::pathing::FAMILY,
        0x0044_1110,
        crate::pathing::location::world_space(e, crate::word_as(this))
    );
    if id != 0 {
        let id = e.with_stack(4, |e, slot| {
            e.mem.set_u32(slot.addr(), id);
            let file = typed_call!(
                crate::forms::FAMILY,
                0x0048_4e60,
                crate::forms::tesform::get_file(
                    e,
                    crate::word_as(this),
                    crate::word_as(0xffff_ffffu32)
                )
            );
            typed_call!(
                crate::forms::FAMILY,
                0x0048_5d50,
                crate::forms::tesform::add_compile_index(e, slot.addr(), crate::word_as(file))
            );
            e.mem.u32(slot.addr())
        });
        resolve_stage_spell(e, this, id);
    }
    typed_call!(
        crate::forms::FAMILY,
        0x0048_4ab0,
        crate::forms::tesform::set_flag_8(e, crate::word_as(this), true)
    );
    typed_call!(
        crate::forms::FAMILY,
        0x0059_2010,
        crate::forms::fallout_shared::insert_radiation_stage(e, crate::word_as(this))
    );
}

// Typed from 00591ec0
/// `BGSRadiationStage`'s record reader (`RET 4`: the `TESFile`): false unless the record's form
/// type byte is `'Z'`; otherwise vtable +0x18, `TESForm::LoadForm`, `00484ab0(0)` and each
/// chunk: `DATA` (8 bytes into the stage's data, `TESForm::LoadData`, then `00462230` on
/// `+0x18` when the file asks for swapped words), `EDID` (vtable +0x134 with the text) and
/// `OBND` (vtable +0xE0). Returns true.
pub fn radiation_stage_load(e: &mut Engine, this: u32, file: u32) -> bool {
    read_threshold_record(e, this, file, 0x5a)
}

fn read_threshold_record(e: &mut Engine, this: u32, file: u32, record_type: u8) -> bool {
    if engine_core::abi::RetVal::into_ret(typed_call!(
        crate::forms::FAMILY,
        0x0047_2660,
        crate::forms::operations::tes_file_get_tes_form(e, crate::word_as(file))
    ))
    .u8()
        != record_type
    {
        return false;
    }
    e.vcall(this, 0x18, &args![]);
    typed_call!(
        crate::forms::FAMILY,
        0x0048_5110,
        crate::forms::tesform::load_form(e, crate::word_as(this), crate::word_as(file))
    );
    typed_call!(
        crate::forms::FAMILY,
        0x0048_4ab0,
        crate::forms::tesform::set_flag_8(e, crate::word_as(this), false)
    );
    loop {
        let chunk = typed_call!(
            crate::forms::FAMILY,
            0x0047_26b0,
            crate::forms::operations::tes_file_get_tes_chunk(e, crate::word_as(file))
        );
        if chunk == 0 {
            break;
        }
        match chunk {
            CHUNK_DATA => {
                let data = typed_call!(
                    crate::scripts::FAMILY,
                    0x0050_0940,
                    crate::scripts::run::plus_18(e, crate::word_as(this))
                );
                typed_call!(
                    crate::forms::FAMILY,
                    0x0048_61f0,
                    crate::forms::tesform::load_data(
                        e,
                        crate::word_as(this),
                        crate::word_as(file),
                        crate::word_as(data),
                        crate::word_as(8u32)
                    )
                );
            }
            CHUNK_EDID => {
                let size = typed_call!(
                    crate::forms::FAMILY,
                    0x0040_1660,
                    crate::forms::records::get_tes_file_m_actual_chunk_size(
                        e,
                        crate::word_as(file)
                    )
                );
                // Only the radiation loader models the alignment padding.
                let capacity = if record_type == 0x5a {
                    (size.wrapping_add(15) & !15).max(16)
                } else {
                    size
                };
                e.with_stack(capacity, |e, text| {
                    engine_core::typed_call!(crate::forms::FAMILY, 0x0047_2890, crate::forms::plugin_loading::read_sized_chunk(e, crate::word_as(file), crate::word_as(text.addr()), crate::word_as(0x200u32)); registers file, text.addr(), 0x200u32);
                    e.vcall(this, 0x134, &args![text.addr()]);
                });
            }
            CHUNK_OBND => {
                e.vcall(this, 0xe0, &args![file]);
            }
            _ => {}
        }
        if chunk == CHUNK_DATA
            && (typed_call!(
                crate::forms::FAMILY,
                0x0040_1680,
                crate::forms::lifecycle::tes_file_get_b_must_endian_convert(
                    e,
                    crate::word_as(file)
                )
            ) != 0)
        {
            typed_call!(
                crate::forms::FAMILY,
                0x0046_2230,
                crate::forms::lifecycle::tesdatahandler_invoke_swap_word(
                    e,
                    crate::word_as(at(this, 0x18))
                )
            );
        }
        if !typed_call!(
            crate::forms::FAMILY,
            0x0047_26f0,
            crate::forms::components::tes_file_next_chunk(e, crate::word_as(file))
        ) {
            break;
        }
    }
    true
}

// Typed from 00592010
pub fn insert_radiation_stage(e: &mut Engine, stage: u32) {
    insert_threshold(e, stage, RADIATION_STAGE_COUNT, RADIATION_STAGES);
}

fn insert_threshold(e: &mut Engine, stage: u32, count_addr: u32, table_addr: u32) {
    let new_count = low_byte(e.global::<u32>(count_addr).wrapping_add(1));
    let array = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0040_24e0,
        crate::dispatch::form_words::zeroed_form_slots(e, u32::from(new_count))
    );
    let mut out = 0u32;
    let mut placed = false;
    let mut i = 0u32;
    while i < e.global::<u32>(count_addr) {
        let mine = typed_call!(
            crate::scripts::FAMILY,
            0x0050_0940,
            crate::scripts::run::plus_18(e, crate::word_as(stage))
        );
        let other_stage = e
            .mem
            .u32(e.global::<u32>(table_addr).wrapping_add(i.wrapping_mul(4)));
        let other = typed_call!(
            crate::scripts::FAMILY,
            0x0050_0940,
            crate::scripts::run::plus_18(e, crate::word_as(other_stage))
        );
        if e.mem.u32(mine) > e.mem.u32(other) && !placed {
            e.mem
                .set_u32(array.wrapping_add(out.wrapping_mul(4)), stage);
            out = out.wrapping_add(1);
            placed = true;
        }
        let other_stage = e
            .mem
            .u32(e.global::<u32>(table_addr).wrapping_add(i.wrapping_mul(4)));
        e.mem
            .set_u32(array.wrapping_add(out.wrapping_mul(4)), other_stage);
        out = out.wrapping_add(1);
        i = i.wrapping_add(1);
    }
    if !placed {
        e.mem
            .set_u32(array.wrapping_add(out.wrapping_mul(4)), stage);
    }
    let old = e.global::<u32>(table_addr);
    typed_call!(
        crate::draw_f::FAMILY,
        0x0040_1030,
        crate::draw_f::memory::operator_delete(e, crate::word_as(old))
    );
    e.set_global(count_addr, u32::from(new_count));
    e.set_global(table_addr, array);
}

// Typed from 00592110
pub fn remove_radiation_stage(e: &mut Engine, stage: u32) {
    remove_threshold(e, stage, RADIATION_STAGE_COUNT, RADIATION_STAGES);
}

fn remove_threshold(e: &mut Engine, stage: u32, count_addr: u32, table_addr: u32) {
    if e.global::<u32>(count_addr) == 0 {
        return;
    }
    let mut found = false;
    let mut i = 0u32;
    while !found && i < e.global::<u32>(count_addr) {
        let entry = e
            .mem
            .u32(e.global::<u32>(table_addr).wrapping_add(i.wrapping_mul(4)));
        if entry == stage {
            found = true;
        }
        i = i.wrapping_add(1);
    }
    if !found {
        return;
    }
    let new_count = e.global::<u32>(count_addr).wrapping_sub(1);
    let array = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x0040_24e0,
        crate::dispatch::form_words::zeroed_form_slots(e, new_count)
    );
    if array != 0 {
        let mut out = 0u32;
        let mut i = 0u32;
        while i < e.global::<u32>(count_addr) {
            let entry = e
                .mem
                .u32(e.global::<u32>(table_addr).wrapping_add(i.wrapping_mul(4)));
            if entry != stage {
                e.mem
                    .set_u32(array.wrapping_add(out.wrapping_mul(4)), entry);
                out = out.wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }
    }
    let old = e.global::<u32>(table_addr);
    typed_call!(
        crate::draw_f::FAMILY,
        0x0040_1030,
        crate::draw_f::memory::operator_delete(e, crate::word_as(old))
    );
    e.set_global(count_addr, new_count);
    e.set_global(table_addr, array);
}

// Typed from 00590d20
/// The message form's copy (`thiscall`, one word, `RET 4`): its own slot +0x18 (clearing it),
/// `0086cf00(0055b980)`, the two flags (`00590d00`, `00590ed0` to `00590e80`, `00590ef0`),
/// `00409480(00639b40)`, then a new item (`00590b60` on 0x10 allocated bytes, null when the
/// allocation fails) for each node of the source's item list up to the first empty one, its text
/// (`00501c10`) and conditions (`00680a70` with 0) copied from the node's item and added
/// (`005911d0`); last `TESForm::CopyAllComponents(source)`.
pub fn copy_message(e: &mut Engine, this: u32, source: u32) {
    e.vcall(this, 0x18, &args![]);
    let value = typed_call!(
        crate::ai_queries::FAMILY,
        0x0055_b980,
        crate::ai_queries::queries::word_at_2c(e, crate::word_as(source))
    );
    typed_call!(
        crate::main_unit::FAMILY,
        0x0086_cf00,
        crate::main_unit::unit::fn_0086cf00(e, crate::word_as(this), crate::word_as(value))
    );
    let flag = u8::from(typed_call!(
        crate::forms::FAMILY,
        0x0059_0d00,
        crate::forms::fallout_shared::message_flag_0(e, crate::word_as(source))
    ));
    typed_call!(
        crate::forms::FAMILY,
        0x0059_0e80,
        crate::forms::fallout_shared::set_message_flag_0(
            e,
            crate::word_as(this),
            crate::word_as(flag)
        )
    );
    let flag = u8::from(typed_call!(
        crate::forms::FAMILY,
        0x0059_0ed0,
        crate::forms::fallout_shared::message_flag_1(e, crate::word_as(source))
    ));
    typed_call!(
        crate::forms::FAMILY,
        0x0059_0ef0,
        crate::forms::fallout_shared::set_message_flag_1(
            e,
            crate::word_as(this),
            crate::word_as(flag)
        )
    );
    let value = typed_call!(
        crate::sky::FAMILY,
        0x0063_9b40,
        crate::sky::precipitation::word_at_3c(e, crate::word_as(source))
    );
    typed_call!(
        crate::magic::FAMILY,
        0x0040_9480,
        crate::magic::enchantment_item::set_cost_override(
            e,
            crate::word_as(this),
            crate::word_as(value)
        )
    );
    let mut node = typed_call!(
        crate::dispatch::FAMILY,
        0x0043_6aa0,
        crate::dispatch::refs::position(e, crate::word_as(source))
    )
    .addr();
    while node != 0 && !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node)) {
        let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        let item = e.mem.u32(slot);
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
        let block = typed_call!(
            crate::crt::FAMILY,
            0x0040_1000,
            crate::crt::crt_a::operator_new(e, 0x10u32)
        )
        .addr();
        let copy = if block == 0 {
            0
        } else {
            typed_call!(
                crate::forms::FAMILY,
                0x0059_0b60,
                crate::forms::lifecycle::bgsmessage_load(e, crate::word_as(block))
            )
            .addr()
        };
        typed_call!(
            crate::forms::FAMILY,
            0x0050_1c10,
            crate::forms::lifecycle::query(e, crate::word_as(copy), crate::word_as(item))
        );
        typed_call!(
            crate::scripts::FAMILY,
            0x0068_0a70,
            crate::scripts::condition::condition_list_copy(
                e,
                crate::word_as(copy.wrapping_add(8)),
                crate::word_as(item.wrapping_add(8)),
                0u32
            )
        );
        typed_call!(
            crate::forms::FAMILY,
            0x0059_11d0,
            crate::forms::fallout_shared::add_message_item(
                e,
                crate::word_as(this),
                crate::word_as(copy)
            )
        );
    }
    typed_call!(
        crate::forms::FAMILY,
        0x0048_51b0,
        crate::forms::tesform::copy_all_components(e, crate::word_as(this), crate::word_as(source))
    );
}

// Typed from 00590e80
/// Sets (`set` non-zero) or clears bit 0x1 of the flag word at +0x38.
pub fn set_message_flag_0(e: &mut Engine, this: u32, set: u8) {
    let flags = e.mem.u32(at(this, 0x38));
    let flags = if set != 0 {
        flags | 1
    } else {
        flags & 0xffff_fffe
    };
    e.mem.set_u32(at(this, 0x38), flags);
}

// Typed from 00590ef0
/// Sets (`set` non-zero) or clears bit 0x2 of the flag word at +0x38.
pub fn set_message_flag_1(e: &mut Engine, this: u32, set: u8) {
    let flags = e.mem.u32(at(this, 0x38));
    let flags = if set != 0 {
        flags | 2
    } else {
        flags & 0xffff_fffd
    };
    e.mem.set_u32(at(this, 0x38), flags);
}

// Typed from 00590f40
/// The message form's comparison (`thiscall`, one word, `RET 4`): true for a null form, when
/// `0055b980`, the two flags, `00639b40` or the item counts (`005ae380` on both first nodes)
/// differ, when a pair of items (walked together while both nodes hold one) has different texts
/// (`00501c30`) or conditions (`00680b70`); else what `TESForm::CompareAllComponents` answers.
pub fn compare_messages(e: &mut Engine, this: u32, form: u32) -> bool {
    if form == 0 {
        return true;
    }
    let other = form;
    let mine = typed_call!(
        crate::ai_queries::FAMILY,
        0x0055_b980,
        crate::ai_queries::queries::word_at_2c(e, crate::word_as(this))
    );
    if mine
        != typed_call!(
            crate::ai_queries::FAMILY,
            0x0055_b980,
            crate::ai_queries::queries::word_at_2c(e, crate::word_as(other))
        )
    {
        return true;
    }
    if typed_call!(
        crate::forms::FAMILY,
        0x0059_0d00,
        crate::forms::fallout_shared::message_flag_0(e, crate::word_as(this))
    ) != typed_call!(
        crate::forms::FAMILY,
        0x0059_0d00,
        crate::forms::fallout_shared::message_flag_0(e, crate::word_as(other))
    ) {
        return true;
    }
    if typed_call!(
        crate::forms::FAMILY,
        0x0059_0ed0,
        crate::forms::fallout_shared::message_flag_1(e, crate::word_as(this))
    ) != typed_call!(
        crate::forms::FAMILY,
        0x0059_0ed0,
        crate::forms::fallout_shared::message_flag_1(e, crate::word_as(other))
    ) {
        return true;
    }
    let mine = typed_call!(
        crate::sky::FAMILY,
        0x0063_9b40,
        crate::sky::precipitation::word_at_3c(e, crate::word_as(this))
    );
    if mine
        != typed_call!(
            crate::sky::FAMILY,
            0x0063_9b40,
            crate::sky::precipitation::word_at_3c(e, crate::word_as(other))
        )
    {
        return true;
    }
    let mut mine = typed_call!(
        crate::dispatch::FAMILY,
        0x0043_6aa0,
        crate::dispatch::refs::position(e, crate::word_as(this))
    )
    .addr();
    let mut theirs = typed_call!(
        crate::dispatch::FAMILY,
        0x0043_6aa0,
        crate::dispatch::refs::position(e, crate::word_as(other))
    )
    .addr();
    let count = e.call(LIST_COUNT, &args![mine]).u32();
    if count != e.call(LIST_COUNT, &args![theirs]).u32() {
        return true;
    }
    while theirs != 0
        && !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, theirs))
        && mine != 0
        && !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, mine))
    {
        let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, theirs));
        let their_item = e.mem.u32(slot);
        let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, mine));
        let my_item = e.mem.u32(slot);
        if typed_call!(
            crate::forms::FAMILY,
            0x0050_1c30,
            crate::forms::operations::text_differs(
                e,
                crate::word_as(my_item),
                crate::word_as(their_item)
            )
        ) {
            return true;
        }
        let differs = e
            .call(
                MSG_CONDITIONS_DIFFER,
                &args![my_item.wrapping_add(8), their_item.wrapping_add(8)],
            )
            .bool();
        if differs {
            return true;
        }
        theirs = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, theirs));
        mine = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, mine));
    }
    (typed_call!(
        crate::forms::FAMILY,
        0x0048_5270,
        crate::forms::tesform::compare_all_components(
            e,
            crate::word_as(this),
            crate::word_as(form)
        )
    ) != 0)
}

// Typed from 005916b0
pub fn save_music_type(e: &mut Engine, this: u32) {
    typed_call!(
        crate::forms::FAMILY,
        0x0048_55a0,
        crate::forms::tesform::start_form(e, crate::word_as(this))
    );
    typed_call!(
        crate::forms::FAMILY,
        0x0048_cea0,
        crate::forms::component_parts::string_part_save(e, crate::word_as(at(this, 0x18)))
    );
    let value = x87_quiet_bits(e.mem.u32(at(this, 0x24)));
    typed_call!(
        crate::forms::FAMILY,
        0x0048_5910,
        crate::forms::tesform::add_chunk_word(e, crate::word_as(CHUNK_ANAM), crate::word_as(value))
    );
    typed_call!(
        crate::forms::FAMILY,
        0x0048_5680,
        crate::forms::tesform::close_form(e, crate::word_as(this))
    );
}

// Typed from 005916f0
pub fn copy_music_type(e: &mut Engine, this: u32, source: u32) {
    let other = cast_form(e, source, TYPE_MUSIC_TYPE);
    if other == 0 {
        return;
    }
    let value = x87_quiet_bits(e.mem.u32(at(other, 0x24)));
    e.mem.set_u32(at(this, 0x24), value);
    typed_call!(
        crate::forms::FAMILY,
        0x0048_51b0,
        crate::forms::tesform::copy_all_components(e, crate::word_as(this), crate::word_as(other))
    );
}

// Typed from 00591740
pub fn compare_music_type(e: &mut Engine, this: u32, form: u32) -> bool {
    let other = cast_form(e, form, TYPE_MUSIC_TYPE);
    if other == 0 {
        return true;
    }
    let mine = x87_load32(e.mem.u32(at(this, 0x24)));
    let theirs = x87_load32(e.mem.u32(at(other, 0x24)));
    if theirs != mine {
        return true;
    }
    (typed_call!(
        crate::forms::FAMILY,
        0x0048_5270,
        crate::forms::tesform::compare_all_components(
            e,
            crate::word_as(this),
            crate::word_as(other)
        )
    ) != 0)
}

// Typed from 00591a00
pub fn construct_file_entry(e: &mut Engine, this: u32, value: u32) -> u32 {
    typed_call!(
        crate::dispatch::FAMILY,
        0x0040_46f0,
        crate::dispatch::forward::effectitem_forward_2(
            e,
            crate::word_as(this),
            crate::word_as(value)
        )
    );
    this
}

// Typed from 00591a20
/// Whether bit 0x10 of the word at +4 is set.
pub fn file_entry_rejected(e: &mut Engine, this: u32) -> bool {
    e.mem.u32(at(this, 4)) & 0x10 != 0
}

// Typed from 00591d30
pub fn copy_radiation_stage(e: &mut Engine, this: u32, source: u32) {
    copy_stage_fields(e, this, source, TYPE_RADIATION_STAGE)
}

fn copy_stage_fields(e: &mut Engine, this: u32, source: u32, kind: u32) {
    let other = cast_form(e, source, kind);
    if other == 0 {
        return;
    }
    typed_call!(
        crate::forms::FAMILY,
        0x0048_51b0,
        crate::forms::tesform::copy_all_components(e, crate::word_as(this), crate::word_as(other))
    );
    let from = typed_call!(
        crate::scripts::FAMILY,
        0x0050_0940,
        crate::scripts::run::plus_18(e, crate::word_as(other))
    );
    let to = typed_call!(
        crate::scripts::FAMILY,
        0x0050_0940,
        crate::scripts::run::plus_18(e, crate::word_as(this))
    );
    typed_call!(
        crate::crt::FAMILY,
        0x0040_1460,
        crate::crt::mem::memcpy_wrapper(e, crate::word_as(to), crate::word_as(from), 8u32)
    );
}

// Typed from 00591d90
pub fn compare_radiation_stage(e: &mut Engine, this: u32, form: u32) -> bool {
    compare_stage_fields(e, this, form, TYPE_RADIATION_STAGE)
}

fn compare_stage_fields(e: &mut Engine, this: u32, form: u32, kind: u32) -> bool {
    let other = cast_form(e, form, kind);
    if other == 0 {
        return true;
    }
    if (typed_call!(
        crate::forms::FAMILY,
        0x0048_5270,
        crate::forms::tesform::compare_all_components(
            e,
            crate::word_as(this),
            crate::word_as(other)
        )
    ) != 0)
    {
        return true;
    }
    let theirs = typed_call!(
        crate::scripts::FAMILY,
        0x0050_0940,
        crate::scripts::run::plus_18(e, crate::word_as(other))
    );
    let mine = typed_call!(
        crate::scripts::FAMILY,
        0x0050_0940,
        crate::scripts::run::plus_18(e, crate::word_as(this))
    );
    engine_core::abi::RetVal::into_ret(typed_call!(
        crate::crt::FAMILY,
        0x00ec_4835,
        crate::crt::mem::memcmp(e, crate::word_as(mine), crate::word_as(theirs), 8u32)
    ))
    .u32()
        != 0
}

// Typed from 00591e10
pub fn save_radiation_stage(e: &mut Engine, this: u32) {
    let data = at(this, 0x18);
    typed_call!(
        crate::forms::FAMILY,
        0x0048_55a0,
        crate::forms::tesform::start_form(e, crate::word_as(this))
    );
    let saved = typed_call!(
        crate::pathing::FAMILY,
        0x0044_1110,
        crate::pathing::location::world_space(e, crate::word_as(this))
    );
    let value = if typed_call!(
        crate::pathing::FAMILY,
        0x0044_1110,
        crate::pathing::location::world_space(e, crate::word_as(this))
    ) != 0
    {
        let form = typed_call!(
            crate::pathing::FAMILY,
            0x0044_1110,
            crate::pathing::location::world_space(e, crate::word_as(this))
        );
        typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, form))
    } else {
        0
    };
    typed_call!(
        crate::forms::FAMILY,
        0x0050_f9a0,
        crate::forms::object::set_previous(e, crate::word_as(this), crate::word_as(value))
    );
    if (typed_call!(
        crate::forms::FAMILY,
        0x0040_1500,
        crate::forms::fields::read_byte_order_flag(e)
    ) != 0)
    {
        typed_call!(
            crate::forms::FAMILY,
            0x0046_2230,
            crate::forms::lifecycle::tesdatahandler_invoke_swap_word(e, crate::word_as(data))
        );
    }
    typed_call!(
        crate::forms::FAMILY,
        0x0048_5e20,
        crate::forms::tesform::save_data_chunk(e, crate::word_as(this), crate::word_as(data), 8u32)
    );
    if (typed_call!(
        crate::forms::FAMILY,
        0x0040_1500,
        crate::forms::fields::read_byte_order_flag(e)
    ) != 0)
    {
        typed_call!(
            crate::forms::FAMILY,
            0x0046_2230,
            crate::forms::lifecycle::tesdatahandler_invoke_swap_word(e, crate::word_as(data))
        );
    }
    typed_call!(
        crate::forms::FAMILY,
        0x0050_f9a0,
        crate::forms::object::set_previous(e, crate::word_as(this), crate::word_as(saved))
    );
    typed_call!(
        crate::forms::FAMILY,
        0x0048_5680,
        crate::forms::tesform::close_form(e, crate::word_as(this))
    );
}
/// This unit's functions, by exe address.
#[rustfmt::skip]

const HUNGER_COUNT:u32=0x011c_3198;
const SLEEP_COUNT: u32 = 0x011c_31b0;

fn threshold_entry(e: &Engine, count_addr: u32, index: u32) -> u32 {
    if index >= e.global::<u32>(count_addr) {
        return 0;
    }
    let table = e.global::<u32>(count_addr + 4);
    e.mem.u32(table.wrapping_add(index.wrapping_mul(4)))
}

fn reached_stage(
    e: &mut Engine,
    count_addr: u32,
    bits: u32,
    entry_at: fn(&mut Engine, u32) -> u32,
) -> u32 {
    let value = engine_core::x87::x87_load32(bits);
    let mut index = 0;
    while index < e.global::<u32>(count_addr) {
        let record = entry_at(e, index);
        if record != 0 {
            let threshold = typed_call!(
                crate::ai::FAMILY,
                0x0096_11e0,
                crate::ai::actor_frame::word_at_18(e, engine_core::Ptr::new(record))
            );
            if value >= f64::from(threshold) {
                return record;
            }
        }
        index += 1;
    }
    0
}

const DEHYDRATION_COUNT: u32 = 0x011c_3180;
const DEHYDRATION_TABLE: u32 = 0x011c_3184;

// Typed from 00401510
pub fn load_dehydration_stage(
    e: &mut Engine,
    form: engine_core::Ptr,
    file: engine_core::Ptr,
) -> bool {
    read_threshold_record(e, form.addr(), file.addr(), 0x76)
}

// Typed from 004017a0
pub fn remove_dehydration_stage(e: &mut Engine, form: engine_core::Ptr) {
    remove_threshold(e, form.addr(), DEHYDRATION_COUNT, DEHYDRATION_TABLE);
}

// Typed from 004018b0
pub fn dehydration_for_value(e: &mut Engine, limit: f32) -> engine_core::Ptr {
    let stage = reached_stage(e, DEHYDRATION_COUNT, limit.to_bits(), |e, index| {
        typed_call!(
            crate::forms::FAMILY,
            0x0040_1930,
            super::components::get_sorted_form_count(e, index)
        )
        .addr()
    });
    engine_core::Ptr::new(stage)
}

// Typed from 00401e20
pub fn insert_hunger_stage(e: &mut Engine, arg: u32) {
    insert_threshold(e, arg, HUNGER_COUNT, HUNGER_COUNT + 4);
}

// Typed from 00401f20
pub fn remove_hunger_stage(e: &mut Engine, arg: u32) {
    remove_threshold(e, arg, HUNGER_COUNT, HUNGER_COUNT + 4);
}

// Typed from 004020b0
pub fn hunger_at(e: &mut Engine, arg: u32) -> u32 {
    threshold_entry(e, HUNGER_COUNT, arg)
}

// Typed from 00402030
pub fn hunger_for_value(e: &mut Engine, arg: u32) -> u32 {
    reached_stage(e, HUNGER_COUNT, arg, |e, index| {
        typed_call!(super::FAMILY, 0x0040_20b0, hunger_at(e, index))
    })
}

// Typed from 00402550
pub fn insert_sleep_stage(e: &mut Engine, arg: u32) {
    insert_threshold(e, arg, SLEEP_COUNT, SLEEP_COUNT + 4);
}

// Typed from 00402650
pub fn remove_sleep_stage(e: &mut Engine, arg: u32) {
    remove_threshold(e, arg, SLEEP_COUNT, SLEEP_COUNT + 4);
}

// Typed from 004027e0
pub fn sleep_at(e: &mut Engine, arg: u32) -> u32 {
    threshold_entry(e, SLEEP_COUNT, arg)
}

// Typed from 00402760
pub fn sleep_for_value(e: &mut Engine, arg: u32) -> u32 {
    reached_stage(e, SLEEP_COUNT, arg, |e, index| {
        typed_call!(super::FAMILY, 0x0040_27e0, sleep_at(e, index))
    })
}

// Typed from 00402990
/// Keep the form list synchronized when the item's listed flag changes.
pub fn set_item_listed(e: &mut Engine, item: u32, on: u8) {
    typed_call!(
        super::FAMILY,
        0x0048_4730,
        super::tesform::set_listed_flag(e, item, on)
    );
}

// Typed from 004029d0
/// Only the low byte of a mask can intersect the alchemy flags.
pub fn alchemy_flag(e: &mut Engine, item: u32, mask: u32) -> u32 {
    u32::from(e.mem.u8(item + 0xbc) & low_byte(mask) != 0)
}

// Typed from 00402a20
/// Change the requested bits without disturbing the other item flags.
pub fn edit_alchemy_flags(e: &mut Engine, item: u32, mask: u32, enabled: u8) {
    let flags = e.mem.u8(item + 0xbc);
    let bits = low_byte(mask);
    let updated = if enabled == 0 {
        flags & !bits
    } else {
        flags | bits
    };
    e.mem.set_u8(item + 0xbc, updated);
}

// Typed from 004029b0
/// The cost is calculated from effects when the override bit is clear.
pub fn uses_effect_cost(e: &mut Engine, item: u32) -> u32 {
    let flag = typed_call!(super::FAMILY, 0x0040_29d0, alchemy_flag(e, item, 1u32));
    u32::from(low_byte(flag) == 0)
}

// Typed from 004029f0
/// Store the inverse of the automatic-cost switch. The forwarding slot reads
/// the empty return as a zero word.
pub fn set_effect_cost(e: &mut Engine, item: u32, on: u8) -> u32 {
    typed_call!(
        super::FAMILY,
        0x0040_2a20,
        edit_alchemy_flags(e, item, 1u32, u8::from(on == 0))
    );
    0
}

// Typed from 00402ae0
/// The embedded effects list receives the virtual call at offset zero.
pub fn effect_list_flag_four(e: &mut Engine, list: u32) -> u32 {
    let item = list.wrapping_sub(0x3c);
    typed_call!(super::FAMILY, 0x0040_29d0, alchemy_flag(e, item, 4u32))
}

// Typed from 00402a90
/// Consult the effects only when the item carries the second flag.
pub fn non_poison_list(e: &mut Engine, list: u32) -> bool {
    let item = list.wrapping_sub(0x3c);
    let flag = typed_call!(super::FAMILY, 0x0040_29d0, alchemy_flag(e, item, 2u32));
    low_byte(flag) != 0
        && !typed_call!(
            crate::magic::FAMILY,
            0x0040_5da0,
            crate::magic::effect_item_list::can_be_poison(e, engine_core::Ptr::new(list))
        )
}

// Typed from 00401bf0
pub fn copy_hunger_stage(e: &mut Engine, this: u32, source: u32) {
    copy_stage_fields(e, this, source, 0x0118_307c)
}

// Typed from 004022b0
pub fn copy_sleep_stage(e: &mut Engine, this: u32, source: u32) {
    copy_stage_fields(e, this, source, 0x0118_30a0)
}

// Typed from 00401c50
pub fn compare_hunger_stage(e: &mut Engine, this: u32, form: u32) -> bool {
    compare_stage_fields(e, this, form, 0x0118_307c)
}

// Typed from 00402310
pub fn compare_sleep_stage(e: &mut Engine, this: u32, form: u32) -> bool {
    compare_stage_fields(e, this, form, 0x0118_30a0)
}

// Typed from 00401b40
pub fn clear_hunger_stage(e: &mut Engine, stage: u32) {
    typed_call!(super::FAMILY, 0x0040_1f20, remove_hunger_stage(e, stage));
}

// Typed from 00402200
pub fn clear_sleep_stage(e: &mut Engine, stage: u32) {
    typed_call!(super::FAMILY, 0x0040_2650, remove_sleep_stage(e, stage));
}

fn resolve_stage_spell(e: &mut Engine, this: u32, id: u32) {
    let form = typed_call!(
        crate::forms::FAMILY,
        0x0048_39c0,
        crate::forms::tesform::form_by_id(e, crate::word_as(id))
    );
    let spell = typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(
            e,
            crate::word_as(form),
            0u32,
            crate::word_as(TYPE_TES_FORM),
            crate::word_as(TYPE_SPELL_ITEM),
            0u32
        )
    );
    typed_call!(
        crate::forms::FAMILY,
        0x0050_f9a0,
        crate::forms::object::set_previous(e, crate::word_as(this), crate::word_as(spell))
    );
}

fn prepare_survival_stage(e: &mut Engine, stage: u32) -> bool {
    if typed_call!(
        crate::dispatch::FAMILY,
        0x0040_13e0,
        crate::dispatch::form_words::flag_8(e, crate::word_as(stage))
    ) {
        return false;
    }
    e.with_stack(4, |e, slot| {
        let id = typed_call!(
            crate::pathing::FAMILY,
            0x0044_1110,
            crate::pathing::location::world_space(e, crate::word_as(stage))
        );
        e.mem.set_u32(slot.addr(), id);
        if id != 0 {
            let file = typed_call!(
                super::FAMILY,
                0x0048_4e60,
                super::tesform::get_file(e, stage, -1i32)
            );
            typed_call!(
                super::FAMILY,
                0x0048_5d50,
                super::tesform::add_compile_index(e, slot.addr(), file)
            );
            let qualified = e.mem.u32(slot.addr());
            resolve_stage_spell(e, stage, qualified);
        }
    });
    typed_call!(
        super::FAMILY,
        0x0048_4ab0,
        super::tesform::set_flag_8(e, stage, true)
    );
    true
}

// Typed from 00401b60
pub fn init_hunger_stage(e: &mut Engine, stage: u32) {
    if prepare_survival_stage(e, stage) {
        typed_call!(super::FAMILY, 0x0040_1e20, insert_hunger_stage(e, stage));
    }
}

// Typed from 00401cd0
pub fn load_hunger_stage(e: &mut Engine, stage: u32, file: u32) -> bool {
    read_threshold_record(e, stage, file, 0x77)
}

// Typed from 00402220
pub fn init_sleep_stage(e: &mut Engine, stage: u32) {
    if prepare_survival_stage(e, stage) {
        typed_call!(super::FAMILY, 0x0040_2550, insert_sleep_stage(e, stage));
    }
}

// Typed from 00402390
pub fn load_sleep_stage(e: &mut Engine, stage: u32, file: u32) -> bool {
    read_threshold_record(e, stage, file, 0x78)
}

fn clear_threshold_pair(e: &mut Engine, pair: u32) {
    typed_call!(
        crate::main_unit::FAMILY,
        0x0084_3170,
        crate::main_unit::lifecycle::bgsreconstructformsinallfilesmap_clear_field_4(
            e,
            engine_core::Ptr::new(pair)
        )
    );
}

// Typed from 004019f0
/// Initialize the two words shared by stage components and return the storage.
pub fn init_threshold_pair(e: &mut Engine, pair: u32) -> u32 {
    clear_threshold_pair(e, pair);
    pair
}

// Typed from 00401b20
/// Resolve the data component before clearing its threshold and spell.
pub fn reset_threshold(e: &mut Engine, stage: u32) {
    let pair = typed_call!(
        crate::scripts::FAMILY,
        0x0050_0940,
        crate::scripts::run::plus_18(e, engine_core::Ptr::new(stage))
    );
    clear_threshold_pair(e, pair);
}

fn release_stage_storage(e: &mut Engine, stage: u32, flags: u32) -> u32 {
    if flags & 1 != 0 {
        typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, engine_core::Ptr::new(stage))
        );
    }
    stage
}

// Typed from 00401a10
pub fn new_hunger_stage(e: &mut Engine, stage: u32) -> u32 {
    construct_threshold(e, stage, 0x0101_15b4, 0x77)
}

// Typed from 00401ac0
pub fn destroy_hunger_stage(e: &mut Engine, stage: u32) {
    e.mem.set_u32(stage, 0x0101_15b4);
    typed_call!(super::FAMILY, 0x0040_1b40, clear_hunger_stage(e, stage));
    typed_call!(
        super::FAMILY,
        0x0048_3630,
        super::tesform::destructor(e, stage)
    );
}

// Typed from 00401a90
pub fn delete_hunger_stage(e: &mut Engine, stage: u32, flags: u32) -> u32 {
    typed_call!(super::FAMILY, 0x0040_1ac0, destroy_hunger_stage(e, stage));
    release_stage_storage(e, stage, flags)
}

// Typed from 004020f0
pub fn new_sleep_stage(e: &mut Engine, stage: u32) -> u32 {
    construct_threshold(e, stage, 0x0101_16fc, 0x78)
}

// Typed from 004021a0
pub fn destroy_sleep_stage(e: &mut Engine, stage: u32) {
    e.mem.set_u32(stage, 0x0101_16fc);
    typed_call!(super::FAMILY, 0x0040_2200, clear_sleep_stage(e, stage));
    typed_call!(
        super::FAMILY,
        0x0048_3630,
        super::tesform::destructor(e, stage)
    );
}

// Typed from 00402170
pub fn delete_sleep_stage(e: &mut Engine, stage: u32, flags: u32) -> u32 {
    typed_call!(super::FAMILY, 0x0040_21a0, destroy_sleep_stage(e, stage));
    release_stage_storage(e, stage, flags)
}

// Typed from 00402820
/// Build the base and embedded form components before installing the alchemy
/// vtables. The final icon is initialized after the vtable writes.
pub fn construct_alchemy(e: &mut Engine, base: u32) -> u32 {
    typed_call!(
        crate::magic::FAMILY,
        0x0040_2b40,
        crate::magic::alchemy_item::new(e, base)
    );
    typed_call!(
        super::FAMILY,
        0x0048_a3d0,
        super::component_parts::texture_swap_construct(e, base + 0x4c)
    );
    typed_call!(
        crate::magic::FAMILY,
        0x0040_2c20,
        crate::magic::lifecycle::tes_icon_construct(e, engine_core::Ptr::new(base + 0x6c))
    );
    typed_call!(
        super::FAMILY,
        0x0047_a130,
        super::lifecycle::bgs_message_icon_construct(e, engine_core::Ptr::new(base + 0x78))
    );
    typed_call!(
        super::FAMILY,
        0x0048_cc50,
        super::component_parts::scriptable_form_construct(e, base + 0x88)
    );
    typed_call!(
        super::FAMILY,
        0x0048_eac0,
        super::component_parts::weight_form_construct(e, base + 0x94)
    );
    typed_call!(
        super::FAMILY,
        0x0047_9320,
        super::lifecycle::bgs_equip_type_construct(e, engine_core::Ptr::new(base + 0x9c))
    );
    typed_call!(
        super::FAMILY,
        0x0047_5350,
        super::lifecycle::bgs_destructible_object_form_construct(
            e,
            engine_core::Ptr::new(base + 0xa4)
        )
    );
    typed_call!(
        super::FAMILY,
        0x0047_b4f0,
        super::lifecycle::bgs_pickup_putdown_sounds_construct(
            e,
            engine_core::Ptr::new(base + 0xac)
        )
    );
    for (offset, table) in [
        (0, 0x0101_1964),
        (0x30, 0x0101_191c),
        (0x3c, 0x0101_1900),
        (0x4c, 0x0101_18dc),
        (0x6c, 0x0101_18bc),
        (0x78, 0x0101_18a8),
        (0x88, 0x0101_1894),
        (0x94, 0x0101_1880),
        (0x9c, 0x0101_186c),
        (0xa4, 0x0101_1858),
        (0xac, 0x0101_1844),
    ] {
        e.mem.set_u32(base + offset, table);
    }
    typed_call!(
        crate::magic::FAMILY,
        0x0040_2c20,
        crate::magic::lifecycle::tes_icon_construct(e, engine_core::Ptr::new(base + 0xcc))
    );
    e.call(0x004f_15a0, &args![base, 0x2fu32]);
    typed_call!(
        crate::magic::FAMILY,
        0x0040_2ea0,
        crate::magic::lifecycle::update(e, engine_core::Ptr::new(base))
    );
    base
}
pub fn funcs() -> Vec<(u32, engine_core::AbiFn)> {
    vec![
        entry!(0x0040_1510,load_dehydration_stage(engine_core::Ptr,engine_core::Ptr)->bool),
        entry!(0x0040_17a0, remove_dehydration_stage(engine_core::Ptr)),
        entry!(0x0040_18b0,dehydration_for_value(f32)->engine_core::Ptr),
        entry!(0x0040_2820,construct_alchemy(u32)->u32),
        entry!(0x0040_19f0,init_threshold_pair(u32)->u32),
        entry!(0x0040_1b20, reset_threshold(u32)),
        entry!(0x0040_1a10,new_hunger_stage(u32)->u32),
        entry!(0x0040_1ac0, destroy_hunger_stage(u32)),
        entry!(0x0040_1a90,delete_hunger_stage(u32,u32)->u32),
        entry!(0x0040_20f0,new_sleep_stage(u32)->u32),
        entry!(0x0040_21a0, destroy_sleep_stage(u32)),
        entry!(0x0040_2170,delete_sleep_stage(u32,u32)->u32),
        entry!(0x0040_1b60, init_hunger_stage(u32)),
        entry!(0x0040_1cd0,load_hunger_stage(u32,u32)->bool),
        entry!(0x0040_2220, init_sleep_stage(u32)),
        entry!(0x0040_2390,load_sleep_stage(u32,u32)->bool),
        entry!(0x0040_1bf0, copy_hunger_stage(u32, u32)),
        entry!(0x0040_22b0, copy_sleep_stage(u32, u32)),
        entry!(0x0040_1c50,compare_hunger_stage(u32,u32)->bool),
        entry!(0x0040_2310,compare_sleep_stage(u32,u32)->bool),
        entry!(0x0040_1b40, clear_hunger_stage(u32)),
        entry!(0x0040_2200, clear_sleep_stage(u32)),
        entry!(0x0040_2990, set_item_listed(u32, u8)),
        entry!(0x0040_29d0,alchemy_flag(u32,u32)->u32),
        entry!(0x0040_2a20, edit_alchemy_flags(u32, u32, u8)),
        entry!(0x0040_29b0,uses_effect_cost(u32)->u32),
        entry!(0x0040_29f0,set_effect_cost(u32,u8)->u32),
        entry!(0x0040_2ae0,effect_list_flag_four(u32)->u32),
        entry!(0x0040_2a90,non_poison_list(u32)->bool),
        entry!(0x0040_1e20, insert_hunger_stage(u32)),
        entry!(0x0040_1f20, remove_hunger_stage(u32)),
        entry!(0x0040_20b0,hunger_at(u32)->u32),
        entry!(0x0040_2030,hunger_for_value(u32)->u32),
        entry!(0x0040_2550, insert_sleep_stage(u32)),
        entry!(0x0040_2650, remove_sleep_stage(u32)),
        entry!(0x0040_27e0,sleep_at(u32)->u32),
        entry!(0x0040_2760,sleep_for_value(u32)->u32),
        entry!(0x0051_b5f0, copy_from(u32, u32)),
        entry!(0x0051_b650, differs_from(u32, u32) -> bool),
        entry!(0x0051_b6d0, thunk_to_deleting_destructor_1(u32, u32) -> u32),
        entry!(0x0051_b6e0, construct_tree(u32) -> u32),
        entry!(0x0051_b990, forward_to_tree_base(u32)),
        entry!(0x0051_b930, construct_member_30(u32) -> u32),
        entry!(0x0051_b970, construct_member_48(u32) -> u32),
        entry!(0x0051_b860, float_70(u32) -> f32),
        entry!(0x0051_b9b0, construct_texture_1024(u32) -> u32),
        entry!(0x0051_b840, set_float_6c(u32, f32)),
        entry!(0x0051_b8c0, set_float_84(u32, f32)),
        entry!(0x0051_b8e0, float_88(u32) -> f32),
        entry!(0x0051_b950, destroy_member_30(u32)),
        entry!(0x0051_b9d0, destruct_tree(u32)),
        entry!(0x0051_b900, deleting_destruct_tree(u32, u32) -> u32),
        entry!(0x0051_bb80, init_item(u32)),
        entry!(0x0051_ba90, seed_index(u32, u32) -> u8),
        entry!(0x0051_baf0, seed_at(u32, u8) -> u32),
        entry!(0x0051_b830, answer_400(u32) -> u32),
        entry!(0x0051_b880, count_as_float(u32) -> f64),
        entry!(0x0051_b8a0, set_count_from_float(u32, f32)),
        entry!(0x0051_d760, thunk_to_tree_deleting_destructor(u32, u32) -> u32),
        entry!(0x0051_d770, construct_weapon(u32) -> u32),
        entry!(0x0051_ddf0, init_weapon_defaults(u32)),
        entry!(0x0051_dad0, deleting_destruct_weapon(u32, u32) -> u32),
        entry!(0x0051_e2a0, weapon_byte_plus_b1(u32, u8) -> i32),
        entry!(0x0051_e300, clear_weapon_components(u32)),
        entry!(0x0051_db00, destruct_weapon(u32)),
        entry!(0x0051_dab0, weapon_name(u32) -> u32),
        entry!(0x0052_5c00, thunk_to_weapon_deleting_destructor(u32, u32) -> u32),
        entry!(0x0052_5c10, thunk_to_3080(u32, u32)),
        entry!(0x0052_5c20, thunk_to_3020(u32, u32) -> u16),
        entry!(0x0052_5c30, thunk_to_30b0(u32, u32, u32)),
        entry!(0x0052_8cb0, store_counted(u32, u32) -> u32),
        entry!(0x0052_8e10, deleting_destruct_map(u32, u32) -> u32),
        entry!(0x0052_9000, clear_hazard_slots(u32)),
        entry!(0x0052_a980, format_temp(u32, u32) -> u32),
        entry!(0x0052_a9b0, append_item(u32, u32)),
        entry!(0x0052_aa80, word_differs(u32, u32) -> bool),
        entry!(0x0052_aaa0, construct_climate(u32) -> u32),
        entry!(0x0052_ab50, deleting_destruct_climate(u32, u32) -> u32),
        entry!(0x0052_ab80, destruct_climate(u32)),
        entry!(0x0052_ac20, init_climate(u32)),
        entry!(0x0052_ac50, set_climate_flag_bits(u32, u32)),
        entry!(0x0052_b780, set_image_space_defaults(u32)),
        entry!(0x0052_b6a0, copy_image_space(u32, u32)),
        entry!(0x0052_b700, image_space_differs(u32, u32) -> bool),
        entry!(
            0x0053_2220,
            blend_modifiers(u32, u32, u32, u32, u32, u32, u32)
        ),
        entry!(0x0053_2e40, add_four(u32, u32, u32) -> u32),
        entry!(0x0053_2ec0, subtract_four(u32, u32, u32) -> u32),
        entry!(0x0053_2f60, multiply_four(u32, u32, u32) -> u32),
        entry!(0x0053_2f40, scale_four(u32, u32, u32) -> u32),
        entry!(0x0053_2fd0, scale_four_into(u32, u32, u32) -> u32),
        entry!(0x0053_2ff0, modifier_default() -> u32),
        entry!(0x0053_30a0, reset_modifier(u32)),
        entry!(0x0053_3000, read_member_outputs(u32, u32, u32, u32) -> u32),
        entry!(0x0053_3060, member_outputs(u32, u32, u32, u32) -> u32),
        entry!(0x0054_0b70, release_buffer(u32, u32)),
        entry!(0x0054_0c20, release_slot(u32, u32, u32)),
        entry!(0x0054_1570, byte_1c(u32) -> u32),
        entry!(0x0054_1590, byte_1f(u32) -> u8),
        entry!(0x0055_a290, forward_to_member_destructor(u32)),
        entry!(0x0055_a240, deleting_destructor(u32, u32) -> u32),
        entry!(0x0055_a270, construct_member(u32) -> u32),
        entry!(0x0055_a2b0, destruct_member_8(u32)),
        entry!(0x0055_a2d0, close_handle_4(u32)),
        entry!(0x0055_6850, cell_skip_flag(u32) -> bool),
        entry!(0x0055_5be0, clear_seen_data(u32)),
        entry!(0x0055_5f60, update_cell_seen_data(u32, u32)),
        entry!(0x0056_4e00, related_flagged(u32) -> bool),
        entry!(0x0056_4e40, flag_8000(u32) -> bool),
        entry!(0x0056_4e60, flag_8000_or_related(u32) -> bool),
        entry!(0x0056_4eb0, set_flag_8000(u32, u8)),
        entry!(0x0056_4f00, extra_flag_2(u32) -> bool),
        entry!(0x0056_4f40, set_extra_flag_2(u32, u8)),
        entry!(0x0056_5090, extra_flag_8(u32) -> bool),
        entry!(0x0056_51e0, form_flag_80000(u32) -> bool),
        entry!(0x0056_50d0, set_extra_flag_8(u32, u8)),
        entry!(0x0057_cb20, release_havok_array(u32, u32)),
        entry!(0x0057_cc10, free_block(u32, u32, u32)),
        entry!(0x0057_cc40, remove_tail(u32, u32) -> u32),
        entry!(0x0057_ce60, size_word() -> u32),
        entry!(0x0057_ce70, set_float_pair(u32, u32)),
        entry!(0x0057_ce90, release_user(u32)),
        entry!(0x0057_cd10, make_user(u32) -> u32),
        entry!(0x0057_d090, word_source() -> u32),
        entry!(
            0x0057_d4f0,
            place_cell(u32, u32, u32, u32, u32, u32, u32, u32, f32, f32, f32)
        ),
        entry!(0x0057_dd70, sqrt_estimate(f32) -> f32),
        entry!(0x0057_dd90, sqrt_rounded(f32) -> f32),
        entry!(0x0057_ddb0, point_key(u32) -> u32),
        entry!(
            0x0057_de00,
            scatter_points_entry(
                u32, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32, f32, f32, u16, u32,
                f32, u8, u8
            )
        ),
        entry!(0x0057_e960, table_value(f32) -> f32),
        entry!(0x0057_e9c0, water_shader_defaults(u32)),
        entry!(0x0059_0d00, message_flag_0(u32) -> bool),
        entry!(0x0059_1200, construct_music_type(u32) -> u32),
        entry!(0x0059_1b70, construct_radiation_stage(u32) -> u32),
        entry!(0x0059_12d0, construct_music_component(u32) -> u32),
        entry!(0x0059_1140, deleting_destruct_music_component(u32, u32) -> u32),
        entry!(0x0059_12a0, deleting_destruct_music_type(u32, u32) -> u32),
        entry!(0x0059_1bf0, deleting_destruct_radiation_stage(u32, u32) -> u32),
        entry!(0x0059_0ed0, message_flag_1(u32) -> bool),
        entry!(0x0059_10d0, clear_message_items(u32)),
        entry!(0x0059_1170, destruct_message_items(u32)),
        entry!(0x0059_11d0, add_message_item(u32, u32)),
        entry!(0x0059_1300, destruct_music_component(u32)),
        entry!(0x0059_1320, destruct_music_type(u32)),
        entry!(0x0059_13b0, clear_music_files(u32)),
        entry!(0x0059_1410, music_init_item(u32)),
        entry!(0x0059_1550, music_load(u32, u32) -> bool),
        entry!(0x0059_17b0, music_scan_folder(u32)),
        entry!(0x0059_1a40, music_file_to_play(u32) -> u32),
        entry!(0x0059_1c20, destruct_radiation_stage(u32)),
        entry!(0x0059_1c80, remove_radiation_stage_from_list(u32)),
        entry!(0x0059_1ca0, radiation_stage_init_item(u32)),
        entry!(0x0059_1ec0, radiation_stage_load(u32, u32) -> bool),
        entry!(0x0059_2010, insert_radiation_stage(u32)),
        entry!(0x0059_2110, remove_radiation_stage(u32)),
        entry!(0x0059_0d20, copy_message(u32, u32)),
        entry!(0x0059_0e80, set_message_flag_0(u32, u8)),
        entry!(0x0059_0ef0, set_message_flag_1(u32, u8)),
        entry!(0x0059_0f40, compare_messages(u32, u32) -> bool),
        entry!(0x0059_16b0, save_music_type(u32)),
        entry!(0x0059_16f0, copy_music_type(u32, u32)),
        entry!(0x0059_1740, compare_music_type(u32, u32) -> bool),
        entry!(0x0059_1a00, construct_file_entry(u32, u32) -> u32),
        entry!(0x0059_1a20, file_entry_rejected(u32) -> bool),
        entry!(0x0059_1d30, copy_radiation_stage(u32, u32)),
        entry!(0x0059_1d90, compare_radiation_stage(u32, u32) -> bool),
        entry!(0x0059_1e10, save_radiation_stage(u32)),
    ]
}
