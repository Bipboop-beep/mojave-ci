//! `fallout/ai/run_008caa70` (the Xbox PDB's source unit), part 1: the small leaves of
//! `ArrowProjectile`'s code and of the `MobileObject` base it builds on - the copy constructor,
//! the two base constructors and the clear, the critical-section forwarder, the word setters and
//! getters, the collision record's constructor, the two-word forwarder, and the cached collision
//! layer. Runs on main and on the AI threads like the rest of the family; none of these compute a
//! float.

use super::FAMILY;
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::x87::{
    x87_add, x87_div, x87_load32, x87_m32, x87_mul, x87_quiet, x87_quiet_bits, x87_store32, x87_sub,
};
use engine_core::{args, typed_call, Engine};

/// The word [`cached_layer`] caches the layer in.
const CACHED_LAYER_WORD: u32 = 0x011d_fc9c;
const FORWARD_SECOND: u32 = 0x004a_3f10;

// Typed from 008caa70
/// Copies the three words at `source` to `this` (a 12-byte copy constructor). Returns `this`.
pub fn copy_three_words(e: &mut Engine, this: Ptr, source: Ptr) -> Ptr {
    for i in 0..3 {
        let word = e.mem.u32(source.addr() + 4 * i);
        e.mem.set_u32(this.addr() + 4 * i, word);
    }
    this
}

// Typed from 008caab0
/// Runs the base constructor `0044fae0` on `this`, then clears the words at +0x44 and +0x40.
/// Returns `this`.
pub fn construct_base(e: &mut Engine, this: Ptr) -> Ptr {
    typed_call!(
        crate::forms::FAMILY,
        0x0044_fae0,
        crate::forms::lifecycle::initialize_critical_section_construct(e, crate::word_as(this))
    );
    e.mem.set_u32(this.addr() + 0x44, 0);
    e.mem.set_u32(this.addr() + 0x40, 0);
    this
}

// Typed from 008caae0
/// Clears the word at +0xc. Returns `this`.
pub fn clear_word_c(e: &mut Engine, this: Ptr) -> Ptr {
    e.mem.set_u32(this.addr() + 0xc, 0);
    this
}

// Typed from 008cab00
/// A forwarder: it hands `this` to `0044fb00`, which calls the import slot `00fdf058`
/// (`DeleteCriticalSection`) on it.
pub fn delete_critical_section(e: &mut Engine, this: Ptr) {
    typed_call!(
        crate::dispatch::FAMILY,
        0x0044_fb00,
        crate::dispatch::forward::forward_delete_critical_section(e, crate::word_as(this))
    );
}

// Typed from 008cc6d0
/// Stores `value` in the word at +0x8C.
pub fn set_word_8c(e: &mut Engine, this: Ptr, value: u32) {
    e.mem.set_u32(this.addr() + 0x8c, value);
}

// Typed from 008cc730
/// Does nothing with `this` and its four stack words.
pub fn nothing(_e: &mut Engine, _this: Ptr, _a: u32, _b: u32, _c: u32, _d: u32) {}

// Typed from 008cdd90
/// The word at +0xA8 (the arrow's enchantment).
pub fn word_at_a8(e: &mut Engine, this: Ptr) -> u32 {
    e.mem.u32(this.addr() + 0xa8)
}

// Typed from 008cc6f0
/// The collision record's constructor: constructs in place the point (+4), the normal (+0x10),
/// the velocity (+0x1C) and the rotation (+0x30). Returns `this`.
pub fn construct_collision_record(e: &mut Engine, this: Ptr) -> Ptr {
    for offset in [0x04, 0x10, 0x1c, 0x30] {
        typed_call!(
            leaf::FAMILY,
            0x0068_15c0,
            leaf::same_word(e, this.addr() + offset)
        );
    }
    this
}

// Typed from 008cd6a0
/// Forwards `first` to `00cb2d90` on `this` and `second` to `004a3f10` on `this + 0x30`.
pub fn forward_two_words(e: &mut Engine, this: Ptr, first: u32, second: u32) {
    typed_call!(
        crate::havok::FAMILY,
        0x00cb_2d90,
        crate::havok::maths::rotation_from_quaternion(
            e,
            crate::word_as(this),
            crate::word_as(first)
        )
    );
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_3f10,
        crate::cell_refs::decal_picks::fn_004a3f10(
            e,
            crate::word_as(this.addr() + 0x30),
            crate::word_as(second)
        )
    );
}

// Typed from 008cddb0
pub fn cached_layer(e: &mut Engine) -> u32 {
    if e.mem.u32(CACHED_LAYER_WORD) == 0 {
        let value = typed_call!(
            crate::scripts::FAMILY,
            0x005d_be10,
            crate::scripts::methods::tesscriptfunctions_initialize_globals_counter(e)
        );
        e.mem.set_u32(CACHED_LAYER_WORD, value);
    }
    e.mem.u32(CACHED_LAYER_WORD)
}

// ---- `ArrowProjectile`'s fields (Xbox PDB names, PC offsets 0x10 below the PDB's) ----

/// `pCurrentProcess` (Xbox PDB +0x78): the process.
const PROCESS: u32 = 0x68;
/// `pShooter` (Xbox PDB +0xB4).
const SHOOTER: u32 = 0xa4;
/// `psCollisionData` (Xbox PDB +0x98): the collision record.
const COLLISION: u32 = 0x88;
/// `eState` (Xbox PDB +0x9C).
const STATE: u32 = 0x8c;
/// `DeltaS` (Xbox PDB +0xC4, an `NiPoint3`).
const DELTA: u32 = 0xb4;
/// `bNeedsFinishInitLoadGame`, `bAddedToInventory` and `bPostForce`.
const NEEDS_FINISH_INIT_LOAD_GAME: u32 = 0xc0;
const ADDED_TO_INVENTORY: u32 = 0xc1;
const POST_FORCE: u32 = 0xc3;
/// `iLoadGameFlags`.
const LOAD_GAME_FLAGS: u32 = 0xc4;
/// `ArrowProjectile`'s two vtables (primary at +0, the second at +0x18).
const VTABLE: u32 = 0x0108_5954;
const VTABLE_2: u32 = 0x0108_5948;
/// `ArrowProjectile::iArrowCount`: the constructor adds one, the destructor takes one.
const ARROW_COUNT: u32 = 0x011d_fc98;

/// The collision record's fields (`ArrowProjectile::CollisionInfo`): type, collidee and closest
/// object.
const COLLISION_TYPE: u32 = 0x00;
const COLLISION_COLLIDEE: u32 = 0x28;
const COLLISION_CLOSEST_OBJECT: u32 = 0x2c;

const HIGH_PROCESS_CONSTRUCT: u32 = 0x008d_7510;

/// The process lists object (`011e0e80`) and the list `004610f0` gives on it.
const PROCESS_LISTS: u32 = 0x011e_0e80;
/// `004b5260`: the first collision object of a node.
/// `TESObjectREFR::Set3D` (`005702e0`): `(this, node, flag)`.
const SET_3D: u32 = 0x0057_02e0;
/// The data handler word (`011c3f2c`).
const DATA_HANDLER: u32 = 0x011c_3f2c;

// Typed from 008cab20
pub fn construct(e: &mut Engine, this: Ptr) -> Ptr {
    let at = this.addr();
    typed_call!(
        super::FAMILY,
        0x0092_eb50,
        super::mobile_object::constructor(e, crate::word_as(this))
    );
    e.mem.set_u32(at, VTABLE);
    e.mem.set_u32(at + 0x18, VTABLE_2);
    typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, at + DELTA));
    typed_call!(crate::forms::FAMILY, 0x0046_a010, crate::forms::methods::tesdatahandler_clear_offset(e, crate::word_as(this), 1u8); words this, 1u32);
    let block = typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, 0x46cu32)
    )
    .addr();
    let process = if block == 0 {
        0
    } else {
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x008d_7510,
            crate::ai::high_process::high_process_high_process(e, crate::word_as(block))
        )
        .addr()
    };
    e.mem.set_u32(at + PROCESS, process);
    e.mem.set_u32(at + COLLISION, 0);
    e.mem.set_u8(at + NEEDS_FINISH_INIT_LOAD_GAME, 0);
    e.mem.set_u32(at + LOAD_GAME_FLAGS, 0);
    e.mem.set_u8(at + ADDED_TO_INVENTORY, 0);
    e.mem.set_u8(at + POST_FORCE, 0);
    let count = e.mem.u32(ARROW_COUNT);
    e.mem.set_u32(ARROW_COUNT, count.wrapping_add(1));
    this
}

// Typed from 008cac60
pub fn destroy(e: &mut Engine, this: Ptr) {
    let at = this.addr();
    e.mem.set_u32(at, VTABLE);
    e.mem.set_u32(at + 0x18, VTABLE_2);
    let count = e.mem.u32(ARROW_COUNT);
    e.mem.set_u32(ARROW_COUNT, count.wrapping_sub(1));

    let list = typed_call!(
        crate::forms::FAMILY,
        0x0046_10f0,
        crate::forms::unplaced_members::member_70(e, crate::word_as(PROCESS_LISTS))
    );
    if list != 0 {
        e.with_stack(4, |e, item| {
            e.mem.set_u32(item.addr(), at);
            engine_core::typed_call!(
                crate::ai::FAMILY,
                0x0090_5330,
                crate::ai::combat_behavior::remove_list_item_by_pointer(
                    e,
                    crate::word_as(list),
                    crate::word_as(item)
                )
            );
        });
    }

    let node = typed_call!(
        crate::dispatch::FAMILY,
        0x0043_fcd0,
        crate::dispatch::scene::reference_3d(e, crate::word_as(this))
    )
    .addr();
    if node != 0 {
        let record = e.mem.u32(at + COLLISION);
        if record != 0 && e.mem.u32(record + COLLISION_TYPE) == 1 {
            let object = { let arg0 = node; engine_core::typed_call!(crate::forms::FAMILY, 0x004b_5260, crate::forms::impact_records::find_first_collision_object(e, crate::word_as(arg0)); registers arg0) }.u32();
            let body = if object == 0 {
                0
            } else {
                typed_call!(
                    crate::distant_terrain::FAMILY,
                    0x006f_a820,
                    crate::distant_terrain::runs::held_at_10(e, crate::word_as(object))
                )
            };
            if body != 0 {
                e.with_stack(0x10, |e, point| {
                    typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, point));
                    e.vcall(body, 0xf0, &args![point]);
                    let record = e.mem.u32(at + COLLISION);
                    let closest = e.mem.u32(record + COLLISION_CLOSEST_OBJECT);
                    engine_core::typed_call!(
                        crate::env::FAMILY,
                        0x0062_ab60,
                        crate::env::balance::dislodge(
                            e,
                            crate::word_as(point),
                            crate::word_as(closest)
                        )
                    );
                });
            }
        }
    }

    if e.mem.u8(at + NEEDS_FINISH_INIT_LOAD_GAME) == 0 {
        let record = e.mem.u32(at + COLLISION);
        if record != 0
            && e.mem.u32(record + COLLISION_TYPE) == 0
            && e.mem.u32(record + COLLISION_COLLIDEE) != 0
        {
            let collidee = e.mem.u32(record + COLLISION_COLLIDEE);
            if e.vcall(collidee, 0x100, &[]).bool() {
                let collidee = e.mem.u32(e.mem.u32(at + COLLISION) + COLLISION_COLLIDEE);
                if collidee != 0
                    && typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, collidee)) != 0
                {
                    let process =
                        typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, collidee));
                    e.vcall(process, 0x6a8, &args![this]);
                }
            }
        }
    }

    let record = e.mem.u32(at + COLLISION);
    typed_call!(
        crate::draw_f::FAMILY,
        0x0040_1030,
        crate::draw_f::memory::operator_delete(e, crate::word_as(record))
    );
    e.call(SET_3D, &args![this, 0u32, 1u32]);
    let data_handler = e.mem.u32(DATA_HANDLER);
    if !(typed_call!(
        crate::extra_data::FAMILY,
        0x0042_26e0,
        crate::extra_data::followers::clearing_data(e, crate::word_as(data_handler))
    ) != 0)
    {
        typed_call!(
            super::FAMILY,
            0x0092_ed60,
            super::mobile_object::clean_up_other_mobile_objects(e, crate::word_as(this), 0u8)
        );
    }
    typed_call!(
        super::FAMILY,
        0x0092_ec40,
        super::mobile_object::destructor(e, crate::word_as(this))
    );
}

// Typed from 008cac30
/// The scalar deleting destructor: [`destroy`], then `operator delete(this)` when bit 0 of
/// `flags` is set. Returns `this`.
pub fn delete_this(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x008c_ac60, destroy(e, this));
    if flags & 1 != 0 {
        typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, crate::word_as(this))
        );
    }
    this
}

/// The collision record's point, normal, velocity and rotation.
const COLLISION_POINT: u32 = 0x04;
const COLLISION_NORMAL: u32 = 0x10;
const COLLISION_VELOCITY: u32 = 0x1c;
const COLLISION_ROTATION: u32 = 0x30;
/// Size of the PC collision record (`operator new(0x54)`).
const COLLISION_SIZE: u32 = 0x54;
/// The nine floats at `011a9448` (an identity matrix in the file's data) and the three-float
/// zero vector at `011f426c`.
const IDENTITY_ROTATION: u32 = 0x011a_9448;
const ZERO_POINT: u32 = 0x011f_426c;
/// `float` `FLT_MAX` at `01085910`.
const FLOAT_MAX: u32 = 0x0108_5910;
/// The player's arrow speed field.
const SPEED: u32 = 0x98;

/// The forward axis vector at `011a9478` (0, 1, 0 in the file's data).
const FORWARD_AXIS: u32 = 0x011a_9478;
/// The frame timer object `0084d030` reads (`011f6394`).
const FRAME_TIMER: u32 = 0x011f_6394;

/// The kinds (`006205a0`, `00457880`) for which the arrow takes the bounce path: the exe's byte
/// map sends 0, 3, 5, 10, 11, 13 and 15 there and every other kind up to 15 past it.
fn takes_bounce_path(kind: u32) -> bool {
    matches!(kind, 0 | 3 | 5 | 10 | 11 | 13 | 15)
}

/// `count` words copied from `source` to `destination`, first to last.
pub(crate) fn copy_words(e: &mut Engine, destination: u32, source: u32, count: u32) {
    for i in 0..count {
        let word = e.mem.u32(source + 4 * i);
        e.mem.set_u32(destination + 4 * i, word);
    }
}

/// The collision record of the arrow (`psCollisionData`).
fn collision(e: &Engine, this: Ptr) -> u32 {
    e.mem.u32(this.addr() + COLLISION)
}

/// A new collision record: `operator new(0x54)`, constructed by `008cc6f0` when the allocation
/// succeeded (null otherwise), stored in `psCollisionData`.
fn new_collision(e: &mut Engine, this: Ptr) -> u32 {
    let block = typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, crate::word_as(COLLISION_SIZE))
    )
    .addr();
    let record = if block == 0 {
        0
    } else {
        typed_call!(
            FAMILY,
            0x008c_c6f0,
            construct_collision_record(e, Ptr::new(block))
        )
        .addr()
    };
    e.mem.set_u32(this.addr() + COLLISION, record);
    record
}

/// The start shared by the record builders (`008cba30`, `008cc740`, `008ccce0`, `008ccfb0`):
/// with a character controller, the record's velocity becomes the controller's linear
/// velocity, or, when that vector's length equals `-FLT_MAX`, the forward axis scaled by the
/// speed and turned by the arrow's 3D (when it has one).
fn take_controller_velocity(e: &mut Engine, this: Ptr) {
    if typed_call!(
        super::FAMILY,
        0x0093_06d0,
        super::mobile_object::char_controller(e, crate::word_as(this))
    ) == 0
    {
        return;
    }
    let controller = typed_call!(
        super::FAMILY,
        0x0093_06d0,
        super::mobile_object::char_controller(e, crate::word_as(this))
    );
    let velocity = typed_call!(
        crate::magic::FAMILY,
        0x0080_7080,
        crate::magic::bhk_character_listener_spell::bhk_character_proxy_get_hk_linear_velocity(
            e,
            crate::word_as(controller)
        )
    );
    e.with_stack(0x38, |e, locals| {
        let vector = locals.addr();
        let prepared = vector + 0x10;
        let scaled = vector + 0x20;
        let turned = vector + 0x2c;
        typed_call!(
            crate::dispatch::FAMILY,
            0x004a_3c90,
            crate::dispatch::math::copy_16(e, crate::word_as(vector), crate::word_as(velocity))
        );
        let prepared = typed_call!(
            crate::cell_refs::FAMILY,
            0x0045_8700,
            crate::cell_refs::tes_p2::fn_00458700(
                e,
                crate::word_as(vector),
                crate::word_as(prepared),
                crate::word_as(0u32)
            )
        )
        .addr();
        let length = f64::from(typed_call!(
            crate::cell_refs::FAMILY,
            0x0045_86d0,
            crate::cell_refs::tes_p2::fn_004586d0(e, crate::word_as(prepared))
        ));
        let lowest = -x87_load32(e.mem.u32(FLOAT_MAX));
        if lowest == length {
            let node = e.vcall(this.addr(), 0x1d0, &[]).u32();
            if node != 0 {
                let speed = x87_quiet_bits(e.mem.u32(this.addr() + SPEED));
                let along = typed_call!(
                    crate::dispatch::FAMILY,
                    0x0045_bb20,
                    crate::dispatch::math::times(
                        e,
                        crate::word_as(FORWARD_AXIS),
                        crate::word_as(scaled),
                        crate::word_as(speed)
                    )
                )
                .addr();
                let node = e.vcall(this.addr(), 0x1d0, &[]).u32();
                let rotation = typed_call!(
                    crate::forms::FAMILY,
                    0x0046_1130,
                    crate::forms::unplaced_members::member_68(e, crate::word_as(node))
                );
                let result = typed_call!(
                    crate::dispatch::FAMILY,
                    0x004b_4500,
                    crate::dispatch::math::rotate(
                        e,
                        crate::word_as(rotation),
                        crate::word_as(turned),
                        crate::word_as(along)
                    )
                )
                .addr();
                let record = collision(e, this);
                copy_words(e, record + COLLISION_VELOCITY, result, 3);
            }
        } else {
            let record = collision(e, this);
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0045_8620,
                crate::cell_refs::tes_p2::fn_00458620(
                    e,
                    crate::word_as(record + COLLISION_VELOCITY),
                    crate::word_as(vector)
                )
            );
        }
    });
}

// Typed from 008cb380
pub fn frame_time_step(e: &mut Engine, this: Ptr, _unused: u32) {
    let seconds = typed_call!(
        crate::scripts::FAMILY,
        0x0084_d030,
        crate::scripts::run::float_at_c(e, crate::word_as(FRAME_TIMER))
    );
    e.vcall(this.addr(), 0x2f8, &args![x87_store32(seconds)]);
}

// Typed from 008ccfb0
pub fn fall(e: &mut Engine, this: Ptr, collidee: Ptr) {
    let at = this.addr();
    if e.mem.u32(at + COLLISION) != 0 {
        let record = e.mem.u32(at + COLLISION);
        e.mem.set_u32(record + COLLISION_TYPE, 4);
    } else {
        let record = new_collision(e, this);
        e.mem.set_u32(record + COLLISION_TYPE, 4);
        let record = e.mem.u32(at + COLLISION);
        e.mem.set_u32(record + COLLISION_CLOSEST_OBJECT, 0);
        let record = e.mem.u32(at + COLLISION);
        e.mem.set_u32(record + COLLISION_COLLIDEE, collidee.addr());
        let record = e.mem.u32(at + COLLISION);
        copy_words(e, record + COLLISION_NORMAL, ZERO_POINT, 3);
        let record = e.mem.u32(at + COLLISION);
        copy_words(e, record + COLLISION_POINT, ZERO_POINT, 3);
        let record = e.mem.u32(at + COLLISION);
        copy_words(e, record + COLLISION_ROTATION, IDENTITY_ROTATION, 9);
        let record = e.mem.u32(at + COLLISION);
        copy_words(e, record + COLLISION_VELOCITY, ZERO_POINT, 3);
        take_controller_velocity(e, this);
    }
    e.mem.set_u32(at + STATE, 1);
}

// Typed from 008ccce0
pub fn bounce(e: &mut Engine, this: Ptr, point: Ptr, normal: Ptr) {
    let at = this.addr();
    if e.mem.u32(at + COLLISION) != 0 {
        if typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_9090,
            crate::cell_refs::operations::multi_bound_marker_data_differs(
                e,
                crate::word_as(normal),
                crate::word_as(ZERO_POINT)
            )
        ) {
            let record = e.mem.u32(at + COLLISION);
            copy_words(e, record + COLLISION_NORMAL, normal.addr(), 3);
        }
        if typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_9090,
            crate::cell_refs::operations::multi_bound_marker_data_differs(
                e,
                crate::word_as(point),
                crate::word_as(ZERO_POINT)
            )
        ) {
            let record = e.mem.u32(at + COLLISION);
            copy_words(e, record + COLLISION_POINT, point.addr(), 3);
        }
        let record = e.mem.u32(at + COLLISION);
        e.mem.set_u32(record + COLLISION_TYPE, 3);
        let record = e.mem.u32(at + COLLISION);
        e.mem.set_u32(record + COLLISION_COLLIDEE, 0);
        return;
    }
    let record = new_collision(e, this);
    e.mem.set_u32(record + COLLISION_TYPE, 3);
    let record = e.mem.u32(at + COLLISION);
    e.mem.set_u32(record + COLLISION_CLOSEST_OBJECT, 0);
    let record = e.mem.u32(at + COLLISION);
    e.mem.set_u32(record + COLLISION_COLLIDEE, 0);
    let record = e.mem.u32(at + COLLISION);
    copy_words(e, record + COLLISION_NORMAL, normal.addr(), 3);
    let record = e.mem.u32(at + COLLISION);
    copy_words(e, record + COLLISION_POINT, point.addr(), 3);
    let record = e.mem.u32(at + COLLISION);
    copy_words(e, record + COLLISION_ROTATION, IDENTITY_ROTATION, 9);
    let record = e.mem.u32(at + COLLISION);
    copy_words(e, record + COLLISION_VELOCITY, ZERO_POINT, 3);
    take_controller_velocity(e, this);
    e.mem.set_u32(at + STATE, 1);
}

const SETTING_BOUNCE_SPEED: u32 = 0x011c_e1dc;
const SETTING_BOUNCE_SPIN: u32 = 0x011c_edac;

/// The save/load game object (`011de45c`) and its test (`0047c850`).
const SAVE_LOAD_GAME: u32 = 0x011d_e45c;

/// `double` 0.0, 2.0 at `01012060` and `01011590`, and `float` -1.0, 2.0 at `01012054`,
/// `010162c0`.
const DOUBLE_ZERO: u32 = 0x0101_2060;
const DOUBLE_HALF: u32 = 0x0101_1588;
const DOUBLE_TWO: u32 = 0x0101_1590;
const FLOAT_MINUS_ONE: u32 = 0x0101_2054;
const FLOAT_TWO: u32 = 0x0101_62c0;

/// `mobileObject_RemoveHavokFromWorld`-style helpers the handler calls: `0062bc10` on the node,
/// `00450b80(0)` (the shadow scene node), `00b5b1c0` and `00b5eeb0` (attach and detach),
/// `00573ed0` (wake a collision object).
/// `005b5e40`: prints the message whose address it gets.
const PRINT_MESSAGE: u32 = 0x005b_5e40;
/// The messages at `01085c5c`, `01085c90` and `01085cf0`.
const MESSAGE_NO_COLLISION_DATA: u32 = 0x0108_5c5c;
const MESSAGE_NO_ACTOR: u32 = 0x0108_5c90;
const MESSAGE_NO_REFERENCE: u32 = 0x0108_5cf0;

/// `00575830`: sets a reference's location.
const SET_LOCATION_ON_REFERENCE: u32 = 0x0057_5830;

const SET_LINEAR_VELOCITY: u32 = 0x0056_15d0;

const SET_ANGULAR_VELOCITY: u32 = 0x0056_1630;

/// `__RTDynamicCast` and the descriptors of `TESObjectREFR` and `Actor`.
const RT_DYNAMIC_CAST: u32 = 0x00ec_43fb;
const REFERENCE_TYPE: u32 = 0x0118_41cc;
const ACTOR_TYPE: u32 = 0x0118_46d4;

// Typed from 008cd210
/// Applies the collision record: without one, false. Without a collision object on the
/// arrow's 3D the message `"AI: No collision data was found on this arrow"` is printed, the
/// record freed and false returned. Otherwise the record's type picks the handler (0
/// [`hit_actor`], 1 [`hit_reference`], 2 [`hit_ground`], 3 [`hit_bounce`], 4 [`hit_fall`], each
/// with the object's rigid body; another type does nothing and counts as false); when it fails
/// the record is freed and the state set to 0. Returns the handler's result.
pub fn apply_collision(e: &mut Engine, this: Ptr) -> bool {
    let at = this.addr();
    if e.mem.u32(at + COLLISION) == 0 {
        return false;
    }
    let object = if e.vcall(at, 0x1d0, &[]).u32() == 0 {
        0
    } else {
        let node = e.vcall(at, 0x1d0, &[]).u32();
        { let arg0 = node; engine_core::typed_call!(crate::forms::FAMILY, 0x004b_5260, crate::forms::impact_records::find_first_collision_object(e, crate::word_as(arg0)); registers arg0) }.u32()
    };
    if object == 0 {
        e.call(PRINT_MESSAGE, &args![MESSAGE_NO_COLLISION_DATA]);
        let record = e.mem.u32(at + COLLISION);
        typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, crate::word_as(record))
        );
        e.mem.set_u32(at + COLLISION, 0);
        return false;
    }
    let body = Ptr::new(typed_call!(
        crate::distant_terrain::FAMILY,
        0x006f_a820,
        crate::distant_terrain::runs::held_at_10(e, crate::word_as(object))
    ));
    let result = match e.mem.u32(e.mem.u32(at + COLLISION) + COLLISION_TYPE) {
        0 => typed_call!(FAMILY, 0x008c_d390, hit_actor(e, this, body)),
        1 => typed_call!(FAMILY, 0x008c_d520, hit_reference(e, this, body)),
        2 => typed_call!(FAMILY, 0x008c_d6d0, hit_ground(e, this, body)),
        3 => typed_call!(FAMILY, 0x008c_d780, hit_bounce(e, this, body)),
        4 => typed_call!(FAMILY, 0x008c_daf0, hit_fall(e, this, body)),
        _ => false,
    };
    if !result {
        let record = e.mem.u32(at + COLLISION);
        if record != 0 {
            typed_call!(
                crate::draw_f::FAMILY,
                0x0040_1030,
                crate::draw_f::memory::operator_delete(e, crate::word_as(record))
            );
            e.mem.set_u32(at + COLLISION, 0);
        }
        e.mem.set_u32(at + STATE, 0);
    }
    result
}

// Typed from 008cd390
/// Collision type 0 (the record `008cba30` builds for an actor): the arrow's own
/// physics stops (slot 0x2A0) and, when the collidee passes slot 0x100 and the record has a
/// bone, the arrow's 3D is taken out of the world, placed at the record's point and rotation,
/// scaled by `009cdae0(3D) / 008d01e0(bone)`, moved from the shadow scene node (`00450b80(0)`)
/// under the bone (slot 0xDC) and back, and the collidee's process told (slot 0x6A4). Without
/// a bone: false. Without an actor collidee: the message `"AI: An arrow thinks it is colliding
/// with an Actor, ..."` and false. `body` (`RET 4`) is not read.
pub fn hit_actor(e: &mut Engine, this: Ptr, _body: Ptr) -> bool {
    let at = this.addr();
    let node = e.vcall(at, 0x1d0, &[]).u32();
    e.vcall(at, 0x2a0, &[]);
    let collidee = e.mem.u32(e.mem.u32(at + COLLISION) + COLLISION_COLLIDEE);
    if collidee == 0 || !e.vcall(collidee, 0x100, &[]).bool() {
        e.call(PRINT_MESSAGE, &args![MESSAGE_NO_ACTOR]);
        return false;
    }
    let bone = e
        .mem
        .u32(e.mem.u32(at + COLLISION) + COLLISION_CLOSEST_OBJECT);
    if bone == 0 {
        return false;
    }
    typed_call!(
        crate::havok::FAMILY,
        0x00c6_9ee0,
        crate::havok::display_streams::bhk_world_remove_objects(
            e,
            crate::word_as(node),
            crate::word_as(1u32),
            crate::word_as(0u32)
        )
    );
    engine_core::typed_call!(
        crate::env::FAMILY,
        0x0062_bc10,
        crate::env::collision::remove_havok(e, crate::word_as(node))
    );
    let point = e.mem.u32(at + COLLISION) + COLLISION_POINT;
    typed_call!(
        crate::animation::FAMILY,
        0x0044_0460,
        crate::animation::bone::set_translate(e, crate::word_as(node), crate::word_as(point))
    );
    let rotation = e.mem.u32(at + COLLISION) + COLLISION_ROTATION;
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_fa80,
        crate::cell_refs::reference_lifecycle::modelloader_initialize_count(
            e,
            crate::word_as(node),
            crate::word_as(rotation)
        )
    );
    let own = f64::from(typed_call!(
        super::FAMILY,
        0x009c_dae0,
        super::fields::combatprocedureattackmelee_read_f32_at_64(e, crate::word_as(node))
    ));
    let other = f64::from(typed_call!(
        FAMILY,
        0x008d_01e0,
        super::run_008cfbc0::speed(e, Ptr::new(bone))
    ));
    let scale = x87_store32(x87_div(own, other));
    typed_call!(
        crate::animation::FAMILY,
        0x0044_0490,
        crate::animation::bone::set_scale(
            e,
            crate::word_as(node),
            crate::word_as(x87_quiet_bits(scale))
        )
    );
    let shadow = typed_call!(
        crate::multibound::FAMILY,
        0x0045_0b80,
        crate::multibound::getters::shadow_scene_node(e, 0u32)
    );
    typed_call!(
        crate::scene_node::FAMILY,
        0x00b5_b1c0,
        crate::scene_node::lists::remove_object(e, crate::word_as(shadow), crate::word_as(node))
    );
    e.vcall(bone, 0xdc, &args![node, 1u32]);
    typed_call!(
        crate::cell_refs::FAMILY,
        0x00b5_eeb0,
        crate::cell_refs::lighting::add_object(e, crate::word_as(shadow), crate::word_as(node))
    );
    let collidee = e.mem.u32(e.mem.u32(at + COLLISION) + COLLISION_COLLIDEE);
    if collidee != 0 && typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, collidee)) != 0 {
        let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, collidee));
        e.vcall(process, 0x6a4, &args![this]);
    }
    true
}

// Typed from 008cd520
/// Collision type 1 (a reference, as the exe's message calls it): the arrow's physics stops
/// (slot 0x2A0); without a collidee the message `"AI: An arrow thinks it is colliding with an
/// Reference, ..."` and false; without a collision object on the record's bone, false.
/// Otherwise the arrow's 3D gets motion 4, `body` takes the filter built from (6, the upper
/// half of the hit body's filter, 0), its low 7 bits set to 0xF unless the hit body's are 4, the
/// arrow joins the list `004610f0` gives on the process lists, and when `body` is not null and
/// the hit body's dynamic mass is above zero, `body`'s velocity (slot 0xF0) goes to `0062a7e0`
/// with the bone. Returns true.
pub fn hit_reference(e: &mut Engine, this: Ptr, body: Ptr) -> bool {
    let at = this.addr();
    e.vcall(at, 0x2a0, &[]);
    if e.mem.u32(e.mem.u32(at + COLLISION) + COLLISION_COLLIDEE) == 0 {
        e.call(PRINT_MESSAGE, &args![MESSAGE_NO_REFERENCE]);
        return false;
    }
    let bone = e
        .mem
        .u32(e.mem.u32(at + COLLISION) + COLLISION_CLOSEST_OBJECT);
    let object = { let arg0 = bone; engine_core::typed_call!(crate::forms::FAMILY, 0x004b_5260, crate::forms::impact_records::find_first_collision_object(e, crate::word_as(arg0)); registers arg0) }.u32();
    if object == 0 {
        return false;
    }
    let hit_body = typed_call!(
        crate::distant_terrain::FAMILY,
        0x006f_a820,
        crate::distant_terrain::runs::held_at_10(e, crate::word_as(object))
    );
    let node = e.vcall(at, 0x1d0, &[]).u32();
    typed_call!(
        crate::havok::FAMILY,
        0x00c6_a350,
        crate::havok::display_streams::bhk_world_set_motion(
            e,
            crate::word_as(node),
            crate::word_as(4u32),
            crate::word_as(1u32),
            crate::word_as(0u32),
            crate::word_as(1u32)
        )
    );
    e.with_stack(0x40, |e, frame| {
        let local = |offset: u32| frame.addr() + 0x40 - offset;
        let hit_filter = typed_call!(
            crate::dispatch::FAMILY,
            0x0043_b4f0,
            crate::dispatch::scene::loaded_3d(
                e,
                crate::word_as(hit_body),
                crate::word_as(local(0x14))
            )
        )
        .addr();
        let layer = typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_3a20,
            crate::cell_refs::methods::bgsdecalmanager_get_shift(e, crate::word_as(hit_filter))
        );
        let filter = local(0x18);
        typed_call!(
            crate::havok::FAMILY,
            0x0062_2290,
            crate::havok::cell_mopp::pack3(
                e,
                crate::word_as(filter),
                6u32,
                crate::word_as(layer),
                0u32
            )
        );
        let hit_filter = typed_call!(
            crate::dispatch::FAMILY,
            0x0043_b4f0,
            crate::dispatch::scene::loaded_3d(
                e,
                crate::word_as(hit_body),
                crate::word_as(local(0x1c))
            )
        )
        .addr();
        if typed_call!(
            crate::havok::FAMILY,
            0x0043_b4d0,
            crate::havok::filter::layer_of(e, crate::word_as(hit_filter))
        ) != 4
        {
            typed_call!(
                crate::cell_refs::FAMILY,
                0x004a_39f0,
                crate::cell_refs::methods::bgsdecalmanager_set_mask(
                    e,
                    crate::word_as(filter),
                    0xfu32
                )
            );
        }
        let word = e.mem.u32(filter);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x0062_6cb0,
            crate::havok::melee_casters::apply_filter(
                e,
                crate::word_as(body),
                crate::word_as(word)
            )
        );
        let list = typed_call!(
            crate::forms::FAMILY,
            0x0046_10f0,
            crate::forms::unplaced_members::member_70(e, crate::word_as(PROCESS_LISTS))
        );
        if list != 0 {
            let item = local(0x24);
            e.mem.set_u32(item, at);
            crate::forms::unplaced_a_005::prepend(e, list, item);
        }
        if !body.is_null() {
            let mass = engine_core::typed_call!(
                crate::env::FAMILY,
                0x0062_ab20,
                crate::env::shape::dynamic_mass(e, crate::word_as(hit_body))
            );
            if mass > e.mem.f64(DOUBLE_ZERO) {
                let velocity = local(0x40);
                typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, velocity));
                e.vcall(body.addr(), 0xf0, &args![velocity]);
                let bone = e
                    .mem
                    .u32(e.mem.u32(at + COLLISION) + COLLISION_CLOSEST_OBJECT);
                engine_core::typed_call!(
                    crate::env::FAMILY,
                    0x0062_a7e0,
                    crate::env::balance::lodge(e, crate::word_as(velocity), crate::word_as(bone))
                );
            }
        }
    });
    true
}

// Typed from 008cd6d0
/// Collision type 2 (the record `008cc740` builds): the arrow's physics stops (slot 0x2A0),
/// its 3D and location go to the record's point, and `body`'s filter gets the low bits 0xF and
/// `00810f90(0)`, then the filter built from (0xF, [`cached_layer`], 0). Returns true.
pub fn hit_ground(e: &mut Engine, this: Ptr, body: Ptr) -> bool {
    let at = this.addr();
    e.vcall(at, 0x2a0, &[]);
    let point = e.mem.u32(at + COLLISION) + COLLISION_POINT;
    let node = e.vcall(at, 0x1d0, &[]).u32();
    typed_call!(
        crate::animation::FAMILY,
        0x0044_0460,
        crate::animation::bone::set_translate(e, crate::word_as(node), crate::word_as(point))
    );
    let point = e.mem.u32(at + COLLISION) + COLLISION_POINT;
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_5830,
        crate::cell_refs::object_refr_p4::tes_object_refr_set_location_on_reference(
            e,
            crate::word_as(this),
            crate::word_as(point)
        )
    );
    e.with_stack(8, |e, frame| {
        let filter = frame.addr() + 4;
        let fresh = frame.addr();
        typed_call!(
            crate::dispatch::FAMILY,
            0x0043_b4f0,
            crate::dispatch::scene::loaded_3d(e, crate::word_as(body), crate::word_as(filter))
        );
        typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_39f0,
            crate::cell_refs::methods::bgsdecalmanager_set_mask(e, crate::word_as(filter), 0xfu32)
        );
        typed_call!(
            crate::magic::FAMILY,
            0x0081_0f90,
            crate::magic::magic_ball_projectile::fn_00810f90(e, crate::word_as(filter), 0u8)
        );
        let word = e.mem.u32(filter);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x0062_6cb0,
            crate::havok::melee_casters::apply_filter(
                e,
                crate::word_as(body),
                crate::word_as(word)
            )
        );
        let group = typed_call!(FAMILY, 0x008c_ddb0, cached_layer(e));
        let made = typed_call!(
            crate::havok::FAMILY,
            0x0062_2290,
            crate::havok::cell_mopp::pack3(
                e,
                crate::word_as(fresh),
                0xfu32,
                crate::word_as(group),
                0u32
            )
        )
        .addr();
        let word = e.mem.u32(made);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x0062_6cb0,
            crate::havok::melee_casters::apply_filter(
                e,
                crate::word_as(body),
                crate::word_as(word)
            )
        );
    });
    true
}

// Typed from 008cd780
/// Collision type 3 (the record `008ccce0` builds): the arrow's physics stops (slot 0x2A0);
/// unless the save/load game's test (`0047c850`) holds, its 3D moves to the record's point and
/// is updated. Its 3D gets motion 1 and `body` the filter built from (4, [`cached_layer`], 0).
/// Unless that test holds again, `body` is sent off: the reflection of `-DeltaS` (normalized,
/// against the normalized record normal: `2 (n . d) n - d`, `0063c8a0`) times the bounce-speed
/// setting and the speed (`005615d0`), and a spin about the arrow's axes (`00561630`) from the
/// record normal in the 3D's space (`|z|` replaced by `|y| * 00631070(z)` when below `|y|`, `y`
/// zeroed, normalized) times the bounce-spin setting. Last the 3D's collision object is woken
/// (`00573ed0(1)`). Returns true.
pub fn hit_bounce(e: &mut Engine, this: Ptr, body: Ptr) -> bool {
    let at = this.addr();
    e.vcall(at, 0x2a0, &[]);
    let save_load_game = e.mem.u32(SAVE_LOAD_GAME);
    if !typed_call!(
        crate::draw::FAMILY,
        0x0047_c850,
        crate::draw::shapes::answers_false(e, crate::word_as(save_load_game))
    ) {
        let point = e.mem.u32(at + COLLISION) + COLLISION_POINT;
        let node = e.vcall(at, 0x1d0, &[]).u32();
        typed_call!(
            crate::animation::FAMILY,
            0x0044_0460,
            crate::animation::bone::set_translate(e, crate::word_as(node), crate::word_as(point))
        );
        e.with_stack(0x10, |e, update| {
            typed_call!(
                crate::game_update::FAMILY,
                0x0043_d410,
                crate::game_update::frame::update_data_new(
                    e,
                    crate::word_as(update),
                    0.0f32,
                    0u8,
                    0u8
                )
            );
            let node = e.vcall(at, 0x1d0, &[]).u32();
            typed_call!(
                crate::scene::FAMILY,
                0x00a5_9c60,
                crate::scene::walk::update(e, crate::word_as(node), crate::word_as(update))
            );
        });
    }
    let node = e.vcall(at, 0x1d0, &[]).u32();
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
    e.with_stack(0xc0, |e, frame| {
        let local = |offset: u32| frame.addr() + 0xc0 - offset;
        let group = typed_call!(FAMILY, 0x008c_ddb0, cached_layer(e));
        let made = typed_call!(
            crate::havok::FAMILY,
            0x0062_2290,
            crate::havok::cell_mopp::pack3(
                e,
                crate::word_as(local(0x6c)),
                4u32,
                crate::word_as(group),
                0u32
            )
        )
        .addr();
        let word = e.mem.u32(made);
        engine_core::typed_call!(crate::havok::FAMILY,0x0062_6cb0,crate::havok::melee_casters::apply_filter(e,crate::word_as(body),crate::word_as(word)));
        let save_load_game = e.mem.u32(SAVE_LOAD_GAME);
        if typed_call!(
            crate::draw::FAMILY,
            0x0047_c850,
            crate::draw::shapes::answers_false(e, crate::word_as(save_load_game))
        ) {
            return;
        }
        let back = local(0x68);
        let minus_one = x87_quiet_bits(e.mem.u32(FLOAT_MINUS_ONE));
        typed_call!(
            crate::pathing::FAMILY,
            0x004a_3760,
            crate::pathing::point::scaled(
                e,
                crate::word_as(back),
                crate::word_as(minus_one),
                crate::word_as(at + DELTA)
            )
        );
        { let arg0 = back; engine_core::typed_call!(crate::forms::FAMILY, 0x0052_5340, crate::forms::impact_records::normalize_direction(e, crate::word_as(arg0)); registers arg0) };
        let normal = e.mem.u32(at + COLLISION) + COLLISION_NORMAL;
        { let arg0 = normal; engine_core::typed_call!(crate::forms::FAMILY, 0x0052_5340, crate::forms::impact_records::normalize_direction(e, crate::word_as(arg0)); registers arg0) };
        let normal = e.mem.u32(at + COLLISION) + COLLISION_NORMAL;
        let dot =
            typed_call!(leaf::FAMILY, 0x004b_6190, leaf::point3_dot(e, normal, back)).to_bits();
        let normal = e.mem.u32(at + COLLISION) + COLLISION_NORMAL;
        let along = typed_call!(
            crate::pathing::FAMILY,
            0x004a_3760,
            crate::pathing::point::scaled(
                e,
                crate::word_as(local(0x78)),
                crate::word_as(x87_quiet_bits(dot)),
                crate::word_as(normal)
            )
        )
        .addr();
        let rest = typed_call!(
            crate::pathing::FAMILY,
            0x0043_9ef0,
            crate::pathing::point::subtract(
                e,
                crate::word_as(along),
                crate::word_as(local(0x84)),
                crate::word_as(back)
            )
        )
        .addr();
        let two = x87_quiet_bits(e.mem.u32(FLOAT_TWO));
        typed_call!(
            crate::pathing::FAMILY,
            0x004a_3760,
            crate::pathing::point::scaled(
                e,
                crate::word_as(local(0x44)),
                crate::word_as(two),
                crate::word_as(rest)
            )
        );
        typed_call!(
            crate::pathing::FAMILY,
            0x0063_c8a0,
            crate::pathing::point::add_to(e, crate::word_as(back), crate::word_as(local(0x44)))
        );
        let setting = typed_call!(
            crate::game_update::FAMILY,
            0x0040_3e20,
            crate::game_update::readers::setting_float(e, crate::word_as(SETTING_BOUNCE_SPEED))
        );
        let speed = x87_mul(
            x87_load32(e.mem.u32(setting)),
            x87_m32(e.mem.u32(at + SPEED)),
        );
        let speed = x87_store32(speed);
        let launch = typed_call!(
            crate::pathing::FAMILY,
            0x004a_3760,
            crate::pathing::point::scaled(
                e,
                crate::word_as(local(0x90)),
                crate::word_as(x87_quiet_bits(speed)),
                crate::word_as(back)
            )
        )
        .addr();
        engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0056_15d0, crate::cell_refs::object_refr::fn_005615d0(e, crate::word_as(body), crate::word_as(launch)));

        let inverse = local(0x34);
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, inverse));
        let node = e.vcall(at, 0x1d0, &[]).u32();
        let rotation = typed_call!(
            crate::forms::FAMILY,
            0x0046_1130,
            crate::forms::unplaced_members::member_68(e, crate::word_as(node))
        );
        typed_call!(
            crate::scene::FAMILY,
            0x004b_46a0,
            crate::scene::maths::inverse_into(e, crate::word_as(rotation), crate::word_as(inverse))
        );
        let local_normal = local(0x5c);
        let normal = e.mem.u32(at + COLLISION) + COLLISION_NORMAL;
        typed_call!(
            crate::dispatch::FAMILY,
            0x004b_4500,
            crate::dispatch::math::rotate(
                e,
                crate::word_as(inverse),
                crate::word_as(local_normal),
                crate::word_as(normal)
            )
        );
        let y = local_normal + 4;
        let z = local_normal + 8;
        let side = f64::from(typed_call!(
            crate::animation::FAMILY,
            0x0040_8820,
            crate::animation::bone::abs_of(e, crate::word_as(x87_quiet_bits(e.mem.u32(y))))
        ));
        let up = f64::from(typed_call!(
            crate::animation::FAMILY,
            0x0040_8820,
            crate::animation::bone::abs_of(e, crate::word_as(x87_quiet_bits(e.mem.u32(z))))
        ));
        if up < side {
            let side = f64::from(typed_call!(
                crate::animation::FAMILY,
                0x0040_8820,
                crate::animation::bone::abs_of(e, crate::word_as(x87_quiet_bits(e.mem.u32(y))))
            ));
            let bits = x87_quiet_bits(e.mem.u32(z));
            let sign = engine_core::typed_call!(crate::env::FAMILY, 0x0063_1070, crate::env::water::water_sign(e, crate::word_as(bits)); registers bits).f64();
            e.mem.set_u32(z, x87_store32(x87_mul(sign, side)));
        }
        e.mem.set_u32(y, 0.0f32.to_bits());
        { let arg0 = local_normal; engine_core::typed_call!(crate::forms::FAMILY, 0x0052_5340, crate::forms::impact_records::normalize_direction(e, crate::word_as(arg0)); registers arg0) };
        let setting = typed_call!(
            crate::game_update::FAMILY,
            0x0040_3e20,
            crate::game_update::readers::setting_float(e, crate::word_as(SETTING_BOUNCE_SPIN))
        );
        let x = -x87_load32(e.mem.u32(local_normal));
        let third = x87_store32(x87_mul(x, x87_m32(e.mem.u32(setting))));
        let setting = typed_call!(
            crate::game_update::FAMILY,
            0x0040_3e20,
            crate::game_update::readers::setting_float(e, crate::word_as(SETTING_BOUNCE_SPIN))
        );
        let first = x87_mul(
            x87_load32(e.mem.u32(setting)),
            x87_m32(e.mem.u32(local_normal + 8)),
        );
        let first = x87_store32(first);
        let spin = local(0x50);
        typed_call!(
            leaf::FAMILY,
            0x0041_6870,
            leaf::point3_new(
                e,
                spin,
                x87_quiet_bits(first),
                0.0f32,
                x87_quiet_bits(third)
            )
        );
        let node = e.vcall(at, 0x1d0, &[]).u32();
        let rotation = typed_call!(
            crate::forms::FAMILY,
            0x0046_1130,
            crate::forms::unplaced_members::member_68(e, crate::word_as(node))
        );
        let turned = typed_call!(
            crate::dispatch::FAMILY,
            0x004b_4500,
            crate::dispatch::math::rotate(
                e,
                crate::word_as(rotation),
                crate::word_as(local(0x9c)),
                crate::word_as(spin)
            )
        )
        .addr();
        engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0056_1630, crate::cell_refs::object_refr::fn_00561630(e, crate::word_as(body), crate::word_as(turned)));
    });
    let node = e.vcall(at, 0x1d0, &[]).u32();
    let object = { let arg0 = node; engine_core::typed_call!(crate::forms::FAMILY, 0x004b_5260, crate::forms::impact_records::find_first_collision_object(e, crate::word_as(arg0)); registers arg0) }.u32();
    if object != 0 {
        typed_call!(crate::cell_refs::FAMILY, 0x0057_3ed0, crate::cell_refs::methods::tesobjectrefr_invoke_argument(e, crate::word_as(object), 1u8); words object, 1u32);
    }
    true
}

// Typed from 008cdaf0
/// Collision type 4 (the record [`fall`] builds): the arrow's physics stops (slot 0x2A0), its
/// 3D gets motion 1, and `body` the filter built from (4, the group, 0), the group being that
/// of the collidee's character controller (`00819250`) when the collidee is an `Actor`
/// (`__RTDynamicCast`) with one, else [`cached_layer`]'s. `body` takes the record's velocity
/// (`005615d0`) and the object of `00620b80`'s result (`004b5a20`) is woken (`00573ed0(1)`).
/// Returns true.
pub fn hit_fall(e: &mut Engine, this: Ptr, body: Ptr) -> bool {
    let at = this.addr();
    e.vcall(at, 0x2a0, &[]);
    let node = e.vcall(at, 0x1d0, &[]).u32();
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
    let collidee = e.mem.u32(e.mem.u32(at + COLLISION) + COLLISION_COLLIDEE);
    let actor = e
        .call(
            RT_DYNAMIC_CAST,
            &args![collidee, 0u32, REFERENCE_TYPE, ACTOR_TYPE, 0u32],
        )
        .u32();
    e.with_stack(8, |e, frame| {
        if actor != 0
            && typed_call!(
                FAMILY,
                0x0093_06d0,
                super::mobile_object::char_controller(e, Ptr::new(actor))
            ) != 0
        {
            let controller = typed_call!(
                FAMILY,
                0x0093_06d0,
                super::mobile_object::char_controller(e, Ptr::new(actor))
            );
            let group = typed_call!(
                crate::magic::FAMILY,
                0x0081_9250,
                crate::magic::projectiles::member_high_half(e, crate::word_as(controller))
            );
            let made = typed_call!(
                crate::havok::FAMILY,
                0x0062_2290,
                crate::havok::cell_mopp::pack3(
                    e,
                    crate::word_as(frame.addr() + 4),
                    4u32,
                    crate::word_as(group),
                    0u32
                )
            )
            .addr();
            let word = e.mem.u32(made);
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x0062_6cb0,
                crate::havok::melee_casters::apply_filter(
                    e,
                    crate::word_as(body),
                    crate::word_as(word)
                )
            );
        } else {
            let group = typed_call!(FAMILY, 0x008c_ddb0, cached_layer(e));
            let made = typed_call!(
                crate::havok::FAMILY,
                0x0062_2290,
                crate::havok::cell_mopp::pack3(
                    e,
                    crate::word_as(frame.addr()),
                    4u32,
                    crate::word_as(group),
                    0u32
                )
            )
            .addr();
            let word = e.mem.u32(made);
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x0062_6cb0,
                crate::havok::melee_casters::apply_filter(
                    e,
                    crate::word_as(body),
                    crate::word_as(word)
                )
            );
        }
    });
    let velocity = e.mem.u32(at + COLLISION) + COLLISION_VELOCITY;
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0056_15d0,
        crate::cell_refs::object_refr::fn_005615d0(
            e,
            crate::word_as(body),
            crate::word_as(velocity)
        )
    );
    let owner = typed_call!(
        crate::dispatch::FAMILY,
        0x0062_0b80,
        crate::dispatch::scene::word_8(e, crate::word_as(body))
    );
    let object = typed_call!(
        crate::forms::FAMILY,
        0x004b_5a20,
        crate::forms::operations::cast_collision_property(e, crate::word_as(owner))
    );
    if object != 0 {
        typed_call!(crate::cell_refs::FAMILY, 0x0057_3ed0, crate::cell_refs::methods::tesobjectrefr_invoke_argument(e, crate::word_as(object), 1u8); words object, 1u32);
    }
    true
}

/// The player global (`011dea3c`), `TES` (`011dea10`), the model loader (`011c3b3c`),
/// `008d6f30` (a reference's parent cell), `00445750` (the model loader's test) and
/// `004511e0` (`TES::IsCellLoaded`-like: `(tes, cell, flag)`).
const PLAYER: u32 = 0x011d_ea3c;
const TES: u32 = 0x011d_ea10;
const MODEL_LOADER: u32 = 0x011c_3b3c;

// Typed from 008cdbf0
pub fn process_level_move(e: &mut Engine, this: Ptr) -> bool {
    let at = this.addr();
    let process = e.mem.u32(at + PROCESS);
    let level = typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, process));
    let mut wanted = 3u32;
    let mut cell = typed_call!(
        crate::ai_queries::FAMILY,
        0x008d_6f30,
        crate::ai_queries::queries::word_at_40(e, crate::word_as(this))
    );
    if e.mem.u32(at + STATE) == 2 && e.mem.u32(at + COLLISION) != 0 {
        let collidee = e.mem.u32(e.mem.u32(at + COLLISION) + COLLISION_COLLIDEE);
        if collidee != 0 {
            if collidee == e.mem.u32(PLAYER) {
                if level != 0 {
                    e.vcall(at, 0x240, &[]);
                }
                return true;
            }
            cell = typed_call!(
                crate::ai_queries::FAMILY,
                0x008d_6f30,
                crate::ai_queries::queries::word_at_40(e, crate::word_as(collidee))
            );
        }
    }
    let has_3d = e.vcall(at, 0x1d0, &[]).u32() != 0;
    let model_loader = e.mem.u32(MODEL_LOADER);
    if has_3d
        || typed_call!(
            crate::cell_refs::FAMILY,
            0x0044_5750,
            crate::cell_refs::reference_queries::model_loader_has_queued_reference(
                e,
                crate::word_as(model_loader),
                crate::word_as(this)
            )
        ) != 0
    {
        let tes = e.mem.u32(TES);
        if typed_call!(
            crate::cell_refs::FAMILY,
            0x0045_11e0,
            crate::cell_refs::attach::is_cell_loaded(
                e,
                crate::word_as(tes),
                crate::word_as(cell),
                1u8
            )
        ) {
            wanted = 0;
        } else {
            let tes = e.mem.u32(TES);
            if typed_call!(
                crate::cell_refs::FAMILY,
                0x0045_11e0,
                crate::cell_refs::attach::is_cell_loaded(
                    e,
                    crate::word_as(tes),
                    crate::word_as(cell),
                    0u8
                )
            ) {
                wanted = 1;
            }
        }
    }
    let flying = e.mem.u32(at + STATE) == 0;
    if level == wanted {
        return true;
    }
    match wanted {
        0 => {
            e.vcall(at, 0x240, &[]);
            true
        }
        1 if !flying => {
            e.vcall(at, 0x24c, &[]);
            true
        }
        _ => {
            // `this` is never null here; the exe still tests it.
            if at != 0 {
                e.vcall(at, 0x10, &args![1u32]);
            }
            false
        }
    }
}

const SET_CONTROLLER_POSITION: u32 = 0x0056_20e0;
const CONTROLLER_FILTER: u32 = 0x0070_c440;

/// `float` 50.0 at `0101b268`, 0.1 at `0101e2bc`, the lowest at `01015f5c`; `double` 8.0 at
/// `010240b0`.
const FLOAT_FIFTY: u32 = 0x0101_b268;
const FLOAT_TENTH: u32 = 0x0101_e2bc;
const FLOAT_LOWEST: u32 = 0x0101_5f5c;
const DOUBLE_EIGHT: u32 = 0x0102_40b0;

// Typed from 008caea0
/// Gives the arrow its Havok character controller and puts it in its cell's world. Nothing
/// happens without a process or when the process level (`0045cd60`) is not 0. Without a
/// controller one is built (`008d10e0`, 0x660 bytes from `00553300`) from a construction record
/// (`00c6da50` ... `00c6de10` on the 0xD8-byte local) holding the arrow's 3D and position, the
/// cell's world, a sphere shape of radius 0.1 (`0056e950`), the collision layer of `shooter`'s
/// shape (`00931ed0`) or of [`cached_layer`], and with a `shooter` the value
/// `00646660(value, 50.0)`; the process is given it (slot 0x290, as an `NiPointer` built by
/// `00633c90`). Then the controller is placed: the cell's water height
/// (`TESObjectCELL::GetWaterHeight`) or `-FLT_MAX`, the world (`bhkCharacterController::SetWorld`),
/// the 3D (`SetNiObject`, wireframe and motion 4 when it changes), its position (8 higher when
/// the world changed) and the world's add (slot 0xD0) with the controller's layer.
pub fn place_controller(e: &mut Engine, this: Ptr, shooter: Ptr, value: f32) {
    let at = this.addr();
    let process = e.mem.u32(at + PROCESS);
    if process == 0 || typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, process)) != 0 {
        return;
    }
    let mut controller = typed_call!(
        FAMILY,
        0x0093_06d0,
        super::mobile_object::char_controller(e, this)
    );
    let cell = typed_call!(
        crate::ai_queries::FAMILY,
        0x008d_6f30,
        crate::ai_queries::queries::word_at_40(e, crate::word_as(this))
    );
    let world = if cell == 0 {
        0
    } else {
        typed_call!(
            crate::game_update::FAMILY,
            0x0045_43c0,
            crate::game_update::cell_frame::cell_havok_world(e, crate::word_as(cell))
        )
    };

    if controller == 0 {
        controller = e.with_stack(0xe0, |e, locals| {
            let info = locals.addr();
            let filter = info + 0xd8;
            typed_call!(
                crate::havok::FAMILY,
                0x00c6_da50,
                crate::havok::character_controller::fn_00c6da50(e, crate::word_as(info), 1u8)
            );
            typed_call!(
                crate::magic::FAMILY,
                0x0081_0550,
                crate::magic::magic_ball_projectile::fn_00810550(e, crate::word_as(info), 0.0f32)
            );
            if !shooter.is_null() {
                // The integer value is pushed only to reserve the stack slot that the blend
                // below overwrites.
                typed_call!(
                    crate::forms::FAMILY,
                    0x0066_ef20,
                    crate::forms::actorvalue::actor_value_owner_get_clamped_actor_value(
                        e,
                        crate::word_as(shooter.addr() + 0xa4),
                        0xbu32
                    )
                );
                let fifty = x87_quiet_bits(e.mem.u32(FLOAT_FIFTY));
                let blended = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(crate::forms::FAMILY, 0x0064_6660, crate::forms::impact_records::blend_gravity(e, crate::word_as(x87_quiet(value)), crate::word_as(f32::from_bits(fifty))))).f64();
                typed_call!(
                    crate::magic::FAMILY,
                    0x0040_7860,
                    crate::magic::effect_setting::set_float_90(
                        e,
                        crate::word_as(info),
                        crate::word_as(x87_store32(blended))
                    )
                );
            }
            let node = e.vcall(at, 0x1d0, &[]).u32();
            typed_call!(
                super::FAMILY,
                0x008a_c890,
                super::actor_life_state::set_word_80(e, crate::word_as(info), crate::word_as(node))
            );
            let position = e.vcall(at, 0x1f4, &[]).u32();
            typed_call!(
                crate::magic::FAMILY,
                0x0081_0510,
                crate::magic::magic_ball_projectile::fn_00810510(
                    e,
                    crate::word_as(info),
                    crate::word_as(position)
                )
            );
            typed_call!(
                crate::forms::FAMILY,
                0x0085_7230,
                crate::forms::records::set_tes_save_load_game_m_p_currently_saving_form_header(
                    e,
                    crate::word_as(info),
                    crate::word_as(world)
                )
            );
            let block = typed_call!(
                crate::crt::FAMILY,
                0x00aa_13e0,
                crate::crt::ni_file::allocate(e, 0x14u32)
            );
            let shape = if block == 0 {
                0
            } else {
                let radius = x87_quiet_bits(e.mem.u32(FLOAT_TENTH));
                typed_call!(crate::cell_refs::FAMILY, 0x0056_e950, crate::cell_refs::components::bhk_sphere_shape_bhk_sphere_shape(e, crate::word_as(block), crate::word_as(radius), 1u8); words block, radius, 1u32).addr()
            };
            typed_call!(
                crate::magic::FAMILY,
                0x0081_05c0,
                crate::magic::magic_ball_projectile::fn_008105c0(
                    e,
                    crate::word_as(info),
                    crate::word_as(shape)
                )
            );
            typed_call!(
                crate::magic::FAMILY,
                0x0081_0530,
                crate::magic::magic_ball_projectile::fn_00810530(e, crate::word_as(info), 0u8)
            );
            let layer = if !shooter.is_null() {
                let shape = typed_call!(
                    super::FAMILY,
                    0x0093_1ed0,
                    super::movement::controller_word(
                        e,
                        crate::word_as(shooter),
                        crate::word_as(filter)
                    )
                );
                typed_call!(
                    crate::cell_refs::FAMILY,
                    0x004a_3a20,
                    crate::cell_refs::methods::bgsdecalmanager_get_shift(e, crate::word_as(shape))
                )
            } else {
                typed_call!(FAMILY, 0x008c_ddb0, cached_layer(e))
            };
            typed_call!(
                crate::magic::FAMILY,
                0x0081_0590,
                crate::magic::magic_ball_projectile::fn_00810590(
                    e,
                    crate::word_as(info),
                    6u32,
                    crate::word_as(layer)
                )
            );
            typed_call!(
                crate::magic::FAMILY,
                0x0081_0570,
                crate::magic::magic_ball_projectile::fn_00810570(e, crate::word_as(info), 6u32)
            );
            let block = typed_call!(
                crate::cell_refs::FAMILY,
                0x0055_3300,
                crate::cell_refs::operations::tesobjectcell_query_argument_1(e, 0x660u32)
            );
            let controller: u32 = if block == 0 {
                0
            } else {
                let listener = typed_call!(
                    FAMILY,
                    0x008d_10e0,
                    super::run_008d10e0::construct_listener(e, Ptr::new(block), info, this.addr())
                );
                listener.addr()
            };
            typed_call!(
                crate::magic::FAMILY,
                0x0081_06b0,
                crate::magic::magic_ball_projectile::fn_008106b0(
                    e,
                    crate::word_as(controller),
                    1.0f32
                )
            );
            let flag = typed_call!(
                crate::forms::FAMILY,
                0x0052_5420,
                crate::forms::fields::tesobjectweap_read_global_u8(e)
            );
            typed_call!(
                crate::magic::FAMILY,
                0x0081_0610,
                crate::magic::magic_ball_projectile::fn_00810610(
                    e,
                    crate::word_as(controller),
                    crate::word_as(u32::from(flag))
                )
            );
            typed_call!(
                crate::magic::FAMILY,
                0x0081_05e0,
                crate::magic::magic_ball_projectile::fn_008105e0(
                    e,
                    crate::word_as(controller),
                    1u8
                )
            );
            // The process takes the controller as an `NiPointer` by value, built in its
            // argument slot.
            let pointer = e.with_stack(4, |e, slot| {
                typed_call!(
                    crate::animation::FAMILY,
                    0x0063_3c90,
                    crate::animation::queued::pointer_init(
                        e,
                        crate::word_as(slot),
                        crate::word_as(controller)
                    )
                );
                e.mem.u32(slot.addr())
            });
            let process = e.mem.u32(at + PROCESS);
            e.vcall(process, 0x290, &args![pointer]);
            typed_call!(
                crate::magic::FAMILY,
                0x0081_0640,
                crate::magic::magic_ball_projectile::fn_00810640(
                    e,
                    crate::word_as(controller),
                    crate::word_as(this)
                )
            );
            typed_call!(
                crate::havok::FAMILY,
                0x00c6_de10,
                crate::havok::character_controller::fn_00c6de10(e, crate::word_as(info))
            );
            controller
        });
    }

    if controller == 0 {
        return;
    }
    if cell != 0 && world != 0 {
        let height = typed_call!(crate::cell_refs::FAMILY, 0x0054_71e0, crate::cell_refs::reference_updates::tes_object_cell_get_water_height(e, crate::word_as(cell)); registers cell).f64();
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0057_b1d0,
            crate::cell_refs::lifecycle::tesobjectrefr_update_field_53c(
                e,
                crate::word_as(controller),
                crate::word_as(x87_store32(height))
            )
        );
    } else {
        let lowest = x87_quiet_bits(e.mem.u32(FLOAT_LOWEST));
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0057_b1d0,
            crate::cell_refs::lifecycle::tesobjectrefr_update_field_53c(
                e,
                crate::word_as(controller),
                crate::word_as(lowest)
            )
        );
    }
    let old_world = engine_core::typed_call!(
        crate::havok::FAMILY,
        0x0062_1ad0,
        crate::havok::camera_caster::controller_world(e, crate::word_as(controller))
    );
    typed_call!(
        crate::havok::FAMILY,
        0x00c7_0c90,
        crate::havok::character_controller::bhk_character_controller_set_world(
            e,
            crate::word_as(controller),
            crate::word_as(world)
        )
    );
    let node = e.vcall(at, 0x1d0, &[]).u32();
    let current = typed_call!(
        crate::magic::FAMILY,
        0x0081_0660,
        crate::magic::magic_ball_projectile::fn_00810660(e, crate::word_as(controller))
    );
    let mut moved = true;
    if current != node {
        typed_call!(
            crate::havok::FAMILY,
            0x00c6_d7a0,
            crate::havok::character_controller::bhk_character_controller_set_ni_object(
                e,
                crate::word_as(controller),
                crate::word_as(node)
            )
        );
        if world != 0
            && (typed_call!(
                crate::game_update::FAMILY,
                0x004b_ae00,
                crate::game_update::grid_cell_array::fn_004bae00(e, crate::word_as(world))
            ) != 0)
        {
            e.vcall(controller, 0xd0, &args![0u32]);
            let object = typed_call!(
                crate::magic::FAMILY,
                0x0081_0660,
                crate::magic::magic_ball_projectile::fn_00810660(e, crate::word_as(controller))
            );
            engine_core::typed_call!(
                crate::shader::FAMILY,
                0x00b6_b910,
                crate::shader::shader_util::wireframe(e, crate::word_as(object), 1)
            );
        }
        typed_call!(
            crate::havok::FAMILY,
            0x00c6_a350,
            crate::havok::display_streams::bhk_world_set_motion(
                e,
                crate::word_as(node),
                crate::word_as(4u32),
                crate::word_as(1u32),
                crate::word_as(0u32),
                crate::word_as(1u32)
            )
        );
        moved = true;
    }
    // The position (EBP-0x130) and the filter word (EBP-0x134).
    e.with_stack(0x10, |e, locals| {
        let position = locals.addr();
        let filter = position + 0xc;
        let source = e.vcall(at, 0x1f4, &[]).u32();
        copy_words(e, position, source, 3);
        if old_world != world {
            if old_world != 0 {
                typed_call!(
                    crate::havok::FAMILY,
                    0x00c6_9ee0,
                    crate::havok::display_streams::bhk_world_remove_objects(
                        e,
                        crate::word_as(node),
                        crate::word_as(1u32),
                        crate::word_as(0u32)
                    )
                );
            }
            let z = x87_load32(e.mem.u32(position + 8));
            let eight = e.mem.f64(DOUBLE_EIGHT);
            e.mem.set_u32(position + 8, x87_store32(x87_add(z, eight)));
            moved = true;
        }
        if world == 0 {
            return;
        }
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_20e0,
            crate::cell_refs::object_refr::bhk_character_controller_set_position(
                e,
                crate::word_as(controller),
                crate::word_as(position)
            )
        );
        // `moved` is set on every path above, so the exe's branch to
        // `bhkWorld::UpdatePosition` below never runs; it is kept as the exe has it.
        if moved {
            e.call(CONTROLLER_FILTER, &args![controller, filter]);
            let layer = typed_call!(
                crate::cell_refs::FAMILY,
                0x004a_3a20,
                crate::cell_refs::methods::bgsdecalmanager_get_shift(e, crate::word_as(filter))
            );
            e.vcall(world, 0xd0, &args![node, 1u32, 0u32, layer, 0u32]);
        } else {
            typed_call!(
                crate::havok::FAMILY,
                0x00c6_9f50,
                crate::havok::display_streams::bhk_world_update_position(
                    e,
                    crate::word_as(node),
                    crate::word_as(1u32),
                    crate::word_as(0u32)
                )
            );
        }
    });
}

/// The arrow's update fields: age, fade alpha, water speed.
const FADE_ALPHA: u32 = 0x90;
const AGE: u32 = 0x94;
const WATER_SPEED: u32 = 0xa0;
const DAMAGE: u32 = 0x9c;

/// `double` 3.0 at `01021928`; the age-limit setting `011ce684`.
const DOUBLE_THREE: u32 = 0x0102_1928;
const SETTING_AGE_LIMIT: u32 = 0x011c_e684;

// Typed from 008cb3c0
/// The arrow's update for `seconds`. A pending load-game finish runs first (slot 0x6C with
/// `iLoadGameFlags`, then `0085f750` on the save/load game) unless the record says it hit
/// something whose 3D is not loaded. With `seconds >= 0` the age grows and passing the age
/// setting makes the state 3; a test on the arrow (`00440d80`) ends the update there. Flying
/// with a controller (state 0): the move (slot 0x250 with the velocity `(0, speed * seconds,
/// 0)` and 0xF), the slowdown under water (speed, damage and the controller's scale by
/// `(water - seconds) / water`; below 0.5 the record becomes type 4 and [`apply_collision`]
/// runs), a new state from a collision ([`apply_collision`]; 3 stays 3, the rest become 2, and
/// the arrow moves to the 3D's location), else the 3D follows the position and points along
/// the motion (`DeltaS`, pitch `-asin(dz / |DeltaS|)`). In state 2 a stuck arrow follows the
/// actor it hit (or is dropped, slot 0xC4, when that actor's 3D or cell is gone); in state 3 it
/// fades out over three seconds and is dropped at zero. Last the 3D is updated (`0043d410`,
/// `00a59c60`).
pub fn update(e: &mut Engine, this: Ptr, seconds: f32) {
    let at = this.addr();
    let seconds_bits = seconds.to_bits();
    if e.mem.u8(at + NEEDS_FINISH_INIT_LOAD_GAME) != 0 {
        let mut finish = true;
        let record = e.mem.u32(at + COLLISION);
        if record != 0 {
            let kind = e.mem.u32(record + COLLISION_TYPE);
            if (kind == 1 || kind == 0) && e.mem.u32(record + COLLISION_COLLIDEE) != 0 {
                let collidee = e.mem.u32(e.mem.u32(at + COLLISION) + COLLISION_COLLIDEE);
                if typed_call!(
                    crate::dispatch::FAMILY,
                    0x0043_fcd0,
                    crate::dispatch::scene::reference_3d(e, crate::word_as(collidee))
                )
                .addr()
                    == 0
                {
                    finish = false;
                }
            }
        }
        if finish {
            e.mem.set_u8(at + NEEDS_FINISH_INIT_LOAD_GAME, 0);
            let flags = e.mem.u32(at + LOAD_GAME_FLAGS);
            e.vcall(at, 0x6c, &args![flags, 0u32]);
            let save_load_game = e.mem.u32(SAVE_LOAD_GAME);
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0085_f750,
                crate::forms::record_streams::tessaveloadgame_invoke_ref_get_node(
                    e,
                    crate::word_as(save_load_game)
                )
            );
        }
    }
    let node = e.vcall(at, 0x1d0, &[]).u32();
    // `FCOMP 0.0; TEST AH,1; JNZ`: below zero or unordered skips to the end.
    if x87_load32(seconds_bits) >= e.mem.f64(DOUBLE_ZERO) {
        let age = x87_add(x87_load32(e.mem.u32(at + AGE)), x87_m32(seconds_bits));
        e.mem.set_u32(at + AGE, x87_store32(age));
        let limit = typed_call!(
            crate::game_update::FAMILY,
            0x0040_3e20,
            crate::game_update::readers::setting_float(e, crate::word_as(SETTING_AGE_LIMIT))
        );
        if x87_load32(e.mem.u32(limit)) < x87_load32(e.mem.u32(at + AGE)) {
            e.mem.set_u32(at + STATE, 3);
        }
        if typed_call!(leaf::FAMILY, 0x0044_0d80, leaf::form_flag_20(e, this)) {
            return;
        }
        if e.mem.u32(at + STATE) == 0
            && typed_call!(
                FAMILY,
                0x0093_06d0,
                super::mobile_object::char_controller(e, this)
            ) != 0
        {
            if update_flight(e, this, node, seconds_bits) {
                return;
            }
        } else if e.mem.u32(at + STATE) == 2 && e.mem.u32(at + COLLISION) != 0 {
            follow_collidee(e, this, node);
        } else if e.mem.u32(at + STATE) == 3 {
            let step = x87_div(x87_load32(seconds_bits), e.mem.f64(DOUBLE_THREE));
            let alpha = x87_sub(x87_m32(e.mem.u32(at + FADE_ALPHA)), step);
            e.mem.set_u32(at + FADE_ALPHA, x87_store32(alpha));
            // `TEST AH,0x41; JP`: zero or below (not unordered) clears it.
            if x87_load32(e.mem.u32(at + FADE_ALPHA)) <= e.mem.f64(DOUBLE_ZERO) {
                e.mem.set_u32(at + FADE_ALPHA, 0.0f32.to_bits());
                e.vcall(at, 0xc4, &args![1u32]);
            }
            if node != 0 {
                let alpha = x87_quiet_bits(e.mem.u32(at + FADE_ALPHA));
                engine_core::typed_call!(
                    crate::shader::FAMILY,
                    0x00b6_bb30,
                    crate::shader::shader_util::fade_alpha(
                        e,
                        crate::word_as(node),
                        crate::word_as(alpha)
                    )
                );
            }
        }
    }
    if node != 0 {
        e.with_stack(0x10, |e, update| {
            let seconds = x87_quiet_bits(seconds_bits);
            typed_call!(
                crate::game_update::FAMILY,
                0x0043_d410,
                crate::game_update::frame::update_data_new(
                    e,
                    crate::word_as(update),
                    crate::word_as(seconds),
                    1u8,
                    0u8
                )
            );
            typed_call!(
                crate::scene::FAMILY,
                0x00a5_9c60,
                crate::scene::walk::update(e, crate::word_as(node), crate::word_as(update))
            );
        });
    }
}

/// The flying part of [`update`] (state 0 with a controller). Returns whether the update ends
/// there (a collision changed the state).
fn update_flight(e: &mut Engine, this: Ptr, node: u32, seconds_bits: u32) -> bool {
    let at = this.addr();
    e.with_stack(0x90, |e, frame| {
        let local = |offset: u32| frame.addr() + 0x90 - offset;
        let velocity = local(0x20);
        let start = local(0x14);
        let position = local(0x2c);
        let rotation = local(0x5c);
        let first_angle = local(0x64);
        let pitch = local(0x38);
        let last_angle = local(0x6c);
        let difference = local(0x8c);

        let step = x87_mul(x87_load32(e.mem.u32(at + SPEED)), x87_m32(seconds_bits));
        let step = x87_store32(step);
        typed_call!(
            leaf::FAMILY,
            0x0041_6870,
            leaf::point3_new(e, velocity, 0.0f32, step, 0.0f32)
        );
        let source = e.vcall(at, 0x1f4, &[]).u32();
        copy_words(e, start, source, 3);
        let controller = typed_call!(
            FAMILY,
            0x0093_06d0,
            super::mobile_object::char_controller(e, this)
        );
        let level = typed_call!(
            crate::magic::FAMILY,
            0x0081_0a80,
            crate::magic::magic_ball_projectile::fn_00810a80(e, crate::word_as(controller))
        );
        let height = f64::from(typed_call!(
            crate::cell_refs::FAMILY,
            0x0045_87d0,
            crate::cell_refs::tes_p2::fn_004587d0(e, crate::word_as(x87_store32(level)))
        ));
        let source = e.vcall(at, 0x1f4, &[]).u32();
        // `TEST AH,0x41; JP`: at or below the water height.
        if x87_load32(e.mem.u32(source + 8)) <= height {
            let spent = x87_mul(x87_load32(seconds_bits), 1.0);
            let water = e.mem.u32(at + WATER_SPEED);
            let left = x87_sub(x87_m32(water), spent);
            let factor = x87_store32(x87_div(left, x87_m32(water)));
            let speed = x87_mul(x87_load32(e.mem.u32(at + SPEED)), x87_m32(factor));
            e.mem.set_u32(at + SPEED, x87_store32(speed));
            let damage = x87_mul(x87_load32(e.mem.u32(at + DAMAGE)), x87_m32(factor));
            e.mem.set_u32(at + DAMAGE, x87_store32(damage));
            let controller = typed_call!(
                FAMILY,
                0x0093_06d0,
                super::mobile_object::char_controller(e, this)
            );
            typed_call!(
                crate::magic::FAMILY,
                0x0081_06b0,
                crate::magic::magic_ball_projectile::fn_008106b0(
                    e,
                    crate::word_as(controller),
                    crate::word_as(x87_quiet_bits(factor))
                )
            );
            let spent = x87_mul(x87_load32(seconds_bits), 1.0);
            let water = x87_sub(x87_m32(e.mem.u32(at + WATER_SPEED)), spent);
            e.mem.set_u32(at + WATER_SPEED, x87_store32(water));
            if x87_load32(e.mem.u32(at + WATER_SPEED)) < e.mem.f64(DOUBLE_HALF) {
                typed_call!(FAMILY, 0x008c_cfb0, fall(e, this, Ptr::new(0u32)));
                typed_call!(FAMILY, 0x008c_d210, apply_collision(e, this));
            }
        }
        let seconds = x87_quiet_bits(seconds_bits);
        e.vcall(at, 0x250, &args![seconds, velocity, 0xfu32]);
        if e.mem.u32(at + STATE) != 0 {
            let next = u32::from(e.mem.u32(at + STATE) == 3) + 2;
            if typed_call!(FAMILY, 0x008c_d210, apply_collision(e, this)) {
                if node != 0 {
                    let location = typed_call!(
                        crate::cell_refs::FAMILY,
                        0x0043_c490,
                        crate::cell_refs::fields::modelloader_member_address_at_58(
                            e,
                            crate::word_as(node)
                        )
                    )
                    .addr();
                    engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0057_5830, crate::cell_refs::object_refr_p4::tes_object_refr_set_location_on_reference(e, crate::word_as(this), crate::word_as(location)));
                }
                e.mem.set_u32(at + STATE, next);
                return true;
            }
        }
        let source = e.vcall(at, 0x1f4, &[]).u32();
        copy_words(e, position, source, 3);
        if node != 0 {
            typed_call!(
                crate::animation::FAMILY,
                0x0044_0460,
                crate::animation::bone::set_translate(
                    e,
                    crate::word_as(node),
                    crate::word_as(position)
                )
            );
            let current = typed_call!(
                crate::pathing::FAMILY,
                0x006a_9540,
                crate::pathing::search::at_34(e, crate::word_as(node))
            );
            copy_words(e, rotation, current, 9);
            engine_core::typed_call!(crate::nimain::FAMILY, 0x00a5_9400, crate::nimain::matrix3::to_euler_angles_zxy(e, crate::word_as(rotation), crate::word_as(first_angle), crate::word_as(pitch), crate::word_as(last_angle)); registers rotation, first_angle, pitch, last_angle);
            let moved = typed_call!(
                crate::pathing::FAMILY,
                0x0043_9ef0,
                crate::pathing::point::subtract(
                    e,
                    crate::word_as(position),
                    crate::word_as(difference),
                    crate::word_as(start)
                )
            )
            .addr();
            copy_words(e, at + DELTA, moved, 3);
            let rise = x87_quiet_bits(e.mem.u32(at + DELTA + 8));
            let length = f64::from(typed_call!(
                crate::pathing::FAMILY,
                0x0045_7990,
                crate::pathing::point::length(e, crate::word_as(at + DELTA))
            ));
            let length = x87_store32(length);
            let sine = x87_store32(x87_div(x87_load32(rise), x87_m32(length)));
            let angle = engine_core::typed_call!(
                crate::forms::FAMILY,
                0x004b_54c0,
                crate::forms::inventory_updates::ni_a_sin(e, crate::word_as(x87_quiet_bits(sine)))
            );
            e.mem.set_u32(pitch, x87_store32(-angle));
            let first = x87_quiet_bits(e.mem.u32(first_angle));
            let second = x87_quiet_bits(e.mem.u32(pitch));
            let last = x87_quiet_bits(e.mem.u32(last_angle));
            engine_core::typed_call!(crate::nimain::FAMILY, 0x00a5_9660, crate::nimain::matrix3::from_euler_angles_zxy(e, crate::word_as(rotation), crate::word_as(first), crate::word_as(second), crate::word_as(last)); registers rotation, first, second, last);
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0043_fa80,
                crate::cell_refs::reference_lifecycle::modelloader_initialize_count(
                    e,
                    crate::word_as(node),
                    crate::word_as(rotation)
                )
            );
        }
        false
    })
}

/// State 2 of [`update`]: the arrow stuck in what it hit.
fn follow_collidee(e: &mut Engine, this: Ptr, node: u32) {
    let at = this.addr();
    let kind = e.mem.u32(e.mem.u32(at + COLLISION) + COLLISION_TYPE);
    if node != 0 && kind == 0 {
        let location = typed_call!(
            crate::draw::FAMILY,
            0x0045_bb80,
            crate::draw::packet::world_translate(e, crate::word_as(node))
        );
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0057_5830,
            crate::cell_refs::object_refr_p4::tes_object_refr_set_location_on_reference(
                e,
                crate::word_as(this),
                crate::word_as(location)
            )
        );
        let mut cell = 0;
        let collidee = e.mem.u32(e.mem.u32(at + COLLISION) + COLLISION_COLLIDEE);
        if collidee != 0 {
            let collidee = e.mem.u32(e.mem.u32(at + COLLISION) + COLLISION_COLLIDEE);
            cell = typed_call!(
                crate::ai_queries::FAMILY,
                0x008d_6f30,
                crate::ai_queries::queries::word_at_40(e, crate::word_as(collidee))
            );
        }
        if cell
            != typed_call!(
                crate::ai_queries::FAMILY,
                0x008d_6f30,
                crate::ai_queries::queries::word_at_40(e, crate::word_as(this))
            )
        {
            if cell == 0 {
                e.vcall(at, 0xc4, &args![1u32]);
            } else {
                typed_call!(
                    super::FAMILY,
                    0x0096_e870,
                    super::process_lists::add_to_temp_change_list(
                        e,
                        crate::word_as(PROCESS_LISTS),
                        crate::word_as(this)
                    )
                );
            }
        }
    }
    if node != 0 && kind == 1 {
        let record = e.mem.u32(at + COLLISION);
        let gone = record == 0 || {
            let collidee = e.mem.u32(record + COLLISION_COLLIDEE);
            collidee == 0 || {
                let collidee = e.mem.u32(e.mem.u32(at + COLLISION) + COLLISION_COLLIDEE);
                typed_call!(
                    crate::dispatch::FAMILY,
                    0x0043_fcd0,
                    crate::dispatch::scene::reference_3d(e, crate::word_as(collidee))
                )
                .addr()
                    == 0
            }
        };
        if gone {
            e.vcall(at, 0xc4, &args![1u32]);
        }
    }
}

/// `float` 24.0 at `0104e0e8`; `TES` (`011dea10`); `00457880` (`TES`'s material kind at a
/// point) and `008cfad0` (the hit sound).
const FLOAT_TWENTY_FOUR: u32 = 0x0104_e0e8;

// Typed from 008cc740
/// The arrow hits the ground or a static at `point` (surface `normal`): a new record of type 2
/// whose point is `point` plus 24 units along the normalized `DeltaS`, identity rotation and the
/// controller's velocity; a kind at `point` that the exe's byte map sends there (`00457880` on
/// `TES`) also takes the bounce path ([`bounce`]). State 1, the hit sound ([`HIT_SOUND`] with the
/// velocity's length), the shooter's process told ([`PROCESS_TOLD`]), and for each of the
/// arrow's enchantment ([`word_at_a8`], its effects at +0x18), `009ee040`'s (+0x30) and
/// `004f9bf0`'s (+0x18) the shooter's magic caster (+0x88) casts it at the item (slots 0x40, 0x48,
/// [`RELEASE_CAST`]). With an enchantment the arrow then drops (`008cc6d0(3)`).
pub fn hit_ground_record(e: &mut Engine, this: Ptr, point: Ptr, normal: Ptr) {
    let at = this.addr();
    new_collision(e, this);
    e.with_stack(0x18, |e, locals| {
        let direction = locals.addr();
        let sum = direction + 0xc;
        copy_words(e, direction, at + DELTA, 3);
        { let arg0 = direction; engine_core::typed_call!(crate::forms::FAMILY, 0x0052_5340, crate::forms::impact_records::normalize_direction(e, crate::word_as(arg0)); registers arg0) };
        let length = x87_quiet_bits(e.mem.u32(FLOAT_TWENTY_FOUR));
        typed_call!(
            crate::pathing::FAMILY,
            0x0043_9180,
            crate::pathing::point::scale_by(e, crate::word_as(direction), crate::word_as(length))
        );
        let record = e.mem.u32(at + COLLISION);
        e.mem.set_u32(record + COLLISION_TYPE, 2);
        let record = e.mem.u32(at + COLLISION);
        e.mem.set_u32(record + COLLISION_CLOSEST_OBJECT, 0);
        let record = e.mem.u32(at + COLLISION);
        e.mem.set_u32(record + COLLISION_COLLIDEE, 0);
        let record = e.mem.u32(at + COLLISION);
        copy_words(e, record + COLLISION_NORMAL, normal.addr(), 3);
        let moved = typed_call!(
            crate::pathing::FAMILY,
            0x0043_9e90,
            crate::pathing::point::add(
                e,
                crate::word_as(point),
                crate::word_as(sum),
                crate::word_as(direction)
            )
        )
        .addr();
        let record = e.mem.u32(at + COLLISION);
        copy_words(e, record + COLLISION_POINT, moved, 3);
    });
    let record = e.mem.u32(at + COLLISION);
    copy_words(e, record + COLLISION_ROTATION, IDENTITY_ROTATION, 9);
    let record = e.mem.u32(at + COLLISION);
    copy_words(e, record + COLLISION_VELOCITY, ZERO_POINT, 3);
    take_controller_velocity(e, this);
    let tes = e.mem.u32(TES);
    let kind = typed_call!(
        crate::cell_refs::FAMILY,
        0x0045_7880,
        crate::cell_refs::tes::fn_00457880(e, crate::word_as(tes), crate::word_as(point))
    );
    if takes_bounce_path(kind) {
        typed_call!(FAMILY, 0x008c_cce0, bounce(e, this, point, normal));
    }
    e.mem.set_u32(at + STATE, 1);
    let velocity = e.mem.u32(at + COLLISION) + COLLISION_VELOCITY;
    let speed = f64::from(typed_call!(
        crate::pathing::FAMILY,
        0x0045_7990,
        crate::pathing::point::length(e, crate::word_as(velocity))
    ));
    let volume = x87_store32(speed);
    let [x, y, z] = super::projectile::point_words(e, point.addr());
    typed_call!(
        super::FAMILY,
        0x008c_fad0,
        super::actor_p7::fake_weapon_hit_sound(
            e,
            crate::word_as(at),
            crate::word_as(volume),
            crate::word_as(x),
            crate::word_as(y),
            crate::word_as(z),
            0u32,
            crate::word_as(kind)
        )
    );
    let shooter = e.mem.u32(at + SHOOTER);
    if shooter != 0 && e.vcall(shooter, 0x428, &[]).u32() != 0 {
        let shooter = e.mem.u32(at + SHOOTER);
        let process = e.vcall(shooter, 0x428, &[]).u32();
        typed_call!(
            super::FAMILY,
            0x008d_0600,
            super::process_lists::print_lists(
                e,
                crate::word_as(process),
                crate::word_as(point),
                0u32
            )
        );
    }
    if e.mem.u32(at + SHOOTER) != 0 {
        if typed_call!(FAMILY, 0x008c_dd90, word_at_a8(e, this)) != 0 {
            let item = typed_call!(FAMILY, 0x008c_dd90, word_at_a8(e, this));
            cast_on_hit(e, this, if item == 0 { 0 } else { item + 0x18 });
        }
        if typed_call!(
            super::FAMILY,
            0x009e_e040,
            super::operations::dialogue_package_get_actor_started_conversation(
                e,
                crate::word_as(this)
            )
        )
        .addr()
            != 0
        {
            let item = typed_call!(
                super::FAMILY,
                0x009e_e040,
                super::operations::dialogue_package_get_actor_started_conversation(
                    e,
                    crate::word_as(this)
                )
            )
            .addr();
            cast_on_hit(e, this, if item == 0 { 0 } else { item + 0x30 });
        }
        if typed_call!(
            crate::scene::FAMILY,
            0x004f_9bf0,
            crate::scene::helpers::word_at_ac(e, crate::word_as(this))
        ) != 0
        {
            let item = typed_call!(
                crate::scene::FAMILY,
                0x004f_9bf0,
                crate::scene::helpers::word_at_ac(e, crate::word_as(this))
            );
            cast_on_hit(e, this, if item == 0 { 0 } else { item + 0x18 });
        }
    }
    if typed_call!(FAMILY, 0x008c_dd90, word_at_a8(e, this)) != 0 {
        typed_call!(FAMILY, 0x008c_c6d0, set_word_8c(e, this, 3));
    }
}

/// One cast of [`hit_ground_record`]: on the shooter's magic caster (`+0x88`), slot 0x40 with
/// `spell`, slot 0x48 with 0, then [`RELEASE_CAST`] with the arrow's item (`007af430`).
fn cast_on_hit(e: &mut Engine, this: Ptr, spell: u32) {
    let caster = e.mem.u32(this.addr() + SHOOTER) + 0x88;
    e.vcall(caster, 0x40, &args![spell]);
    let caster = e.mem.u32(this.addr() + SHOOTER) + 0x88;
    e.vcall(caster, 0x48, &args![0u32]);
    let item = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, this));
    let caster = e.mem.u32(this.addr() + SHOOTER) + 0x88;
    typed_call!(
        crate::magic::FAMILY,
        0x0081_5870,
        crate::magic::magic_caster::magic_caster_release_cast(
            e,
            crate::word_as(caster),
            crate::word_as(item)
        )
    );
}

/// `float` 512.0, 2.0, 200.0, 18.0 at `010231a0`, `010162c0`, `0102226c`, `01047224`; `double`
/// 18.0 and 2.0 at `010356f0`, `01011590`; `float` -1024.0 at `01085c58`.
const FLOAT_512: u32 = 0x0102_31a0;
const FLOAT_200: u32 = 0x0102_226c;
const FLOAT_EIGHTEEN: u32 = 0x0104_7224;
const DOUBLE_EIGHTEEN: u32 = 0x0103_56f0;
const FLOAT_MINUS_1024: u32 = 0x0108_5c58;
/// The settings the actor hit reads: the impulse (`011cf624`) and the chance of keeping the
/// arrow (`011cf510`, read as an integer through `0043d4d0`).
const SETTING_IMPULSE: u32 = 0x011c_f624;
const SETTING_KEEP_CHANCE: u32 = 0x011c_f510;
const HIT_ACTOR: u32 = 0x005a_c750;
const ANGLE_SET: u32 = 0x004a_0c90;
const MATRIX_PRODUCT: u32 = 0x0043_f8d0;

// Typed from 008cba30
/// The arrow hits `target` at `point` (surface `normal`): a new collision record of type 0
/// (point, normal, identity rotation, the controller's velocity) and state 1. With a `target`:
/// the shooter's process hears of it, the target is recorded and told; when the shooter is the
/// player (or `00493bb0` holds for it), the target's slot 0x22C (with 0) answers false and then
/// true, and slot 0x21C is false or slot 0x38C true, the target's 3D is pushed with
/// `006466e0(impulse setting, 1)` from 1024 units behind the arrow along its forward axis.
/// Then a ray (`008cfbc0`, 9 words) from 512 units behind the arrow along its heading (slot
/// 0x2BC) and pitch (`00931d70`) finds a node of the target's 3D: the record gets the point 18
/// units deeper and the rotation in that node's space, and the node's collision body is kept.
/// When nothing was found, or `00894d60`, the target's process and `009a6ae0` hold and the point
/// is at or above the target's position plus half its height (`008853a0`), a second search
/// (`00c7ff40` with 7 in the latter case, else `00c806b0` with a 200-unit pick at `point`)
/// gives the node; without one the arrow falls and stops. A found body takes the hit
/// (`008d0020`). A kind (`006205a0` of the node's body's `004ae6a0`) that the exe's byte map
/// sends there makes the arrow bounce; when slot 0x21C holds and slot 0x38C does not, the arrow
/// falls and drops (`008cc6d0(3)`); otherwise, without an enchantment, `00487f50() % 100` below
/// the keep-chance setting gives the target the arrow's item (slot 0x190 with it, 0, 1) and
/// sets `bAddedToInventory`.
pub fn hit_target(e: &mut Engine, this: Ptr, point: Ptr, normal: Ptr, target: Ptr) {
    let at = this.addr();
    let record = new_collision(e, this);
    e.mem.set_u32(record + COLLISION_TYPE, 0);
    let record = e.mem.u32(at + COLLISION);
    e.mem.set_u32(record + COLLISION_CLOSEST_OBJECT, 0);
    let record = e.mem.u32(at + COLLISION);
    e.mem.set_u32(record + COLLISION_COLLIDEE, 0);
    let record = e.mem.u32(at + COLLISION);
    copy_words(e, record + COLLISION_NORMAL, normal.addr(), 3);
    let record = e.mem.u32(at + COLLISION);
    copy_words(e, record + COLLISION_POINT, point.addr(), 3);
    let record = e.mem.u32(at + COLLISION);
    copy_words(e, record + COLLISION_ROTATION, IDENTITY_ROTATION, 9);
    let record = e.mem.u32(at + COLLISION);
    copy_words(e, record + COLLISION_VELOCITY, ZERO_POINT, 3);
    take_controller_velocity(e, this);
    e.mem.set_u32(at + STATE, 1);
    if target.is_null() {
        return;
    }
    e.with_stack(0x320, |e, frame| {
        let local = |offset: u32| frame.addr() + 0x320 - offset;
        actor_hit(e, this, point, normal, target, &local);
    });
}

/// The part of [`hit_target`] after the record is built (`target` not null); `local(n)` is the
/// address of the exe's `EBP - n`.
fn actor_hit(
    e: &mut Engine,
    this: Ptr,
    point: Ptr,
    normal: Ptr,
    target: Ptr,
    local: &dyn Fn(u32) -> u32,
) {
    let at = this.addr();
    let target_at = target.addr();
    let node = e.vcall(at, 0x1d0, &[]).u32();
    let shooter = e.mem.u32(at + SHOOTER);
    if shooter != 0 && e.vcall(shooter, 0x428, &[]).u32() != 0 {
        let position = e.vcall(target_at, 0x1f4, &[]).u32();
        let shooter = e.mem.u32(at + SHOOTER);
        let process = e.vcall(shooter, 0x428, &[]).u32();
        typed_call!(
            super::FAMILY,
            0x008d_0600,
            super::process_lists::print_lists(
                e,
                crate::word_as(process),
                crate::word_as(position),
                1u32
            )
        );
    }
    let record = e.mem.u32(at + COLLISION);
    e.mem.set_u32(record + COLLISION_COLLIDEE, target_at);
    typed_call!(
        super::FAMILY,
        0x008a_5300,
        super::actor_alert::process_slot_778(e, crate::word_as(target))
    );
    let collidee = e.mem.u32(e.mem.u32(at + COLLISION) + COLLISION_COLLIDEE);
    let collidee_word = typed_call!(
        crate::scripts::FAMILY,
        0x005d_43c0,
        crate::scripts::fields::tesscriptfunctions_member_address_at_44(
            e,
            crate::word_as(collidee)
        )
    );
    let item = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, this));
    e.call(HIT_ACTOR, &args![item, collidee_word, 0x100u32]);

    let shooter = e.mem.u32(at + SHOOTER);
    if shooter != 0
        && (shooter == e.mem.u32(PLAYER)
            || (typed_call!(
                crate::ai_queries::FAMILY,
                0x0049_3bb0,
                crate::ai_queries::queries::byte_at_104(e, crate::word_as(shooter))
            ) != 0))
        && !e.vcall(target_at, 0x22c, &args![0u32]).bool()
        && e.vcall(target_at, 0x22c, &args![0u32]).bool()
        && (!e.vcall(target_at, 0x21c, &[]).bool() || e.vcall(target_at, 0x38c, &[]).bool())
    {
        let target_node = typed_call!(
            crate::dispatch::FAMILY,
            0x0043_fcd0,
            crate::dispatch::scene::reference_3d(e, crate::word_as(target))
        )
        .addr();
        if target_node != 0 {
            push_target(e, this, node, target_node, local);
        }
    }

    let mut body = 0u32;
    let player = e.mem.u32(PLAYER);
    let ray_root = if target_at == player {
        typed_call!(
            super::FAMILY,
            0x0095_0bb0,
            super::actor_update::player_3d(e, crate::word_as(player), 0u8)
        )
    } else {
        typed_call!(
            crate::dispatch::FAMILY,
            0x0043_fcd0,
            crate::dispatch::scene::reference_3d(e, crate::word_as(target))
        )
        .addr()
    };
    let distance = local(0xcc);
    e.mem
        .set_u32(distance, x87_quiet_bits(e.mem.u32(FLOAT_512)));
    let direction = local(0xd8);
    let heading = local(0xfc);
    let pitch = local(0x120);
    typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, direction));
    typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, heading));
    typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, pitch));
    let angle = e.vcall(at, 0x2bc, &args![0u32]).f64();
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_0c90,
        crate::cell_refs::bgsdecalmanager::fn_004a0c90(
            e,
            crate::word_as(heading),
            crate::word_as(x87_store32(angle))
        )
    );
    let looking = typed_call!(
        super::FAMILY,
        0x0093_1d70,
        super::movement::looking(e, crate::word_as(this))
    );
    {
        let arg0 = pitch;
        let arg1 = x87_store32(looking);
        engine_core::typed_call!(crate::forms::FAMILY, 0x0052_4ac0, crate::forms::impact_records::nimatrix3_make_x_rotation(e, crate::word_as(arg0), crate::word_as(arg1)); registers arg0, arg1)
    };
    let product = e
        .call(MATRIX_PRODUCT, &args![heading, local(0x144), pitch])
        .u32();
    copy_words(e, heading, product, 9);
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_9f50,
        crate::cell_refs::reference_updates::multibound_matrix_get_axis(
            e,
            crate::word_as(heading),
            1u32,
            crate::word_as(direction)
        )
    );
    {
        let arg0 = direction;
        engine_core::typed_call!(crate::forms::FAMILY, 0x0052_5340, crate::forms::impact_records::normalize_direction(e, crate::word_as(arg0)); registers arg0)
    };
    let two = x87_quiet_bits(e.mem.u32(FLOAT_TWO));
    let reach = x87_quiet_bits(e.mem.u32(distance));
    let ahead = typed_call!(
        crate::dispatch::FAMILY,
        0x0045_bb20,
        crate::dispatch::math::times(
            e,
            crate::word_as(direction),
            crate::word_as(local(0x15c)),
            crate::word_as(reach)
        )
    )
    .addr();
    let back = typed_call!(
        crate::dispatch::FAMILY,
        0x0053_d280,
        crate::dispatch::math::divided(
            e,
            crate::word_as(ahead),
            crate::word_as(local(0x150)),
            crate::word_as(two)
        )
    )
    .addr();
    let position = e.vcall(at, 0x1f4, &[]).u32();
    let start = local(0x168);
    typed_call!(
        crate::pathing::FAMILY,
        0x0043_9ef0,
        crate::pathing::point::subtract(
            e,
            crate::word_as(position),
            crate::word_as(start),
            crate::word_as(back)
        )
    );

    let mut found = false;
    let alive = !e.vcall(target_at, 0x22c, &args![1u32]).bool();
    let target_node = e.vcall(target_at, 0x1d0, &[]).u32();
    let [x, y, z] = super::projectile::point_words(e, start);
    let [dx, dy, dz] = super::projectile::point_words(e, direction);
    let mut bone = typed_call!(
        super::FAMILY,
        0x008c_fbc0,
        super::run_008cfbc0::ray(
            e,
            crate::word_as(target_node),
            crate::word_as(x),
            crate::word_as(y),
            crate::word_as(z),
            crate::word_as(dx),
            crate::word_as(dy),
            crate::word_as(dz),
            crate::word_as(distance),
            crate::word_as(u32::from(alive))
        )
    )
    .addr();
    if bone != 0 {
        let depth = x87_add(x87_load32(e.mem.u32(distance)), e.mem.f64(DOUBLE_EIGHTEEN));
        let depth = x87_store32(depth);
        typed_call!(
            crate::dispatch::FAMILY,
            0x0045_bb20,
            crate::dispatch::math::times(
                e,
                crate::word_as(direction),
                crate::word_as(local(0x180)),
                crate::word_as(x87_quiet_bits(depth))
            )
        );
        place_on_bone(
            e,
            this,
            node,
            bone,
            Some(start),
            local(0x180),
            local,
            BoneLocals::FIRST,
        );
        let object = { let arg0 = bone; engine_core::typed_call!(crate::forms::FAMILY, 0x004b_5260, crate::forms::impact_records::find_first_collision_object(e, crate::word_as(arg0)); registers arg0) }.u32();
        if object != 0 {
            body = typed_call!(
                crate::distant_terrain::FAMILY,
                0x006f_a820,
                crate::distant_terrain::runs::held_at_10(e, crate::word_as(object))
            );
        }
        found = true;
    }

    let mut blocked = false;
    if typed_call!(
        super::FAMILY,
        0x0089_4d60,
        super::actor_steps::is_blocking(e, crate::word_as(target))
    ) && typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, target)) != 0
        && typed_call!(
            super::FAMILY,
            0x009a_6ae0,
            super::combat_utilities::facing::is_target_in_hit_cone(
                e,
                crate::word_as(target),
                crate::word_as(this),
                engine_core::Ptr::new(0)
            )
        )
    {
        let source = typed_call!(
            crate::dispatch::FAMILY,
            0x0043_6aa0,
            crate::dispatch::refs::position(e, crate::word_as(target))
        )
        .addr();
        let feet = local(0x228);
        copy_words(e, feet, source, 3);
        let height = f64::from(typed_call!(
            super::FAMILY,
            0x0088_53a0,
            super::actor_update::height(e, crate::word_as(target))
        ));
        let half = x87_div(height, e.mem.f64(DOUBLE_TWO));
        let top = x87_store32(x87_add(half, x87_m32(e.mem.u32(feet + 8))));
        // `FCOMPP; TEST AH,1; JNZ`: the point's height at or above the middle (not unordered)
        // marks it blocked.
        if x87_load32(e.mem.u32(point.addr() + 8)) >= x87_load32(top) {
            blocked = true;
        }
    }

    if !found || blocked {
        let pick = local(0x240);
        let from = local(0x250);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x0062_40d0,
            crate::havok::collision_listener::construct_record(e, crate::word_as(pick))
        );
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, from));
        typed_call!(
            crate::dispatch::FAMILY,
            0x004a_3e00,
            crate::dispatch::math::havok_vector(e, crate::word_as(from), crate::word_as(point))
        );
        typed_call!(
            super::FAMILY,
            0x008a_50f0,
            super::actor_alert::copy_xyz_from(e, crate::word_as(pick), crate::word_as(from))
        );
        let radius = x87_quiet_bits(e.mem.u32(FLOAT_200));
        typed_call!(
            super::FAMILY,
            0x008a_50d0,
            super::actor_alert::set_lane_3(e, crate::word_as(pick), crate::word_as(radius))
        );
        let picked = if blocked {
            engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00c7_ff40,
                crate::havok::world_queries::find_layer(
                    e,
                    crate::word_as(ray_root),
                    crate::word_as(7u32)
                )
            ))
            .u32()
        } else {
            let alive = !e.vcall(target_at, 0x22c, &args![1u32]).bool();
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00c8_06b0,
                crate::havok::entity_simulation::bhkutilfunctions_update_frame_bytes(
                    e,
                    crate::word_as(ray_root),
                    crate::word_as(pick),
                    crate::word_as(u32::from(alive))
                )
            )
        };
        if picked != 0 {
            body = picked;
            let object = typed_call!(
                crate::dispatch::FAMILY,
                0x004a_e750,
                crate::dispatch::scene::character_proxy(e, crate::word_as(body))
            );
            let owner = typed_call!(
                crate::forms::FAMILY,
                0x004b_5a20,
                crate::forms::operations::cast_collision_property(e, crate::word_as(object))
            );
            if owner != 0 {
                bone = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, owner));
                let depth = x87_quiet_bits(e.mem.u32(FLOAT_EIGHTEEN));
                typed_call!(
                    crate::dispatch::FAMILY,
                    0x0045_bb20,
                    crate::dispatch::math::times(
                        e,
                        crate::word_as(direction),
                        crate::word_as(local(0x264)),
                        crate::word_as(depth)
                    )
                );
                place_on_bone(
                    e,
                    this,
                    node,
                    bone,
                    None,
                    local(0x264),
                    local,
                    BoneLocals::SECOND,
                );
            }
        }
        if e.mem
            .u32(e.mem.u32(at + COLLISION) + COLLISION_CLOSEST_OBJECT)
            == 0
        {
            typed_call!(FAMILY, 0x008c_cfb0, fall(e, this, target));
            return;
        }
    }

    if body != 0 {
        let rotation = typed_call!(
            crate::forms::FAMILY,
            0x0046_1130,
            crate::forms::unplaced_members::member_68(e, crate::word_as(node))
        );
        let forward = typed_call!(
            crate::dispatch::FAMILY,
            0x004b_4500,
            crate::dispatch::math::rotate(
                e,
                crate::word_as(rotation),
                crate::word_as(local(0x304)),
                crate::word_as(FORWARD_AXIS)
            )
        )
        .addr();
        let [x, y, z] = super::projectile::point_words(e, point.addr());
        let [dx, dy, dz] = super::projectile::point_words(e, forward);
        typed_call!(
            super::FAMILY,
            0x008d_0020,
            super::run_008cfbc0::push(
                e,
                crate::word_as(at),
                crate::word_as(x),
                crate::word_as(y),
                crate::word_as(z),
                crate::word_as(dx),
                crate::word_as(dy),
                crate::word_as(dz),
                crate::word_as(body)
            )
        );
    }

    let closest = e
        .mem
        .u32(e.mem.u32(at + COLLISION) + COLLISION_CLOSEST_OBJECT);
    if closest != 0 {
        let closest = e
            .mem
            .u32(e.mem.u32(at + COLLISION) + COLLISION_CLOSEST_OBJECT);
        let object = typed_call!(
            crate::dispatch::FAMILY,
            0x0043_b610,
            crate::dispatch::scene::collision_object(e, crate::word_as(closest))
        )
        .addr();
        let rigid = if object == 0 {
            0
        } else {
            typed_call!(
                crate::distant_terrain::FAMILY,
                0x006f_a820,
                crate::distant_terrain::runs::held_at_10(e, crate::word_as(object))
            )
        };
        let material = if rigid == 0 {
            0
        } else {
            typed_call!(
                crate::scene::FAMILY,
                0x004a_e6a0,
                crate::scene::containers::proxy_list_count(e, crate::word_as(rigid))
            )
        };
        if material != 0 {
            let kind = engine_core::typed_call!(
                crate::havok::FAMILY,
                0x0062_05a0,
                crate::havok::zone_target::material_index(e, crate::word_as(material))
            );
            if takes_bounce_path(kind) {
                typed_call!(FAMILY, 0x008c_cce0, bounce(e, this, point, normal));
                return;
            }
        }
    }

    if e.vcall(target_at, 0x21c, &[]).bool() && !e.vcall(target_at, 0x38c, &[]).bool() {
        typed_call!(FAMILY, 0x008c_cfb0, fall(e, this, target));
        typed_call!(FAMILY, 0x008c_c6d0, set_word_8c(e, this, 3));
        return;
    }
    if typed_call!(FAMILY, 0x008c_dd90, word_at_a8(e, this)) == 0 {
        let roll = typed_call!(
            crate::forms::FAMILY,
            0x0048_7f50,
            crate::forms::leveled_list::random_number(e)
        ) % 100;
        let chance = typed_call!(
            crate::multibound::FAMILY,
            0x0043_d4d0,
            crate::multibound::getters::setting_value(e, crate::word_as(SETTING_KEEP_CHANCE))
        );
        if roll < e.mem.u32(chance) {
            let item = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, this));
            e.vcall(target_at, 0x190, &args![item, 0u32, 1u32]);
            e.mem.set_u8(at + ADDED_TO_INVENTORY, 1);
        }
    }
}

/// The locals one bone placement of [`hit_target`] uses (the exe's `EBP - n`): the inverse
/// transform, the sum, the result point, the inverse rotation and the product.
struct BoneLocals {
    transform: u32,
    sum: u32,
    result: u32,
    rotation: u32,
    product: u32,
}

impl BoneLocals {
    const FIRST: BoneLocals = BoneLocals {
        transform: 0x1b4,
        sum: 0x1c0,
        result: 0x1cc,
        rotation: 0x1f0,
        product: 0x214,
    };
    const SECOND: BoneLocals = BoneLocals {
        transform: 0x298,
        sum: 0x2a4,
        result: 0x2b0,
        rotation: 0x2d4,
        product: 0x2f8,
    };
}

/// One bone placement of [`hit_target`]: the record's point becomes `origin + depth` in the
/// bone's space (`origin` the ray start, or with `None` the bone's own position `0045bb80`,
/// read where the exe reads it) (`00476a80`, the inverse of the bone's transform `004b4880`,
/// `00439e90`, `00524c40`), its rotation the inverse of the bone's rotation (`004b46a0`)
/// times the arrow's (`0043f8d0`), and its closest object the bone.
#[allow(clippy::too_many_arguments)]
fn place_on_bone(
    e: &mut Engine,
    this: Ptr,
    node: u32,
    bone: u32,
    origin: Option<u32>,
    depth: u32,
    local: &dyn Fn(u32) -> u32,
    locals: BoneLocals,
) {
    let transform = local(locals.transform);
    typed_call!(
        crate::dispatch::FAMILY,
        0x0047_6a80,
        crate::dispatch::math::transform_new(e, crate::word_as(transform))
    );
    let world = typed_call!(
        crate::forms::FAMILY,
        0x0046_1130,
        crate::forms::unplaced_members::member_68(e, crate::word_as(bone))
    );
    typed_call!(
        crate::dispatch::FAMILY,
        0x004b_4880,
        crate::dispatch::math::invert_non_uniform(
            e,
            crate::word_as(world),
            crate::word_as(transform)
        )
    );
    let origin = match origin {
        Some(origin) => origin,
        None => typed_call!(
            crate::draw::FAMILY,
            0x0045_bb80,
            crate::draw::packet::world_translate(e, crate::word_as(bone))
        ),
    };
    let sum = typed_call!(
        crate::pathing::FAMILY,
        0x0043_9e90,
        crate::pathing::point::add(
            e,
            crate::word_as(origin),
            crate::word_as(local(locals.sum)),
            crate::word_as(depth)
        )
    )
    .addr();
    let result = engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0052_4c40,
        crate::forms::file_records::tesobjectweap_query_matrix_multiply_vector(
            e,
            crate::word_as(transform),
            crate::word_as(local(locals.result)),
            crate::word_as(sum)
        )
    )
    .addr();
    let record = e.mem.u32(this.addr() + COLLISION);
    copy_words(e, record + COLLISION_POINT, result, 3);
    let rotation = local(locals.rotation);
    typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, rotation));
    let world = typed_call!(
        crate::forms::FAMILY,
        0x0046_1130,
        crate::forms::unplaced_members::member_68(e, crate::word_as(bone))
    );
    typed_call!(
        crate::scene::FAMILY,
        0x004b_46a0,
        crate::scene::maths::inverse_into(e, crate::word_as(world), crate::word_as(rotation))
    );
    let own = typed_call!(
        crate::forms::FAMILY,
        0x0046_1130,
        crate::forms::unplaced_members::member_68(e, crate::word_as(node))
    );
    let product = e
        .call(MATRIX_PRODUCT, &args![rotation, local(locals.product), own])
        .u32();
    let record = e.mem.u32(this.addr() + COLLISION);
    copy_words(e, record + COLLISION_ROTATION, product, 9);
    let record = e.mem.u32(this.addr() + COLLISION);
    e.mem.set_u32(record + COLLISION_CLOSEST_OBJECT, bone);
}

/// The impulse part of [`hit_target`]: the target's 3D is released from its force
/// (`00cb9650`) and set to motion 1, updated, and pushed (`0062b660`) along the arrow's
/// forward axis from 1024 units behind its position with the impulse `006466e0(setting, 1)`.
fn push_target(e: &mut Engine, this: Ptr, node: u32, target_node: u32, local: &dyn Fn(u32) -> u32) {
    let at = this.addr();
    let setting = typed_call!(
        crate::game_update::FAMILY,
        0x0040_3e20,
        crate::game_update::readers::setting_float(e, crate::word_as(SETTING_IMPULSE))
    );
    let value = x87_quiet_bits(e.mem.u32(setting));
    let impulse = f64::from(engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0064_66e0,
        crate::forms::entry_conditions::combatformulas_query_float_function(
            e,
            crate::word_as(value),
            crate::word_as(1u32)
        )
    ));
    let impulse = x87_store32(impulse);
    engine_core::typed_call!(crate::havok::FAMILY, 0x00cb_9650, crate::havok::constraints_and_entities::bhkforcecontroller_link::bhk_force_controller_remove_force(e, crate::word_as(target_node)); words target_node);
    typed_call!(
        crate::havok::FAMILY,
        0x00c6_a350,
        crate::havok::display_streams::bhk_world_set_motion(
            e,
            crate::word_as(target_node),
            crate::word_as(1u32),
            crate::word_as(1u32),
            crate::word_as(0u32),
            crate::word_as(1u32)
        )
    );
    let update = local(0x84);
    typed_call!(
        crate::game_update::FAMILY,
        0x0043_d410,
        crate::game_update::frame::update_data_new(e, crate::word_as(update), 0.0f32, 0u8, 0u8)
    );
    typed_call!(
        crate::scene::FAMILY,
        0x00a5_9c60,
        crate::scene::walk::update(e, crate::word_as(target_node), crate::word_as(update))
    );
    let forward = local(0x90);
    let rotation = typed_call!(
        crate::forms::FAMILY,
        0x0046_1130,
        crate::forms::unplaced_members::member_68(e, crate::word_as(node))
    );
    typed_call!(
        crate::dispatch::FAMILY,
        0x004b_4500,
        crate::dispatch::math::rotate(
            e,
            crate::word_as(rotation),
            crate::word_as(forward),
            crate::word_as(FORWARD_AXIS)
        )
    );
    typed_call!(
        crate::dispatch::FAMILY,
        0x004a_0c10,
        crate::dispatch::math::normalize(e, crate::word_as(forward))
    );
    let back = x87_quiet_bits(e.mem.u32(FLOAT_MINUS_1024));
    let offset = typed_call!(
        crate::dispatch::FAMILY,
        0x0045_bb20,
        crate::dispatch::math::times(
            e,
            crate::word_as(forward),
            crate::word_as(local(0x9c)),
            crate::word_as(back)
        )
    )
    .addr();
    let position = e.vcall(at, 0x1f4, &[]).u32();
    let from = typed_call!(
        crate::pathing::FAMILY,
        0x0043_9e90,
        crate::pathing::point::add(
            e,
            crate::word_as(position),
            crate::word_as(local(0xa8)),
            crate::word_as(offset)
        )
    )
    .addr();
    copy_words(e, forward, from, 3);
    let origin = local(0xc0);
    typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, origin));
    typed_call!(
        crate::dispatch::FAMILY,
        0x004a_3e00,
        crate::dispatch::math::havok_vector(e, crate::word_as(origin), crate::word_as(forward))
    );
    engine_core::typed_call!(
        crate::env::FAMILY,
        0x0062_b660,
        crate::env::collision::explosion(
            e,
            crate::word_as(target_node),
            crate::word_as(origin),
            f32::from_bits(x87_quiet_bits(impulse)),
            Ptr::NULL
        )
    );
}
