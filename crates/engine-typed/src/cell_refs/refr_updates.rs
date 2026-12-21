use engine_core::prelude::*;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

layout! {
    /// `TESObjectREFR` (Xbox PDB), 0x68 bytes on the PC; offsets are the Xbox
    /// ones minus 0x10 (see the module notes). The `TESForm` base is the first
    /// 0x18 bytes.
    pub struct TESObjectREFR: 0x68 {
        /// Vtable pointer of the `TESChildCell` base.
        0x18 vfptrTESChildCell: u32,
        /// `pRandomSound` (Xbox PDB): `TESSound*`.
        0x1C pRandomSound: Ptr,
        /// `data` (Xbox PDB): the embedded [`OBJ_REFR`].
        0x20 data: Inline<OBJ_REFR>,
        /// `fRefScale` (Xbox PDB).
        0x3C fRefScale: f32,
        /// `pParentCell` (Xbox PDB): `TESObjectCELL*`.
        0x40 pParentCell: Ptr,
        /// `pLoadedData` (Xbox PDB): `LOADED_REF_DATA*`.
        0x64 pLoadedData: Ptr,
    }
}

layout! {
    /// `OBJ_REFR` (Xbox PDB), 0x1C bytes: the reference's base object,
    /// rotation and position (two `NiPoint3`).
    #[allow(non_camel_case_types)]
    pub struct OBJ_REFR: 0x1c {
        /// `pObjectReference` (Xbox PDB): `TESBoundObject*`.
        0x00 pObjectReference: Ptr,
        /// `Angle` (Xbox PDB), `NiPoint3`.
        0x04 AngleX: f32,
        0x08 AngleY: f32,
        0x0C AngleZ: f32,
        /// `Location` (Xbox PDB), `NiPoint3`.
        0x10 LocationX: f32,
        0x14 LocationY: f32,
        0x18 LocationZ: f32,
    }
}
/// The identity function on `this` (`006815c0`): the item slot of a list
/// node, which is the node's first field.
const LIST_ITEM_SLOT: u32 = 0x0068_15c0;
const SLOT_GET_3D: u32 = 0x1d0;
const SLOT_GET_POSITION: u32 = 0x1f4;

fn extra_list(e: &mut Engine, refr: u32) -> u32 {
    typed_call!(
        crate::scripts::FAMILY,
        0x005d_43c0,
        crate::scripts::fields::tesscriptfunctions_member_address_at_44(e, crate::word_as(refr))
    )
    .into_ret()
    .u32()
}

/// The first dword of a `NiPointer` slot.
fn ni_pointer_get(e: &mut Engine, slot: u32) -> u32 {
    typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, slot))
}

/// A set of stack locals the game passes by address, freed together.
#[derive(Default)]
struct Locals(Vec<u32>);
/// The identity on `this` that the game uses as a trivial constructor
/// (`006815c0`); [`LIST_ITEM_SLOT`] is the same function.
const TRIVIAL_CONSTRUCTOR: u32 = LIST_ITEM_SLOT;
/// The global float `-1.0` the AABB case scales the box bounds with.
const MINUS_ONE: u32 = 0x0101_2054;
/// The 3x3 identity matrix `InitHavokForPrimitiveTrigger` compares the
/// reference's orientation with.
const IDENTITY_MATRIX: u32 = 0x011a_9448;
/// Collision filter bits every primitive-trigger phantom gets before the
/// reference's own filter value is or-ed in.
const TRIGGER_FILTER_BASE: u32 = 0x0005_0000;
/// Filter value used when the reference has no collision data.
const DEFAULT_COLLISION_FILTER: u32 = 0x16;
/// The collision filter value that always selects the shape phantom over
/// the AABB phantom.
const SHAPE_PHANTOM_FILTER: u32 = 0x17;
const VTABLE_HKP_SHAPE: u32 = 0x0103_05a8;

fn copy_words(e: &mut Engine, from: u32, to: u32, count: u32) {
    for word in 0..count {
        let value = e.mem.u32(from + 4 * word);
        e.mem.set_u32(to + 4 * word, value);
    }
}

// Typed from 0056d640
/// Constructor that installs the vtable `010305a8` (RTTI `hkpShape`): the
/// referenced-object base (`00538ef0`), the vtable, a trivial constructor
/// on the member at `this + 0xc`, the word at `this + 8` set to 0, and
/// `00537e90` on that member with `shape_type`. Returns `this`. The
/// exception-unwinding frame is not translated.
pub fn fn_0056d640(e: &mut Engine, this: Ptr, shape_type: u32) -> Ptr {
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0053_8ef0,
        crate::cell_refs::tesland::fn_00538ef0(e, crate::word_as(this))
    );
    e.mem.set_u32(this.addr(), VTABLE_HKP_SHAPE);
    e.call(TRIVIAL_CONSTRUCTOR, &args![this.addr() + 0xc]);
    e.mem.set_u32(this.addr() + 8, 0);
    e.call(0x0053_7e90, &args![this.addr() + 0xc, shape_type]);
    this
}

// Typed from 0056ded0
/// Constructs a 0x40-byte Havok transform at `this`: the rotation part
/// ([`fn_0056df00`]) and a trivial constructor on the translation vector at
/// `this + 0x30`. (The engine map's library name `SafeSQueue<>` is a false
/// match.) Returns `this`.
pub fn fn_0056ded0(e: &mut Engine, this: Ptr) -> Ptr {
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0056_df00,
        crate::cell_refs::lifecycle::tesobjectrefr_query(e, crate::word_as(this))
    );
    e.call(TRIVIAL_CONSTRUCTOR, &args![this.addr() + 0x30]);
    this
}

// Typed from 0056df80
/// `NI2HK` (Xbox PDB): converts the Gamebryo transform `source` (rotation
/// matrix first, translation at `+0x24`) into the Havok transform `out`:
/// the rotation ([`fn_0056dff0`]) and the translation vector (`004a3e00`,
/// then [`fn_0056d300`]). Returns `out`. The stack-protector check is not
/// translated.
pub fn ni2hk(e: &mut Engine, out: Ptr, source: Ptr) -> Ptr {
    let out = e.call(TRIVIAL_CONSTRUCTOR, &args![out]).u32();
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0056_dff0,
        crate::cell_refs::refr_updates::fn_0056dff0(
            e,
            crate::word_as(Ptr::<()>::new(out)),
            crate::word_as(source)
        )
    )
    .into_ret()
    .ptr::<()>();
    let vector = e.mem.alloc(16);
    e.call(TRIVIAL_CONSTRUCTOR, &args![vector]);
    let translation = typed_call!(
        crate::dispatch::FAMILY,
        0x004a_3e00,
        crate::dispatch::math::havok_vector(
            e,
            crate::word_as(vector),
            crate::word_as(source.addr() + 0x24)
        )
    )
    .addr();
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0056_d300,
        crate::cell_refs::havok_members::cinfo_set_position(
            e,
            crate::word_as(out),
            crate::word_as(translation)
        )
    );
    e.mem.free(vector);
    Ptr::new(out)
}

// Typed from 0056dff0
/// Converts the three rotation columns of the Gamebryo matrix `source` into
/// the vectors of the Havok rotation `out`: for each index `i` it reads
/// column `i` (`00439f50`, three floats) and stores it as a 16-byte vector
/// (`004b4cf0` picks the vector `i` of `out`, `00553fc0` fills it). Returns
/// `out`.
pub fn fn_0056dff0(e: &mut Engine, out: Ptr, source: Ptr) -> Ptr {
    let column = e.mem.alloc(12);
    e.call(TRIVIAL_CONSTRUCTOR, &args![column]);
    for index in 0..3u32 {
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_9f50,
            crate::cell_refs::reference_updates::multibound_matrix_get_axis(
                e,
                crate::word_as(source),
                crate::word_as(index),
                crate::word_as(column)
            )
        );
        let row = typed_call!(
            crate::dispatch::FAMILY,
            0x004b_4cf0,
            crate::dispatch::scene::plane(e, crate::word_as(out), crate::word_as(index))
        )
        .addr();
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0055_3fc0,
            crate::cell_refs::reference_lifecycle::tesobjectcell_initialize(
                e,
                crate::word_as(row),
                crate::word_as(column)
            )
        );
    }
    e.mem.free(column);
    out
}

/// The `NiPointer<bhkPhantom>` slot of the reference's loaded data
/// (`LOADED_REF_DATA::spPhantom`, Xbox PDB, `+0x18`), read from the
/// reference each time the way the game does.
fn phantom_slot(e: &Engine, this: Ptr<TESObjectREFR>) -> u32 {
    e.get(this, TESObjectREFR::pLoadedData).addr() + 0x18
}

/// The reference's `NiTransform` that `InitHavokForPrimitiveTrigger` builds:
/// identity matrix constructor (`00476a80`), the orientation copied over it
/// (`GetOrientation`, `0056fa00`), the position (virtual `+0x1f4`) at
/// `+0x24` and scale 1.0 at `+0x30`. Returns the 0x34-byte block.
fn build_trigger_transform(e: &mut Engine, me: u32, locals: &mut Locals) -> u32 {
    let transform = locals.alloc(e, 0x34);
    typed_call!(
        crate::dispatch::FAMILY,
        0x0047_6a80,
        crate::dispatch::math::transform_new(e, crate::word_as(transform))
    );
    let orientation_out = locals.alloc(e, 0x24);
    let orientation = typed_call!(
        crate::refr_3d::FAMILY,
        0x0056_fa00,
        crate::refr_3d::collision::tes_object_refr_get_orientation(
            e,
            crate::word_as(me),
            crate::word_as(orientation_out)
        )
    )
    .addr();
    copy_words(e, orientation, transform, 9);
    let position = e.vcall(me, SLOT_GET_POSITION, &args![]).u32();
    copy_words(e, position, transform + 0x24, 3);
    e.mem.set_f32(transform + 0x30, 1.0);
    transform
}

// Typed from 0056d7e0
/// `TESObjectREFR::InitHavokForPrimitiveTrigger` (Xbox PDB): gives a
/// primitive trigger volume (the `BGSPrimitive` of the reference's extra
/// data) a Havok phantom, so entering it can be detected. Does nothing
/// without a parent cell and its loaded-cell holder (`004543c0`).
///
/// The reference's scale (`00567490`) and its 3D root's scale (`00440490`)
/// are set to 1.0 and the root's local translation to the origin
/// (`00a59c60`). The reference's orientation, position and scale 1.0 go
/// into an `NiTransform`. The phantom kind depends on the collision filter
/// (the reference's collision data when it has any, else 0x16) and the
/// primitive:
///
/// - a box primitive (type 1), a filter other than 0x17 and an orientation
///   equal to the identity matrix (`011a9448`) get a `bhkAabbPhantom`
///   (`0056e550`) whose box is the position plus and minus the primitive's
///   bounds (`00413fc0`; the minus case scales them by the global `-1.0`
///   at `01012054`);
/// - every other case builds the shape first (a `bhkBoxShape`, `0056e610`,
///   for type 1; a `bhkSphereShape`, `0056e950`, from the first bound for
///   type 2; for other types the shape stays null) and wraps it in a
///   `bhkSimpleShapePhantom` (`0056e2d0`) placed with
///   `bhkShapePhantom::SetTransform` ([`bhk_shape_phantom_set_transform`]).
///
/// Both store the phantom in the loaded data's `spPhantom` (`0066b0d0`).
/// Then a `bhkCollisionObject` ([`fn_0056d580`]) is made for the 3D root, a
/// `BSXFlags` extra data (`00c42f70`, set to 2, 1) is added to the root
/// (`00a5bca0`), the phantom is tied to the root (`00c85c10`) and added to
/// the cell holder ([`fn_0056d2c0`]).
///
/// The temporaries (transform, vectors, creation-info records) are blocks of
/// the engine's memory, freed on every exit. The exception-unwinding frame
/// and the stack-protector check are not translated.
pub fn tes_object_refr_init_havok_for_primitive_trigger(e: &mut Engine, this: Ptr<TESObjectREFR>) {
    let me = this.addr();
    let list = extra_list(e, me);
    let primitive = typed_call!(
        crate::extra_data::FAMILY,
        0x0041_fbe0,
        crate::extra_data::rooms::primitive(e, crate::word_as(list))
    )
    .into_ret()
    .u32();
    let holder = if typed_call!(
        crate::ai_queries::FAMILY,
        0x008d_6f30,
        crate::ai_queries::queries::word_at_40(e, crate::word_as(me))
    )
    .into_ret()
    .u32()
        != 0
    {
        let cell = typed_call!(
            crate::ai_queries::FAMILY,
            0x008d_6f30,
            crate::ai_queries::queries::word_at_40(e, crate::word_as(me))
        )
        .into_ret()
        .u32();
        typed_call!(
            crate::game_update::FAMILY,
            0x0045_43c0,
            crate::game_update::cell_frame::cell_havok_world(e, crate::word_as(cell))
        )
        .into_ret()
        .u32()
    } else {
        0
    };
    if holder == 0 {
        return;
    }
    let mut locals = Locals::default();
    let mut shape = 0u32;
    let unused_transform = locals.alloc(e, 0x40);
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0056_ded0,
        crate::cell_refs::refr_updates::fn_0056ded0(
            e,
            crate::word_as(Ptr::<()>::new(unused_transform))
        )
    )
    .into_ret()
    .ptr::<()>();
    let box_vector = locals.alloc(e, 16);
    e.call(TRIVIAL_CONSTRUCTOR, &args![box_vector]);
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0056_7490,
        crate::cell_refs::refr_models::fn_00567490(e, crate::word_as(me), crate::word_as(1.0f32))
    );
    let node = e.vcall(me, SLOT_GET_3D, &args![]).u32();
    typed_call!(
        crate::animation::FAMILY,
        0x0044_0490,
        crate::animation::bone::set_scale(e, crate::word_as(node), crate::word_as(1.0f32))
    );
    let origin = locals.alloc(e, 12);
    typed_call!(
        crate::game_update::FAMILY,
        0x0043_d410,
        crate::game_update::frame::update_data_new(
            e,
            crate::word_as(origin),
            crate::word_as(0.0f32),
            crate::word_as(0.0f32),
            crate::word_as(0.0f32)
        )
    );
    let node = e.vcall(me, SLOT_GET_3D, &args![]).u32();
    typed_call!(
        crate::scene::FAMILY,
        0x00a5_9c60,
        crate::scene::walk::update(e, crate::word_as(node), crate::word_as(origin))
    );
    let transform = build_trigger_transform(e, me, &mut locals);

    let list = extra_list(e, me);
    let collision_data = typed_call!(
        crate::extra_data::FAMILY,
        0x0042_11a0,
        crate::extra_data::rooms::collision_data(e, crate::word_as(list))
    )
    .into_ret()
    .u32();
    let filter = if collision_data != 0 {
        ni_pointer_get(e, collision_data)
    } else {
        DEFAULT_COLLISION_FILTER
    };
    let aabb = filter != SHAPE_PHANTOM_FILTER
        && typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, primitive)) == 1
        && typed_call!(
            crate::cell_refs::FAMILY,
            0x004d_9ae0,
            crate::cell_refs::reference_updates::ni_matrix3_operator_eq(
                e,
                crate::word_as(transform),
                crate::word_as(IDENTITY_MATRIX)
            )
        )
        .into_ret()
        .bool();
    let position = transform + 0x24;

    if aabb {
        let cinfo = locals.alloc(e, 0x40);
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_e4e0,
            crate::cell_refs::operations::tesobjectrefr_construct_3(e, crate::word_as(cinfo))
        );
        let vector = locals.alloc(e, 16);
        e.call(TRIVIAL_CONSTRUCTOR, &args![vector]);
        let sum = locals.alloc(e, 12);
        e.call(TRIVIAL_CONSTRUCTOR, &args![sum]);
        // the box corner at position + bounds goes to cinfo + 0x30
        let bounds = locals.alloc(e, 12);
        let added = locals.alloc(e, 12);
        let result = typed_call!(
            crate::extra_data::FAMILY,
            0x0041_3fc0,
            crate::extra_data::records::primitive_radii(
                e,
                crate::word_as(primitive),
                crate::word_as(bounds)
            )
        )
        .into_ret()
        .u32();
        let result = typed_call!(
            crate::pathing::FAMILY,
            0x0043_9e90,
            crate::pathing::point::add(
                e,
                crate::word_as(result),
                crate::word_as(added),
                crate::word_as(position)
            )
        )
        .addr();
        copy_words(e, result, sum, 3);
        typed_call!(
            crate::dispatch::FAMILY,
            0x004a_3e00,
            crate::dispatch::math::havok_vector(e, crate::word_as(vector), crate::word_as(sum))
        );
        typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_3f10,
            crate::cell_refs::decal_picks::fn_004a3f10(
                e,
                crate::word_as(cinfo + 0x30),
                crate::word_as(vector)
            )
        );
        // and the one at position - bounds to cinfo + 0x20
        let minus_one = e.global::<f32>(MINUS_ONE);
        let bounds = locals.alloc(e, 12);
        let scaled = locals.alloc(e, 12);
        let added = locals.alloc(e, 12);
        let result = typed_call!(
            crate::extra_data::FAMILY,
            0x0041_3fc0,
            crate::extra_data::records::primitive_radii(
                e,
                crate::word_as(primitive),
                crate::word_as(bounds)
            )
        )
        .into_ret()
        .u32();
        let result = typed_call!(
            crate::dispatch::FAMILY,
            0x0045_bb20,
            crate::dispatch::math::times(
                e,
                crate::word_as(result),
                crate::word_as(scaled),
                crate::word_as(minus_one)
            )
        )
        .addr();
        let result = typed_call!(
            crate::pathing::FAMILY,
            0x0043_9e90,
            crate::pathing::point::add(
                e,
                crate::word_as(result),
                crate::word_as(added),
                crate::word_as(position)
            )
        )
        .addr();
        copy_words(e, result, sum, 3);
        typed_call!(
            crate::dispatch::FAMILY,
            0x004a_3e00,
            crate::dispatch::math::havok_vector(e, crate::word_as(vector), crate::word_as(sum))
        );
        typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_3f10,
            crate::cell_refs::decal_picks::fn_004a3f10(
                e,
                crate::word_as(cinfo + 0x20),
                crate::word_as(vector)
            )
        );
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0054_07b0,
            crate::cell_refs::fields::tesland_write_u8(
                e,
                crate::word_as(cinfo + 8),
                crate::word_as(2u32)
            )
        );
        e.mem.set_u32(cinfo, TRIGGER_FILTER_BASE | filter);
        let raw = typed_call!(
            crate::crt::FAMILY,
            0x00aa_13e0,
            crate::crt::ni_file::allocate(e, crate::word_as(0x18u32))
        )
        .into_ret()
        .u32();
        let phantom = if raw != 0 {
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0056_e550,
                crate::cell_refs::components::bhk_aabb_phantom_new(
                    e,
                    crate::word_as(raw),
                    crate::word_as(cinfo)
                )
            )
            .addr()
        } else {
            0
        };
        let slot = phantom_slot(e, this);
        typed_call!(
            crate::scene::FAMILY,
            0x0066_b0d0,
            crate::scene::helpers::pointer_assign(e, crate::word_as(slot), crate::word_as(phantom))
        );
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_d730,
            crate::cell_refs::operations::tesobjectrefr_invoke(
                e,
                crate::word_as(Ptr::<()>::new(cinfo))
            )
        );
    } else {
        if typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, primitive)) == 1 {
            let bounds = locals.alloc(e, 12);
            let result = typed_call!(
                crate::extra_data::FAMILY,
                0x0041_3fc0,
                crate::extra_data::records::primitive_radii(
                    e,
                    crate::word_as(primitive),
                    crate::word_as(bounds)
                )
            )
            .into_ret()
            .u32();
            typed_call!(
                crate::dispatch::FAMILY,
                0x004a_3e00,
                crate::dispatch::math::havok_vector(
                    e,
                    crate::word_as(box_vector),
                    crate::word_as(result)
                )
            );
            let raw = typed_call!(
                crate::crt::FAMILY,
                0x00aa_13e0,
                crate::crt::ni_file::allocate(e, crate::word_as(0x14u32))
            )
            .into_ret()
            .u32();
            shape = if raw != 0 {
                typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0056_e610,
                    crate::cell_refs::components::bhk_box_shape_bhk_box_shape(
                        e,
                        crate::word_as(raw),
                        crate::word_as(box_vector)
                    )
                )
                .addr()
            } else {
                0
            };
        }
        if typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, primitive)) == 2 {
            let raw = typed_call!(
                crate::crt::FAMILY,
                0x00aa_13e0,
                crate::crt::ni_file::allocate(e, crate::word_as(0x14u32))
            )
            .into_ret()
            .u32();
            shape = if raw != 0 {
                let bounds = locals.alloc(e, 12);
                let result = typed_call!(
                    crate::extra_data::FAMILY,
                    0x0041_3fc0,
                    crate::extra_data::records::primitive_radii(
                        e,
                        crate::word_as(primitive),
                        crate::word_as(bounds)
                    )
                )
                .into_ret()
                .u32();
                let radius = e.mem.f32(result);
                let radius = typed_call!(
                    crate::dispatch::FAMILY,
                    0x004a_3e90,
                    crate::dispatch::math::havok_scale(e, crate::word_as(radius))
                )
                .into_ret()
                .f32();
                typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0056_e950,
                    crate::cell_refs::components::bhk_sphere_shape_bhk_sphere_shape(
                        e,
                        crate::word_as(raw),
                        crate::word_as(radius),
                        crate::word_as(0u32)
                    )
                )
                .addr()
            } else {
                0
            };
        }
        let cinfo = locals.alloc(e, 0x60);
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_e090,
            crate::cell_refs::lifecycle::tesobjectrefr_query_2(
                e,
                crate::word_as(Ptr::<()>::new(cinfo))
            )
        );
        let hk_shape = typed_call!(
            crate::dispatch::FAMILY,
            0x0062_0b80,
            crate::dispatch::scene::word_8(e, crate::word_as(shape))
        )
        .into_ret()
        .u32();
        e.mem.set_u32(cinfo + 4, hk_shape);
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0054_07b0,
            crate::cell_refs::fields::tesland_write_u8(
                e,
                crate::word_as(cinfo + 8),
                crate::word_as(2u32)
            )
        );
        e.mem.set_u32(cinfo, TRIGGER_FILTER_BASE | filter);
        let raw = typed_call!(
            crate::crt::FAMILY,
            0x00aa_13e0,
            crate::crt::ni_file::allocate(e, crate::word_as(0x18u32))
        )
        .into_ret()
        .u32();
        let phantom = if raw != 0 {
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0056_e2d0,
                crate::cell_refs::components::bhk_simple_shape_phantom_bhk_simple_shape_phantom(
                    e,
                    crate::word_as(raw),
                    crate::word_as(cinfo)
                )
            )
            .addr()
        } else {
            0
        };
        e.inline_helper()
            .call(0x0056_df20, &engine_core::args![phantom, transform]);
        let slot = phantom_slot(e, this);
        typed_call!(
            crate::scene::FAMILY,
            0x0066_b0d0,
            crate::scene::helpers::pointer_assign(e, crate::word_as(slot), crate::word_as(phantom))
        );
        typed_call!(
            crate::refr_3d::FAMILY,
            0x0056_ea90,
            crate::refr_3d::collision::fn_0056ea90(e, crate::word_as(cinfo))
        );
    }

    let raw = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, crate::word_as(0x14u32))
    )
    .into_ret()
    .u32();
    if raw != 0 {
        let node = e.vcall(me, SLOT_GET_3D, &args![]).u32();
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_d580,
            crate::cell_refs::havok_members::collision_object_new(
                e,
                crate::word_as(raw),
                crate::word_as(node)
            )
        );
    }
    let raw = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, crate::word_as(0x10u32))
    )
    .into_ret()
    .u32();
    let flags = if raw != 0 {
        typed_call!(
            crate::nimain::FAMILY,
            0x00c4_2f70,
            crate::nimain::flags::construct(e, crate::word_as(raw))
        )
        .addr()
    } else {
        0
    };
    typed_call!(
        crate::forms::FAMILY,
        0x0051_9230,
        crate::forms::operations::clear_2(
            e,
            crate::word_as(flags),
            crate::word_as(2u32),
            crate::word_as(1u32)
        )
    );
    let node = e.vcall(me, SLOT_GET_3D, &args![]).u32();
    typed_call!(
        crate::nimain::FAMILY,
        0x00a5_bca0,
        crate::nimain::object_net::add_extra_data_unnamed(
            e,
            crate::word_as(node),
            crate::word_as(flags)
        )
    );
    let node = e.vcall(me, SLOT_GET_3D, &args![]).u32();
    let slot = phantom_slot(e, this);
    let phantom = ni_pointer_get(e, slot);
    typed_call!(
        crate::havok::FAMILY,
        0x00c8_5c10,
        crate::havok::world_object::set_av_object(
            e,
            crate::word_as(phantom),
            crate::word_as(node),
            crate::word_as(0u32)
        )
    );
    let slot = phantom_slot(e, this);
    let phantom = ni_pointer_get(e, slot);
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0056_d2c0,
        crate::cell_refs::havok_members::world_add(
            e,
            crate::word_as(holder),
            crate::word_as(phantom)
        )
    );
    locals.release(e);
}

impl Locals {
    fn alloc(&mut self, e: &mut Engine, size: u32) -> u32 {
        let block = e.mem.alloc(size);
        self.0.push(block);
        block
    }

    fn release(self, e: &mut Engine) {
        for block in self.0 {
            e.mem.free(block);
        }
    }
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0056_d640, fn_0056d640(Ptr, u32) -> Ptr),
        entry!(
            0x0056_d7e0,
            tes_object_refr_init_havok_for_primitive_trigger(Ptr<TESObjectREFR>)
        ),
        entry!(0x0056_ded0, fn_0056ded0(Ptr) -> Ptr),
        entry!(0x0056_df80, ni2hk(Ptr, Ptr) -> Ptr),
        entry!(0x0056_dff0, fn_0056dff0(Ptr, Ptr) -> Ptr),
    ]
}
