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
    typed_call!(FAMILY, 0x0062_2780, release_list(e, this));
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
    if typed_call!(FAMILY, 0x0062_2470, has_entries(e, this)) {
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
            typed_call!(
                FAMILY,
                0x0062_2490,
                construct_shape_info(e, crate::word_as(shape_cinfo))
            );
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
    typed_call!(FAMILY, 0x0062_28e0, set_at(e, this, index, value))
}

// Typed from 00622470
pub fn has_entries(e: &mut Engine, this: Ptr) -> bool {
    let entries = Ptr::new(this.addr().wrapping_add(8));
    typed_call!(
        dispatch::FAMILY,
        0x0099_38b0,
        dispatch::scene::esize(e, entries)
    ) != 0
}

// Typed from 00622490
pub fn construct_shape_info(e: &mut Engine, this: Ptr) -> Ptr {
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0053_7bb0,
        crate::cell_refs::tesland::fn_00537bb0(e, this.addr())
    );
    typed_call!(
        FAMILY,
        0x0062_24c0,
        construct_height_info(e, Ptr::new(this.addr().wrapping_add(0x10)))
    );
    this
}

// Typed from 006224c0
pub fn construct_height_info(e: &mut Engine, this: Ptr) -> Ptr {
    typed_call!(FAMILY, 0x0062_24f0, initialize_extents(e, this));
    e.mem.set_u32(this.addr().wrapping_add(0x30), 0);
    e.mem.set_f32(this.addr().wrapping_add(0x34), 0.0);
    this
}

// Typed from 006224f0
pub fn initialize_extents(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    let flag = base.wrapping_add(0x20);
    typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, base));
    typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, flag));
    typed_call!(
        crate::scene::FAMILY,
        0x004b_4d50,
        crate::scene::unplaced_a_004::store_four_floats_raw(e, this, 1.0, 1.0, 1.0, 0.0)
    );
    e.mem.set_u32(base.wrapping_add(0x10), 2);
    e.mem.set_u32(base.wrapping_add(0x14), 2);
    e.mem.set_f32(base.wrapping_add(0x18), 0.0);
    let scale = x87_quiet_bits(e.mem.u32(0x0101_2054));
    e.mem.set_u32(base.wrapping_add(0x1c), scale);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x0062_2570,
        crate::havok::cell_mopp::construct_bool(e, crate::word_as(flag), crate::word_as(0u32))
    );
    this
}

// Typed from 00622730
pub fn set_rotation(e: &mut Engine, this: Ptr, angle: f32) {
    use engine_core::x87::{x87_mul, x87_quiet, x87_store32};
    let half = e.global::<f64>(0x0101_1588);
    let scaled = f32::from_bits(x87_store32(x87_mul(f64::from(x87_quiet(angle)), half)));
    typed_call!(
        crate::extra_data::FAMILY,
        0x0041_69a0,
        crate::extra_data::records::sincos(e, scaled, this.addr().wrapping_add(4), this.addr())
    );
    e.mem.set_f32(this.addr().wrapping_add(12), 0.0);
    e.mem.set_f32(this.addr().wrapping_add(8), 0.0);
}

const POINTER_LIST_BASE: u32 = 0x0104_dc94;

// Typed from 00622780
pub fn release_list(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), POINTER_LIST_BASE);
    let held = e.mem.u32(this.addr().wrapping_add(4));
    typed_call!(
        crate::garbage::FAMILY,
        0x004b_0220,
        crate::garbage::collector::fn_004b0220(e, Ptr::new(held))
    );
}

// Typed from 006227e0
pub fn construct_list(e: &mut Engine, this: Ptr, capacity: u32, grow_by: u32) -> Ptr {
    typed_call!(FAMILY,0x0062_2870,construct_list_base(e, this, crate::word_as(capacity), crate::word_as(grow_by)); words this, capacity, grow_by);
    e.mem.set_u32(this.addr(), 0x0104_dc9c);
    this
}

// Typed from 00622810
pub fn delete_list_base(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x0062_2780, release_list(e, this));
    if flags & 1 != 0 {
        typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, crate::word_as(this))
        );
    }
    this
}

// Typed from 00622840
pub fn delete_list(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x0062_1e40, list_destructor(e, this));
    if flags & 1 != 0 {
        typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, crate::word_as(this))
        );
    }
    this
}

// Typed from 00622870
pub fn construct_list_base(e: &mut Engine, this: Ptr, capacity: u16, grow_by: u16) -> Ptr {
    let base = this.addr();
    e.mem.set_u32(base, POINTER_LIST_BASE);
    e.mem.set_u16(base.wrapping_add(8), capacity);
    e.mem.set_u16(base.wrapping_add(14), grow_by);
    e.mem.set_u16(base.wrapping_add(10), 0);
    e.mem.set_u16(base.wrapping_add(12), 0);
    let stored = e.mem.u16(base.wrapping_add(8));
    let block = if stored == 0 {
        0
    } else {
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x005e_0ba0,
            crate::cell_refs::biped_anim::fn_005e0ba0(e, crate::word_as(u32::from(stored)))
        )
        .addr()
    };
    e.mem.set_u32(base.wrapping_add(4), block);
    this
}

// Typed from 006228e0
pub fn set_at(e: &mut Engine, this: Ptr, index: u32, value: u32) -> u32 {
    let base = this.addr();
    if index >= u32::from(e.mem.u16(base.wrapping_add(8))) {
        let size = index.wrapping_add(u32::from(e.mem.u16(base.wrapping_add(14))));
        typed_call!(
            crate::scripts::FAMILY,
            0x0060_bef0,
            crate::scripts::quest::fn_0060bef0(e, this.cast(), size)
        );
    }
    typed_call!(FAMILY, 0x0062_2920, assign_slot(e, this, index, value));
    index
}

// Typed from 00622920
pub fn assign_slot(e: &mut Engine, this: Ptr, index: u32, value: u32) {
    const EMPTY: u32 = 0x011c_c1f4;
    const GUARD: u32 = 0x011c_c1f8;
    let guard = e.mem.u32(GUARD);
    if guard & 1 == 0 {
        e.mem.set_u32(GUARD, guard | 1);
        typed_call!(
            crate::animation::FAMILY,
            0x0063_3c90,
            crate::animation::queued::pointer_init(e, Ptr::new(EMPTY), Ptr::NULL)
        );
        typed_call!(
            crate::crt::FAMILY,
            0x00ec_658f,
            crate::crt::runtime::atexit(e, Ptr::new(0x00fc_b910))
        );
    }
    let base = this.addr();
    let end = base.wrapping_add(10);
    let count = base.wrapping_add(12);
    let slot = |e: &Engine| {
        e.mem
            .u32(base.wrapping_add(4))
            .wrapping_add(index.wrapping_mul(4))
    };
    let occupied = |e: &mut Engine, ptr: u32| {
        engine_core::typed_call!(
            crate::env::FAMILY,
            0x0063_1820,
            crate::env::water_listener::first_words_differ(e, Ptr::new(ptr), Ptr::new(EMPTY))
        ) & 0xff
            != 0
    };
    let delta = if index < u32::from(e.mem.u16(end)) {
        if occupied(e, value) {
            let previous = Ptr::new(slot(e));
            u16::from(typed_call!(
                crate::scene::FAMILY,
                0x004b_0460,
                crate::scene::containers::pointer_equals(e, previous, Ptr::new(EMPTY))
            ))
        } else {
            let previous = slot(e);
            if occupied(e, previous) {
                u16::MAX
            } else {
                0
            }
        }
    } else {
        e.mem
            .set_u16(end, crate::crt::low_half(index.wrapping_add(1)));
        u16::from(occupied(e, value))
    };
    if delta != 0 {
        let updated = e.mem.u16(count).wrapping_add(delta);
        e.mem.set_u16(count, updated);
    }
    let destination = Ptr::new(slot(e));
    typed_call!(
        crate::ai::FAMILY,
        0x006e_5cc0,
        crate::ai::movement::ni_pointer_assign(e, destination, Ptr::new(value))
    );
}

// Typed from 00621d10
pub fn construct_cell_mopp(e: &mut Engine, this: Ptr) -> Ptr {
    typed_call!(
        dispatch::FAMILY,
        0x0049_68b0,
        dispatch::refs::ref_object_new(e, this.cast())
    );
    e.mem.set_u32(this.addr(), CELL_MOPP_VTABLE);
    typed_call!(
        FAMILY,
        0x0062_27e0,
        construct_list(e, Ptr::new(this.addr().wrapping_add(8)), 0, 1)
    );
    let count = e.mem.u32(CELL_MOPP_COUNT);
    e.mem.set_u32(CELL_MOPP_COUNT, count.wrapping_add(1));
    this
}

// Typed from 00621370
pub fn set_caster_world(e: &mut Engine, this: Ptr, world: u32) {
    for pointer in [this.addr(), this.addr() + 4] {
        if typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, pointer)) == 0 {
            continue;
        }
        let object = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, pointer));
        e.vcall(object, 0x9c, &args![world]);
        if world != 0 {
            let color = typed_call!(
                FAMILY,
                0x00ca_bb00,
                super::components::hk_color_rgb_from_chars(e, 0xff, 0x2e, 0x2e, 0x19)
            );
            let current = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, pointer));
            typed_call!(
                FAMILY,
                0x00c6_8e30,
                super::components::bhk_world_set_debug_object_color(
                    e,
                    Ptr::new(world),
                    Ptr::new(current),
                    color
                )
            );
        }
    }
}

fn grid_object(e: &mut Engine, array: u32, index: u32) -> u32 {
    let element = typed_call!(
        leaf::FAMILY,
        0x0087_7a30,
        leaf::array_element(e, array, index)
    );
    typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, element))
}

// Typed from 00622590
pub fn place_grid(e: &mut Engine, this: Ptr, world: u32, position: Ptr, _flags: u32) -> bool {
    use engine_core::x87::{x87_add, x87_load32, x87_m32, x87_store32};
    if world == 0 || !typed_call!(FAMILY, 0x0062_2470, has_entries(e, this)) {
        return false;
    }
    let array = this.addr().wrapping_add(8);
    e.with_stack(0x20,|e,frame|{
 let point=frame.addr();
 let rotation=point.wrapping_add(0x10);
 typed_call!(leaf::FAMILY,0x0068_15c0,leaf::same_word(e,rotation));
 let angle=f32::from_bits(x87_quiet_bits(e.mem.u32(0x0101_ff38)));
 typed_call!(FAMILY,0x0062_2730,set_rotation(e,Ptr::new(rotation),angle));
 let step=e.global::<f64>(0x0101_6968);
 let mut dy=0u32;
 for row in 0..2 {
 let mut dx=x87_quiet_bits(e.mem.u32(0x0104_dc8c));
 for column in 0..2{
 let object=grid_object(e,array,2*row+column);
 let x=e.mem.u32(position.addr());
 let y=e.mem.u32(position.addr().wrapping_add(4));
 let z=e.mem.u32(position.addr().wrapping_add(8));
 let px=x87_store32(x87_add(x87_load32(x),x87_m32(dx)));
 let py=x87_store32(x87_add(x87_load32(y),x87_m32(dy)));
 e.mem.set_u32(point,px);
 e.mem.set_u32(point.wrapping_add(4),py);
 e.mem.set_u32(point.wrapping_add(8),z);
 engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0056_10f0, crate::cell_refs::object_refr::fn_005610f0(e, crate::word_as(object), crate::word_as(point)));
 typed_call!(crate::cell_refs::FAMILY,0x0056_1150,crate::cell_refs::reference_lifecycle::ni_quaternion_invoke_quaternion_construct(e,Ptr::new(object),Ptr::new(rotation)));
 dx=x87_store32(x87_add(x87_load32(dx),step));
 }
 dy=x87_store32(x87_add(x87_load32(dy),step));
 }
 });
    if typed_call!(FAMILY, 0x0062_1ef0, owner_of_bodies(e, this)) == 0 {
        let mut index = 0;
        while index
            < u32::from(typed_call!(
                dispatch::FAMILY,
                0x0099_38b0,
                dispatch::scene::esize(e, Ptr::new(array))
            ))
        {
            let object = Ptr::new(grid_object(e, array, index));
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0056_d2c0,
                crate::cell_refs::havok_members::world_add(e, Ptr::new(world), object)
            );
            let color = typed_call!(
                FAMILY,
                0x00ca_bb00,
                super::components::hk_color_rgb_from_chars(e, 0xdc, 0x96, 0x28, 0xff)
            );
            typed_call!(
                FAMILY,
                0x00c6_8e30,
                super::components::bhk_world_set_debug_object_color(
                    e,
                    Ptr::new(world),
                    object,
                    color
                )
            );
            index = index.wrapping_add(1);
        }
    }
    false
}

// Typed from 00622570
/// Preserve the whole argument byte, including noncanonical true values.
pub fn construct_bool(e: &mut Engine, this: Ptr, value: u8) -> Ptr {
    e.mem.set_u8(this.addr(), value);
    this
}
