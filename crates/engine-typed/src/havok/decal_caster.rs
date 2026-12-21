//! `fallout shared/havok/decalcaster`: `DecalCaster`, which keeps a sphere phantom in a smart
//! pointer at +0x3a0, names it, feeds it contact records and casts through it. The record, filter
//! and phantom helpers it calls stay by address.
//!
//! **Threads.** Main: `Threads::Main`. **Floats.** Main-thread code: plain `f32`, with the x87
//! quieting the translation does at each load (`x87_quiet`), since a `FLD`/`FSTP` pair only quiets
//! a signalling NaN here; a single x87 operation on two floats is the same at either precision,
//! and the stored results go through the x87 store the translation uses (`x87_store32`).

use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::x87::{x87_quiet, x87_store32};
use engine_core::{args, typed_call, Engine};

use super::{camera_caster, FAMILY};

/// Offset of the smart pointer that holds the phantom.
const PHANTOM_OFFSET: u32 = 0x3a0;
/// The string `"DecalCaster"` the initializer names the phantom with.
const NAME_STRING: u32 = 0x0104_dcf0;
/// The double the value of `00622f80` is compared with (0.0).
const ZERO: u32 = 0x0101_2060;

/// `006219f0` (unnamed in the engine map): `thiscall`, `RET 4`.
/// `00cabb00` (Ghidra names it `hkColor::rgbFromChars`, unconfirmed): cdecl, four words.
const COLOR_FROM_BYTES: u32 = 0x00ca_bb00;
/// `00621480` (unnamed in the engine map): cdecl, one word.
/// `00621b20` (unnamed in the engine map): `thiscall`, `RET 4`; takes a `float`.
const OWNER_SET_VALUE: u32 = 0x0062_1b20;
/// `006233c0` (`run_00623370.rs`): `thiscall`, `RET 4`.

// Typed from 00622d60
/// `DecalCaster::Init` (engine map name). `thiscall`, `RET 8` (a `float` and a word), the stack
/// realigned to 16 bytes. Builds a sphere shape of the radius (0x14 bytes from `00aa13e0`,
/// `0056e950` with the radius and 1), fills the 0x60-byte record kept on the stack (its first word
/// is what `00559450` answers for a 4-byte word built with `008c71b0`, layer `0x27` through
/// `004a39f0` and `source` through `0059ce80`; its second word the pointer `004ae750` answers for
/// the shape; `0056e120` on `record + 0x20`), makes the phantom from it (0x18 bytes,
/// `0056e2d0`), stores it in the smart pointer at `this + 0x3a0` (`0066b0d0`), names the held
/// object `"DecalCaster"` (`00622f20`), sets the multi-layer collision of layer `0x27`
/// (`00c82870` with `0x1fe3f637` and `0xfffffd47`) and destroys the record. The FS:[0]
/// exception frame is not modelled.
pub fn decal_caster_init(e: &mut Engine, this: Ptr, radius: f32, source: u32) {
    let shape_block = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, 0x14u32)
    );
    let shape = if shape_block == 0 {
        0
    } else {
        // The radius travels through the x87 stack (`FLD`/`FSTP`).
        typed_call!(crate::cell_refs::FAMILY, 0x0056_e950, crate::cell_refs::components::bhk_sphere_shape_bhk_sphere_shape(e, crate::word_as(shape_block), crate::word_as(x87_quiet(radius)), 1u8); words shape_block, x87_quiet(radius), 1u32).addr()
    };
    // The exe's frame: `EBP` on a 16-byte boundary (`AND ESP,0xfffffff0`), 0xb4 bytes below it;
    // the record at `EBP-0x90` and the filter at `EBP-0x94`.
    e.with_stack(0xb4 + 0x10, |e, raw| {
        let ebp = (raw.addr().wrapping_add(0xb4 + 0xf)) & !0xf;
        let record = ebp.wrapping_sub(0x90);
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_e090,
            crate::cell_refs::lifecycle::tesobjectrefr_query_2(e, crate::word_as(record))
        );
        let filter = ebp.wrapping_sub(0x94);
        typed_call!(
            crate::dispatch::FAMILY,
            0x008c_71b0,
            crate::dispatch::refs::store_word(e, crate::word_as(filter), 0u32)
        );
        typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_39f0,
            crate::cell_refs::methods::bgsdecalmanager_set_mask(e, crate::word_as(filter), 0x27u32)
        );
        typed_call!(
            crate::scripts::FAMILY,
            0x0059_ce80,
            crate::scripts::conditions::fn_0059ce80(
                e,
                crate::word_as(filter),
                crate::word_as(source)
            )
        );
        let info = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, filter));
        e.mem.set_u32(record, info);
        let shape_pointer = typed_call!(
            crate::dispatch::FAMILY,
            0x004a_e750,
            crate::dispatch::scene::character_proxy(e, crate::word_as(shape))
        );
        e.mem.set_u32(record.wrapping_add(4), shape_pointer);
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_e120,
            crate::cell_refs::operations::tesobjectrefr_invoke_offset_2(
                e,
                crate::word_as(record.wrapping_add(0x20))
            )
        );
        let phantom_block = typed_call!(
            crate::crt::FAMILY,
            0x00aa_13e0,
            crate::crt::ni_file::allocate(e, 0x18u32)
        );
        let phantom = if phantom_block == 0 {
            0
        } else {
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0056_e2d0,
                crate::cell_refs::components::bhk_simple_shape_phantom_bhk_simple_shape_phantom(
                    e,
                    crate::word_as(phantom_block),
                    crate::word_as(record)
                )
            )
            .addr()
        };
        let holder = this.addr().wrapping_add(PHANTOM_OFFSET);
        typed_call!(
            crate::scene::FAMILY,
            0x0066_b0d0,
            crate::scene::helpers::pointer_assign(
                e,
                crate::word_as(holder),
                crate::word_as(phantom)
            )
        );
        let held = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, holder));
        typed_call!(
            FAMILY,
            0x0062_2f20,
            name_phantom(e, Ptr::new(held), NAME_STRING)
        );
        typed_call!(
            crate::havok::FAMILY,
            0x00c8_2870,
            crate::havok::collision_filter::bhk_collision_filter_set_multi_layer_collision(
                e,
                0x27u32,
                0x1fe3_f637u32,
                0xffff_fd47u32
            )
        );
        typed_call!(
            crate::refr_3d::FAMILY,
            0x0056_ea90,
            crate::refr_3d::collision::fn_0056ea90(e, crate::word_as(record))
        );
    });
}

// Typed from 00622f20
pub fn name_phantom(e: &mut Engine, this: Ptr, name: u32) {
    let held = typed_call!(
        crate::dispatch::FAMILY,
        0x004a_e750,
        crate::dispatch::scene::character_proxy(e, crate::word_as(this))
    );
    if held != 0 {
        typed_call!(crate::crt::FAMILY, 0x00a2_9680, crate::crt::ni_alloc::empty(e); words this);
        typed_call!(
            FAMILY,
            0x0062_2f60,
            assign_phantom_name(e, Ptr::new(held), name)
        );
        typed_call!(crate::crt::FAMILY, 0x00a2_9680, crate::crt::ni_alloc::empty(e); words this);
    }
}

// Typed from 00622f60
pub fn assign_phantom_name(e: &mut Engine, this: Ptr, value: u32) {
    typed_call!(
        crate::havok::FAMILY,
        0x00cb_0c10,
        crate::havok::operations::hk_string_ptr_operator_assign(
            e,
            crate::word_as(this.addr().wrapping_add(0x74)),
            crate::word_as(value)
        )
    );
}

// Typed from 00623070
pub fn list_link(e: &mut Engine, this: Ptr) -> u32 {
    let list = typed_call!(
        crate::dispatch::FAMILY,
        0x0046_0140,
        crate::dispatch::refs::at_10(e, crate::word_as(this))
    )
    .addr();
    typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, list))
}

// Typed from 00622f80
/// Unnamed in the engine map. `thiscall`, `RET 0xC`, the stack realigned to 16 bytes. When
/// `value` is not 0.0 (the compare is ordered: a NaN counts as not zero), hands it to
/// `00623310`; then runs `006233c0` with 0 and the object's vtable slot `+8`. When the smart
/// pointer at `this + 0x3a0` holds something, builds two 0x20-byte records on the stack
/// (`006815c0`, `00621290`), copies `first` and `second` into them (`004a3e00`), runs `00c9eba0`
/// on the held object with both records, `this` and 0, and asks `005609f0` on what `00621210`
/// answers for a stack byte (the byte it gets is not read afterwards). Ends with `00623070` on
/// `this`; its answer is left in `EAX` (returned here). The /GS stack cookie check is not
/// modelled.
pub fn cast_target(e: &mut Engine, this: Ptr, first: u32, second: u32, value: f32) -> u32 {
    // The stack frame: `EBP` on a 16-byte boundary (`AND ESP,0xfffffff0`), 0x50 bytes below it;
    // `frame` is `EBP-0x44`: the byte at `-0x41`, the record at `-0x40` and the record at `-0x20`.
    e.with_stack(0x50 + 0x10, |e, raw| {
        let frame = ((raw.addr().wrapping_add(0x50 + 0xf)) & !0xf).wrapping_sub(0x44);
        let second_record = frame.wrapping_add(4);
        let first_record = frame.wrapping_add(0x24);
        let zero: f64 = e.global(ZERO);
        if f64::from(x87_quiet(value)) != zero {
            typed_call!(FAMILY, 0x0062_3310, owner_set_value(e, this, value));
        }
        typed_call!(FAMILY, 0x0062_33c0, choose_layers(e, this, 0));
        e.vcall(this.addr(), 8, &args![]);
        let holder = this.addr().wrapping_add(PHANTOM_OFFSET);
        if typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, holder)) != 0 {
            typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, first_record));
            typed_call!(
                FAMILY,
                0x0062_1290,
                camera_caster::linear_cast_input_init(e, second_record)
            );
            typed_call!(
                crate::dispatch::FAMILY,
                0x004a_3e00,
                crate::dispatch::math::havok_vector(
                    e,
                    crate::word_as(first_record),
                    crate::word_as(first)
                )
            );
            typed_call!(
                crate::dispatch::FAMILY,
                0x004a_3e00,
                crate::dispatch::math::havok_vector(
                    e,
                    crate::word_as(second_record),
                    crate::word_as(second)
                )
            );
            let held = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, holder));
            typed_call!(
                FAMILY,
                0x00c9_eba0,
                camera_caster::world_linear_cast(
                    e,
                    held,
                    first_record,
                    second_record,
                    this.addr(),
                    0
                )
            );
            let result = typed_call!(
                FAMILY,
                0x0062_1210,
                camera_caster::has_hits(e, this.addr(), frame.wrapping_add(3))
            );
            // The byte the exe keeps in `-9` is never read again.
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0056_09f0,
                crate::cell_refs::fields::tesobjectrefr_read_i8(e, crate::word_as(result))
            );
        }
        typed_call!(FAMILY, 0x0062_3070, list_link(e, this))
    })
}

// Typed from 00623090
pub fn pair_records(e: &mut Engine, this: Ptr, first: u32, second: Ptr) {
    let holder = this.addr().wrapping_add(PHANTOM_OFFSET);
    if typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, holder)) != 0 {
        let held = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, holder));
        typed_call!(
            FAMILY,
            0x0062_30f0,
            consume_record(e, Ptr::new(held), first)
        );
        e.vcall(second.addr(), 8, &args![]);
        let held = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, holder));
        typed_call!(
            FAMILY,
            0x0062_3150,
            target_pointer_slot(e, Ptr::new(held), second.addr())
        );
    }
}

// Typed from 006230f0
/// Unnamed in the engine map. `thiscall`, `RET 4`, the stack realigned to 16 bytes. Builds a
/// 0x1c-byte record on the stack (`006815c0`), copies `source` into it (`004a3e00`) and hands
/// what that answers to `006219f0` on `this`. The /GS stack cookie check is not modelled.
pub fn consume_record(e: &mut Engine, this: Ptr, source: u32) {
    // The record at `EBP-0x20`, `EBP` on a 16-byte boundary (`AND ESP,0xfffffff0`, `SUB ESP,0x20`).
    e.with_stack(0x20 + 0x10, |e, raw| {
        let record = ((raw.addr().wrapping_add(0x20 + 0xf)) & !0xf).wrapping_sub(0x20);
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, record));
        let copied = typed_call!(
            crate::dispatch::FAMILY,
            0x004a_3e00,
            crate::dispatch::math::havok_vector(e, crate::word_as(record), crate::word_as(source))
        )
        .addr();
        engine_core::typed_call!(crate::havok::FAMILY, 0x0062_19f0, crate::havok::unplaced_a_006::proxy_move_phantom(e, crate::word_as(this), crate::word_as(copied)); registers this, copied);
    });
}

// Typed from 00623150
pub fn target_pointer_slot(e: &mut Engine, this: Ptr, target: u32) {
    let held = typed_call!(
        crate::dispatch::FAMILY,
        0x004a_e750,
        crate::dispatch::scene::character_proxy(e, crate::word_as(this))
    );
    if held != 0 && typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, held)) != 0 {
        typed_call!(crate::crt::FAMILY, 0x00a2_9680, crate::crt::ni_alloc::empty(e); words this);
        e.vcall(held, 0x44, &args![target, 0u32]);
        typed_call!(crate::crt::FAMILY, 0x00a2_9680, crate::crt::ni_alloc::empty(e); words this);
    }
}

// Typed from 006231a0
pub fn decal_caster_add(e: &mut Engine, this: Ptr, target: u32) {
    let holder = this.addr().wrapping_add(PHANTOM_OFFSET);
    if typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, holder)) != 0
        && typed_call!(FAMILY, 0x0062_3230, current_target(e, this)) != target
    {
        let held = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, holder));
        e.vcall(held, 0x9c, &args![target]);
        if target != 0 {
            let color = e
                .call(COLOR_FROM_BYTES, &args![0xffu32, 0x10u32, 0x10u32, 0x19u32])
                .u32();
            let held = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, holder));
            typed_call!(
                crate::havok::FAMILY,
                0x00c6_8e30,
                crate::havok::components::bhk_world_set_debug_object_color(
                    e,
                    crate::word_as(target),
                    crate::word_as(held),
                    crate::word_as(color)
                )
            );
        }
    }
}

// Typed from 00623230
pub fn current_target(e: &mut Engine, this: Ptr) -> u32 {
    let holder = this.addr().wrapping_add(PHANTOM_OFFSET);
    let mut answer = 0;
    if typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, holder)) != 0 {
        let held = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, holder));
        let value = e.vcall(held, 0x94, &args![]).u32();
        answer = engine_core::typed_call!(crate::havok::FAMILY, 0x0062_1480, crate::havok::unplaced_a_006::bhk_world_from_hk_world(e, crate::word_as(value)); registers value).u32();
    }
    answer
}

// Typed from 00623310
pub fn owner_set_value(e: &mut Engine, this: Ptr, value: f32) {
    let holder = this.addr().wrapping_add(PHANTOM_OFFSET);
    if typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, holder)) != 0 {
        let held = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, holder));
        let owner = typed_call!(
            crate::scene::FAMILY,
            0x004a_e6c0,
            crate::scene::containers::proxy_word(e, crate::word_as(held))
        );
        if owner != 0 {
            let converted = f64::from(typed_call!(
                crate::dispatch::FAMILY,
                0x004a_3e90,
                crate::dispatch::math::havok_scale(e, crate::word_as(x87_quiet(value)))
            ));
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x0062_1b20,
                crate::havok::decal_caster::set_float_at_10(
                    e,
                    crate::word_as(owner),
                    crate::word_as(x87_store32(converted))
                )
            );
        }
    }
}

const SMALL_SLOT: u32 = 0x011c_c1fc;
const LARGE_SLOT: u32 = 0x011c_c200;

// Typed from 00622ba0
pub fn small_radius(e: &mut Engine) -> f64 {
    engine_core::x87::x87_load32(e.mem.u32(0x0101_e340))
}

// Typed from 00622bb0
pub fn large_radius(e: &mut Engine) -> f64 {
    engine_core::x87::x87_load32(e.mem.u32(0x0103_2adc))
}

// Typed from 00622c80
pub fn construct_caster(e: &mut Engine, caster: Ptr, radius: f32, source: u32) -> Ptr {
    typed_call!(
        FAMILY,
        0x0062_0ff0,
        camera_caster::all_cd_point_collector_construct(e, caster.addr())
    );
    let phantom = Ptr::new(caster.addr().wrapping_add(PHANTOM_OFFSET));
    typed_call!(
        crate::animation::FAMILY,
        0x0063_3c90,
        crate::animation::queued::pointer_init(e, phantom, Ptr::NULL)
    );
    let radius = x87_quiet(radius);
    typed_call!(
        FAMILY,
        0x0062_2d60,
        decal_caster_init(e, caster, radius, source)
    );
    caster
}

fn new_caster(e: &mut Engine, large: bool) -> u32 {
    let storage = typed_call!(
        crate::cell_refs::FAMILY,
        0x0055_3300,
        crate::cell_refs::operations::tesobjectcell_query_argument_1(e, 944)
    );
    if storage == 0 {
        return 0;
    }
    let source = typed_call!(
        crate::scripts::FAMILY,
        0x005d_be10,
        crate::scripts::methods::tesscriptfunctions_initialize_globals_counter(e)
    );
    // The source query can change the radius, so read it again after allocation.
    let radius = if large {
        typed_call!(FAMILY, 0x0062_2bb0, large_radius(e))
    } else {
        typed_call!(FAMILY, 0x0062_2ba0, small_radius(e))
    };
    let size = f32::from_bits(x87_store32(radius));
    typed_call!(
        FAMILY,
        0x0062_2c80,
        construct_caster(e, Ptr::new(storage), size, source)
    )
    .addr()
}

// Typed from 00622a70
pub fn cached_caster(e: &mut Engine, size: f32, create: u8) -> u32 {
    let threshold = typed_call!(FAMILY, 0x0062_2ba0, small_radius(e));
    let large = f64::from(x87_quiet(size)) > threshold;
    let slot = if large { LARGE_SLOT } else { SMALL_SLOT };
    let previous = e.mem.u32(slot);
    if previous != 0 || create == 0 {
        return previous;
    }
    let fresh = new_caster(e, large);
    e.mem.set_u32(slot, fresh);
    fresh
}

// Typed from 00622d00
pub fn destroy_caster(e: &mut Engine, caster: Ptr) {
    let phantom = Ptr::new(caster.addr().wrapping_add(PHANTOM_OFFSET));
    typed_call!(
        crate::dispatch::FAMILY,
        0x0045_cec0,
        crate::dispatch::refs::release_held(e, phantom)
    );
    typed_call!(
        FAMILY,
        0x0062_11b0,
        camera_caster::all_cd_point_collector_destructor(e, caster.addr())
    );
}

// Typed from 00622c50
pub fn delete_caster(e: &mut Engine, caster: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x0062_2d00, destroy_caster(e, caster));
    if flags & 1 != 0 {
        typed_call!(
            crate::ai::FAMILY,
            0x0087_e9b0,
            crate::ai::actor_core::free_block(e, caster)
        );
    }
    caster
}

// Typed from 00622bc0
pub fn clear_cached_casters(e: &mut Engine) {
    for slot in [LARGE_SLOT, SMALL_SLOT] {
        let cached = Ptr::new(e.mem.u32(slot));
        if !cached.is_null() {
            typed_call!(FAMILY, 0x0062_2c50, delete_caster(e, cached, 1));
        }
        e.mem.set_u32(slot, 0);
    }
}

// Typed from 006232f0
pub fn hit_record(e: &mut Engine, caster: Ptr, index: u32) -> u32 {
    let array = typed_call!(
        crate::dispatch::FAMILY,
        0x0046_0140,
        crate::dispatch::refs::at_10(e, caster)
    );
    typed_call!(
        crate::magic::FAMILY,
        0x0080_7770,
        crate::magic::telekinesis::element_at(e, array, index)
    )
}

// Typed from 00623290
pub fn hit_object(e: &mut Engine, caster: Ptr, index: u32) -> u32 {
    let record = typed_call!(FAMILY, 0x0062_32f0, hit_record(e, caster, index));
    let body = Ptr::new(e.mem.u32(record + 72));
    if body.is_null() {
        return 0;
    }
    let owner = typed_call!(
        crate::forms::FAMILY,
        0x004b_59d0,
        crate::forms::methods::globalfunc_get_step_2(e, body)
    );
    let property = typed_call!(
        crate::forms::FAMILY,
        0x004b_5a50,
        crate::forms::file_records::globalfunc_query_world_object_get_property(e, Ptr::new(owner))
    );
    match property {
        0 => 0,
        address => typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, address)),
    }
}

// Typed from 00623370
pub fn copy_hit_vectors(e: &mut Engine, caster: Ptr, index: u32, position: u32, normal: u32) {
    let record = typed_call!(FAMILY, 0x0062_32f0, hit_record(e, caster, index));
    let point = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, record));
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0045_8620,
        crate::cell_refs::tes_p2::fn_00458620(e, Ptr::new(position), Ptr::new(point))
    );
    let direction = typed_call!(
        crate::dispatch::FAMILY,
        0x0046_0140,
        crate::dispatch::refs::at_10(e, Ptr::new(record))
    );
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0045_8620,
        crate::cell_refs::tes_p2::fn_00458620(e, Ptr::new(normal), direction)
    );
}

// Typed from 006233c0
pub fn choose_layers(e: &mut Engine, _caster: Ptr, kind: u32) {
    let layers = match kind {
        0 => 0x26636,
        1 => 0x20000100,
        _ => return,
    };
    typed_call!(
        FAMILY,
        0x00c8_2870,
        super::collision_filter::bhk_collision_filter_set_multi_layer_collision(e, 39, layers, 0)
    );
}

// Typed from 00621b00
/// Load the shared float field, quieting a signaling NaN as the x87 load does.
pub fn float_at_10(e: &mut Engine, this: Ptr) -> f32 {
    engine_core::x87::x87_quiet(e.mem.f32(this.addr().wrapping_add(0x10)))
}

// Typed from 00621b20
/// Store a float through the x87 register, preserving signed zero and the NaN payload.
pub fn set_float_at_10(e: &mut Engine, this: Ptr, value: f32) {
    e.mem.set_f32(
        this.addr().wrapping_add(0x10),
        engine_core::x87::x87_quiet(value),
    );
}
