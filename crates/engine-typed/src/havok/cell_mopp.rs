//! `fallout shared/havok/cellmopp`: `CellMopp`, the object that builds a cell's collision
//! shapes. `Create` turns a list of scene-graph objects into rigid bodies sharing a heightfield
//! BV-tree shape and keeps the bodies in the array at +8; the rest are the array's teardown, the
//! shape's constructors and small packers.
//!
//! `CellMopp`'s vtable `0104dab4` is confirmed by its RTTI; the rigid-body cinfo is the Xbox
//! PDB's 0xE0-byte `bhkRigidBodyCinfo`, the array at +8 an `NiTArray` of `NiPointer`s.
//!
//! **Threads.** The cell's shapes are built and torn down on the main thread:
//! `Threads::Main`. **Floats.** Main-thread code: plain `f32`, with the x87 quieting the
//! translation does at each load (`x87_quiet_bits`), since a `FLD`/`FSTP` pair only quiets a
//! signalling NaN here.

use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::x87::x87_quiet_bits;
use engine_core::{args, typed_call, Engine};

use super::FAMILY;
use crate::dispatch;

/// `CellMopp`'s vtable (RTTI name `.?AVCellMopp@@`).
const CELL_MOPP_VTABLE: u32 = 0x0104_dab4;
/// `bhkTriSampledHeightFieldBvTreeShape`'s vtable (RTTI name confirmed).
const TRI_SAMPLED_SHAPE_VTABLE: u32 = 0x0104_dac4;
/// `bhkBvTreeShape`'s vtable (RTTI name confirmed).
const BV_TREE_SHAPE_VTABLE: u32 = 0x0104_dbac;
/// Instance counters: `CellMopp`'s (its destructor decrements it), and those the `bhkBvTreeShape`
/// and `bhkTriSampledHeightFieldBvTreeShape` constructors increment.
const CELL_MOPP_COUNT: u32 = 0x011c_c1c8;
const BV_TREE_SHAPE_COUNT: u32 = 0x0126_82cc;
const TRI_SAMPLED_SHAPE_COUNT: u32 = 0x0126_834c;
/// The `NiRTTI` records returned by the two `GetRTTI` functions.
const BV_TREE_SHAPE_RTTI: u32 = 0x0126_82d0;
const TRI_SAMPLED_SHAPE_RTTI: u32 = 0x0126_8350;
/// A setting object whose word at +4 `Create` reads as a `float`; the getter `00403e20` returns
/// the address of that word (of a static zero for a null object).
const SETTING_OBJECT: u32 = 0x011c_c1d8;
/// The `float` at `0101e704`, which `Create` scales (`004a3e90`) to build the extents vector.
const EXTENT_BASE: u32 = 0x0101_e704;
/// The word `Create` passes as the second argument of `SetAVObject`.
const SET_AV_OBJECT_ARGUMENT: u32 = 0x011f_4a20;
/// Stores four `float`s at `this[0..4]`; the arguments are in memory order.
/// Heightfield cinfo helpers: the constructor of the 0x10-byte object `Init` takes, and the
/// routine that works out the minimum and maximum height of the extents object.
const SHAPE_CINFO_CONSTRUCT: u32 = 0x0062_2490;
/// `00622470`: nonzero when the array at `this + 8` has entries.
const HAS_ENTRIES: u32 = 0x0062_2470;
/// Destructor of the array object at +8.
const LIST_DESTRUCT: u32 = 0x0062_2780;
/// Array insert used by `fn_006227b0`.
const LIST_SET_AT: u32 = 0x0062_28e0;
/// `00621480`: what the owner lookup returns for the first body's +0x94 value.

// Typed from 00621d90
pub fn scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x0062_1dc0, destructor_body(e, this));
    if flags & 1 != 0 {
        typed_call!(
            crate::crt::FAMILY,
            0x00aa_1460,
            crate::crt::ni_file::free_sized(e, crate::word_as(this), 0x18u32)
        );
    }
    this
}

// Typed from 00621dc0
/// The `CellMopp` destructor body: restores its vtable, decrements the global instance counter,
/// destroys the rigid bodies and the list at +8, then runs the base destructor. The FS:[0]
/// exception-unwinding frame is not modelled.
pub fn destructor_body(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), CELL_MOPP_VTABLE);
    let count = e.mem.u32(CELL_MOPP_COUNT);
    e.mem.set_u32(CELL_MOPP_COUNT, count.wrapping_sub(1));
    typed_call!(FAMILY, 0x0062_1e60, remove_bodies_and_clear(e, this));
    typed_call!(FAMILY, 0x0062_1e40, list_destructor(e, this.byte_add(8)));
    typed_call!(
        crate::dispatch::FAMILY,
        0x0049_6910,
        crate::dispatch::refs::ref_object_drop(e, crate::word_as(this))
    );
}

// Typed from 00621e40
/// Runs the destructor of the array object at +8 (`00622780`: it sets vtable `0104dc94` and
/// frees the buffer at +4).
pub fn list_destructor(e: &mut Engine, this: Ptr) {
    e.call(LIST_DESTRUCT, &args![this]);
}

// Typed from 00621e60
/// Removes the bodies from the owner (`fn_00621e80`), then empties the array at +8
/// (`RemoveAll`).
pub fn remove_bodies_and_clear(e: &mut Engine, this: Ptr) {
    typed_call!(FAMILY, 0x0062_1e80, remove_bodies(e, this));
    typed_call!(
        crate::garbage::FAMILY,
        0x004d_ffa0,
        crate::garbage::collector::ni_t_array_ni_pointer_bs_temp_effect_remove_all(
            e,
            crate::word_as(this.byte_add(8))
        )
    );
}

// Typed from 00621e80
pub fn remove_bodies(e: &mut Engine, this: Ptr) {
    let owner = typed_call!(FAMILY, 0x0062_1ef0, owner_of_bodies(e, this));
    if owner == 0 {
        return;
    }
    let list = this.byte_add(8);
    let mut index = 0u32;
    loop {
        let count = u32::from(typed_call!(
            crate::dispatch::FAMILY,
            0x0099_38b0,
            crate::dispatch::scene::esize(e, crate::word_as(list))
        ));
        if index >= count {
            break;
        }
        let entry = typed_call!(
            leaf::FAMILY,
            0x0087_7a30,
            leaf::array_element(e, list, index)
        );
        let body = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, entry));
        if body != 0 {
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0053_80d0,
                crate::forms::unplaced_a_005::creature_notes_misc::vcall_slot_a0_or_zero(
                    e,
                    crate::word_as(owner),
                    crate::word_as(body)
                )
            );
        }
        index += 1;
    }
}

// Typed from 00621ef0
pub fn owner_of_bodies(e: &mut Engine, this: Ptr) -> u32 {
    let list = this.byte_add(8);
    if u32::from(typed_call!(
        crate::dispatch::FAMILY,
        0x0099_38b0,
        crate::dispatch::scene::esize(e, crate::word_as(list))
    )) == 0
    {
        return 0;
    }
    let first = typed_call!(
        leaf::FAMILY,
        0x0087_7a30,
        leaf::array_element(e, list, 0u32)
    );
    if typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, first)) == 0 {
        return 0;
    }
    let first = typed_call!(
        leaf::FAMILY,
        0x0087_7a30,
        leaf::array_element(e, list, 0u32)
    );
    let body = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, first));
    let value = e.vcall(body, 0x94, &args![]).u32();
    engine_core::typed_call!(crate::havok::FAMILY, 0x0062_1480, crate::havok::unplaced_a_006::bhk_world_from_hk_world(e, crate::word_as(value)); registers value).u32()
}

// Typed from 00621f60
/// `CellMopp::Create` (Xbox PDB): returns false when the array at +8 already has entries
/// (`00622470`). Otherwise, when `av_objects` is not null, constructs one rigid-body cinfo and,
/// for each non-null entry of the `count`-element array `av_objects`, builds a
/// `bhkTriSampledHeightField BvTreeShape` from a 0x11 by 0x11 sample grid (extents from
/// `004a3e90`, scale `scale`), makes a `bhkRigidBody` from the cinfo carrying that shape,
/// attaches the entry to the body (`bhkWorldObject::SetAVObject`) and stores the body in the
/// array at +8 (`fn_006227b0`); the cinfo is destroyed after the loop. Returns true. The FS:[0]
/// exception frame and the /GS cookie check are not modelled.
pub fn cell_mopp_create(
    e: &mut Engine,
    this: Ptr,
    av_objects: u32,
    count: u32,
    scale: f32,
) -> bool {
    if e.call(HAS_ENTRIES, &args![this]).bool() {
        return false;
    }
    if av_objects == 0 {
        return true;
    }
    // The game's stack frame: `EBP` is `frame + 0x190`; the objects sit at their EBP-relative
    // offsets.
    e.with_stack(0x190, |e, frame| {
        let ebp = frame.addr().wrapping_add(0x190);
        let cinfo = ebp.wrapping_sub(0x100);
        let color_word = ebp.wrapping_sub(0x104);
        let shape_cinfo = ebp.wrapping_sub(0x160);
        let extents = ebp.wrapping_sub(0x150);
        let shape_pointer = ebp.wrapping_sub(0x170);
        let body_pointer = ebp.wrapping_sub(0x184);

        typed_call!(
            crate::havok::FAMILY,
            0x00c8_f510,
            crate::havok::components::bhk_rigid_body_cinfo_construct(e, crate::word_as(cinfo))
        );
        engine_core::typed_call!(crate::forms::FAMILY, 0x0050_7610, crate::forms::unplaced_a_004::set_float_b0(e, crate::word_as(cinfo), crate::word_as(0.0f32)));
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_d360,
            crate::cell_refs::havok_members::cinfo_set_byte_d4(e, crate::word_as(cinfo), 5u32)
        );
        let lookup = typed_call!(
            crate::game_update::FAMILY,
            0x0040_3e20,
            crate::game_update::readers::setting_float(e, crate::word_as(SETTING_OBJECT))
        );
        let lookup_value = x87_quiet_bits(e.mem.u32(lookup));
        engine_core::typed_call!(crate::forms::FAMILY, 0x0050_76c0, crate::forms::unplaced_a_004::set_float_c0(e, crate::word_as(cinfo), crate::word_as(lookup_value)));
        typed_call!(
            FAMILY,
            0x0062_2290,
            pack3(e, Ptr::new(color_word), 0x11, 1, 0)
        );
        let color = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, color_word));
        typed_call!(
            crate::refr_3d::FAMILY,
            0x0056_f0f0,
            crate::refr_3d::collision::fn_0056f0f0(e, crate::word_as(cinfo), crate::word_as(color))
        );

        for index in 0..count {
            let object = e.mem.u32(av_objects.wrapping_add(index.wrapping_mul(4)));
            if object == 0 {
                continue;
            }
            e.call(SHAPE_CINFO_CONSTRUCT, &args![shape_cinfo]);
            e.mem.set_u32(ebp.wrapping_sub(0x13c), 0x11);
            e.mem.set_u32(ebp.wrapping_sub(0x140), 0x11);
            let base = x87_quiet_bits(e.mem.u32(EXTENT_BASE));
            let first = typed_call!(
                crate::dispatch::FAMILY,
                0x004a_3e90,
                crate::dispatch::math::havok_scale(e, crate::word_as(base))
            );
            let second = typed_call!(
                crate::dispatch::FAMILY,
                0x004a_3e90,
                crate::dispatch::math::havok_scale(e, 1.0f32)
            );
            let third = typed_call!(
                crate::dispatch::FAMILY,
                0x004a_3e90,
                crate::dispatch::math::havok_scale(e, crate::word_as(base))
            );
            engine_core::typed_call!(crate::scene::FAMILY, 0x004b_4d50, crate::scene::unplaced_a_004::store_four_floats_raw(e, crate::word_as(extents), crate::word_as(third), crate::word_as(second), crate::word_as(first), crate::word_as(0.0f32)));
            let form = typed_call!(
                crate::cell_refs::FAMILY,
                0x0049_ec60,
                crate::cell_refs::methods::bgsautowater_get_step_3(e, crate::word_as(object))
            );
            e.mem.set_u32(ebp.wrapping_sub(0x120), form);
            e.mem
                .set_u32(ebp.wrapping_sub(0x11c), x87_quiet_bits(scale.to_bits()));
            engine_core::typed_call!(crate::havok::FAMILY, 0x00ca_fef0, crate::havok::triangle_and_weapon_shapes::support_21_a_missing_array_changes_nothing_object::a_missing_array_changes_nothing(e,crate::word_as(extents)));

            let shape_memory = typed_call!(
                crate::crt::FAMILY,
                0x00aa_13e0,
                crate::crt::ni_file::allocate(e, 0x14u32)
            );
            let shape = if shape_memory == 0 {
                0
            } else {
                typed_call!(
                    FAMILY,
                    0x0062_2310,
                    tri_sampled_height_field_bv_tree_shape_construct(
                        e,
                        Ptr::new(shape_memory),
                        shape_cinfo,
                    )
                )
                .addr()
            };
            typed_call!(
                crate::animation::FAMILY,
                0x0063_3c90,
                crate::animation::queued::pointer_init(
                    e,
                    crate::word_as(shape_pointer),
                    crate::word_as(shape)
                )
            );
            let held_shape =
                typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, shape_pointer));
            let shape_id = typed_call!(
                dispatch::FAMILY,
                0x0062_0b80,
                dispatch::scene::word_8(e, held_shape)
            );
            typed_call!(
                FAMILY,
                0x0062_22f0,
                set_shape_words(e, Ptr::new(cinfo), shape_id)
            );

            let body_memory = typed_call!(
                crate::crt::FAMILY,
                0x00aa_13e0,
                crate::crt::ni_file::allocate(e, 0x1cu32)
            );
            let body = if body_memory == 0 {
                0
            } else {
                typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0056_d380,
                    crate::cell_refs::havok_members::rigid_body_new(
                        e,
                        crate::word_as(body_memory),
                        crate::word_as(cinfo)
                    )
                )
                .addr()
            };
            typed_call!(
                crate::havok::FAMILY,
                0x00c8_5c10,
                crate::havok::world_object::set_av_object(
                    e,
                    crate::word_as(body),
                    crate::word_as(object),
                    crate::word_as(SET_AV_OBJECT_ARGUMENT)
                )
            );
            typed_call!(
                crate::animation::FAMILY,
                0x0063_3c90,
                crate::animation::queued::pointer_init(
                    e,
                    crate::word_as(body_pointer),
                    crate::word_as(body)
                )
            );
            let list = this.byte_add(8);
            typed_call!(FAMILY, 0x0062_27b0, list_push(e, list, body_pointer));
            typed_call!(
                crate::dispatch::FAMILY,
                0x0045_cec0,
                crate::dispatch::refs::release_held(e, crate::word_as(body_pointer))
            );
            typed_call!(
                crate::dispatch::FAMILY,
                0x0045_cec0,
                crate::dispatch::refs::release_held(e, crate::word_as(shape_pointer))
            );
        }
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_d730,
            crate::cell_refs::operations::tesobjectrefr_invoke(e, crate::word_as(cinfo))
        );
    });
    true
}

// Typed from 00622290
/// Packs three bytes' worth of values into the word at `this` (see `pack3_body`) and returns
/// `this`.
pub fn pack3(e: &mut Engine, this: Ptr, low: u32, middle: u32, high: u32) -> Ptr {
    typed_call!(FAMILY, 0x0062_22c0, pack3_body(e, this, low, middle, high));
    this
}

// Typed from 006222c0
pub fn pack3_body(e: &mut Engine, this: Ptr, low: u32, middle: u32, high: u32) {
    e.mem
        .set_u32(this.addr(), (middle << 16) | (high << 8) | low);
}

// Typed from 006222f0
pub fn set_shape_words(e: &mut Engine, this: Ptr, value: u32) {
    e.mem.set_u32(this.addr().wrapping_add(4), value);
    e.mem.set_u32(this.addr().wrapping_add(0x24), value);
}

// Typed from 00622310
/// `bhkTriSampledHeightFieldBvTreeShape::bhkTriSampledHeightFieldBvTreeShape` (Xbox PDB): the
/// `bhkBvTreeShape` base constructor, the derived vtable, `Init(cinfo)` and the instance
/// counter. Returns `this`. The FS:[0] exception frame is not modelled.
pub fn tri_sampled_height_field_bv_tree_shape_construct(
    e: &mut Engine,
    this: Ptr,
    cinfo: u32,
) -> Ptr {
    typed_call!(FAMILY, 0x0062_2390, bv_tree_shape_construct(e, this));
    e.mem.set_u32(this.addr(), TRI_SAMPLED_SHAPE_VTABLE);
    typed_call!(
        crate::havok::FAMILY,
        0x00cb_0820,
        crate::havok::height_field_bv_tree::init(e, crate::word_as(this), crate::word_as(cinfo))
    );
    let count = e.mem.u32(TRI_SAMPLED_SHAPE_COUNT);
    e.mem
        .set_u32(TRI_SAMPLED_SHAPE_COUNT, count.wrapping_add(1));
    this
}

// Typed from 00622390
pub fn bv_tree_shape_construct(e: &mut Engine, this: Ptr) -> Ptr {
    typed_call!(
        crate::havok::FAMILY,
        0x0056_e6f0,
        crate::havok::methods::bhkrefobject_construct(e, crate::word_as(this))
    );
    e.mem.set_u32(this.addr(), BV_TREE_SHAPE_VTABLE);
    let count = e.mem.u32(BV_TREE_SHAPE_COUNT);
    e.mem.set_u32(BV_TREE_SHAPE_COUNT, count.wrapping_add(1));
    this
}

// Typed from 006223c0
/// `bhkBvTreeShape::GetRTTI` (Xbox PDB): the class's `NiRTTI` record.
pub fn bv_tree_shape_get_rtti(_e: &mut Engine, _this: Ptr) -> u32 {
    BV_TREE_SHAPE_RTTI
}

// Typed from 006223d0
pub fn bv_tree_shape_find_shape_collection(e: &mut Engine, this: Ptr) -> u32 {
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_7190,
        crate::cell_refs::operations::tesobjectrefr_query_in_order(e, crate::word_as(this))
    )
}

// Typed from 006223f0
pub fn bv_tree_shape_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(
        crate::havok::FAMILY,
        0x00ca_4da0,
        crate::havok::bv_tree_shape::bhk_bv_tree_shape_destructor(e, crate::word_as(this))
    );
    if flags & 1 != 0 {
        typed_call!(
            crate::crt::FAMILY,
            0x00aa_1460,
            crate::crt::ni_file::free_sized(e, crate::word_as(this), 0x14u32)
        );
    }
    this
}

// Typed from 00622420
pub fn tri_sampled_height_field_bv_tree_shape_get_rtti(_e: &mut Engine, _this: Ptr) -> u32 {
    TRI_SAMPLED_SHAPE_RTTI
}

// Typed from 00622440
pub fn tri_sampled_height_field_bv_tree_shape_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    typed_call!(
        crate::havok::FAMILY,
        0x00ca_ff80,
        crate::havok::height_field_bv_tree::destructor(e, crate::word_as(this))
    );
    if flags & 1 != 0 {
        typed_call!(
            crate::crt::FAMILY,
            0x00aa_1460,
            crate::crt::ni_file::free_sized(e, crate::word_as(this), 0x14u32)
        );
    }
    this
}

// Typed from 006227b0
pub fn list_push(e: &mut Engine, this: Ptr, value: u32) -> u32 {
    let index = u32::from(e.mem.u16(this.addr().wrapping_add(0xa)));
    e.call(LIST_SET_AT, &args![this, index, value]).u32()
}
