//! The projectile classes (the Xbox PDB unit `fallout/magic`, translated in
//! `crates/engine-fallout-magic/src/units/fallout_magic/run_0080f660.rs`,
//! `run_008117d0.rs`, `run_00819250.rs`, `run_0081db60.rs` and `run_0081f000.rs`), native:
//! the `MagicProjectile` base constructor and the `MagicBallProjectile`,
//! `MagicBoltProjectile` and `MagicFogProjectile` constructors and deleting destructors, the
//! impulse and collision helpers, a point copy and three small accessors.
//!
//! **Threads.** Projectiles are made and updated on the main thread: [`super::MAGIC`] is
//! `Threads::Both`. **Floats.** Values the executable loads with `FLD` are read with
//! `x87_load32`/`x87_quiet_bits` (quieting a signalling NaN), memory operands with `x87_m32`, and
//! each x87 result is stored where the exe stores one (`x87_store32`).

use engine_core::prelude::*;
use engine_core::typed::leaf;

/// Three words at `011f426c` (a point).
const GLOBAL_POINT: u32 = 0x011f_426c;

// Typed from 0080f790
/// No Xbox PDB name (a fastcall with one unread stack word): the `float` at +8 of the record
/// `00430830` gives for `this`, loaded into `ST0` (a signalling NaN comes back quiet).
pub fn record_float_at_8(e: &mut Engine, this: Ptr, _unused_1: u32) -> f32 {
    let record = engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0043_0830,
        crate::extra_data::objects::angles_of(e, crate::word_as(this))
    );
    x87_quiet(e.mem.f32(record + 8))
}

// Typed from 0080f7b0
/// No Xbox PDB name: stores the byte argument at `this + 0x87` (`RET 4`).
pub fn store_byte_at_87(e: &mut Engine, this: Ptr, value: u8) {
    e.mem.set_u8(this.addr() + 0x87, value);
}

// Typed from 0080f7d0
/// No Xbox PDB name: a thiscall with two unread stack words (`RET 8`); returns `true`
/// (`MOV AL,1`).
pub fn answers_true(_e: &mut Engine, _this: Ptr, _unused_1: u32, _unused_2: u32) -> bool {
    true
}

// Typed from 0080f760
/// Unnamed (`thiscall`, `RET 4`; `this` is not read): copies the three words at `011f426c` to
/// `out` and returns `out`.
pub fn copy_global_point(e: &mut Engine, _this: Ptr, out: u32) -> u32 {
    for i in 0..3 {
        let word = e.global::<u32>(GLOBAL_POINT + 4 * i);
        e.mem.set_u32(out + 4 * i, word);
    }
    out
}

// The `MagicProjectile` base constructor `0081dbb0` (`thiscall`, no stack words) is a family
// member, so callers reach it with `typed_call!`.

// Typed from 0080f6e0
/// The `MagicBallProjectile` constructor (`thiscall`, plain `RET`): the `MagicProjectile`
/// constructor `0081dbb0`, the two vtables (`0107a554` at +0, `0107a548` at +0x18), the sound
/// handle at +0xB4 (`0041a250`) and the word at +0xC0 cleared. Returns `this`.
pub fn magic_ball_projectile_construct(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    typed_call!(
        super::FAMILY,
        0x0081_dbb0,
        magic_projectile_construct(e, this)
    );
    e.mem.set_u32(base, 0x0107_a554);
    e.mem.set_u32(base + 0x18, 0x0107_a548);
    engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0041_a250,
        crate::extra_data::access::sound_handle_init(e, crate::word_as(base + 0xb4))
    );
    e.mem.set_u32(base + 0xc0, 0);
    this
}

// Typed from 0080f7e0
/// A scalar deleting destructor (`thiscall`, `RET 4`): the destructor body `0080fb30`, then
/// `00401030` when bit 0 of `flags` is set. Returns `this`.
pub fn magic_ball_projectile_delete(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0080_fb30,
        crate::magic::magic_ball_projectile::fn_0080fb30(e, crate::word_as(this))
    );
    if flags & 1 != 0 {
        engine_core::typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, crate::word_as(this))
        );
    }
    this
}

/// The float `fSpeed` starts at (`01017a3c`).
const INITIAL_SPEED: u32 = 0x0101_7a3c;
/// The five reference-counted pointers the constructor builds, in its order, and the four it
/// assigns null again.
const POINTER_MEMBERS: [u32; 5] = [0xa8, 0xb4, 0xb8, 0xbc, 0xc0];
const POINTER_ASSIGNED: [u32; 4] = [0xa8, 0xb4, 0xb8, 0xbc];

// Typed from 008117d0
/// The `MagicBoltProjectile` constructor (`thiscall`, plain `RET`): the `MagicProjectile`
/// constructor `0081dbb0`, the two vtables (`0107a8f4` at +0, `0107a8e8` at +0x18), null
/// pointers at +0xA8, +0xB4, +0xB8, +0xBC and +0xC0 (`00633c90`), the sound handle at +0xC8
/// (`0041a250`), `eState` 0 (`008133d0`), `fSpeed` (+0x88) from the float at `01017a3c`
/// (`FLD`/`FSTP`), +0xB0 and +0xC4 cleared, the pointers at +0xA8, +0xB4, +0xB8 and +0xBC
/// assigned null again (`0066b0d0`) and `fCollideTime` (+0xD4) 0.0. Returns `this`.
pub fn magic_bolt_projectile_construct(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    typed_call!(
        super::FAMILY,
        0x0081_dbb0,
        magic_projectile_construct(e, this)
    );
    e.mem.set_u32(base, 0x0107_a8f4);
    e.mem.set_u32(base + 0x18, 0x0107_a8e8);
    for offset in POINTER_MEMBERS {
        engine_core::typed_call!(
            crate::animation::FAMILY,
            0x0063_3c90,
            crate::animation::queued::pointer_init(
                e,
                crate::word_as(base + offset),
                engine_core::Ptr::new(0)
            )
        );
    }
    engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0041_a250,
        crate::extra_data::access::sound_handle_init(e, crate::word_as(base + 0xc8))
    );
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0081_33d0,
        crate::magic::magic_bolt_projectile::fn_008133d0(e, crate::word_as(this), 0u32)
    );
    let speed = x87_quiet_bits(e.global::<u32>(INITIAL_SPEED));
    e.mem.set_u32(base + 0x88, speed);
    e.mem.set_u32(base + 0xb0, 0);
    e.mem.set_u32(base + 0xc4, 0);
    for offset in POINTER_ASSIGNED {
        engine_core::typed_call!(
            crate::scene::FAMILY,
            0x0066_b0d0,
            crate::scene::helpers::pointer_assign(
                e,
                crate::word_as(base + offset),
                engine_core::Ptr::new(0)
            )
        );
    }
    e.mem.set_f32(base + 0xd4, 0.0);
    this
}

// Typed from 00811930
/// Unnamed (`thiscall`): true (`EAX` = 1) when bit 0x20 of the form flags (`00440d80`) is
/// clear, false (0) when it is set (`NEG`/`SBB`/`ADD`).
pub fn form_flag_20_is_clear(e: &mut Engine, this: Ptr) -> bool {
    !typed_call!(leaf::FAMILY, 0x0044_0d80, leaf::form_flag_20(e, this))
}

// Typed from 00811950
/// The `MagicBoltProjectile` scalar deleting destructor (`thiscall`, `RET 4`): the destructor
/// body `00811e10`, then `00401030` when bit 0 of `flags` is set. Returns `this`.
pub fn magic_bolt_projectile_delete(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0081_1e10,
        crate::magic::magic_bolt_projectile::magic_bolt_projectile_destructor(
            e,
            crate::word_as(this)
        )
    );
    if flags & 1 != 0 {
        engine_core::typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, crate::word_as(this))
        );
    }
    this
}

// Typed from 00819250
/// Unnamed (`thiscall`, plain `RET`): when the first word of the member at `this + 0x594`
/// (`00559450`) is not null, it is looked up through `0043b4f0` into a stack word and the
/// result is that word's high 16 bits (`004a3a20`); otherwise 0.
pub fn member_high_half(e: &mut Engine, this: Ptr) -> u32 {
    let member = this.addr() + 0x594;
    if typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, member)) == 0 {
        return 0;
    }
    e.with_stack(4, |e, out| {
        let first = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, member));
        let found = engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0043_b4f0,
            crate::dispatch::scene::loaded_3d(e, crate::word_as(first), crate::word_as(out))
        )
        .addr();
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_3a20,
            crate::cell_refs::methods::bgsdecalmanager_get_shift(e, crate::word_as(found))
        )
    })
}

// Typed from 008192a0
/// The `MagicFogProjectile` constructor (`thiscall`, plain `RET`): the `MagicProjectile`
/// constructor `0081dbb0`, the two vtables (`0107ad84` at +0, `0107ad78` at +0x18), the sound
/// handle at +0xBC (`0041a250`), then +0xCC (`pLight`) and +0xC8 (`pTargetList`) cleared.
/// Returns `this`.
pub fn magic_fog_projectile_construct(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    typed_call!(
        super::FAMILY,
        0x0081_dbb0,
        magic_projectile_construct(e, this)
    );
    e.mem.set_u32(base, 0x0107_ad84);
    e.mem.set_u32(base + 0x18, 0x0107_ad78);
    engine_core::typed_call!(
        crate::extra_data::FAMILY,
        0x0041_a250,
        crate::extra_data::access::sound_handle_init(e, crate::word_as(base + 0xbc))
    );
    e.mem.set_u32(base + 0xcc, 0);
    e.mem.set_u32(base + 0xc8, 0);
    this
}

// Typed from 00819330
/// A scalar deleting destructor (`thiscall`, `RET 4`): the destructor body `008196e0`, then
/// `00401030` when bit 0 of `flags` is set. Returns `this`.
pub fn magic_fog_projectile_delete(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0081_96e0,
        crate::magic::magic_fog_projectile::fn_008196e0(e, crate::word_as(this))
    );
    if flags & 1 != 0 {
        engine_core::typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, crate::word_as(this))
        );
    }
    this
}

const HIGH_PROCESS_CONSTRUCT: u32 = 0x008d_7510;

/// The `BGSLoadGameBuffer` destructor body on `this`.
fn load_game_buffer_destruct(e: &mut Engine, this: Ptr) {
    engine_core::typed_call!(
        crate::save::FAMILY,
        0x0086_46f0,
        crate::save::load_game_buffer::fn_008646f0(e, crate::word_as(this))
    );
}

// Typed from 0081db90
/// Unnamed (`thiscall`, no stack words): runs the `BGSLoadGameBuffer` destructor body
/// (`008646f0`) on `this`.
pub fn load_game_buffer_destruct_entry(e: &mut Engine, this: Ptr) {
    load_game_buffer_destruct(e, this);
}

// Typed from 0081db60
/// Unnamed (`RET 4`): a scalar deleting destructor around `0081db90` (the destructor body),
/// freeing the memory (`00401030`) when bit 0 of `flags` is set. Returns `this`.
pub fn load_game_buffer_delete(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(
        super::FAMILY,
        0x0081_db90,
        load_game_buffer_destruct_entry(e, this)
    );
    if flags & 1 != 0 {
        engine_core::typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, crate::word_as(this))
        );
    }
    this
}

// Typed from 0081dbb0
/// Unnamed (`thiscall`): a constructor on the `MobileObject` base (`0092eb50`) storing the
/// vtables `0107b394` (+0) and `0107b388` (+0x18), running `0046a010(1)`, clearing the floats
/// at +0x88, +0x8C and +0x90 and the words +0x94 to +0xA0, giving the object a new
/// `HighProcess` (`00401000(0x46c)`, `008d7510`; 0 when the allocation fails) at +0x68, and
/// setting its object reference to its own form (`00575690` with `007af430`). Returns `this`.
pub fn magic_projectile_construct(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    engine_core::typed_call!(
        crate::ai::FAMILY,
        0x0092_eb50,
        crate::ai::mobile_object::constructor(e, crate::word_as(this))
    );
    e.mem.set_u32(base, 0x0107_b394);
    e.mem.set_u32(base + 0x18, 0x0107_b388);
    engine_core::typed_call!(crate::forms::FAMILY, 0x0046_a010, crate::forms::methods::tesdatahandler_clear_offset(e, crate::word_as(this), 1u8); words this, 1u32);
    e.mem.set_u32(base + 0x90, 0.0f32.to_bits());
    for offset in [0x94u32, 0x98, 0x9c, 0xa0] {
        e.mem.set_u32(base + offset, 0);
    }
    e.mem.set_u32(base + 0x88, 0.0f32.to_bits());
    e.mem.set_u32(base + 0x8c, 0.0f32.to_bits());
    let memory = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, 0x46cu32)
    )
    .addr();
    let process = if memory != 0 {
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x008d_7510,
            crate::ai::high_process::high_process_high_process(e, crate::word_as(memory))
        )
        .addr()
    } else {
        0
    };
    e.mem.set_u32(base + 0x68, process);
    let form = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, this));
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_5690,
        crate::cell_refs::operations::tes_object_refr_set_object_reference(
            e,
            crate::word_as(this),
            crate::word_as(form)
        )
    );
    this
}

// Typed from 0081dcd0
/// Unnamed (`RET 4`): a scalar deleting destructor around `MagicProjectile::~MagicProjectile`
/// (`0081de70`), freeing the memory (`00401030`) when bit 0 of `flags` is set. Returns `this`.
pub fn magic_projectile_delete(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0081_de70,
        crate::magic::effect_processing::magic_projectile_destructor(e, crate::word_as(this))
    );
    if flags & 1 != 0 {
        engine_core::typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, crate::word_as(this))
        );
    }
    this
}

// Typed from 0081f1e0
/// Unnamed (`thiscall`, two stack words, `RET 8`): runs `00c9c1d0` on `this`, then calls the
/// vtable slot +0x50 of the object `009d9f40` answers (the member at +0xe0) with `first` and
/// `second`.
pub fn activate_and_slot(e: &mut Engine, this: Ptr, first: u32, second: u32) {
    activate_slot_body(e, this, first, second);
}

/// Activates `this` and calls the member's slot; shared with the impulse.
fn activate_slot_body(e: &mut Engine, this: Ptr, first: u32, second: u32) {
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c9_c1d0,
        crate::havok::bodies::activate(e, crate::word_as(this))
    );
    let member = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x009d_9f40,
        crate::dispatch::scene::part_e0(e, crate::word_as(this))
    )
    .addr();
    e.vcall(member, 0x50, &args![first, second]);
}

/// The reference's vtable slot +0x98: its scene object.
const SLOT_98: u32 = 0x98;
/// The float the impulse scale starts at (`010546cc`).
const INITIAL_SCALE: u32 = 0x0105_46cc;
/// The settings the scale is multiplied by, by layer, and the two used after it.
const LAYER_SETTING_2_10: u32 = 0x011c_f9d4;
const LAYER_SETTING_8_29: u32 = 0x011c_ecac;
const LAYER_SETTING_14: u32 = 0x011c_e3e4;
const LAYER_SETTING_OTHER: u32 = 0x011c_e798;
const REFERENCE_FLOAT_LIMIT: u32 = 0x011c_f114;
const IMPULSE_SCALE_SETTING: u32 = 0x011c_e224;

/// The setting the impulse scale is multiplied by for a collision layer (the exe's jump table
/// on `layer - 2`).
fn layer_setting(layer: u32) -> u32 {
    match layer.wrapping_sub(2) {
        0 | 8 => LAYER_SETTING_2_10,
        6 | 0x1b => LAYER_SETTING_8_29,
        0xc => LAYER_SETTING_14,
        _ => LAYER_SETTING_OTHER,
    }
}

// Typed from 0081f000
/// Unnamed (`thiscall`, `RET 0x1c`: two points of three floats and a reference; `this` is not
/// read; the frame is 16-byte aligned). With a reference whose slot +0x98 answers an object, it
/// starts from the float at `010546cc`, multiplies it by a setting chosen by the reference's
/// collision layer (`0043b4f0`, `0043b4d0`), then, when the setting `011cf114` is greater than
/// the reference's float (`004b5400`), by that float divided by the setting, then by the
/// setting `011ce224` (x87, rounded to `float` at each store). It builds a vector from
/// `second`, another from `first`, runs `0062aea0` on the first, scales it by the result
/// (`005dbf20`, `00627920`) and hands both to the reference's body (`004ae750`, via
/// [`activate_and_slot`]), between two calls of `00483710` on the object.
#[allow(clippy::too_many_arguments)]
pub fn apply_impulse(
    e: &mut Engine,
    _this: Ptr,
    first_x: f32,
    first_y: f32,
    first_z: f32,
    second_x: f32,
    second_y: f32,
    second_z: f32,
    reference: u32,
) {
    if reference == 0 {
        return;
    }
    let object = e.vcall(reference, SLOT_98, &args![]).u32();
    if object == 0 {
        return;
    }
    e.with_stack(0xa0, |e, frame| {
        // The exe aligns its frame to 16 bytes (`AND ESP,0xfffffff0`).
        let aligned = (frame.addr() + 0xf) & !0xf;
        let filter = aligned;
        let vector = aligned + 0x10;
        let other = aligned + 0x20;
        let scaled = aligned + 0x30;
        let first = aligned + 0x40;
        let second = aligned + 0x4c;
        for (i, value) in (0u32..).zip([first_x, first_y, first_z, second_x, second_y, second_z]) {
            e.mem.set_u32(first + 4 * i, value.to_bits());
        }
        let mut scale = x87_quiet_bits(e.global::<u32>(INITIAL_SCALE));
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0043_b4f0,
            crate::dispatch::scene::loaded_3d(e, crate::word_as(reference), crate::word_as(filter))
        );
        let layer = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x0043_b4d0,
            crate::havok::filter::layer_of(e, crate::word_as(filter))
        );
        let value = engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x0040_3e20,
            crate::game_update::readers::setting_float(e, crate::word_as(layer_setting(layer)))
        );
        scale = x87_store32(x87_mul(x87_load32(scale), x87_m32(e.mem.u32(value))));
        let float = x87_store32(engine_core::typed_call!(crate::forms::FAMILY, 0x004b_5400, crate::forms::methods::globalfunc_query_body_of_object(e, crate::word_as(reference)); registers reference).f64());
        let value = engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x0040_3e20,
            crate::game_update::readers::setting_float(e, crate::word_as(REFERENCE_FLOAT_LIMIT))
        );
        if x87_load32(e.mem.u32(value)) > x87_load32(float) {
            let value = engine_core::typed_call!(
                crate::game_update::FAMILY,
                0x0040_3e20,
                crate::game_update::readers::setting_float(
                    e,
                    crate::word_as(REFERENCE_FLOAT_LIMIT)
                )
            );
            let ratio = x87_div(x87_load32(float), x87_m32(e.mem.u32(value)));
            scale = x87_store32(x87_mul(ratio, x87_m32(scale)));
        }
        let value = engine_core::typed_call!(
            crate::game_update::FAMILY,
            0x0040_3e20,
            crate::game_update::readers::setting_float(e, crate::word_as(IMPULSE_SCALE_SETTING))
        );
        scale = x87_store32(x87_mul(x87_load32(scale), x87_m32(e.mem.u32(value))));
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, vector));
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x004a_3e00,
            crate::dispatch::math::havok_vector(e, crate::word_as(vector), crate::word_as(second))
        );
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, other));
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x004a_3e00,
            crate::dispatch::math::havok_vector(e, crate::word_as(other), crate::word_as(first))
        );
        engine_core::typed_call!(crate::env::FAMILY,0x0062_aea0,crate::env::vector::normalize(e,crate::word_as(vector)));
        typed_call!(crate::scripts::FAMILY, 0x005d_bf20, crate::scripts::command_queries::axis_vector(e, crate::word_as(scaled), crate::word_as(scale)));
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x0062_7920,
            crate::havok::area_bound::scale_by(e, crate::word_as(vector), crate::word_as(scaled))
        );
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0048_3710,
            crate::dispatch::refs::nothing_1(e, crate::word_as(object))
        );
        let body = engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x004a_e750,
            crate::dispatch::scene::character_proxy(e, crate::word_as(reference))
        );
        typed_call!(
            super::FAMILY,
            0x0081_f1e0,
            activate_and_slot(e, Ptr::new(body), vector, other)
        );
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x0048_3710,
            crate::dispatch::refs::nothing_1(e, crate::word_as(object))
        );
    });
}

/// The unit's functions, by exe address.
pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0080_f790, record_float_at_8(Ptr, u32) -> f32),
        entry!(0x0080_f7b0, store_byte_at_87(Ptr, u8)),
        entry!(0x0080_f7d0, answers_true(Ptr, u32, u32) -> bool),
        entry!(0x0080_f760, copy_global_point(Ptr, u32) -> u32),
        entry!(0x0080_f6e0, magic_ball_projectile_construct(Ptr) -> Ptr),
        entry!(0x0080_f7e0, magic_ball_projectile_delete(Ptr, u32) -> Ptr),
        entry!(0x0081_17d0, magic_bolt_projectile_construct(Ptr) -> Ptr),
        entry!(0x0081_1930, form_flag_20_is_clear(Ptr) -> bool),
        entry!(0x0081_1950, magic_bolt_projectile_delete(Ptr, u32) -> Ptr),
        entry!(0x0081_9250, member_high_half(Ptr) -> u32),
        entry!(0x0081_92a0, magic_fog_projectile_construct(Ptr) -> Ptr),
        entry!(0x0081_9330, magic_fog_projectile_delete(Ptr, u32) -> Ptr),
        entry!(0x0081_db90, load_game_buffer_destruct_entry(Ptr)),
        entry!(0x0081_db60, load_game_buffer_delete(Ptr, u32) -> Ptr),
        entry!(0x0081_dbb0, magic_projectile_construct(Ptr) -> Ptr),
        entry!(0x0081_dcd0, magic_projectile_delete(Ptr, u32) -> Ptr),
        entry!(0x0081_f1e0, activate_and_slot(Ptr, u32, u32)),
        entry!(
            0x0081_f000,
            apply_impulse(Ptr, f32, f32, f32, f32, f32, f32, u32)
        ),
    ]
}
