//! `fallout/ai/run_009b88e0`: a projectile's state machine and impact processing: the flag test
//! (`009b88e0`), the two pointer setters and their pair (`009ba350`, `009ba390`, `009ba320`), the
//! state advance (`009b8a20`), the impact add (`009b8900`), the impact processing (`009b8b10`),
//! the bounce (`009b8c90`), the limb cut (`009b90b0`) with its hinge helpers (`009ba3d0`,
//! `009ba410`, `009ba4a0`).
//!
//! **Native.** The calls between these functions are this family's typed calls; the engine's
//! projectile, node, ray, Havok and list helpers are other addresses' calls, and the leaf
//! getters are the leaf family's typed calls. Virtual slots are called through the slot, as the
//! exe calls them.
//!
//! **Threads and floats.** The x87 steps (the impact test's products, the bounce's dot and
//! scaled vectors, the limb cut's transforms) are done with `engine_core::x87` at the running
//! thread's precision, as the translation does. Main and the AI threads run it alike.

use super::FAMILY;
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::x87::{x87_load32, x87_m32, x87_mul, x87_quiet_bits, x87_store32, x87_sub};
use engine_core::{args, typed_call, Engine};

const IMPACT_ALLOWED: u32 = 0x009c_2c80;
const PROJECTILE_ADD_IMPACT: u32 = 0x009b_f5a0;
const PROJECTILE_HOLDER: u32 = 0x011f_2250;
const HOLDER_SET_SECOND: u32 = 0x009c_8c40;
const STATE_1_UPDATE: u32 = 0x009b_c8f0;
const STATE_2_UPDATE: u32 = 0x009b_8c90;
const STATE_3_UPDATE: u32 = 0x009b_90b0;
const STATE_4_UPDATE: u32 = 0x009b_a660;
const ONE_THIRTIETH: u32 = 0x0108_fdd0;
const ZERO: u32 = 0x0101_2060;
/// The state word at +0x150.
const STATE: u32 = 0x150;

// Typed from 009b88e0
pub fn flag_800(e: &mut Engine, this: Ptr) -> u32 {
    typed_call!(crate::forms::FAMILY, 0x004f_d420, crate::forms::methods::has_flags(e, crate::word_as(this), 0x800u32); registers this, 0x800u32).u32()
}

// Typed from 009ba350
pub fn set_first_pointer(e: &mut Engine, this: Ptr, pointer: u32) {
    let value = if pointer == 0 {
        0
    } else {
        typed_call!(
            crate::dispatch::FAMILY,
            0x004a_e750,
            crate::dispatch::scene::character_proxy(e, crate::word_as(pointer))
        )
    };
    e.mem.set_u32(this.addr() + 0xc, value);
}

// Typed from 009ba390
pub fn set_second_pointer(e: &mut Engine, this: Ptr, pointer: u32) {
    let value = if pointer == 0 {
        0
    } else {
        typed_call!(
            crate::dispatch::FAMILY,
            0x004a_e750,
            crate::dispatch::scene::character_proxy(e, crate::word_as(pointer))
        )
    };
    e.mem.set_u32(this.addr() + 0x10, value);
}

// Typed from 009ba320
/// Unnamed in the map (`thiscall`, `(first, second)`; the decompiler's library match
/// `CRect::MoveToXY` is wrong): `set_first_pointer(first)` and `set_second_pointer(second)`.
pub fn set_two_pointers(e: &mut Engine, this: Ptr, first: u32, second: u32) {
    typed_call!(FAMILY, 0x009b_a350, set_first_pointer(e, this, first));
    typed_call!(FAMILY, 0x009b_a390, set_second_pointer(e, this, second));
}

// Typed from 009b8a20
pub fn advance_state(e: &mut Engine, this: Ptr) {
    let state = this.addr() + STATE;
    if e.mem.u32(state) == 3 {
        e.mem.set_u32(state, 4);
        return;
    }
    if typed_call!(
        leaf::FAMILY,
        0x0082_56d0,
        leaf::both_words_zero(e, this.addr() + 0x88)
    ) {
        return;
    }
    e.mem.set_u32(state, 1);
    let object = typed_call!(
        crate::extra_data::FAMILY,
        0x0041_81e0,
        crate::extra_data::access::save_form(e, crate::word_as(this))
    );
    if engine_core::abi::RetVal::into_ret(typed_call!(
        super::FAMILY,
        0x009b_7c90,
        super::run_009b7a20::flag_test(e, crate::word_as(object))
    ))
    .bool()
    {
        e.mem.set_u32(state, 3);
    }
    if typed_call!(
        crate::cell_refs::FAMILY,
        0x0044_4d00,
        crate::cell_refs::methods::modelloader_get_offset_2(e, crate::word_as(this), 1u32)
    ) && !typed_call!(
        crate::cell_refs::FAMILY,
        0x0044_4d00,
        crate::cell_refs::methods::modelloader_get_offset_2(e, crate::word_as(this), 2u32)
    ) {
        e.mem.set_u32(state, 0);
    }
    if !typed_call!(
        crate::cell_refs::FAMILY,
        0x0044_4d00,
        crate::cell_refs::methods::modelloader_get_offset_2(e, crate::word_as(this), 1u32)
    ) {
        let object = typed_call!(
            crate::extra_data::FAMILY,
            0x0041_81e0,
            crate::extra_data::access::save_form(e, crate::word_as(this))
        );
        if typed_call!(
            crate::forms::FAMILY,
            0x004f_d420,
            crate::forms::methods::has_flags(e, crate::word_as(object), 0x10u32)
        ) || typed_call!(
            crate::dispatch::FAMILY,
            0x009d_9f00,
            crate::dispatch::lifecycle::get_field_144(e, crate::word_as(this))
        ) != 0
        {
            e.mem.set_u32(state, 2);
        }
    }
}

// Typed from 009b8900
/// Unnamed in the map (`thiscall`, six words): the impact is allowed when the list at +0x88
/// is empty or its first item's byte at +0x28 is set. The fourth word's kind (via
/// `0043b540`, `008c71b0` on a local and `0043b4d0`; 0 without it) is read. When allowed and
/// `009c2c80(first, fourth, this, 004181e0 object)` answers true, and the state (+0x150) is
/// not 3 or the kind is 1, 2, 9, 0x11, 0xD or 0x14, `Projectile::AddImpact` with the six
/// words; when that answers true the state moves on (`advance_state`) and the answer is true.
/// Otherwise false.
#[allow(clippy::too_many_arguments)]
pub fn add_impact(
    e: &mut Engine,
    this: Ptr,
    first: u32,
    second: u32,
    third: u32,
    fourth: u32,
    fifth: u32,
    sixth: u32,
) -> bool {
    let list = this.addr() + 0x88;
    let allowed = typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, list)) || {
        let item = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, list));
        let record = e.mem.u32(item);
        e.mem.u8(record.wrapping_add(0x28)) != 0
    };
    let kind = if fourth != 0 {
        let source = typed_call!(
            crate::dispatch::FAMILY,
            0x0043_b540,
            crate::dispatch::scene::handle_3d(e, crate::word_as(fourth))
        );
        e.with_stack(4, |e, local| {
            let filled = typed_call!(
                crate::dispatch::FAMILY,
                0x008c_71b0,
                crate::dispatch::refs::store_word(e, crate::word_as(local), crate::word_as(source))
            )
            .addr();
            typed_call!(
                crate::havok::FAMILY,
                0x0043_b4d0,
                crate::havok::filter::layer_of(e, crate::word_as(filled))
            )
        })
    } else {
        0
    };
    if !allowed {
        return false;
    }
    let object = typed_call!(
        crate::extra_data::FAMILY,
        0x0041_81e0,
        crate::extra_data::access::save_form(e, crate::word_as(this))
    );
    if !e
        .call(IMPACT_ALLOWED, &args![first, fourth, this, object])
        .bool()
    {
        return false;
    }
    let state = e.mem.u32(this.addr() + STATE);
    if state == 3 && ![1u32, 2, 9, 0x11, 0xd, 0x14].contains(&kind) {
        return false;
    }
    if !e
        .call(
            PROJECTILE_ADD_IMPACT,
            &args![this, first, second, third, fourth, fifth, sixth],
        )
        .bool()
    {
        return false;
    }
    typed_call!(FAMILY, 0x009b_8a20, advance_state(e, this));
    true
}

// Typed from 009b8b10
pub fn process_impacts(e: &mut Engine, this: Ptr) -> bool {
    let mut processed = false;
    if e.mem.u8(this.addr() + 0x90) == 0
        && !typed_call!(
            leaf::FAMILY,
            0x0082_56d0,
            leaf::both_words_zero(e, this.addr() + 0x88)
        )
    {
        let mut go = true;
        if typed_call!(
            crate::cell_refs::FAMILY,
            0x0044_4d00,
            crate::cell_refs::methods::modelloader_get_offset_2(e, crate::word_as(this), 1u32)
        ) {
            let total = f64::from(typed_call!(
                super::FAMILY,
                0x0097_9260,
                super::fields::read_f32_at_d4(e, crate::word_as(this))
            ));
            let rate = f64::from(typed_call!(
                super::FAMILY,
                0x0096_69c0,
                super::playercharacter_p3::fn_009669c0(e, crate::word_as(this))
            ));
            let scale = e.global::<f64>(ONE_THIRTIETH);
            let scaled = x87_quiet_bits(x87_store32(x87_mul(rate, scale)));
            let step = f64::from(typed_call!(
                crate::pathing::FAMILY,
                0x0040_8840,
                crate::pathing::point::abs(e, crate::word_as(scaled))
            ));
            let left = x87_store32(x87_sub(total, step));
            let limit = f64::from(typed_call!(
                crate::forms::FAMILY,
                0x0064_4660,
                crate::forms::fields::combatformulas_read_f32_at_e0(e, crate::word_as(this))
            ));
            go = if limit <= e.global::<f64>(ZERO) {
                true
            } else {
                let bound = f64::from(typed_call!(
                    crate::forms::FAMILY,
                    0x0050_8070,
                    crate::forms::fields::read_f32_at_110(e, crate::word_as(this))
                ));
                x87_load32(left) < bound
            };
        }
        if go {
            processed = typed_call!(
                super::FAMILY,
                0x009c_1b70,
                super::projectile::projectile_process_impacts(e, crate::word_as(this))
            );
        }
    }
    if processed {
        if typed_call!(
            crate::pathing::FAMILY,
            0x0044_1110,
            crate::pathing::location::world_space(e, crate::word_as(PROJECTILE_HOLDER))
        ) == this.addr()
        {
            engine_core::typed_call!(
                crate::ai::FAMILY,
                0x009c_8b90,
                crate::ai::combat_behavior::vats_update_p_camera(
                    e,
                    crate::word_as(PROJECTILE_HOLDER),
                    crate::word_as(0u32)
                )
            );
        }
        if typed_call!(
            leaf::FAMILY,
            0x007a_f430,
            leaf::word_at_20(e, PROJECTILE_HOLDER)
        ) == this.addr()
        {
            engine_core::typed_call!(
                crate::ai::FAMILY,
                0x009c_8c40,
                crate::ai::vats::fn_009c8c40(
                    e,
                    crate::word_as(PROJECTILE_HOLDER),
                    crate::word_as(0u32)
                )
            );
        }
        let update = match e.mem.u32(this.addr() + STATE).wrapping_sub(1) {
            0 => Some(STATE_1_UPDATE),
            1 => Some(STATE_2_UPDATE),
            2 => Some(STATE_3_UPDATE),
            3 => Some(STATE_4_UPDATE),
            _ => None,
        };
        if let Some(update) = update {
            e.call(update, &args![this]);
        }
    }
    processed
}

/// `0047c850` (unnamed): `thiscall` on the object at `0x011de45c`; a `bool`.
const PAUSE_OWNER: u32 = 0x011d_e45c;
/// The point `0x011f426c` (three words) the code copies as a zero point.
const ZERO_POINT: u32 = 0x011f_426c;
/// `-1.0` (`float`, `0x01012054`) and `2.0` (`float`, `0x010162c0`).
const MINUS_ONE: u32 = 0x0101_2054;
const TWO_FLOAT: u32 = 0x0101_62c0;
/// `00525340` (unnamed, `tesobjectweap`): `cdecl`, one word; normalizes the point.
const POINT_SUBTRACT: u32 = 0x0043_9ef0;
const SETTING_BOUNCE: u32 = 0x011c_e1dc;
const SETTING_IMPALE: u32 = 0x011c_e1e8;
/// `00631070` (unnamed, `teswaterlistener`): `cdecl`, one float; a float in `ST0`.

/// `Projectile` limb-cut state (`cut_limb`): the function-local `static float` at
/// `0x011f2018` and its guard bit (bit 0 of `0x011f201c`).
const STATIC_FLOAT: u32 = 0x011f_2018;
const STATIC_GUARD: u32 = 0x011f_201c;

/// The impale depth `cut_limb` reads at `0x9B9624` and `0x9B9AE1`: the copy cached once in
/// [`STATIC_FLOAT`].
fn impale_depth_word(e: &mut Engine) -> u32 {
    e.mem.u32(STATIC_FLOAT)
}
/// `0042ce10` (unnamed, `extradatalist`): `thiscall` on the object at `0x011ddf38`; a
/// `bool`.
const VATS_OWNER: u32 = 0x011d_df38;
/// `00726070` (unnamed): `thiscall`; the list's next node (also a count of the ray hits).
/// `10.0` (`float`, `0x01017b78`), `512.0` (`0x010231a0`), `1024.0` (`0x010236e0`) and
/// `0.5` (`0x01016248`).
const TEN: u32 = 0x0101_7b78;
const RANGE_512: u32 = 0x0102_31a0;
const RANGE_1024: u32 = 0x0102_36e0;
const HALF: u32 = 0x0101_6248;
/// `0044ddc0` / `00877a30` (unnamed): an array's count (`+8`) and the address of element
/// `index` (`RET 4`).
/// The table of limb node names (`0x01196d6c`, one word per part).
const LIMB_NAMES: u32 = 0x0119_6d6c;
/// `NiObject::Clone` (`00a5d2c0`, Xbox PDB): `thiscall`, one word (`RET 4`).
const ATTACH_TO_SKELETON: u32 = 0x004a_de40;
/// The identity rotation (`0x011a9448`) and the pivot point (`0x011a9478`) the code uses.
const IDENTITY_ROTATION: u32 = 0x011a_9448;
const PIVOT_POINT: u32 = 0x011a_9478;
/// `TESObjectREFR::SetLocationOnReference` (`00575830`, Xbox PDB, `RET 4`) and
/// `Projectile::Sync3DWithReference` (`009bf470`, Xbox PDB, `RET 8`).
const SET_LOCATION_ON_REFERENCE: u32 = 0x0057_5830;
/// `0062c250` (unnamed, `teshavokutilities`): `thiscall`, two words (`RET 8`): an out
/// transform and another; the product.
const TRANSFORM_MULTIPLY: u32 = 0x0062_c250;
/// `00a5b950` (unnamed, `niobjectnet`): `thiscall`, one word (`RET 4`).
/// The ray-cast helpers (see `run_009b36f0`): input constructor `004a3c20`, no-op
/// constructor `006815c0`, rotation `004a0c90`, `MobileObject::GetLooking` `00931d70`,
/// `NiMatrix3::MakeXRotation` `00524ac0`, `NiMatrix3::operator*` `0043f8d0`, column
/// `00439f50`, normalize `004a0c10`, the ray's start `004a3da0`, end `007f68a0`, filter
/// `004a3f70`, collector `004a3fb0`, `hkpAllRayHitCollector` `004a3a70` / `004a3bc0`.
const RAY_CONSTRUCT: u32 = 0x004a_3c20;
const MATRIX_ROTATION: u32 = 0x004a_0c90;
const MATRIX_MULTIPLY: u32 = 0x0043_f8d0;
const RAY_SET_START: u32 = 0x004a_3da0;
/// `004b4f00` (unnamed): `thiscall`; the body's transform; `00632b40` (`RET 4`) copies it
/// into a 0x40-byte local; `hkRotation::renormalize` (`00cb2fc0`, engine map).
const TRANSFORM_FROM: u32 = 0x0063_2b40;

/// `00553fc0` (unnamed): `cdecl` (vector, point); `0062aea0` (unnamed): `thiscall`,
/// normalizes the vector.
const CONTROLLER_FILTER: u32 = 0x0070_c440;
const DEBUG_TIME_SETTING: u32 = 0x011f_210c;
const TES: u32 = 0x011d_ea10;
/// `00cbe240` (unnamed, `hkphingeconstraintdata`): `thiscall`, four words (`RET 0x10`).
/// `004b5120` (unnamed, `globalfunc`): the base constructor (`ECX` only).
/// The `bhkHingeConstraint` and `bhkConstraint` vtables (RTTI `.?AVbhkHingeConstraint@@`,
/// `.?AVbhkConstraint@@`) and the two instance counters (`0x01268434`, `0x01268188`).
const HINGE_VTABLE: u32 = 0x0108_fddc;
const CONSTRAINT_VTABLE: u32 = 0x0108_febc;
const HINGE_COUNT: u32 = 0x0126_8434;
const CONSTRAINT_COUNT: u32 = 0x0126_8188;

/// The ray filter word as both ray tests build it into `filter` (`008c71b0` with 0, then
/// the controller's or layer 6 with the source's group or a new key).
fn build_filter(e: &mut Engine, this: Ptr, filter: u32, controller_slot: u32, source_slot: u32) {
    typed_call!(
        crate::dispatch::FAMILY,
        0x008c_71b0,
        crate::dispatch::refs::store_word(e, crate::word_as(filter), 0u32)
    );
    if typed_call!(
        super::FAMILY,
        0x0093_06d0,
        super::mobile_object::char_controller(e, crate::word_as(this))
    ) != 0
    {
        let controller = typed_call!(
            super::FAMILY,
            0x0093_06d0,
            super::mobile_object::char_controller(e, crate::word_as(this))
        );
        let word = e
            .call(CONTROLLER_FILTER, &args![controller, controller_slot])
            .u32();
        let value = e.mem.u32(word);
        e.mem.set_u32(filter, value);
        return;
    }
    typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_39f0,
        crate::cell_refs::methods::bgsdecalmanager_set_mask(e, crate::word_as(filter), 6u32)
    );
    let source_counts = if typed_call!(
        crate::setup::FAMILY,
        0x0087_4480,
        crate::setup::pass::word_fc(e, crate::word_as(this))
    ) != 0
    {
        let source = typed_call!(
            crate::setup::FAMILY,
            0x0087_4480,
            crate::setup::pass::word_fc(e, crate::word_as(this))
        );
        e.vcall(source, 0x100, &[]).u8() != 0
    } else {
        false
    };
    if source_counts {
        let source = typed_call!(
            crate::setup::FAMILY,
            0x0087_4480,
            crate::setup::pass::word_fc(e, crate::word_as(this))
        );
        let object = typed_call!(
            super::FAMILY,
            0x0093_1ed0,
            super::movement::controller_word(
                e,
                crate::word_as(source),
                crate::word_as(source_slot)
            )
        );
        let group = typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_3a20,
            crate::cell_refs::methods::bgsdecalmanager_get_shift(e, crate::word_as(object))
        );
        typed_call!(
            crate::scripts::FAMILY,
            0x0059_ce80,
            crate::scripts::conditions::fn_0059ce80(
                e,
                crate::word_as(filter),
                crate::word_as(group)
            )
        );
    } else {
        let key = typed_call!(
            crate::scripts::FAMILY,
            0x005d_be10,
            crate::scripts::methods::tesscriptfunctions_initialize_globals_counter(e)
        );
        typed_call!(
            crate::scripts::FAMILY,
            0x0059_ce80,
            crate::scripts::conditions::fn_0059ce80(e, crate::word_as(filter), crate::word_as(key))
        );
    }
}

/// The aim the ray tests use: position (slot `+0x1f4`) into `position`, and the facing
/// (slot `+0x2bc` with 0) and looking angles (`00931d70`) as a rotation whose column 1,
/// normalized, goes into `direction`. `matrix`, `looking` and `product` are the locals.
fn aim(e: &mut Engine, this: Ptr, locals: [u32; 5]) {
    let [position, direction, matrix, looking, product] = locals;
    let p = this.addr();
    typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, position));
    typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, direction));
    let source = e.vcall(p, 0x1f4, &[]).u32();
    let words = e.mem.bytes(source, 0xc);
    e.mem.write(position, &words);
    typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, matrix));
    let facing = e.vcall(p, 0x2bc, &args![0u32]).f64();
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_0c90,
        crate::cell_refs::bgsdecalmanager::fn_004a0c90(
            e,
            crate::word_as(matrix),
            crate::word_as(x87_store32(facing))
        )
    );
    typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, looking));
    let look = typed_call!(
        super::FAMILY,
        0x0093_1d70,
        super::movement::looking(e, crate::word_as(this))
    );
    {
        let arg0 = looking;
        let arg1 = x87_store32(look);
        engine_core::typed_call!(crate::forms::FAMILY, 0x0052_4ac0, crate::forms::impact_records::nimatrix3_make_x_rotation(e, crate::word_as(arg0), crate::word_as(arg1)); registers arg0, arg1)
    };
    let result = e
        .call(MATRIX_MULTIPLY, &args![matrix, product, looking])
        .u32();
    let words = e.mem.bytes(result, 0x24);
    e.mem.write(matrix, &words);
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_9f50,
        crate::cell_refs::reference_updates::multibound_matrix_get_axis(
            e,
            crate::word_as(matrix),
            1u32,
            crate::word_as(direction)
        )
    );
    typed_call!(
        crate::dispatch::FAMILY,
        0x004a_0c10,
        crate::dispatch::math::normalize(e, crate::word_as(direction))
    );
}

/// The bounce: the reflected direction of the projectile (`009b7010` times -1.0,
/// normalized, minus the normal times twice its dot with the normal) scaled by the
/// `Setting` `0x011ce1dc` times the shooter's speed, added to the node's velocity.
fn reflect_velocity(e: &mut Engine, this: Ptr, node: u32, impact: u32) {
    e.with_stack(0xe0, |e, frame| {
        let base = frame.addr() + 0xe0;
        let at = |offset: u32| base - offset;
        let velocity = at(0x24);
        let reflected = at(0x4c);
        for word in 0..3 {
            let value = e.mem.u32(ZERO_POINT + 4 * word);
            e.mem.set_u32(velocity + 4 * word, value);
        }
        let direction = engine_core::typed_call!(
            super::FAMILY,
            0x009b_7010,
            super::combat_groups::hitdata_initialize_count(
                e,
                crate::word_as(this),
                crate::word_as(at(0x94))
            )
        )
        .addr();
        let minus_one = x87_quiet_bits(e.mem.u32(MINUS_ONE));
        let flipped = typed_call!(
            crate::pathing::FAMILY,
            0x004a_3760,
            crate::pathing::point::scaled(
                e,
                crate::word_as(at(0xa0)),
                crate::word_as(minus_one),
                crate::word_as(direction)
            )
        )
        .addr();
        let words = e.mem.bytes(flipped, 0xc);
        e.mem.write(reflected, &words);
        { let arg0 = reflected; engine_core::typed_call!(crate::forms::FAMILY, 0x0052_5340, crate::forms::impact_records::normalize_direction(e, crate::word_as(arg0)); registers arg0) };
        { let arg0 = impact + 0x10; engine_core::typed_call!(crate::forms::FAMILY, 0x0052_5340, crate::forms::impact_records::normalize_direction(e, crate::word_as(arg0)); registers arg0) };
        let dot = x87_store32(f64::from(typed_call!(
            leaf::FAMILY,
            0x004b_6190,
            leaf::point3_dot(e, impact + 0x10, reflected)
        )));
        let along = typed_call!(
            crate::pathing::FAMILY,
            0x004a_3760,
            crate::pathing::point::scaled(
                e,
                crate::word_as(at(0xac)),
                crate::word_as(x87_quiet_bits(dot)),
                crate::word_as(impact + 0x10)
            )
        )
        .addr();
        let difference = e
            .call(POINT_SUBTRACT, &args![along, at(0xb8), reflected])
            .u32();
        let two = x87_quiet_bits(e.mem.u32(TWO_FLOAT));
        typed_call!(
            crate::pathing::FAMILY,
            0x004a_3760,
            crate::pathing::point::scaled(
                e,
                crate::word_as(at(0x40)),
                crate::word_as(two),
                crate::word_as(difference)
            )
        );
        let sum = typed_call!(
            crate::pathing::FAMILY,
            0x0043_9e90,
            crate::pathing::point::add(
                e,
                crate::word_as(reflected),
                crate::word_as(at(0xc4)),
                crate::word_as(at(0x40))
            )
        )
        .addr();
        let words = e.mem.bytes(sum, 0xc);
        e.mem.write(velocity, &words);
        let setting = typed_call!(
            crate::game_update::FAMILY,
            0x0040_3e20,
            crate::game_update::readers::setting_float(e, crate::word_as(SETTING_BOUNCE))
        );
        let shooter = typed_call!(
            crate::extra_data::FAMILY,
            0x0041_81e0,
            crate::extra_data::access::save_form(e, crate::word_as(this))
        );
        let speed = typed_call!(
            crate::pathing::FAMILY,
            0x0069_ef80,
            crate::pathing::search::request_radius(e, crate::word_as(shooter))
        );
        let factor = x87_store32(x87_mul(speed, x87_m32(e.mem.u32(setting))));
        typed_call!(
            crate::pathing::FAMILY,
            0x0043_9180,
            crate::pathing::point::scale_by(
                e,
                crate::word_as(velocity),
                crate::word_as(x87_quiet_bits(factor))
            )
        );
        engine_core::typed_call!(crate::env::FAMILY, 0x0062_b8d0, crate::env::velocity::change_linear(e,crate::word_as(node),crate::word_as(velocity),true));
    });
}

// Typed from 009b8c90
pub fn bounce(e: &mut Engine, this: Ptr) -> bool {
    let p = this.addr();
    if e.vcall(p, 0x1d0, &[]).u32() == 0 {
        return true;
    }
    if typed_call!(
        leaf::FAMILY,
        0x0082_56d0,
        leaf::both_words_zero(e, p + 0x88)
    ) {
        return true;
    }
    if typed_call!(
        leaf::FAMILY,
        0x007a_f430,
        leaf::word_at_20(e, PROJECTILE_HOLDER)
    ) == p
    {
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x009c_8c40,
            crate::ai::vats::fn_009c8c40(
                e,
                crate::word_as(PROJECTILE_HOLDER),
                crate::word_as(0u32)
            )
        );
    }
    let node = e.vcall(p, 0x1d0, &[]).u32();
    let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, p + 0x88));
    let impact = e.mem.u32(slot);
    typed_call!(crate::scripts::FAMILY, 0x005d_e0a0, crate::scripts::methods::tesscriptfunctions_clear_offset_2(e, crate::word_as(this), 4u32, 1u8); words this, 4u32, 1u32);
    e.vcall(p, 0x2a4, &[]);
    let collision = { let arg0 = node; engine_core::typed_call!(crate::forms::FAMILY, 0x004b_5260, crate::forms::impact_records::find_first_collision_object(e, crate::word_as(arg0)); registers arg0) }.u32();
    if collision != 0 {
        typed_call!(crate::cell_refs::FAMILY, 0x0057_3ed0, crate::cell_refs::methods::tesobjectrefr_invoke_argument(e, crate::word_as(collision), 1u8); words collision, 1u32);
    }
    let pause_owner = e.mem.u32(PAUSE_OWNER);
    if u8::from(typed_call!(
        crate::draw::FAMILY,
        0x0047_c850,
        crate::draw::shapes::answers_false(e, crate::word_as(pause_owner))
    )) == 0
        && typed_call!(
            crate::dispatch::FAMILY,
            0x009d_9f00,
            crate::dispatch::lifecycle::get_field_144(e, crate::word_as(this))
        ) == 0
    {
        typed_call!(
            crate::animation::FAMILY,
            0x0044_0460,
            crate::animation::bone::set_translate(
                e,
                crate::word_as(node),
                crate::word_as(impact + 0x4)
            )
        );
        e.with_stack(0xc, |e, point| {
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
            typed_call!(
                crate::scene::FAMILY,
                0x00a5_9c60,
                crate::scene::walk::update(e, crate::word_as(node), crate::word_as(point))
            );
        });
    }
    typed_call!(
        crate::havok::FAMILY,
        0x00c6_a350,
        crate::havok::display_streams::bhk_world_set_motion(
            e,
            crate::word_as(node),
            crate::word_as(1u32),
            crate::word_as(1u32),
            crate::word_as(0u32),
            crate::word_as(1u32)
        )
    );
    let key = typed_call!(
        crate::scripts::FAMILY,
        0x005d_be10,
        crate::scripts::methods::tesscriptfunctions_initialize_globals_counter(e)
    );
    typed_call!(
        crate::havok::FAMILY,
        0x00c6_a3d0,
        crate::havok::display_streams::set_request_word(
            e,
            crate::word_as(node),
            crate::word_as(key),
            crate::word_as(1u32),
            crate::word_as(0u32)
        )
    );
    typed_call!(
        crate::havok::FAMILY,
        0x00c6_a0b0,
        crate::havok::display_streams::set_secondary_byte(
            e,
            crate::word_as(node),
            crate::word_as(1u32),
            crate::word_as(1u32),
            crate::word_as(0u32)
        )
    );
    let pause_owner = e.mem.u32(PAUSE_OWNER);
    if u8::from(typed_call!(
        crate::draw::FAMILY,
        0x0047_c850,
        crate::draw::shapes::answers_false(e, crate::word_as(pause_owner))
    )) != 0
    {
        return true;
    }
    reflect_velocity(e, this, node, impact);
    e.with_stack(0xe0, |e, frame| {
        let base = frame.addr() + 0xe0;
        let at = |offset: u32| base - offset;
        let spin = at(0x30);
        let inverse = at(0x70);
        let local = at(0x88);
        let side = at(0x7c);
        for word in 0..3 {
            let value = e.mem.u32(ZERO_POINT + 4 * word);
            e.mem.set_u32(spin + 4 * word, value);
        }
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, inverse));
        let own = e.vcall(p, 0x1d0, &[]).u32();
        let transform = typed_call!(
            crate::forms::FAMILY,
            0x0046_1130,
            crate::forms::unplaced_members::member_68(e, crate::word_as(own))
        );
        typed_call!(
            crate::scene::FAMILY,
            0x004b_46a0,
            crate::scene::maths::inverse_into(
                e,
                crate::word_as(transform),
                crate::word_as(inverse)
            )
        );
        typed_call!(
            crate::dispatch::FAMILY,
            0x004b_4500,
            crate::dispatch::math::rotate(
                e,
                crate::word_as(inverse),
                crate::word_as(local),
                crate::word_as(impact + 0x10)
            )
        );
        let y = x87_quiet_bits(e.mem.u32(local + 4));
        let first = f64::from(typed_call!(
            crate::animation::FAMILY,
            0x0040_8820,
            crate::animation::bone::abs_of(e, crate::word_as(y))
        ));
        let z = x87_quiet_bits(e.mem.u32(local + 8));
        let second = f64::from(typed_call!(
            crate::animation::FAMILY,
            0x0040_8820,
            crate::animation::bone::abs_of(e, crate::word_as(z))
        ));
        // `FCOMP` of the second against the first, `TEST AH,0x5; JP`: on only when below.
        if second < first {
            let y = x87_quiet_bits(e.mem.u32(local + 4));
            let again = f64::from(typed_call!(
                crate::animation::FAMILY,
                0x0040_8820,
                crate::animation::bone::abs_of(e, crate::word_as(y))
            ));
            let z = x87_quiet_bits(e.mem.u32(local + 8));
            let water = engine_core::typed_call!(crate::env::FAMILY, 0x0063_1070, crate::env::water::water_sign(e, crate::word_as(z)); registers z).f64();
            e.mem.set_u32(local + 8, x87_store32(x87_mul(water, again)));
        }
        e.mem.set_u32(local + 4, 0.0f32.to_bits());
        { let arg0 = local; engine_core::typed_call!(crate::forms::FAMILY, 0x0052_5340, crate::forms::impact_records::normalize_direction(e, crate::word_as(arg0)); registers arg0) };
        let x = x87_load32(e.mem.u32(local));
        let z = x87_load32(e.mem.u32(local + 8));
        typed_call!(
            leaf::FAMILY,
            0x0041_6870,
            leaf::point3_new(e, side, x87_store32(-z), 0.0f32.to_bits(), x87_store32(-x))
        );
        let node_transform = typed_call!(
            crate::forms::FAMILY,
            0x0046_1130,
            crate::forms::unplaced_members::member_68(e, crate::word_as(node))
        );
        let turned = typed_call!(
            crate::dispatch::FAMILY,
            0x004b_4500,
            crate::dispatch::math::rotate(
                e,
                crate::word_as(node_transform),
                crate::word_as(at(0xd0)),
                crate::word_as(side)
            )
        )
        .addr();
        let words = e.mem.bytes(turned, 0xc);
        e.mem.write(spin, &words);
        let setting = typed_call!(
            crate::game_update::FAMILY,
            0x0040_3e20,
            crate::game_update::readers::setting_float(e, crate::word_as(SETTING_BOUNCE))
        );
        let factor = x87_quiet_bits(e.mem.u32(setting));
        typed_call!(
            crate::pathing::FAMILY,
            0x0043_9180,
            crate::pathing::point::scale_by(e, crate::word_as(spin), crate::word_as(factor))
        );
        engine_core::typed_call!(crate::env::FAMILY, 0x0062_ba80, crate::env::velocity::change_angular(e,crate::word_as(node),crate::word_as(spin),true));
    });
    true
}

/// How `cut_limb` ends before its cloning local exists.
enum CutEnd {
    Done,
    Expire,
    GiveUp,
}

// Typed from 009b90b0
// Translation incomplete: 009b90b0 - the C++ exception-unwinding frame (FS:[0]) and the /GS cookie check (00ec408c) are not translated.
/// Unnamed in the map (`ECX` only; state 3 of the projectile update: a limb cut off by the
/// impact). Keeps the `Setting` `0x011ce1e8`'s float in a function-local `static` on the
/// first call. Without an impact (the list at `+0x88`; in state 4 its second entry), or one
/// whose actor's slot `+0x100` is false, the state becomes 4 (`009ba660`). An impact
/// already handled (`+0x28`) does nothing; one whose part (`+0x24`) the actor has not lost
/// (`TESObjectREFR::GetDismembered`), or lost already as the actor's dismemberment extra
/// says (`0042e8c0`, a set byte at `+1` of the entry for the part), or without a node,
/// expires the projectile (`009bc8f0`). Otherwise the limb node (the actor node's slot
/// `+0x9c` with the part's name from `0x01196d6c`) is cloned (`NiObject::Clone`), the
/// actor hides it (`008b6df0`), its skinned children are attached to its skeleton
/// (`004ade40`), it goes into the cell world (slot `+0xd0`) at the origin, its first child
/// placed where the actor's was (`008b42e0`, `0062c250`, lowered by the static), and it is
/// attached under the projectile node (slot `+0xdc`). A ray 512 below to 1024 ahead
/// (`009c5ba0`) that hits a different rigid body hinges the limb to it
/// (`hkHingeConstraintCinfo`, `hinge_set_frames`, `hinge_constraint_construct`, `bhkRigidBody::AddActCon`), and
/// a second ray along the projectile (the dead debug drawing after it is kept) says the
/// limb stuck: a hit on a layer 1, 2, 9, 0xd, 0x11 or 0x14 body with motion type 4 or 5
/// (an earlier other reference ends the search). Stuck, the limb keeps the controller's
/// collision key and the projectile follows it; otherwise the projectile is synced, its
/// node gets the actor's key, motion and the projectile's velocity (`009b7010`), and the
/// holder at `0x011f2250` lets go of it.
pub fn cut_limb(e: &mut Engine, this: Ptr) {
    let p = this.addr();
    if e.mem.u32(STATIC_GUARD) & 1 == 0 {
        let guard = e.mem.u32(STATIC_GUARD);
        e.mem.set_u32(STATIC_GUARD, guard | 1);
        let value = typed_call!(
            crate::game_update::FAMILY,
            0x0040_3e20,
            crate::game_update::readers::setting_float(e, crate::word_as(SETTING_IMPALE))
        );
        let value = x87_quiet_bits(e.mem.u32(value));
        e.mem.set_u32(STATIC_FLOAT, value);
    }
    let vats_owner = e.mem.u32(VATS_OWNER);
    let in_vats = u8::from(typed_call!(
        crate::extra_data::FAMILY,
        0x0042_ce10,
        crate::extra_data::classes::flag_2_of_244(e, crate::word_as(vats_owner))
    )) != 0;
    let end = cut_limb_body(e, this, in_vats);
    match end {
        CutEnd::Done => {}
        CutEnd::Expire => {
            typed_call!(
                super::FAMILY,
                0x009b_c8f0,
                super::projectile::fn_009bc8f0(e, crate::word_as(this))
            );
        }
        CutEnd::GiveUp => {
            e.mem.set_u32(p + STATE, 4);
            typed_call!(
                super::FAMILY,
                0x009b_a660,
                super::run_009ba550::impact_handling(e, crate::word_as(this))
            );
        }
    }
}

/// The body of `cut_limb` after the static and the VATS test.
fn cut_limb_body(e: &mut Engine, this: Ptr, in_vats: bool) -> CutEnd {
    let p = this.addr();
    if typed_call!(
        leaf::FAMILY,
        0x0082_56d0,
        leaf::both_words_zero(e, p + 0x88)
    ) {
        return CutEnd::GiveUp;
    }
    let node = e.vcall(p, 0x1d0, &[]).u32();
    let children = e.vcall(node, 0xc, &[]).u32();
    let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, p + 0x88));
    let mut impact = e.mem.u32(slot);
    e.mem.set_u32(p + 0x158, x87_quiet_bits(e.mem.u32(TEN)));
    if e.mem.u32(p + STATE) == 4 {
        impact = if typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, p + 0x88)) != 0 {
            let next = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, p + 0x88));
            let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, next));
            e.mem.u32(slot)
        } else {
            0
        };
    }
    if impact == 0 || e.mem.u32(impact) == 0 {
        return CutEnd::GiveUp;
    }
    let target = e.mem.u32(impact);
    if e.vcall(target, 0x100, &[]).u8() == 0 {
        return CutEnd::GiveUp;
    }
    if e.mem.u8(impact + 0x28) != 0 {
        return CutEnd::Done;
    }
    let actor = e.mem.u32(impact);
    let part = e.mem.u32(impact + 0x24);
    if typed_call!(crate::cell_refs::FAMILY, 0x0057_3090, crate::cell_refs::components::tes_object_refr_get_dismembered(e, crate::word_as(actor), crate::word_as(part)); registers actor, part).u8() == 0 {
        return CutEnd::Expire;
    }
    let extra_list = typed_call!(
        crate::scripts::FAMILY,
        0x005d_43c0,
        crate::scripts::fields::tesscriptfunctions_member_address_at_44(e, crate::word_as(actor))
    );
    let extra = typed_call!(
        crate::extra_data::FAMILY,
        0x0042_e8c0,
        crate::extra_data::more_setters::dismemberment(e, crate::word_as(extra_list))
    );
    let mut cut_before = false;
    let mut index = 0u32;
    while index < typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, extra + 0x20)) {
        let entry_slot = typed_call!(
            leaf::FAMILY,
            0x0087_7a30,
            leaf::array_element(e, extra + 0x20, index)
        );
        let entry = e.mem.u32(entry_slot);
        let wanted = i32::from(e.mem.i8(impact + 0x24));
        if i32::from(e.mem.u8(entry)) == wanted {
            let entry_slot = typed_call!(
                leaf::FAMILY,
                0x0087_7a30,
                leaf::array_element(e, extra + 0x20, index)
            );
            let entry = e.mem.u32(entry_slot);
            if e.mem.u8(entry + 1) != 0 {
                cut_before = true;
            }
        }
        index = index.wrapping_add(1);
    }
    let part_node = if e.mem.u32(impact) != 0 {
        let actor = e.mem.u32(impact);
        e.vcall(actor, 0x1d0, &[]).u32()
    } else {
        0
    };
    if part_node == 0 || cut_before {
        return CutEnd::Expire;
    }
    let part = e.mem.u32(impact + 0x24);
    let name = e.mem.u32(part.wrapping_mul(4).wrapping_add(LIMB_NAMES));
    e.with_stack(0xd00, |e, frame| {
        let base = frame.addr() + 0xd00;
        let at = |offset: u32| base - offset;
        // `part_node` is set here, so the exe's null branch (limb 0) is not taken.
        let mut name_constructed = false;
        let limb = if part_node != 0 {
            let string = typed_call!(crate::cell_refs::FAMILY, 0x0043_8170, crate::cell_refs::methods::fixed_string_construct(e, crate::word_as(at(0x50)), crate::word_as(name))).addr();
            name_constructed = true;
            e.vcall(part_node, 0x9c, &args![string]).u32()
        } else {
            0
        };
        if name_constructed {
            typed_call!(crate::cell_refs::FAMILY, 0x0043_81b0, crate::cell_refs::operations::fixed_string_destruct(e, crate::word_as(at(0x50))));
        }
        let scale = x87_store32(f64::from(typed_call!(super::FAMILY, 0x008d_01e0, super::run_008cfbc0::speed(e, crate::word_as(limb)))));
        if limb == 0 {
            e.mem.set_u8(p + 0x90, 0);
            return CutEnd::Done;
        }
        let cloning = at(0x80);
        typed_call!(crate::cell_refs::FAMILY, 0x004a_d050, crate::cell_refs::operations::bipedanim_query_argument(e, crate::word_as(cloning), crate::word_as(1.0f32.to_bits())));
        typed_call!(crate::cell_refs::FAMILY, 0x004a_d240, crate::cell_refs::methods::bipedanim_initialize_m_f_scale_z(e, crate::word_as(cloning), crate::word_as(1.0f32.to_bits())));
        let clone = engine_core::typed_call!(crate::nimain::FAMILY, 0x00a5_d2c0, crate::nimain::object::clone_with_process(e, crate::word_as(limb), crate::word_as(cloning)); registers limb, cloning).u32();
        let part = e.mem.u32(impact + 0x24);
        typed_call!(super::FAMILY, 0x008b_6df0, super::actor_limbs::remove_limb(e, crate::word_as(actor), crate::word_as(part)));
        let limb = clone;
        typed_call!(crate::scene::FAMILY, 0x0045_0f90, crate::scene::trees::set_app_culled(e, crate::word_as(limb), 0u8));
        typed_call!(crate::animation::FAMILY, 0x0044_0490, crate::animation::bone::set_scale(e, crate::word_as(limb), crate::word_as(x87_quiet_bits(scale))));
        let skin = e.vcall(limb, 0xc, &[]).u32();
        if skin != 0 {
            let mut index = 0u32;
            while index < u32::from(typed_call!(crate::dispatch::FAMILY, 0x0043_b480, crate::dispatch::scene::child_count(e, crate::word_as(skin)))) {
                let child = typed_call!(crate::dispatch::FAMILY, 0x0043_b4a0, crate::dispatch::scene::child(e, crate::word_as(skin), crate::word_as(index))).addr();
                if child != 0 && u8::from(typed_call!(crate::animation::FAMILY, 0x0049_10d0, crate::animation::anim_object::find_skinned_node(e, crate::word_as(child)))) != 0 {
                    engine_core::typed_call!(crate::cell_refs::FAMILY, 0x004a_de40, crate::cell_refs::biped_anim::biped_anim_attach_to_skeleton(e, crate::word_as(skin), crate::word_as(child), crate::word_as(skin), crate::word_as(0u32)));
                }
                index = index.wrapping_add(1);
            }
        }
        typed_call!(crate::game_update::FAMILY, 0x0043_d410, crate::game_update::frame::update_data_new(e, crate::word_as(at(0x9c)), crate::word_as(0.0f32.to_bits()), 0u8, 0u8));
        typed_call!(crate::scene::FAMILY, 0x00a5_9c60, crate::scene::walk::update(e, crate::word_as(limb), crate::word_as(at(0x9c))));
        let cell = typed_call!(crate::ai_queries::FAMILY, 0x008d_6f30, crate::ai_queries::queries::word_at_40(e, crate::word_as(this)));
        let world = typed_call!(crate::game_update::FAMILY, 0x0045_43c0, crate::game_update::cell_frame::cell_havok_world(e, crate::word_as(cell)));
        if world != 0 {
            e.vcall(world, 0xd0, &args![limb, 1u32, 0u32, 0u32, 1u32]);
        }
        typed_call!(crate::animation::FAMILY, 0x0044_0460, crate::animation::bone::set_translate(e, crate::word_as(limb), crate::word_as(ZERO_POINT)));
        engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0043_fa80, crate::cell_refs::reference_lifecycle::modelloader_initialize_count(e, crate::word_as(limb), crate::word_as(IDENTITY_ROTATION)));
        if skin != 0 && typed_call!(crate::multibound::FAMILY, 0x0045_bc00, crate::multibound::getters::node_child(e, crate::word_as(skin), 0u32)) != 0 {
            let placed = at(0xd4);
            let first = typed_call!(crate::dispatch::FAMILY, 0x0043_b4a0, crate::dispatch::scene::child(e, crate::word_as(skin), 0u32)).addr();
            let transform = typed_call!(crate::forms::FAMILY, 0x0046_1130, crate::forms::unplaced_members::member_68(e, crate::word_as(first)));
            let words = e.mem.bytes(transform, 0x34);
            e.mem.write(placed, &words);
            if !in_vats {
                engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0057_5830, crate::cell_refs::object_refr_p4::tes_object_refr_set_location_on_reference(e, crate::word_as(this), crate::word_as(impact + 0x4)));
            }
            typed_call!(super::FAMILY, 0x009b_f470, super::projectile::projectile_sync_3d_with_reference(e, crate::word_as(this), 0u8, 0u8));
            typed_call!(crate::game_update::FAMILY, 0x0043_d410, crate::game_update::frame::update_data_new(e, crate::word_as(at(0xe0)), crate::word_as(0.0f32.to_bits()), 0u8, 0u8));
            e.vcall(children, 0xb8, &args![at(0xe0)]);
            let parent = at(0x114);
            let transform = typed_call!(crate::forms::FAMILY, 0x0046_1130, crate::forms::unplaced_members::member_68(e, crate::word_as(children)));
            let words = e.mem.bytes(transform, 0x34);
            e.mem.write(parent, &words);
            let inverse = at(0x148);
            typed_call!(crate::dispatch::FAMILY, 0x0047_6a80, crate::dispatch::math::transform_new(e, crate::word_as(inverse)));
            typed_call!(crate::scene::FAMILY, 0x008b_42e0, crate::scene::skin::transform_inverse(e, crate::word_as(parent), crate::word_as(inverse)));
            let product = e
                .call(TRANSFORM_MULTIPLY, &args![inverse, at(0x17c), placed])
                .u32();
            let words = e.mem.bytes(product, 0x34);
            e.mem.write(placed, &words);
            let height = x87_load32(e.mem.u32(placed + 0x28));
            let lowered = x87_sub(height, x87_m32(impale_depth_word(e)));
            e.mem.set_u32(placed + 0x28, x87_store32(lowered));
            let first = typed_call!(crate::dispatch::FAMILY, 0x0043_b4a0, crate::dispatch::scene::child(e, crate::word_as(skin), 0u32)).addr();
            typed_call!(crate::animation::FAMILY, 0x0044_0460, crate::animation::bone::set_translate(e, crate::word_as(first), crate::word_as(placed + 0x24)));
            let first = typed_call!(crate::dispatch::FAMILY, 0x0043_b4a0, crate::dispatch::scene::child(e, crate::word_as(skin), 0u32)).addr();
            engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0043_fa80, crate::cell_refs::reference_lifecycle::modelloader_initialize_count(e, crate::word_as(first), crate::word_as(placed)));
            let scale = x87_quiet_bits(e.mem.u32(placed + 0x30));
            let first = typed_call!(crate::dispatch::FAMILY, 0x0043_b4a0, crate::dispatch::scene::child(e, crate::word_as(skin), 0u32)).addr();
            typed_call!(crate::animation::FAMILY, 0x0044_0490, crate::animation::bone::set_scale(e, crate::word_as(first), crate::word_as(scale)));
        }
        e.vcall(children, 0xdc, &args![limb, 1u32]);
        let key = typed_call!(super::FAMILY, 0x009b_7cb0, super::run_009b7a20::global_key(e));
        engine_core::typed_call!(crate::nimain::FAMILY, 0x00a5_b950, crate::nimain::object_net::set_name(e, crate::word_as(limb), crate::word_as(key)); registers limb, key);
        typed_call!(crate::havok::FAMILY, 0x00c6_9f50, crate::havok::display_streams::bhk_world_update_position(e, crate::word_as(limb), crate::word_as(1u32), crate::word_as(1u32)));
        typed_call!(crate::havok::FAMILY, 0x00c6_a350, crate::havok::display_streams::bhk_world_set_motion(e, crate::word_as(limb), crate::word_as(4u32), crate::word_as(1u32), crate::word_as(1u32), crate::word_as(1u32)));
        typed_call!(crate::game_update::FAMILY, 0x0043_d410, crate::game_update::frame::update_data_new(e, crate::word_as(at(0x188)), crate::word_as(0.0f32.to_bits()), 0u8, 0u8));
        typed_call!(crate::scene::FAMILY, 0x00a5_9c60, crate::scene::walk::update(e, crate::word_as(children), crate::word_as(at(0x188))));
        let mut stuck = false;
        if limb != 0 {
            stuck = hinge_and_test(e, this, impact, limb, at);
        }
        e.mem.set_u8(impact + 0x28, 1);
        if stuck {
            if typed_call!(super::FAMILY, 0x008d_8b80, super::fields::middle_high_process_get_current_furniture(e, crate::word_as(this))).addr() != 0 {
                typed_call!(crate::dispatch::FAMILY, 0x0081_26e0, crate::dispatch::lifecycle::set_field_140(e, crate::word_as(this), 0u32));
            }
            typed_call!(crate::havok::FAMILY, 0x00c6_9f50, crate::havok::display_streams::bhk_world_update_position(e, crate::word_as(limb), crate::word_as(1u32), crate::word_as(1u32)));
            typed_call!(crate::havok::FAMILY, 0x00c6_a350, crate::havok::display_streams::bhk_world_set_motion(e, crate::word_as(limb), crate::word_as(4u32), crate::word_as(1u32), crate::word_as(1u32), crate::word_as(1u32)));
            if typed_call!(super::FAMILY, 0x0093_06d0, super::mobile_object::char_controller(e, crate::word_as(this))) != 0 {
                let controller = typed_call!(super::FAMILY, 0x0093_06d0, super::mobile_object::char_controller(e, crate::word_as(this)));
                let word = e
                    .call(CONTROLLER_FILTER, &args![controller, at(0xcac)])
                    .u32();
                let group = typed_call!(crate::cell_refs::FAMILY, 0x004a_3a20, crate::cell_refs::methods::bgsdecalmanager_get_shift(e, crate::word_as(word)));
                typed_call!(crate::havok::FAMILY, 0x00c6_a3d0, crate::havok::display_streams::set_request_word(e, crate::word_as(limb), crate::word_as(group), crate::word_as(1u32), crate::word_as(1u32)));
                if !in_vats {
                    engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0057_5830, crate::cell_refs::object_refr_p4::tes_object_refr_set_location_on_reference(e, crate::word_as(this), crate::word_as(impact + 0x4)));
                    let vector = at(0xcc0);
                    typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, vector));
                    typed_call!(crate::dispatch::FAMILY, 0x004a_3e00, crate::dispatch::math::havok_vector(e, crate::word_as(vector), crate::word_as(impact + 0x4)));
                    let controller = typed_call!(super::FAMILY, 0x0093_06d0, super::mobile_object::char_controller(e, crate::word_as(this)));
                    typed_call!(crate::havok::FAMILY, 0x00c6_e390, crate::havok::character_controller::bhk_character_controller_set_position_ov2(e, crate::word_as(controller), crate::word_as(vector)));
                }
                typed_call!(super::FAMILY, 0x009b_f470, super::projectile::projectile_sync_3d_with_reference(e, crate::word_as(this), 0u8, 0u8));
            }
            if !in_vats {
                e.mem.set_u8(p + 0x90, 0);
            }
        } else {
            if !in_vats {
                engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0057_5830, crate::cell_refs::object_refr_p4::tes_object_refr_set_location_on_reference(e, crate::word_as(this), crate::word_as(impact + 0x4)));
            }
            typed_call!(super::FAMILY, 0x009b_f470, super::projectile::projectile_sync_3d_with_reference(e, crate::word_as(this), 0u8, 0u8));
            typed_call!(crate::scripts::FAMILY, 0x005d_e0a0, crate::scripts::methods::tesscriptfunctions_clear_offset_2(e, crate::word_as(this), 4u32, 1u8); words this, 4u32, 1u32);
            e.vcall(p, 0x2a4, &[]);
            typed_call!(crate::havok::FAMILY, 0x00c6_9f50, crate::havok::display_streams::bhk_world_update_position(e, crate::word_as(limb), crate::word_as(1u32), crate::word_as(1u32)));
            let object = typed_call!(super::FAMILY, 0x0093_1ed0, super::movement::controller_word(e, crate::word_as(actor), crate::word_as(at(0xcc4))));
            let group = typed_call!(crate::cell_refs::FAMILY, 0x004a_3a20, crate::cell_refs::methods::bgsdecalmanager_get_shift(e, crate::word_as(object)));
            typed_call!(crate::havok::FAMILY, 0x00c6_a3d0, crate::havok::display_streams::set_request_word(e, crate::word_as(children), crate::word_as(group), crate::word_as(1u32), crate::word_as(1u32)));
            typed_call!(crate::havok::FAMILY, 0x00c6_a350, crate::havok::display_streams::bhk_world_set_motion(e, crate::word_as(children), crate::word_as(1u32), crate::word_as(1u32), crate::word_as(1u32), crate::word_as(1u32)));
            typed_call!(crate::havok::FAMILY, 0x00c6_a0b0, crate::havok::display_streams::set_secondary_byte(e, crate::word_as(children), crate::word_as(1u32), crate::word_as(1u32), crate::word_as(0u32)));
            let two = x87_quiet_bits(e.mem.u32(TWO_FLOAT));
            let speed = x87_store32(f64::from(typed_call!(super::FAMILY, 0x0096_69c0, super::playercharacter_p3::fn_009669c0(e, crate::word_as(this)))));
            let direction = engine_core::typed_call!(super::FAMILY, 0x009b_7010, super::combat_groups::hitdata_initialize_count(e, crate::word_as(this), crate::word_as(at(0xce8)))).addr();
            let scaled = typed_call!(crate::dispatch::FAMILY, 0x0045_bb20, crate::dispatch::math::times(e, crate::word_as(direction), crate::word_as(at(0xcdc)), crate::word_as(speed))).addr();
            typed_call!(crate::dispatch::FAMILY, 0x0053_d280, crate::dispatch::math::divided(e, crate::word_as(scaled), crate::word_as(at(0xcd0)), crate::word_as(two)));
            engine_core::typed_call!(crate::env::FAMILY, 0x0062_b8d0, crate::env::velocity::change_linear(e,crate::word_as(children),crate::word_as(at(0xcd0)),true));
            if typed_call!(
                leaf::FAMILY,
                0x007a_f430,
                leaf::word_at_20(e, PROJECTILE_HOLDER)
            ) == p
            {
                engine_core::typed_call!(crate::ai::FAMILY, 0x009c_8c40, crate::ai::vats::fn_009c8c40(e, crate::word_as(PROJECTILE_HOLDER), crate::word_as(0u32)));
            }
        }
        typed_call!(crate::cell_refs::FAMILY, 0x004a_d270, crate::cell_refs::operations::ni_cloning_process_destructor(e, crate::word_as(cloning)));
        CutEnd::Done
    })
}

/// `cut_limb`'s two rays (frame offsets as the exe's): the hinge to what the first ray
/// hits, then whether the second ray says the limb stuck.
fn hinge_and_test(
    e: &mut Engine,
    this: Ptr,
    impact: u32,
    limb: u32,
    at: impl Fn(u32) -> u32,
) -> bool {
    let p = this.addr();
    let mut hit_object = 0u32;
    let cell = typed_call!(
        crate::ai_queries::FAMILY,
        0x008d_6f30,
        crate::ai_queries::queries::word_at_40(e, crate::word_as(this))
    );
    let _world = typed_call!(
        crate::game_update::FAMILY,
        0x0045_43c0,
        crate::game_update::cell_frame::cell_havok_world(e, crate::word_as(cell))
    );
    let ray = at(0x250);
    let position = at(0x25c);
    let direction = at(0x268);
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_3c20,
        crate::cell_refs::decal_picks::fn_004a3c20(e, crate::word_as(ray))
    );
    aim(
        e,
        this,
        [position, direction, at(0x28c), at(0x2b0), at(0x2d4)],
    );
    let below = x87_quiet_bits(e.mem.u32(RANGE_512));
    let down = typed_call!(
        crate::dispatch::FAMILY,
        0x0045_bb20,
        crate::dispatch::math::times(
            e,
            crate::word_as(direction),
            crate::word_as(at(0x2e0)),
            crate::word_as(below)
        )
    )
    .addr();
    let start = e
        .call(POINT_SUBTRACT, &args![position, at(0x2ec), down])
        .u32();
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_3da0,
        crate::cell_refs::decal_picks::fn_004a3da0(e, crate::word_as(ray), crate::word_as(start))
    );
    let ahead = x87_quiet_bits(e.mem.u32(RANGE_1024));
    let end = typed_call!(
        crate::dispatch::FAMILY,
        0x0045_bb20,
        crate::dispatch::math::times(
            e,
            crate::word_as(direction),
            crate::word_as(at(0x2f8)),
            crate::word_as(ahead)
        )
    )
    .addr();
    typed_call!(
        crate::interface::FAMILY,
        0x007f_68a0,
        crate::interface::framed::vatsmenu_invoke_convert_4_a3_e00(
            e,
            crate::word_as(ray),
            crate::word_as(end)
        )
    );
    let collector = at(0x620);
    typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_3a70,
        crate::cell_refs::operations::bgsdecalmanager_construct(e, crate::word_as(collector))
    );
    typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_3fb0,
        crate::cell_refs::lifecycle::clear_p_all_collector(
            e,
            crate::word_as(ray),
            crate::word_as(collector)
        )
    );
    if u8::from(typed_call!(
        super::FAMILY,
        0x009c_5ba0,
        super::projectile::fn_009c5ba0(e, crate::word_as(ray), crate::word_as(limb), 0u32, 1u32)
    )) != 0
    {
        let holder = typed_call!(
            super::FAMILY,
            0x008c_dd90,
            super::run_008caa70::word_at_a8(e, crate::word_as(ray))
        );
        let hits = typed_call!(
            crate::dispatch::FAMILY,
            0x0046_0140,
            crate::dispatch::refs::at_10(e, crate::word_as(holder))
        )
        .addr();
        if typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, hits)) as i32 > 0 {
            let holder = typed_call!(
                super::FAMILY,
                0x008c_dd90,
                super::run_008caa70::word_at_a8(e, crate::word_as(ray))
            );
            let hits = typed_call!(
                crate::dispatch::FAMILY,
                0x0046_0140,
                crate::dispatch::refs::at_10(e, crate::word_as(holder))
            )
            .addr();
            let hit = typed_call!(
                crate::forms::FAMILY,
                0x004a_46b0,
                crate::forms::methods::get_stride(e, crate::word_as(hits), crate::word_as(0u32))
            );
            let collidable = e.mem.u32(hit + 0x50);
            hit_object = engine_core::typed_call!(
                crate::forms::FAMILY,
                0x004b_5820,
                crate::forms::file_records::get_av_object_for_collidable(
                    e,
                    crate::word_as(collidable)
                )
            );
        }
    }
    typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_3bc0,
        crate::cell_refs::operations::bgsdecalmanager_destruct_2(e, crate::word_as(collector))
    );
    if hit_object == 0 {
        return false;
    }
    let own_node = e.vcall(p, 0x1d0, &[]).u32();
    let own_collision = { let arg0 = own_node; engine_core::typed_call!(crate::forms::FAMILY, 0x004b_5260, crate::forms::impact_records::find_first_collision_object(e, crate::word_as(arg0)); registers arg0) }.u32();
    let own_body = if own_collision != 0 {
        typed_call!(
            crate::distant_terrain::FAMILY,
            0x006f_a820,
            crate::distant_terrain::runs::held_at_10(e, crate::word_as(own_collision))
        )
    } else {
        0
    };
    let hit_collision = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004b_5260,
        crate::forms::impact_records::find_first_collision_object(e, crate::word_as(hit_object))
    ))
    .u32();
    let hit_body = if hit_collision != 0 {
        typed_call!(
            crate::distant_terrain::FAMILY,
            0x006f_a820,
            crate::distant_terrain::runs::held_at_10(e, crate::word_as(hit_collision))
        )
    } else {
        0
    };
    if hit_body == 0 || hit_body == own_body {
        return false;
    }
    let hinge = at(0x650);
    typed_call!(
        super::FAMILY,
        0x009b_a550,
        super::run_009ba550::hk_hinge_constraint_cinfo_construct(e, crate::word_as(hinge))
    );
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cb_dcb0,
        crate::havok::world_shapes::hk_hinge_constraint_cinfo_create_data(e, crate::word_as(hinge))
    );
    typed_call!(
        FAMILY,
        0x009b_a320,
        set_two_pointers(e, Ptr::new(hinge), hit_body, own_body)
    );
    let hit_frame = at(0x690);
    let own_frame = at(0x6d0);
    let converted = typed_call!(
        crate::dispatch::FAMILY,
        0x004a_e750,
        crate::dispatch::scene::character_proxy(e, crate::word_as(hit_body))
    );
    let transform = engine_core::typed_call!(
        crate::scene::FAMILY,
        0x004b_4f00,
        crate::scene::unplaced_a_004::motion_member_at_10(e, crate::word_as(converted))
    )
    .addr();
    engine_core::typed_call!(
        crate::env::FAMILY,
        0x0063_2b40,
        crate::env::view::copy_transform(e, crate::word_as(hit_frame), crate::word_as(transform))
    );
    let converted = typed_call!(
        crate::dispatch::FAMILY,
        0x004a_e750,
        crate::dispatch::scene::character_proxy(e, crate::word_as(own_body))
    );
    let transform = engine_core::typed_call!(
        crate::scene::FAMILY,
        0x004b_4f00,
        crate::scene::unplaced_a_004::motion_member_at_10(e, crate::word_as(converted))
    )
    .addr();
    engine_core::typed_call!(
        crate::env::FAMILY,
        0x0063_2b40,
        crate::env::view::copy_transform(e, crate::word_as(own_frame), crate::word_as(transform))
    );
    let rotation = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, hit_frame));
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cb_2fc0,
        crate::havok::entity_simulation::hk_rotation_renormalize(e, crate::word_as(rotation))
    );
    let rotation = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, own_frame));
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cb_2fc0,
        crate::havok::entity_simulation::hk_rotation_renormalize(e, crate::word_as(rotation))
    );
    let column = at(0x6dc);
    typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, column));
    let own_node = e.vcall(p, 0x1d0, &[]).u32();
    let transform = typed_call!(
        crate::forms::FAMILY,
        0x0046_1130,
        crate::forms::unplaced_members::member_68(e, crate::word_as(own_node))
    );
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_9f50,
        crate::cell_refs::reference_updates::multibound_matrix_get_axis(
            e,
            crate::word_as(transform),
            1u32,
            crate::word_as(column)
        )
    );
    let axis = at(0x6f0);
    typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, axis));
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0055_3fc0,
        crate::cell_refs::reference_lifecycle::tesobjectcell_initialize(
            e,
            crate::word_as(axis),
            crate::word_as(column)
        )
    );
    engine_core::typed_call!(
        crate::env::FAMILY,
        0x0062_aea0,
        crate::env::vector::normalize(e, crate::word_as(axis))
    );
    let node_transform = at(0x724);
    let own_node = e.vcall(p, 0x1d0, &[]).u32();
    let transform = typed_call!(
        crate::forms::FAMILY,
        0x0046_1130,
        crate::forms::unplaced_members::member_68(e, crate::word_as(own_node))
    );
    let words = e.mem.bytes(transform, 0x34);
    e.mem.write(node_transform, &words);
    let drop = x87_quiet_bits(impale_depth_word(e));
    let pivot = typed_call!(
        crate::pathing::FAMILY,
        0x004a_0bd0,
        crate::pathing::point::negated(e, crate::word_as(PIVOT_POINT), crate::word_as(at(0x73c)))
    )
    .addr();
    typed_call!(
        crate::dispatch::FAMILY,
        0x0045_bb20,
        crate::dispatch::math::times(
            e,
            crate::word_as(pivot),
            crate::word_as(at(0x730)),
            crate::word_as(drop)
        )
    );
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0052_4c40,
        crate::forms::file_records::tesobjectweap_query_matrix_multiply_vector(
            e,
            crate::word_as(node_transform),
            crate::word_as(at(0x748)),
            crate::word_as(at(0x730))
        )
    );
    let pivot_vector = at(0x760);
    typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, pivot_vector));
    typed_call!(
        crate::dispatch::FAMILY,
        0x004a_3e00,
        crate::dispatch::math::havok_vector(
            e,
            crate::word_as(pivot_vector),
            crate::word_as(at(0x748))
        )
    );
    typed_call!(
        FAMILY,
        0x009b_a3d0,
        hinge_set_frames(e, Ptr::new(hinge), hit_frame, own_frame, pivot_vector, axis)
    );
    let block = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, 0x10u32)
    );
    let constraint = if block != 0 {
        typed_call!(
            FAMILY,
            0x009b_a410,
            hinge_constraint_construct(e, Ptr::new(block), hinge)
        )
        .addr()
    } else {
        0
    };
    typed_call!(
        crate::havok::FAMILY,
        0x00c8_ef80,
        crate::havok::ragdoll_motion::add_act_con(e, crate::word_as(hit_body), constraint)
    );
    let cell = typed_call!(
        crate::ai_queries::FAMILY,
        0x008d_6f30,
        crate::ai_queries::queries::word_at_40(e, crate::word_as(this))
    );
    let world = typed_call!(
        crate::game_update::FAMILY,
        0x0045_43c0,
        crate::game_update::cell_frame::cell_havok_world(e, crate::word_as(cell))
    );
    typed_call!(
        crate::havok::FAMILY,
        0x00c8_dac0,
        crate::havok::ragdoll_motion::add_act_con_to_world(
            e,
            crate::word_as(hit_body),
            crate::word_as(world)
        )
    );

    let cell = typed_call!(
        crate::ai_queries::FAMILY,
        0x008d_6f30,
        crate::ai_queries::queries::word_at_40(e, crate::word_as(this))
    );
    let _world = typed_call!(
        crate::game_update::FAMILY,
        0x0045_43c0,
        crate::game_update::cell_frame::cell_havok_world(e, crate::word_as(cell))
    );
    let ray = at(0x830);
    let position = at(0x83c);
    let direction = at(0x848);
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_3c20,
        crate::cell_refs::decal_picks::fn_004a3c20(e, crate::word_as(ray))
    );
    aim(
        e,
        this,
        [position, direction, at(0x86c), at(0x890), at(0x8b4)],
    );
    let filter = at(0x8b8);
    build_filter(e, this, filter, at(0x8bc), at(0x8c4));
    let full = f64::from(typed_call!(
        super::FAMILY,
        0x0097_9260,
        super::fields::read_f32_at_d4(e, crate::word_as(this))
    ));
    let used = f64::from(typed_call!(
        crate::forms::FAMILY,
        0x0050_8070,
        crate::forms::fields::read_f32_at_110(e, crate::word_as(this))
    ));
    let length = x87_store32(x87_sub(full, used));
    let end = at(0x8e0);
    typed_call!(
        crate::dispatch::FAMILY,
        0x0045_bb20,
        crate::dispatch::math::times(
            e,
            crate::word_as(direction),
            crate::word_as(end),
            crate::word_as(x87_quiet_bits(length))
        )
    );
    let filter_word = e.mem.u32(filter);
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_3f70,
        crate::cell_refs::reference_lifecycle::initialize_frame_bytes(
            e,
            crate::word_as(ray),
            crate::word_as(filter_word)
        )
    );
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_3da0,
        crate::cell_refs::decal_picks::fn_004a3da0(
            e,
            crate::word_as(ray),
            crate::word_as(position)
        )
    );
    typed_call!(
        crate::interface::FAMILY,
        0x007f_68a0,
        crate::interface::framed::vatsmenu_invoke_convert_4_a3_e00(
            e,
            crate::word_as(ray),
            crate::word_as(end)
        )
    );
    let collector = at(0xc00);
    typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_3a70,
        crate::cell_refs::operations::bgsdecalmanager_construct(e, crate::word_as(collector))
    );
    typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_3fb0,
        crate::cell_refs::lifecycle::clear_p_all_collector(
            e,
            crate::word_as(ray),
            crate::word_as(collector)
        )
    );
    let cell = typed_call!(
        crate::ai_queries::FAMILY,
        0x008d_6f30,
        crate::ai_queries::queries::word_at_40(e, crate::word_as(this))
    );
    let world = typed_call!(
        crate::game_update::FAMILY,
        0x0045_43c0,
        crate::game_update::cell_frame::cell_havok_world(e, crate::word_as(cell))
    );
    e.vcall(world, 0xc8, &args![ray]);
    // `XOR ECX,ECX; JZ`: the zero flag is always set, so the debug line below is never
    // drawn (a compiler-folded condition). Kept as the exe has it.
    let zero_flag = true;
    if !zero_flag {
        let one = 1.0f32.to_bits();
        let half = x87_quiet_bits(e.mem.u32(HALF));
        let color = at(0xc14);
        typed_call!(
            crate::extra_data::FAMILY,
            0x0041_4430,
            crate::extra_data::records::color_new(
                e,
                crate::word_as(color),
                crate::word_as(one),
                crate::word_as(half),
                crate::word_as(half),
                crate::word_as(one)
            )
        );
        let sum = typed_call!(
            crate::pathing::FAMILY,
            0x0043_9e90,
            crate::pathing::point::add(
                e,
                crate::word_as(position),
                crate::word_as(at(0xc20)),
                crate::word_as(end)
            )
        )
        .addr();
        let line = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::forms::FAMILY,
            0x004b_3890,
            crate::forms::impact_records::build_segment(
                e,
                crate::word_as(position),
                crate::word_as(color),
                crate::word_as(sum),
                crate::word_as(color),
                crate::word_as(1u32)
            )
        ; words position, color, sum, color, 1u32))
        .u32();
        let time = typed_call!(
            crate::game_update::FAMILY,
            0x0040_3e20,
            crate::game_update::readers::setting_float(e, crate::word_as(DEBUG_TIME_SETTING))
        );
        let time = x87_quiet_bits(e.mem.u32(time));
        let tes = e.mem.u32(TES);
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0045_8e20,
            crate::cell_refs::tes_p2::tes_add_temp_debug_object(
                e,
                crate::word_as(tes),
                crate::word_as(line),
                crate::word_as(time)
            )
        );
    }
    let mut stuck = false;
    let mut index = 0i32;
    while !stuck {
        let holder = typed_call!(
            super::FAMILY,
            0x008c_dd90,
            super::run_008caa70::word_at_a8(e, crate::word_as(ray))
        );
        let hits = typed_call!(
            crate::dispatch::FAMILY,
            0x0046_0140,
            crate::dispatch::refs::at_10(e, crate::word_as(holder))
        )
        .addr();
        if index >= typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, hits)) as i32 {
            break;
        }
        let holder = typed_call!(
            super::FAMILY,
            0x008c_dd90,
            super::run_008caa70::word_at_a8(e, crate::word_as(ray))
        );
        let hits = typed_call!(
            crate::dispatch::FAMILY,
            0x0046_0140,
            crate::dispatch::refs::at_10(e, crate::word_as(holder))
        )
        .addr();
        let hit = typed_call!(
            crate::forms::FAMILY,
            0x004a_46b0,
            crate::forms::methods::get_stride(
                e,
                crate::word_as(hits),
                crate::word_as(index as u32)
            )
        );
        let copy = at(0xc90);
        typed_call!(
            crate::pathing::FAMILY,
            0x0069_6c30,
            crate::pathing::navmesh_misc::copy_assign_54(
                e,
                crate::word_as(copy),
                crate::word_as(hit)
            )
        );
        let collidable = e.mem.u32(copy + 0x50);
        let av_object = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x004b_5820,
            crate::forms::file_records::get_av_object_for_collidable(e, crate::word_as(collidable))
        );
        let collidable = e.mem.u32(copy + 0x50);
        let object = typed_call!(
            crate::forms::FAMILY,
            0x004b_59f0,
            crate::forms::operations::globalfunc_query_in_order(e, crate::word_as(collidable))
        );
        let body = typed_call!(
            crate::forms::FAMILY,
            0x004b_5a80,
            crate::forms::operations::globalfunc_query_3(e, crate::word_as(object))
        );
        let reference = typed_call!(
            crate::scene::FAMILY,
            0x0056_f930,
            crate::scene::helpers::reference_for_3d(e, crate::word_as(av_object))
        );
        let layer = if body != 0 {
            let source = typed_call!(
                crate::dispatch::FAMILY,
                0x0043_b4f0,
                crate::dispatch::scene::loaded_3d(
                    e,
                    crate::word_as(body),
                    crate::word_as(at(0xca0))
                )
            )
            .addr();
            typed_call!(
                crate::havok::FAMILY,
                0x0043_b4d0,
                crate::havok::filter::layer_of(e, crate::word_as(source))
            )
        } else {
            0
        };
        let mut sticks = false;
        if body != 0 && matches!(layer, 1 | 2 | 9 | 0x11 | 0xd | 0x14) {
            sticks = typed_call!(
                crate::forms::FAMILY,
                0x0051_7630,
                crate::forms::operations::query_object_proxy(e, crate::word_as(body))
            ) == 5
                || typed_call!(
                    crate::forms::FAMILY,
                    0x0051_7630,
                    crate::forms::operations::query_object_proxy(e, crate::word_as(body))
                ) == 4;
        }
        if sticks {
            stuck = true;
        } else if body != 0 && reference != p && reference != 0 && reference != e.mem.u32(impact) {
            break;
        }
        index = index.wrapping_add(1);
    }
    typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_3bc0,
        crate::cell_refs::operations::bgsdecalmanager_destruct_2(e, crate::word_as(collector))
    );
    typed_call!(
        super::FAMILY,
        0x009b_a610,
        super::run_009ba550::hk_hinge_constraint_cinfo_destruct(e, crate::word_as(hinge))
    );
    stuck
}

// Typed from 009ba3d0
pub fn hinge_set_frames(
    e: &mut Engine,
    this: Ptr,
    first: u32,
    second: u32,
    third: u32,
    fourth: u32,
) {
    let data = e.mem.u32(this.addr() + 0x4);
    if data != 0 {
        engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_e240, crate::havok::gsk_contacts::hkphingeconstraintdata_utility::the_unnamed_setter_rotates_the_axis_and_the_two_built(e,crate::word_as(data),crate::word_as(first),crate::word_as(second),crate::word_as(third),crate::word_as(fourth)));
    }
}

// Typed from 009ba410
// Translation incomplete: 009ba410 - the C++ exception-unwinding frame (FS:[0]) is not translated.
/// `bhkHingeConstraint`'s constructor (unnamed in the map; `thiscall`, `RET 4`): the base
/// (`constraint_construct`), the vtable `0108fddc`, `bhkConstraint::Init` with `cinfo + 4` (null for
/// a null `cinfo`), and one more hinge constraint counted at `0x01268434`. Returns `this`.
pub fn hinge_constraint_construct(e: &mut Engine, this: Ptr, cinfo: u32) -> Ptr {
    typed_call!(FAMILY, 0x009b_a4a0, constraint_construct(e, this));
    e.mem.set_u32(this.addr(), HINGE_VTABLE);
    let data = if cinfo != 0 { cinfo + 0x4 } else { 0 };
    typed_call!(
        crate::havok::FAMILY,
        0x00c8_9dd0,
        crate::havok::bhk_constraint::bhk_constraint_init(
            e,
            crate::word_as(this),
            crate::word_as(data)
        )
    );
    let count = e.mem.u32(HINGE_COUNT);
    e.mem.set_u32(HINGE_COUNT, count.wrapping_add(1));
    this
}

// Typed from 009ba4a0
pub fn constraint_construct(e: &mut Engine, this: Ptr) -> Ptr {
    typed_call!(
        crate::forms::FAMILY,
        0x004b_5120,
        crate::forms::lifecycle::globalfunc_destruct(e, crate::word_as(this))
    );
    e.mem.set_u32(this.addr(), CONSTRAINT_VTABLE);
    let count = e.mem.u32(CONSTRAINT_COUNT);
    e.mem.set_u32(CONSTRAINT_COUNT, count.wrapping_add(1));
    this
}
