use engine_core::prelude::*;
use engine_core::x87::x87_step;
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

/// `this + 0x44`: the reference's embedded `ExtraDataList` (also called on
/// other references and on list nodes; the game never inlines it).
pub(crate) const GET_EXTRA_LIST: u32 = 0x005d_43c0;

/// `BaseExtraList` methods (the receiver is the list, `this + 0x44` of a
/// reference).
pub(crate) const EXTRA_GET_DATA: u32 = 0x0041_0220; // GetExtraData(type) -> BSExtraData*
pub(crate) const EXTRA_REMOVE: u32 = 0x0041_0020; // RemoveExtra(extra, free)
pub(crate) const EXTRA_ADD: u32 = 0x0040_ff60; // AddExtra(extra)
/// The reference's parent cell (`pParentCell`, +0x40).
pub(crate) const GET_PARENT_CELL: u32 = 0x008d_6f30;
/// The zero vector (three dwords) at `011f426c`.
pub(crate) const ZERO_VECTOR: u32 = 0x011f_426c;

pub(crate) fn extra_list(e: &mut Engine, refr: u32) -> u32 {
    typed_call!(
        crate::scripts::FAMILY,
        0x005d_43c0,
        crate::scripts::fields::tesscriptfunctions_member_address_at_44(e, crate::word_as(refr))
    )
    .into_ret()
    .u32()
}

/// JIP LN NVSE's ash pile test (step 3.9 G06, JIP's own: "Recognize custom ashpile
/// activators") at `site`, the start of one of the exe's two compares of `refr`'s base form with
/// the ash pile forms (`011ca27c`, `011ca280`): JIP's 14 bytes there test the base's ash pile
/// bit instead. `Some(true)`: an ash pile (the compares' "equal" path), `Some(false)`: not one;
/// `None` (the bit clear, or no handler): the exe's compares run. One load while JIP is not
/// installed; the words are built after it.
pub(crate) fn jip_ash_pile_test(e: &mut Engine, site: u32, refr: u32) -> Option<bool> {
    if e.jip_patches() & engine_core::extend::jip_patches::INSTALLED == 0 {
        return None;
    }
    e.site(site, &[refr]).map(|answer| answer & 0xff != 0)
}
/// `TESForm::cFormType` (`00401170`, the byte at +4), `iFormID`
/// (`0084e3a0`, +0x0c), `iFormFlags` getter (`0044ddc0`, +8) and setter
/// (`00403550`).
const FORM_TYPE: u32 = 0x0040_1170;
/// `operator new(size)` and the scope guard the allocation tag is set by.
const OPERATOR_NEW: u32 = 0x0040_1000;
/// The error log (`005b5e40`, cdecl: format, then its arguments).
const LOG_MESSAGE: u32 = 0x005b_5e40;
const GET_CONTROLLER: u32 = 0x0043_b230;
const CHECKED_CAST: u32 = 0x0065_3270;
const MAKE_VELOCITY: u32 = 0x0043_d410;
const SET_3D_VELOCITY: u32 = 0x00a5_9c60;
/// `NiFixedString` constructor from a C string (`00438170`) and destructor
/// (`004381b0`); the C string pointers of the two idle sequence names and of
/// "Unequip" are kept in the exe's data.
const FIXED_STRING_CONSTRUCT: u32 = 0x0043_8170;
const FIXED_STRING_DESTRUCT: u32 = 0x0043_81b0;
const ZERO_DOUBLE: u32 = 0x0101_2060;

// ---------------------------------------------------------------------------
// Small helpers.

/// The base form of `this` and its `cFormType`, `None` when it has no base
/// form (the exe asks for the base form twice, as `if (GetBase()) {
/// GetBase()->GetType() }`).
fn base_type(e: &mut Engine, this: u32) -> Option<u32> {
    if typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, this)) == 0 {
        return None;
    }
    let base = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, this));
    Some(
        typed_call!(
            crate::dispatch::FAMILY,
            0x0040_1170,
            crate::dispatch::form_words::byte_at_4(e, crate::word_as(base))
        )
        .into_ret()
        .u32(),
    )
}

/// Gives the 3D object `node` a velocity record built from `value` and the
/// two flag words: `0043d410(record, value, a, b)`, then `00a59c60`.
fn set_velocity(e: &mut Engine, node: u32, value: f32, a: u32, b: u32) {
    e.with_stack(0xc, |e, record| {
        typed_call!(
            crate::game_update::FAMILY,
            0x0043_d410,
            crate::game_update::frame::update_data_new(
                e,
                crate::word_as(record),
                crate::word_as(value),
                crate::word_as(a),
                crate::word_as(b)
            )
        );
        typed_call!(
            crate::scene::FAMILY,
            0x00a5_9c60,
            crate::scene::walk::update(e, crate::word_as(node), crate::word_as(record))
        );
    });
}

// ---------------------------------------------------------------------------
// Second batch: the functions from `00567470` to `00568fa0`.

/// Callees and data of the second batch, by exe address.
///
/// Extra data kinds the markers use: `0x12` (the used-marker bits) and
/// `0x82` (the reserved-marker bits); `0x25` carries a float next to the base
/// form's own (see `fn_00568ad0`).
const EXTRA_KIND_USED_MARKERS: u32 = 0x12;
const EXTRA_KIND_RESERVED_MARKERS: u32 = 0x82;
/// `ExtraUsedMarkers` methods (Xbox PDB `GetMarkerUsed`, `SetMarkerUsed`) and
/// the two constructors (0x10 bytes each) of the used and the reserved
/// extra.
const MARKERS_GET_USED: u32 = 0x0043_2f80;
const MARKERS_SET_USED: u32 = 0x0043_2fc0;
const USED_MARKERS_CONSTRUCT: u32 = 0x0043_2f00;
const MARKERS_EXTRA_SIZE: u32 = 0x10;
/// Furniture form: `TESFurniture::GetMarkerEnabled` (`00509450`), the
/// marker count (`00509490`) and entry at index (`005094d0`) of its marker
/// table, an entry's kind (`005094b0`, the byte at +0xe) and the kind tests
/// `TESFurniture::IsSitMarker` (`00509510`) and `IsSleepMarker`
/// (`005094f0`), both cdecl.
const FURNITURE_MARKER_ENABLED: u32 = 0x0050_9450;
const FURNITURE_MARKER_COUNT: u32 = 0x0050_9490;
const FURNITURE_MARKER_AT: u32 = 0x0050_94d0;
const FURNITURE_MARKER_KIND: u32 = 0x0050_94b0;
const IS_SIT_MARKER: u32 = 0x0050_9510;
const IS_SLEEP_MARKER: u32 = 0x0050_94f0;
const FURNITURE_MARKER_LIMIT: u32 = 0x1e;
/// `BSFurnitureMarker::Find` (`00c54400`, cdecl, from a 3D object),
/// `FurnitureMark::SetHeading` (`00c54550`, `this` and a float), the mark's
/// kind setter (`00568ab0`, in this file), its position copy (`0098ddd0`),
/// `TESObjectREFR::GetOrientation` (`0056fa00`, a 0x24-byte matrix),
/// `NiMatrix3::TransformVertices` (`00a582f0`, cdecl: matrix, translation,
/// count, source, destination), the vector difference (`00439ef0`), the
/// vector length (`00457990`) and the identity getter of a list node's item
/// (`006815c0`), and the reference's rotation (`00430830`, `this + 0x24`).
const FURNITURE_FIND: u32 = 0x00c5_4400;
const MARK_SET_HEADING: u32 = 0x00c5_4550;
const MARK_SET_POSITION: u32 = 0x0098_ddd0;
const GET_ORIENTATION: u32 = 0x0056_fa00;
const TRANSFORM_VERTICES: u32 = 0x00a5_82f0;
const VECTOR_DIFFERENCE: u32 = 0x0043_9ef0;
const VECTOR_LENGTH: u32 = 0x0045_7990;
const ROTATION_OF: u32 = 0x0043_0830;
const FLOAT_MAX_COPY: u32 = 0x0101_6970;

/// `BaseExtraList::GetExtraData(kind)` on the reference's list.
fn extra_data_of(e: &mut Engine, this: u32, kind: u32) -> u32 {
    let list = extra_list(e, this);
    typed_call!(
        crate::dispatch::FAMILY,
        0x0041_0220,
        crate::dispatch::extra::get_extra_data(e, crate::word_as(list), crate::word_as(kind))
    )
    .addr()
}

// Typed from 00567f80
/// `TESObjectREFR::GetMarkerUsed` (Xbox PDB): whether marker `index` is used:
/// by the used-marker extra when the base form is furniture (type 0x27), else
/// (unless `ignore_reserved`) by the reserved-marker extra.
pub fn tes_object_refr_get_marker_used(
    e: &mut Engine,
    this: Ptr<TESObjectREFR>,
    index: u32,
    ignore_reserved: u8,
) -> u8 {
    let me = this.addr();
    let mut used = 0u8;
    let used_extra = extra_data_of(e, me, EXTRA_KIND_USED_MARKERS);
    let reserved_extra = extra_data_of(e, me, EXTRA_KIND_RESERVED_MARKERS);
    if used_extra != 0 && base_type(e, me) == Some(0x27) {
        used = typed_call!(
            crate::extra_data::FAMILY,
            0x0043_2f80,
            crate::extra_data::object_refs::marker_used(
                e,
                crate::word_as(used_extra),
                crate::word_as(index)
            )
        )
        .into_ret()
        .u8();
    }
    if reserved_extra != 0 && used == 0 && ignore_reserved == 0 {
        used = typed_call!(
            crate::extra_data::FAMILY,
            0x0043_2f80,
            crate::extra_data::object_refs::marker_used(
                e,
                crate::word_as(reserved_extra),
                crate::word_as(index)
            )
        )
        .into_ret()
        .u8();
    }
    used
}

/// What `SetMarkerUsed` and `SetMarkerReserved` share after their checks:
/// marks the reference changed (virtual `+0x48`, 0x80000000), then sets the
/// marker `index` in the extra of `kind` (creating it with `construct` when
/// `value` is set and there is none) and removes an extra that ends up with
/// no marker (its dword at +0xc is 0). The unwinding frame of the exe around
/// the construction is not translated.
fn update_marker_extra(
    e: &mut Engine,
    this: u32,
    kind: u32,
    construct: u32,
    index: u32,
    value: u8,
) {
    e.vcall(this, 0x48, &args![0x8000_0000u32]);
    let extra = extra_data_of(e, this, kind);
    if extra != 0 {
        typed_call!(
            crate::extra_data::FAMILY,
            0x0043_2fc0,
            crate::extra_data::object_refs::set_marker_used(
                e,
                crate::word_as(extra),
                crate::word_as(index),
                crate::word_as(value)
            )
        );
        if e.mem.u32(extra + 0xc) == 0 {
            let list = extra_list(e, this);
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0041_0020,
                crate::cell_refs::extra_list::remove_extra(
                    e,
                    crate::word_as(list),
                    crate::word_as(extra),
                    crate::word_as(1u32)
                )
            );
        }
    } else if value != 0 {
        let block = typed_call!(
            crate::crt::FAMILY,
            0x0040_1000,
            crate::crt::crt_a::operator_new(e, crate::word_as(MARKERS_EXTRA_SIZE))
        )
        .into_ret()
        .u32();
        let created = if block == 0 {
            0
        } else {
            e.call(construct, &args![block]).u32()
        };
        let list = extra_list(e, this);
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0040_ff60,
            crate::cell_refs::extra_list::add_extra(
                e,
                crate::word_as(list),
                crate::word_as(created)
            )
        );
        typed_call!(
            crate::extra_data::FAMILY,
            0x0043_2fc0,
            crate::extra_data::object_refs::set_marker_used(
                e,
                crate::word_as(created),
                crate::word_as(index),
                crate::word_as(value)
            )
        );
    }
}

// Typed from 00568020
/// `TESObjectREFR::SetMarkerUsed` (Xbox PDB): for a furniture reference
/// (base form type 0x27) sets marker `index` used or free in the used-marker
/// extra (kind 0x12), see [`update_marker_extra`].
pub fn tes_object_refr_set_marker_used(
    e: &mut Engine,
    this: Ptr<TESObjectREFR>,
    index: u32,
    used: u8,
) {
    let me = this.addr();
    if base_type(e, me) == Some(0x27) {
        update_marker_extra(
            e,
            me,
            EXTRA_KIND_USED_MARKERS,
            USED_MARKERS_CONSTRUCT,
            index,
            used,
        );
    }
}

// Typed from 00568260
/// `TESObjectREFR::HasFreeMarker` (Xbox PDB): whether
/// [`tes_object_refr_get_first_free_marker_index`] finds a marker; false
/// without a base form, and for a base form that is not furniture when
/// `used_only` is set.
pub fn tes_object_refr_has_free_marker(
    e: &mut Engine,
    this: Ptr<TESObjectREFR>,
    used_only: u8,
) -> bool {
    let mut found = false;
    if let Some(kind) = base_type(e, this.addr()) {
        if kind == 0x27 || used_only == 0 {
            found = typed_call!(
                crate::cell_refs::FAMILY,
                0x0056_82c0,
                crate::cell_refs::object_refr_p2::tes_object_refr_get_first_free_marker_index(
                    e,
                    crate::word_as(this),
                    crate::word_as(used_only)
                )
            )
            .into_ret()
            .i32()
                != -1;
        }
    }
    found
}

// Typed from 005682c0
/// `TESObjectREFR::GetFirstFreeMarkerIndex` (Xbox PDB): for furniture the
/// first of the 0x1e markers that the furniture form enables and that is not
/// used (nor, unless `used_only`, reserved); for another base form 0 when
/// the single marker 0 is free (and `used_only` is not set, and one of the
/// two extras exists, or neither does); -1 when there is none or no base
/// form.
pub fn tes_object_refr_get_first_free_marker_index(
    e: &mut Engine,
    this: Ptr<TESObjectREFR>,
    used_only: u8,
) -> i32 {
    let me = this.addr();
    let used = extra_data_of(e, me, EXTRA_KIND_USED_MARKERS);
    let reserved = extra_data_of(e, me, EXTRA_KIND_RESERVED_MARKERS);
    let Some(kind) = base_type(e, me) else {
        return -1;
    };
    if kind == 0x27 {
        let furniture = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, me));
        for index in 0..FURNITURE_MARKER_LIMIT {
            if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0050_9450,
                crate::forms::record_loaders::marker_enabled(
                    e,
                    crate::word_as(furniture),
                    crate::word_as(index)
                )
            ))
            .u8()
                == 0
            {
                continue;
            }
            if used != 0
                && typed_call!(
                    crate::extra_data::FAMILY,
                    0x0043_2f80,
                    crate::extra_data::object_refs::marker_used(
                        e,
                        crate::word_as(used),
                        crate::word_as(index)
                    )
                )
                .into_ret()
                .u8()
                    != 0
            {
                continue;
            }
            if used_only == 0
                && reserved != 0
                && typed_call!(
                    crate::extra_data::FAMILY,
                    0x0043_2f80,
                    crate::extra_data::object_refs::marker_used(
                        e,
                        crate::word_as(reserved),
                        crate::word_as(index)
                    )
                )
                .into_ret()
                .u8()
                    != 0
            {
                continue;
            }
            return index as i32;
        }
        return -1;
    }
    if used_only != 0 || (used == 0 && reserved == 0) {
        return 0;
    }
    // A single marker, index 0.
    if (used == 0
        || typed_call!(
            crate::extra_data::FAMILY,
            0x0043_2f80,
            crate::extra_data::object_refs::marker_used(
                e,
                crate::word_as(used),
                crate::word_as(0u32)
            )
        )
        .into_ret()
        .u8()
            == 0)
        && (reserved == 0
            || typed_call!(
                crate::extra_data::FAMILY,
                0x0043_2f80,
                crate::extra_data::object_refs::marker_used(
                    e,
                    crate::word_as(reserved),
                    crate::word_as(0u32)
                )
            )
            .into_ret()
            .u8()
                == 0)
    {
        return 0;
    }
    -1
}

// Typed from 00568480
/// Not named in the Xbox PDB: frees all 0x1e markers of a furniture
/// reference (`SetMarkerUsed(i, 0)` and `SetMarkerReserved(i, 0)` for each);
/// nothing for another base form.
pub fn fn_00568480(e: &mut Engine, this: Ptr<TESObjectREFR>) {
    let me = this.addr();
    if base_type(e, me) == Some(0x27)
        && typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, me)) != 0
    {
        for index in 0..FURNITURE_MARKER_LIMIT {
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0056_8020,
                crate::cell_refs::object_refr_p2::tes_object_refr_set_marker_used(
                    e,
                    crate::word_as(this),
                    crate::word_as(index),
                    crate::word_as(0)
                )
            );
            e.inline_helper()
                .call(0x0056_8150, &engine_core::args![this, index, 0u32]);
        }
    }
}

/// The heading `fn_00568650(entry)` of a marker entry plus the reference's
/// rotation about z (`00430830` + 8), summed in `double` and rounded to
/// `float` as the exe does.
fn marker_heading(e: &mut Engine, this: u32, entry: u32) -> f32 {
    let own = e
        .inline_helper()
        .call(0x0056_8650, &engine_core::args![Ptr::<()>::new(entry)])
        .f32();
    let rotation = typed_call!(
        crate::extra_data::FAMILY,
        0x0043_0830,
        crate::extra_data::objects::angles_of(e, crate::word_as(this))
    )
    .into_ret()
    .u32();
    (f64::from(e.mem.f32(rotation + 8)) + f64::from(own)) as f32
}

// Typed from 00568500
/// `TESObjectREFR::GetMarkerAtIndex` (Xbox PDB): for a furniture reference
/// with a loaded 3D whose furniture markers (`BSFurnitureMarker::Find`) have
/// an entry `index`: copies the entry's four words to `out`, moves its
/// position (the vector `006815c0(out)` gives) by the reference's orientation
/// and location (`NiMatrix3::TransformVertices`, one vertex, written back to
/// `out`), and sets the entry's heading (`FurnitureMark::SetHeading`) to the
/// reference's rotation about z plus the entry's own. Returns whether the
/// entry exists.
pub fn tes_object_refr_get_marker_at_index(
    e: &mut Engine,
    this: Ptr<TESObjectREFR>,
    index: u32,
    out: Ptr,
) -> bool {
    let me = this.addr();
    let out = out.addr();
    let mut found = false;
    if base_type(e, me) != Some(0x27) {
        return found;
    }
    if e.vcall(me, 0x1d0, &args![]).u32() == 0 {
        return found;
    }
    let furniture = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, me));
    if furniture == 0 {
        return found;
    }
    let node = e.vcall(me, 0x1d0, &args![]).u32();
    let markers = typed_call!(
        crate::scene::FAMILY,
        0x00c5_4400,
        crate::scene::bsfurnituremarker::bs_furniture_marker_find(e, crate::word_as(node))
    )
    .into_ret()
    .u32();
    if markers == 0 {
        return found;
    }
    let count = typed_call!(
        crate::forms::FAMILY,
        0x0050_9490,
        crate::forms::lifecycle::tesfurniture_query_forward(e, crate::word_as(markers))
    )
    .into_ret()
    .u32();
    if count <= index {
        return found;
    }
    found = true;
    let entry = typed_call!(
        crate::dispatch::FAMILY,
        0x0050_94d0,
        crate::dispatch::forward::tesfurniture_forward_to_member(
            e,
            crate::word_as(markers),
            crate::word_as(index)
        )
    )
    .addr();
    for word in 0..4 {
        let value = e.mem.u32(entry + 4 * word);
        e.mem.set_u32(out + 4 * word, value);
    }
    let point = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, out));
    e.with_stack(12, |e, source| {
        for word in 0..3 {
            let value = e.mem.u32(point + 4 * word);
            e.mem.set_u32(source.addr() + 4 * word, value);
        }
        let location = e.vcall(me, 0x1f4, &args![]).u32();
        e.with_stack(0x24, |e, matrix| {
            let matrix = typed_call!(
                crate::refr_3d::FAMILY,
                0x0056_fa00,
                crate::refr_3d::collision::tes_object_refr_get_orientation(
                    e,
                    crate::word_as(me),
                    crate::word_as(matrix)
                )
            )
            .addr();
            typed_call!(
                crate::nimain::FAMILY,
                0x00a5_82f0,
                crate::nimain::matrix3::transform_vertices(
                    e,
                    crate::word_as(matrix),
                    crate::word_as(location),
                    crate::word_as(1u32),
                    crate::word_as(source),
                    crate::word_as(out)
                )
            );
        });
    });
    let heading = marker_heading(e, me, entry);
    typed_call!(
        crate::scene::FAMILY,
        0x00c5_4550,
        crate::scene::bsfurnituremarker::furniture_mark_set_heading(
            e,
            crate::word_as(out),
            crate::word_as(heading)
        )
    );
    found
}

// Typed from 005686b0
/// `TESObjectREFR::GetClosestFreeMarker` (Xbox PDB), `RET 0x18`: of the free
/// furniture markers the closest to `from` (distance of the transformed
/// marker positions, `00457990` of the difference `00439ef0`). A free
/// marker is one the furniture enables, `GetMarkerUsed(i, ignore_reserved)`
/// does not report, and whose kind is a sit marker with `sit` set or a sleep
/// marker with `sleep` set, or neither kind. The chosen index is stored in
/// `*index_out`, and `mark` (a `FurnitureMark`) gets the kind, the position
/// and the heading. Without a loaded 3D, and for a reference that is not
/// furniture and `ignore_reserved` is 0, `mark` gets the reference's own
/// location and heading 0 and `*index_out` is -1 (true for the non-furniture
/// case, false for furniture without 3D). The scratch arrays of the exe's
/// stack (`alloca`) are heap blocks here.
#[allow(clippy::too_many_arguments)]
pub fn tes_object_refr_get_closest_free_marker(
    e: &mut Engine,
    this: Ptr<TESObjectREFR>,
    from: Ptr,
    sit: u8,
    sleep: u8,
    mark: Ptr,
    index_out: Ptr,
    ignore_reserved: u8,
) -> bool {
    let me = this.addr();
    let mark = mark.addr();
    let index_out = index_out.addr();
    let mut found = false;
    if base_type(e, me) == Some(0x27) {
        if e.vcall(me, 0x1d0, &args![]).u32() == 0 {
            let location = e.vcall(me, 0x1f4, &args![]).u32();
            typed_call!(
                crate::ai::FAMILY,
                0x0098_ddd0,
                crate::ai::combat_behavior::combatgroup_initialize(
                    e,
                    crate::word_as(mark),
                    crate::word_as(location)
                )
            );
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0056_8ab0,
                crate::cell_refs::fields::tesobjectrefr_write_u8_at_e(
                    e,
                    crate::word_as(Ptr::<()>::new(mark)),
                    crate::word_as(0u8)
                )
            );
            typed_call!(
                crate::scene::FAMILY,
                0x00c5_4550,
                crate::scene::bsfurnituremarker::furniture_mark_set_heading(
                    e,
                    crate::word_as(mark),
                    crate::word_as(0.0f32)
                )
            );
            e.mem.set_u32(index_out, u32::MAX);
            return false;
        }
        let furniture = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, me));
        if furniture == 0 {
            return found;
        }
        let node = e.vcall(me, 0x1d0, &args![]).u32();
        let markers = typed_call!(
            crate::scene::FAMILY,
            0x00c5_4400,
            crate::scene::bsfurnituremarker::bs_furniture_marker_find(e, crate::word_as(node))
        )
        .into_ret()
        .u32();
        if markers == 0 {
            return found;
        }
        let count = typed_call!(
            crate::forms::FAMILY,
            0x0050_9490,
            crate::forms::lifecycle::tesfurniture_query_forward(e, crate::word_as(markers))
        )
        .into_ret()
        .u32();
        if count == 0 {
            return found;
        }
        let positions = e.mem.alloc(count * 12);
        let indices = e.mem.alloc(count * 4);
        let mut candidates = 0u32;
        for index in 0..count {
            if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0050_9450,
                crate::forms::record_loaders::marker_enabled(
                    e,
                    crate::word_as(furniture),
                    crate::word_as(index)
                )
            ))
            .u8()
                == 0
            {
                continue;
            }
            if typed_call!(
                crate::cell_refs::FAMILY,
                0x0056_7f80,
                crate::cell_refs::object_refr_p2::tes_object_refr_get_marker_used(
                    e,
                    crate::word_as(this),
                    crate::word_as(index),
                    crate::word_as(ignore_reserved)
                )
            )
            .into_ret()
            .u8()
                != 0
            {
                continue;
            }
            let entry = typed_call!(
                crate::dispatch::FAMILY,
                0x0050_94d0,
                crate::dispatch::forward::tesfurniture_forward_to_member(
                    e,
                    crate::word_as(markers),
                    crate::word_as(index)
                )
            )
            .addr();
            let kind = typed_call!(
                crate::forms::FAMILY,
                0x0050_94b0,
                crate::forms::fields::tesfurniture_read_u8_at_e(e, crate::word_as(entry))
            )
            .into_ret()
            .u32();
            let wanted = (typed_call!(
                crate::forms::FAMILY,
                0x0050_9510,
                crate::forms::component_queries::tes_furniture_is_sit_marker(
                    e,
                    crate::word_as(kind)
                )
            )
            .into_ret()
            .u8()
                != 0
                && sit != 0)
                || (typed_call!(
                    crate::forms::FAMILY,
                    0x0050_94f0,
                    crate::forms::methods::tes_furniture_is_sleep_marker(e, crate::word_as(kind))
                )
                .into_ret()
                .u8()
                    != 0
                    && sleep != 0)
                || (typed_call!(
                    crate::forms::FAMILY,
                    0x0050_9510,
                    crate::forms::component_queries::tes_furniture_is_sit_marker(
                        e,
                        crate::word_as(kind)
                    )
                )
                .into_ret()
                .u8()
                    == 0
                    && typed_call!(
                        crate::forms::FAMILY,
                        0x0050_94f0,
                        crate::forms::methods::tes_furniture_is_sleep_marker(
                            e,
                            crate::word_as(kind)
                        )
                    )
                    .into_ret()
                    .u8()
                        == 0);
            if !wanted {
                continue;
            }
            let entry = typed_call!(
                crate::dispatch::FAMILY,
                0x0050_94d0,
                crate::dispatch::forward::tesfurniture_forward_to_member(
                    e,
                    crate::word_as(markers),
                    crate::word_as(index)
                )
            )
            .addr();
            let point = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, entry));
            for word in 0..3 {
                let value = e.mem.u32(point + 4 * word);
                e.mem.set_u32(positions + candidates * 12 + 4 * word, value);
            }
            e.mem.set_u32(indices + candidates * 4, index);
            candidates += 1;
        }
        if candidates != 0 {
            let moved = e.mem.alloc(count * 12);
            let location = e.vcall(me, 0x1f4, &args![]).u32();
            e.with_stack(0x24, |e, matrix| {
                let matrix = typed_call!(
                    crate::refr_3d::FAMILY,
                    0x0056_fa00,
                    crate::refr_3d::collision::tes_object_refr_get_orientation(
                        e,
                        crate::word_as(me),
                        crate::word_as(matrix)
                    )
                )
                .addr();
                typed_call!(
                    crate::nimain::FAMILY,
                    0x00a5_82f0,
                    crate::nimain::matrix3::transform_vertices(
                        e,
                        crate::word_as(matrix),
                        crate::word_as(location),
                        crate::word_as(candidates),
                        crate::word_as(positions),
                        crate::word_as(moved)
                    )
                );
            });
            let mut closest = e.global::<f32>(FLOAT_MAX_COPY);
            let mut closest_slot = 0x7fu32;
            for slot in 0..candidates {
                let distance = e.with_stack(12, |e, difference| {
                    let difference = typed_call!(
                        crate::pathing::FAMILY,
                        0x0043_9ef0,
                        crate::pathing::point::subtract(
                            e,
                            crate::word_as(from),
                            crate::word_as(difference),
                            crate::word_as(moved + slot * 12)
                        )
                    )
                    .addr();
                    typed_call!(
                        crate::pathing::FAMILY,
                        0x0045_7990,
                        crate::pathing::point::length(e, crate::word_as(difference))
                    )
                    .into_ret()
                    .f32()
                });
                if distance < closest {
                    closest = distance;
                    closest_slot = slot;
                }
            }
            if closest_slot != 0x7f {
                let index = e.mem.u32(indices + closest_slot * 4);
                e.mem.set_u32(index_out, index);
                let entry = typed_call!(
                    crate::dispatch::FAMILY,
                    0x0050_94d0,
                    crate::dispatch::forward::tesfurniture_forward_to_member(
                        e,
                        crate::word_as(markers),
                        crate::word_as(index)
                    )
                )
                .addr();
                let kind = typed_call!(
                    crate::forms::FAMILY,
                    0x0050_94b0,
                    crate::forms::fields::tesfurniture_read_u8_at_e(e, crate::word_as(entry))
                )
                .into_ret()
                .u32();
                typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0056_8ab0,
                    crate::cell_refs::fields::tesobjectrefr_write_u8_at_e(
                        e,
                        crate::word_as(Ptr::<()>::new(mark)),
                        crate::word_as(kind as u8)
                    )
                );
                typed_call!(
                    crate::ai::FAMILY,
                    0x0098_ddd0,
                    crate::ai::combat_behavior::combatgroup_initialize(
                        e,
                        crate::word_as(mark),
                        crate::word_as(moved + closest_slot * 12)
                    )
                );
                let entry = typed_call!(
                    crate::dispatch::FAMILY,
                    0x0050_94d0,
                    crate::dispatch::forward::tesfurniture_forward_to_member(
                        e,
                        crate::word_as(markers),
                        crate::word_as(index)
                    )
                )
                .addr();
                let heading = marker_heading(e, me, entry);
                typed_call!(
                    crate::scene::FAMILY,
                    0x00c5_4550,
                    crate::scene::bsfurnituremarker::furniture_mark_set_heading(
                        e,
                        crate::word_as(mark),
                        crate::word_as(heading)
                    )
                );
                found = true;
            }
            e.mem.free(moved);
        }
        e.mem.free(positions);
        e.mem.free(indices);
        return found;
    }
    if ignore_reserved == 0 {
        let reserved = extra_data_of(e, me, EXTRA_KIND_RESERVED_MARKERS);
        if reserved != 0 {
            // (the exe computes `!GetMarkerUsed(reserved, 0)` here and then
            // overwrites it with true below)
            typed_call!(
                crate::extra_data::FAMILY,
                0x0043_2f80,
                crate::extra_data::object_refs::marker_used(
                    e,
                    crate::word_as(reserved),
                    crate::word_as(0u32)
                )
            );
        }
        let location = e.vcall(me, 0x1f4, &args![]).u32();
        typed_call!(
            crate::ai::FAMILY,
            0x0098_ddd0,
            crate::ai::combat_behavior::combatgroup_initialize(
                e,
                crate::word_as(mark),
                crate::word_as(location)
            )
        );
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_8ab0,
            crate::cell_refs::fields::tesobjectrefr_write_u8_at_e(
                e,
                crate::word_as(Ptr::<()>::new(mark)),
                crate::word_as(0u8)
            )
        );
        typed_call!(
            crate::scene::FAMILY,
            0x00c5_4550,
            crate::scene::bsfurnituremarker::furniture_mark_set_heading(
                e,
                crate::word_as(mark),
                crate::word_as(0.0f32)
            )
        );
        e.mem.set_u32(index_out, u32::MAX);
        found = true;
    }
    found
}
const EXTRA_OF_REFERENCE: u32 = 0x0052_7080;
const EXTRA_KIND_LOCK: u32 = 0x2a;
/// The byte of the list that `fn_005692d0` and `fn_00569350` pass on to the
/// base form (`00418b40`, set by `0041ac30`); the form type those two
/// functions require in the base form is `0x25`.
const EXTRA_GET_BYTE: u32 = 0x0041_8b40;
const EXTRA_SET_BYTE: u32 = 0x0041_ac30;
const BASE_FORM_TYPE_WITH_BYTE: u32 = 0x25;
/// The emittance helpers: the property type the search asks for
/// (`00438220`, no arguments), `NiAVObject::GetProperty(node, type)`
/// (`00a59d30`), the property kind test (`004a2020(property, kind)`, kind
/// `0x1d`), a node's child count (`0043b480`) and child at an index
/// (`0043b4a0`), the list's emittance flag (`00421d20`) and the message
/// format the check logs (`01030028`).
const EMITTANCE_PROPERTY_TYPE: u32 = 0x0043_8220;
const NODE_GET_PROPERTY: u32 = 0x00a5_9d30;
const PROPERTY_IS_KIND: u32 = 0x004a_2020;
const EMITTANCE_PROPERTY_KIND: u32 = 0x1d;
const NODE_CHILD_COUNT: u32 = 0x0043_b480;
const NODE_CHILD_AT: u32 = 0x0043_b4a0;
const EMITTANCE_MESSAGE: u32 = 0x0103_0028;
/// Virtual slots of the reference and of 3D objects: `Get3D` (`+0x1d0`),
/// the node cast of a 3D object (`+0xc`, null when it is not a node), a name
/// getter of the reference (`+0x130`, used for the log), the position getter
/// (`+0x1f4`), and the form-changed notification (`+0x4c`).
const SLOT_GET_3D: u32 = 0x1d0;
const SLOT_AS_NODE: u32 = 0xc;
const SLOT_NAME: u32 = 0x130;
const SLOT_POSITION: u32 = 0x1f4;
/// The base form type of the emittance check (`0x1e`).
const EMITTANCE_FORM_TYPE: u32 = 0x1e;
/// `fn_005695a0`: a test of a 3D object (`004b2960`), its world bound
/// (`0043d450`) and the controller slot (`+0x98`) that must answer 2.
const NODE_IS_VALID: u32 = 0x004b_2960;
const SLOT_BOUND_TEST: u32 = 0x98;
const BOUND_TEST_INSIDE: u32 = 2;
/// `fn_00569670`: the "is kind of" test (`0045bad0(record, object)`, cdecl,
/// with the record at `011c7d34`), the two casts' records (`011f4acc`,
/// `011f4428`; the cast is `CHECKED_CAST`), and the object `005495f0` gives
/// for the first kind, with its range functions: the cursor constructor
/// (`00534550`), `a67360(range, 1)`, the fill (`00a67410(range, cursor)`),
/// the release (`00a673d0`), the point count (`00456650`, a word), the
/// point reader (`00534570(cursor, index, out)`) and the point transform
/// (`00461130`, then `00524c40(this, out, point)`), the child count of the
/// second kind (`00453470`).
const KIND_TEST: u32 = 0x0045_bad0;
const KIND_RECORD_TEST: u32 = 0x011c_7d34;
const CAST_RECORD_POINTS: u32 = 0x011f_4acc;
const CAST_RECORD_GROUP: u32 = 0x011f_4428;
const POINTS_RANGE_OF: u32 = 0x0054_95f0;
const CURSOR_CONSTRUCT: u32 = 0x0053_4550;
const RANGE_BEGIN: u32 = 0x00a6_7360;
const RANGE_FILL: u32 = 0x00a6_7410;
const RANGE_END: u32 = 0x00a6_73d0;
const POINTS_COUNT: u32 = 0x0045_6650;
const CURSOR_READ_POINT: u32 = 0x0053_4570;
const POINTS_TRANSFORM_OF: u32 = 0x0046_1130;
const TRANSFORM_POINT: u32 = 0x0052_4c40;
const GROUP_CHILD_COUNT: u32 = 0x0045_3470;
const SLOT_VISIT_POINT: u32 = 0x8c;
const EXTRA_GET_LINKED_CHILDREN: u32 = 0x0041_e500;
const EXTRA_GET_ACTIVATE_PARENTS: u32 = 0x0041_e780;
const EXTRA_GET_ACTIVATE_CHILDREN: u32 = 0x0041_eda0;
const EXTRA_GET_CHILD_TIMER: u32 = 0x0041_e9e0;
const EXTRA_GET_DECALS: u32 = 0x0041_f050;
/// The link drawing: the visited set (`0057c440(set, 0x25)` constructor,
/// `0057c850(set, reference, out byte)` find, `005594e0(set, reference,
/// byte)` insert, `00438af0` remove all, `0057c780` destructor; 0x10
/// bytes), the node names (`"LinkLine"` at `01030088`, `"ActivateLine"` at
/// `01030094`), `NiFixedString` is `FIXED_STRING_CONSTRUCT` /
/// `FIXED_STRING_DESTRUCT`, a node's child by name (virtual `+0x9c`),
/// remove child (`+0xe8`), attach child (`+0xdc(child, flag)`).
const VISITED_CONSTRUCT: u32 = 0x0057_c440;
const VISITED_FIND: u32 = 0x0057_c850;
const VISITED_INSERT: u32 = 0x0055_94e0;
const VISITED_REMOVE_ALL: u32 = 0x0043_8af0;
const VISITED_DESTRUCT: u32 = 0x0057_c780;
const VISITED_SIZE: u32 = 0x10;
const VISITED_BUCKETS: u32 = 0x25;
const ACTIVATE_LINE_NAME: u32 = 0x0103_0094;
const SLOT_FIND_CHILD: u32 = 0x9c;
const SLOT_REMOVE_CHILD: u32 = 0xe8;
const SLOT_ATTACH_CHILD: u32 = 0xdc;
/// The activate line: the line's temp effects removal (`004def90`), the
/// vector maths of `NiMatrix3` (`Inverse` is `004b45b0(matrix, out)`; the
/// product with a vector is `004b4500(matrix, out, vector)`), the vector
/// scale (`0045bb20(vector, out, factor)`), the colour constructor
/// (`00414430(colour, r, g, b, a)`), the line maker (`004b3890`, cdecl:
/// start, end colour, end, start colour, 1), the `NiNode`-sized allocation
/// (`00aa13e0(0xac)`, cdecl), its constructor (`00a5ecb0(object, 0)`), the
/// name setter (`00a5b950(object, name)`) and `NiAVObject::UpdateProperties`
/// (`00a5a040`).
const REMOVE_ALL_EFFECTS: u32 = 0x004d_ef90;
const MATRIX_INVERSE: u32 = 0x004b_45b0;
const MATRIX_TIMES_VECTOR: u32 = 0x004b_4500;
const VECTOR_SCALE: u32 = 0x0045_bb20;
const COLOUR_CONSTRUCT: u32 = 0x0041_4430;
const MAKE_LINE: u32 = 0x004b_3890;
const NI_ALLOCATE: u32 = 0x00aa_13e0;
const LINE_NODE_SIZE: u32 = 0xac;
const LINE_NODE_CONSTRUCT: u32 = 0x00a5_ecb0;
const SET_NODE_NAME: u32 = 0x00a5_b950;
const UPDATE_PROPERTIES: u32 = 0x00a5_a040;
/// `TESObjectREFR::Activate(reference, activator, 0, 0, 1)` (`00573170`) and
/// `TESObjectCELL::AddActivatingRef(cell, reference)` (`005455c0`), the two
/// forms in globals `fn_0056a290` compares the base form with, and the form
/// flag bit `fn_0056a380` clears through `+0x4c`.
const ACTIVATE_REFERENCE: u32 = 0x0057_3170;
const CELL_ADD_ACTIVATING_REF: u32 = 0x0054_55c0;
const GLOBAL_ACTIVATOR_FORM_A: u32 = 0x011c_a27c;
const GLOBAL_ACTIVATOR_FORM_B: u32 = 0x011c_a280;
/// The decals: `fn_0056a8d0` (refresh), the decal data constructor
/// (`004a37b0`, a 0x80 byte record), the smart pointer functions
/// (`00633c90(pointer, 0)` constructor, `0045cec0` destructor), the
/// "is this a worn kind" test (`0056a860`) and the helper that gives the
/// holder object (`0056a880`), the random float (`00476b70(a, b)`, cdecl),
/// the holder's float getters (`006b9130`, `006a7f50`, `00488d50`,
/// `00621b00`, `0047c860`), its flag getters (`004a41a0`, `004a4160`,
/// `004a4120`, `004a4200`) and distance (`004a7bd0`), the colour maker
/// (`00416870(out, r, g, b)`) and the decal manager entry (`004a3fe0(cell,
/// data, 4, 0)`).
const DECAL_REFRESH: u32 = 0x0056_a8d0;
const DECAL_DATA_CONSTRUCT: u32 = 0x004a_37b0;
const DECAL_DATA_SIZE: u32 = 0x80;
const SMART_POINTER_CONSTRUCT: u32 = 0x0063_3c90;
const SMART_POINTER_DESTRUCT: u32 = 0x0045_cec0;
const DECAL_HAS_HOLDER: u32 = 0x0056_a860;
const DECAL_HOLDER: u32 = 0x0056_a880;
const RANDOM_FLOAT: u32 = 0x0047_6b70;
const HOLDER_FLOAT_A: u32 = 0x006b_9130;
const HOLDER_FLOAT_B: u32 = 0x006a_7f50;
const HOLDER_FLOAT_C: u32 = 0x0048_8d50;
const HOLDER_FLOAT_D: u32 = 0x0062_1b00;
const HOLDER_FLOAT_E: u32 = 0x0047_c860;
const HOLDER_FLOAT_F: u32 = 0x0084_d030;
const HOLDER_FLAG_A: u32 = 0x004a_41a0;
const HOLDER_FLAG_B: u32 = 0x004a_4160;
const HOLDER_FLAG_C: u32 = 0x004a_4120;
const HOLDER_FLAG_D: u32 = 0x004a_4200;
const HOLDER_DISTANCE: u32 = 0x004a_7bd0;
const DECAL_MANAGER_ADD: u32 = 0x004a_3fe0;
const BYTE_DIVISOR: u32 = 0x0101_e568;
const DECAL_FLOAT_40_DEFAULT: u32 = 0x0101_e574;
const DECAL_FLOAT_58_SOURCE: u32 = 0x0102_49d8;
const DECAL_SIZE_FACTOR: u32 = 0x0102_e430;
/// Offsets inside the decal data record the decal function fills (the
/// constructor writes the rest).
const DECAL_FIRST_VECTOR: u32 = 0x00;
const DECAL_SECOND_VECTOR: u32 = 0x0c;
const DECAL_NODE: u32 = 0x28;
const DECAL_BASE_FORM: u32 = 0x30;
const DECAL_FLOAT_38: u32 = 0x38;
const DECAL_FLOAT_3C: u32 = 0x3c;
const DECAL_FLOAT_40: u32 = 0x40;
const DECAL_FLOAT_58: u32 = 0x58;
const DECAL_FLOAT_4C: u32 = 0x4c;
const DECAL_FLOAT_54: u32 = 0x54;
const DECAL_COLOUR: u32 = 0x60;
const DECAL_BYTE_70: u32 = 0x70;
const DECAL_BYTE_72: u32 = 0x72;
const DECAL_BYTE_73: u32 = 0x73;
const DECAL_FLAG_A: u32 = 0x74;
const DECAL_FLAG_B: u32 = 0x75;
const DECAL_FLAG_D: u32 = 0x76;
/// The reference's decal list entries: the position (+4) and rotation
/// (+0x10) of a decal record, whose first dword is the decal reference.
const DECAL_RECORD_POSITION: u32 = 0x04;
const DECAL_RECORD_ROTATION: u32 = 0x10;

/// Copies the three dwords at `from` to `to`.
fn copy_vector(e: &mut Engine, from: u32, to: u32) {
    for i in 0..3 {
        let word = e.mem.u32(from + 4 * i);
        e.mem.set_u32(to + 4 * i, word);
    }
}

// Typed from 005691f0
/// `TESObjectREFR::GetExtraLock` (Xbox PDB): the reference's lock extra data
/// (kind `0x2a`, `00527080`); without one, that of the door its teleport
/// data links to (recursively).
pub fn tes_object_refr_get_extra_lock(e: &mut Engine, this: Ptr<TESObjectREFR>) -> u32 {
    let mut lock = typed_call!(
        crate::dispatch::FAMILY,
        0x0052_7080,
        crate::dispatch::loaded_refs::extra_data_lookup(
            e,
            crate::word_as(this.addr()),
            crate::word_as(EXTRA_KIND_LOCK)
        )
    )
    .into_ret()
    .u32();
    if lock == 0 {
        let link = e.inline_helper().call(0x0056_8e50, &args![this]).u32();
        if link != 0 && typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, link)) != 0 {
            let door = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, link));
            lock = typed_call!(
                crate::cell_refs::FAMILY,
                0x0056_91f0,
                crate::cell_refs::object_refr_p2::tes_object_refr_get_extra_lock(
                    e,
                    crate::word_as(Ptr::<()>::new(door))
                )
            )
            .into_ret()
            .u32();
        }
    }
    lock
}

// Typed from 005692d0
/// Not named in the Xbox PDB: when the base form is of type `0x25`, its
/// virtual `+0x188` called with the list's byte (`00418b40`); else 0.
pub fn fn_005692d0(e: &mut Engine, this: Ptr<TESObjectREFR>) -> u32 {
    let me = this.addr();
    let mut result = 0;
    if base_type(e, me) == Some(BASE_FORM_TYPE_WITH_BYTE) {
        let base = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, me));
        if base != 0 {
            let list = extra_list(e, me);
            let value = typed_call!(
                crate::extra_data::FAMILY,
                0x0041_8b40,
                crate::extra_data::access::seed(e, crate::word_as(list))
            )
            .into_ret()
            .u8();
            result = e.vcall(base, 0x188, &args![value]).u32();
        }
    }
    result
}

// Typed from 00569350
/// Not named in the Xbox PDB: the setter of the above. With a list, and a
/// base form that has none or is of type `0x25`, the base form's virtual
/// `+0x184` is called with `value` and its byte result is stored in the
/// list (`0041ac30`).
pub fn fn_00569350(e: &mut Engine, this: Ptr<TESObjectREFR>, value: u32) {
    let me = this.addr();
    if extra_list(e, me) == 0 {
        return;
    }
    if let Some(kind) = base_type(e, me) {
        if kind != BASE_FORM_TYPE_WITH_BYTE {
            return;
        }
    }
    let base = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, me));
    if base != 0 {
        let stored = e.vcall(base, 0x184, &args![value]).u8();
        let list = extra_list(e, me);
        typed_call!(
            crate::extra_data::FAMILY,
            0x0041_ac30,
            crate::extra_data::setters::set_seed(e, crate::word_as(list), crate::word_as(stored))
        );
    }
}

// Typed from 00569410
/// `FindEmittanceProperty` (Xbox PDB), cdecl: whether the 3D object has the
/// emittance property (the property of the type `00438220` gives, of kind
/// `0x1d`), or any node below it does (recursively through the children of
/// the node cast, virtual `+0xc`).
pub fn find_emittance_property(e: &mut Engine, node: Ptr) -> bool {
    let node = node.addr();
    if node == 0 {
        return false;
    }
    let property_type = typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_8220,
        crate::cell_refs::fields::extradataobjects_return_constant(e)
    )
    .into_ret()
    .u32();
    let property = typed_call!(
        crate::cell_refs::FAMILY,
        0x00a5_9d30,
        crate::cell_refs::scenegraph::get_property(
            e,
            crate::word_as(node),
            crate::word_as(property_type)
        )
    )
    .into_ret()
    .u32();
    if property != 0
        && typed_call!(
            crate::render::FAMILY,
            0x004a_2020,
            crate::render::passes::has_flag(
                e,
                crate::word_as(property),
                crate::word_as(EMITTANCE_PROPERTY_KIND)
            )
        )
        .into_ret()
        .bool()
    {
        return true;
    }
    let as_node = e.vcall(node, SLOT_AS_NODE, &args![]).u32();
    if as_node != 0 {
        let count = typed_call!(
            crate::dispatch::FAMILY,
            0x0043_b480,
            crate::dispatch::scene::child_count(e, crate::word_as(as_node))
        )
        .into_ret()
        .u32();
        for index in 0..count {
            let child = typed_call!(
                crate::dispatch::FAMILY,
                0x0043_b4a0,
                crate::dispatch::scene::child(e, crate::word_as(as_node), crate::word_as(index))
            )
            .addr();
            if typed_call!(
                crate::cell_refs::FAMILY,
                0x0056_9410,
                crate::cell_refs::object_refr_p2::find_emittance_property(
                    e,
                    crate::word_as(Ptr::<()>::new(child))
                )
            )
            .into_ret()
            .bool()
            {
                return true;
            }
        }
    }
    false
}

// Typed from 005694c0
/// `TESObjectREFR::CheckUsesExternalEmittance` (Xbox PDB): false without a
/// base form; true for a base form of type `0x1e` whose list has emittance
/// data (`00569580`); otherwise whether the loaded 3D (virtual `+0x1d0`)
/// supports emittance (`FindEmittanceProperty`). When it does not but the
/// reference has explicit emittance data, the mismatch is logged with the
/// name (virtual `+0x130`) and form ID.
pub fn tes_object_refr_check_uses_external_emittance(
    e: &mut Engine,
    this: Ptr<TESObjectREFR>,
) -> bool {
    let me = this.addr();
    let Some(kind) = base_type(e, me) else {
        return false;
    };
    if kind == EMITTANCE_FORM_TYPE
        && typed_call!(
            crate::game_update::FAMILY,
            0x0056_9580,
            crate::game_update::cell_frame::reference_emittance_source(e, crate::word_as(this))
        )
        .into_ret()
        .u32()
            != 0
    {
        return true;
    }
    let mut found = false;
    if e.vcall(me, SLOT_GET_3D, &args![]).u32() != 0 {
        let node = e.vcall(me, SLOT_GET_3D, &args![]).u32();
        found = typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_9410,
            crate::cell_refs::object_refr_p2::find_emittance_property(
                e,
                crate::word_as(Ptr::<()>::new(node))
            )
        )
        .into_ret()
        .bool();
        if !found
            && typed_call!(
                crate::game_update::FAMILY,
                0x0056_9580,
                crate::game_update::cell_frame::reference_emittance_source(e, crate::word_as(this))
            )
            .into_ret()
            .u32()
                != 0
        {
            let id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, me));
            let name = e.vcall(me, SLOT_NAME, &args![]).u32();
            e.call(LOG_MESSAGE, &args![EMITTANCE_MESSAGE, name, id]);
        }
    }
    found
}

// Typed from 005695a0
/// Not named in the Xbox PDB: whether the loaded 3D passes `004b2960`, is
/// not null, and the virtual `+0x98` of `other`'s controller (`0043b230`)
/// answers 2 for the 3D's world bound (`0043d450`).
pub fn fn_005695a0(e: &mut Engine, this: Ptr<TESObjectREFR>, other: Ptr) -> bool {
    let node = e.vcall(this.addr(), SLOT_GET_3D, &args![]).u32();
    if typed_call!(
        crate::forms::FAMILY,
        0x004b_2960,
        crate::forms::inventory_updates::globalfunc_test_bound_radius(e, crate::word_as(node))
    )
    .into_ret()
    .u32()
        == 0
        || node == 0
    {
        return false;
    }
    let controller = typed_call!(
        crate::dispatch::FAMILY,
        0x0043_b230,
        crate::dispatch::scene::first_controller(e, crate::word_as(other.addr()))
    )
    .addr();
    let bound = typed_call!(leaf::FAMILY, 0x0043_d450, leaf::world_bound(e, node));
    e.vcall(controller, SLOT_BOUND_TEST, &args![bound]).u32() == BOUND_TEST_INSIDE
}

// Typed from 00569670
/// Not named in the Xbox PDB, cdecl: walks the object `object`: when it is
/// of the kind `011c7d34` the byte at `found` is the result; when it casts
/// to the points kind (record `011f4acc`), `*found = 1` and each of its
/// points, transformed (`00461130`, `00524c40`), is handed to the visitor's
/// virtual `+0x8c` (a point it refuses ends the walk with 0 when `stop` is
/// set); when it casts to the group kind (`011f4428`) every child is walked
/// the same way and a 0 from one ends it. The result is `*found`. The
/// counter of accepted points the exe keeps is never read and not kept.
pub fn fn_00569670(e: &mut Engine, object: Ptr, visitor: Ptr, found: Ptr, stop: u8) -> u8 {
    let (object, visitor, found) = (object.addr(), visitor.addr(), found.addr());
    if typed_call!(
        crate::multibound::FAMILY,
        0x0045_bad0,
        crate::multibound::getters::is_exactly(
            e,
            crate::word_as(KIND_RECORD_TEST),
            crate::word_as(object)
        )
    )
    .into_ret()
    .bool()
    {
        return e.mem.u8(found);
    }
    let points = typed_call!(
        crate::dispatch::FAMILY,
        0x0065_3270,
        crate::dispatch::scene::cast_if(
            e,
            crate::word_as(CAST_RECORD_POINTS),
            crate::word_as(object)
        )
    )
    .into_ret()
    .u32();
    if points != 0 {
        e.mem.set_u8(found, 1);
        let range = typed_call!(
            crate::cell_refs::FAMILY,
            0x0054_95f0,
            crate::cell_refs::methods::tesobjectcell_address_of_offset_2(e, crate::word_as(points))
        )
        .addr();
        let early = e.with_stack(0x30, |e, block| -> Option<u8> {
            let cursor = block.addr();
            let point = cursor + 0x10;
            let transformed = cursor + 0x20;
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0053_4550,
                crate::cell_refs::tesland::fn_00534550(e, crate::word_as(cursor))
            );
            if !typed_call!(
                crate::nimain::FAMILY,
                0x00a6_7360,
                crate::nimain::geometry_data::lock_vertex_buffers(
                    e,
                    crate::word_as(range),
                    crate::word_as(1u32)
                )
            )
            .into_ret()
            .bool()
            {
                return Some(0);
            }
            typed_call!(
                crate::nimain::FAMILY,
                0x00a6_7410,
                crate::nimain::geometry_data::get_locked_vertices(
                    e,
                    crate::word_as(range),
                    crate::word_as(cursor)
                )
            );
            let mut index = 0i32;
            while index
                < i32::from(
                    typed_call!(
                        crate::forms::FAMILY,
                        0x0045_6650,
                        crate::forms::unplaced_members::member_fatigue(e, crate::word_as(points))
                    )
                    .into_ret()
                    .u16(),
                )
            {
                copy_vector(e, ZERO_VECTOR, point);
                typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0053_4570,
                    crate::cell_refs::tesland::fn_00534570(
                        e,
                        crate::word_as(cursor),
                        crate::word_as(index),
                        crate::word_as(point)
                    )
                );
                let transform = typed_call!(
                    crate::forms::FAMILY,
                    0x0046_1130,
                    crate::forms::unplaced_members::member_68(e, crate::word_as(points))
                )
                .into_ret()
                .u32();
                let result = typed_call!(
                    crate::forms::FAMILY,
                    0x0052_4c40,
                    crate::forms::file_records::tesobjectweap_query_matrix_multiply_vector(
                        e,
                        crate::word_as(transform),
                        crate::word_as(transformed),
                        crate::word_as(point)
                    )
                )
                .addr();
                copy_vector(e, result, point);
                if !e.vcall(visitor, SLOT_VISIT_POINT, &args![point]).bool() && stop != 0 {
                    typed_call!(
                        crate::nimain::FAMILY,
                        0x00a6_73d0,
                        crate::nimain::geometry_data::unlock_vertex_buffers(
                            e,
                            crate::word_as(range)
                        )
                    );
                    return Some(0);
                }
                index += 1;
            }
            typed_call!(
                crate::nimain::FAMILY,
                0x00a6_73d0,
                crate::nimain::geometry_data::unlock_vertex_buffers(e, crate::word_as(range))
            );
            if stop == 0 {
                return Some(0);
            }
            None
        });
        if let Some(result) = early {
            return result;
        }
    }
    let group = typed_call!(
        crate::dispatch::FAMILY,
        0x0065_3270,
        crate::dispatch::scene::cast_if(
            e,
            crate::word_as(CAST_RECORD_GROUP),
            crate::word_as(object)
        )
    )
    .into_ret()
    .u32();
    if group != 0 {
        let mut index = 0u32;
        while index
            < typed_call!(
                crate::dispatch::FAMILY,
                0x0045_3470,
                crate::dispatch::scene::esize_of_children(e, crate::word_as(group))
            )
            .into_ret()
            .u32()
        {
            let child = typed_call!(
                crate::dispatch::FAMILY,
                0x0043_b4a0,
                crate::dispatch::scene::child(e, crate::word_as(group), crate::word_as(index))
            )
            .addr();
            if typed_call!(
                crate::cell_refs::FAMILY,
                0x0056_9670,
                crate::cell_refs::object_refr_p2::fn_00569670(
                    e,
                    crate::word_as(Ptr::<()>::new(child)),
                    crate::word_as(Ptr::<()>::new(visitor)),
                    crate::word_as(Ptr::<()>::new(found)),
                    crate::word_as(stop)
                )
            )
            .into_ret()
            .u8()
                == 0
            {
                return 0;
            }
            index += 1;
        }
    }
    e.mem.u8(found)
}

// Typed from 00569cb0
/// `TESObjectREFR::RedrawRefLinks` (Xbox PDB): a reference already in the
/// visited set (`visited`, or a set of its own when null) is skipped;
/// otherwise it is added (`005594e0`, with the byte the failed lookup left
/// in the exe's stack slot; zero here), its link line is removed
/// (`DrawRefLink`) and the walk goes on through the reference its list
/// links to (`00569b80`) and the linked children (`0041e500`, nodes until an
/// empty one). The set is emptied and destroyed at the end. The unwinding
/// frame is not translated.
pub fn tes_object_refr_redraw_ref_links(
    e: &mut Engine,
    this: Ptr<TESObjectREFR>,
    flag: u8,
    visited: Ptr,
) {
    let me = this.addr();
    e.with_stack(VISITED_SIZE + 4, |e, block| {
        let own = block.addr();
        let byte = own + VISITED_SIZE;
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0057_c440,
            crate::cell_refs::lifecycle::tesobjectrefr_construct_4(
                e,
                crate::word_as(own),
                crate::word_as(VISITED_BUCKETS)
            )
        );
        let visited = if visited.addr() == 0 {
            own
        } else {
            visited.addr()
        };
        if typed_call!(
            crate::cell_refs::FAMILY,
            0x0057_c850,
            crate::cell_refs::reference_updates::tesobjectrefr_get_slot_2(
                e,
                crate::word_as(visited),
                crate::word_as(me),
                crate::word_as(byte)
            )
        )
        .into_ret()
        .bool()
        {
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0057_c780,
                crate::cell_refs::lifecycle::tesobjectrefr_destruct(e, crate::word_as(own))
            );
            return;
        }
        let stored = e.mem.u8(byte);
        typed_call!(
            crate::forms::FAMILY,
            0x0055_94e0,
            crate::forms::unplaced_a_005::creature_notes_misc::map_set_at_u8(
                e,
                crate::word_as(visited),
                crate::word_as(me),
                crate::word_as(stored)
            )
        );
        let target = e
            .inline_helper()
            .call(0x0056_9b80, &engine_core::args![this])
            .u32();
        if target != 0 {
            e.inline_helper().call(0x0056_9be0, &args![this, flag]);
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0056_9cb0,
                crate::cell_refs::object_refr_p2::tes_object_refr_redraw_ref_links(
                    e,
                    crate::word_as(Ptr::<()>::new(target)),
                    crate::word_as(flag),
                    crate::word_as(Ptr::<()>::new(visited))
                )
            );
        }
        let list = extra_list(e, me);
        let mut node = typed_call!(
            crate::extra_data::FAMILY,
            0x0041_e500,
            crate::extra_data::links::linked_ref_children(e, crate::word_as(list))
        )
        .into_ret()
        .u32();
        while node != 0 && !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node)) {
            let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
            let child = e.mem.u32(slot);
            e.inline_helper()
                .call(0x0056_9be0, &args![Ptr::<()>::new(child), flag]);
            let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
            let child = e.mem.u32(slot);
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0056_9cb0,
                crate::cell_refs::object_refr_p2::tes_object_refr_redraw_ref_links(
                    e,
                    crate::word_as(Ptr::<()>::new(child)),
                    crate::word_as(flag),
                    crate::word_as(Ptr::<()>::new(visited))
                )
            );
            node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
        }
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0043_8af0,
            crate::forms::shared_queries::clear_buckets(e, crate::word_as(own))
        );
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0057_c780,
            crate::cell_refs::lifecycle::tesobjectrefr_destruct(e, crate::word_as(own))
        );
    });
}

// Typed from 00569df0
/// `TESObjectREFR::DrawActivateRefLink` (Xbox PDB): on the node cast of the
/// loaded 3D, looks up the `"ActivateLine"` child; an existing one has its
/// effects removed (`004def90`) and, when `draw` is 0, is removed from the
/// node. With `draw` set, for every reference in the activate parent list
/// (`0041e780`) a line from this reference to it is made: the offset of the
/// positions (`00439ef0`) is taken into this reference's frame (inverse of
/// its orientation, then divided by its scale), and `004b3890` makes the
/// line geometry (black start colour, white end colour); a missing child
/// node is created (0xac bytes, `00a5ecb0`, named `"ActivateLine"`) and
/// attached once, and each line is attached to it. When anything was drawn
/// the node's properties are updated (`00a5a040`) and given a velocity
/// record of 0.0. The unwinding frames are not translated.
pub fn tes_object_refr_draw_activate_ref_link(e: &mut Engine, this: Ptr<TESObjectREFR>, draw: u8) {
    let me = this.addr();
    let node = e.vcall(me, SLOT_GET_3D, &args![]).u32();
    if node == 0 {
        return;
    }
    let as_node = e.vcall(node, SLOT_AS_NODE, &args![]).u32();
    if as_node == 0 {
        return;
    }
    let mut drawn = false;
    let line = e.with_stack(4, |e, fixed| {
        let name = typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_8170,
            crate::cell_refs::methods::fixed_string_construct(
                e,
                crate::word_as(fixed),
                crate::word_as(ACTIVATE_LINE_NAME)
            )
        )
        .addr();
        let line = e.vcall(as_node, SLOT_FIND_CHILD, &args![name]).u32();
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_81b0,
            crate::cell_refs::operations::fixed_string_destruct(e, crate::word_as(fixed))
        );
        line
    });
    let mut line_node = if line == 0 {
        0
    } else {
        e.vcall(line, SLOT_AS_NODE, &args![]).u32()
    };
    if line_node != 0 {
        typed_call!(
            crate::scene::FAMILY,
            0x004d_ef90,
            crate::scene::unplaced_a_004::node_clear_temp_effects(e, crate::word_as(line_node))
        );
        if draw == 0 {
            e.vcall(as_node, SLOT_REMOVE_CHILD, &args![line_node]);
            line_node = 0;
        }
    }
    if draw != 0 {
        let list = extra_list(e, me);
        let mut entry = typed_call!(
            crate::extra_data::FAMILY,
            0x0041_e780,
            crate::extra_data::links::activate_parents(e, crate::word_as(list))
        )
        .into_ret()
        .u32();
        while entry != 0 && !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, entry))
        {
            let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, entry));
            let record = e.mem.u32(slot);
            let target = e.mem.u32(record);
            entry = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, entry));
            // The locals of the exe's frame, in one block: the offset vector,
            // the orientation and its inverse, two vector results, the two
            // colours, the zero vector and the velocity record.
            let made = e.with_stack(0xe0, |e, block| {
                let block = block.addr();
                let offset = block;
                let orientation = block + 0x10;
                let inverse = block + 0x40;
                let result_a = block + 0x70;
                let result_b = block + 0x80;
                let colour_a = block + 0x90;
                let colour_b = block + 0xa0;
                let zero = block + 0xb0;
                copy_vector(e, ZERO_VECTOR, zero);
                let own_position = e.vcall(me, SLOT_POSITION, &args![]).u32();
                let target_position = e.vcall(target, SLOT_POSITION, &args![]).u32();
                typed_call!(
                    crate::pathing::FAMILY,
                    0x0043_9ef0,
                    crate::pathing::point::subtract(
                        e,
                        crate::word_as(target_position),
                        crate::word_as(offset),
                        crate::word_as(own_position)
                    )
                );
                typed_call!(
                    crate::refr_3d::FAMILY,
                    0x0056_fa00,
                    crate::refr_3d::collision::tes_object_refr_get_orientation(
                        e,
                        crate::word_as(me),
                        crate::word_as(orientation)
                    )
                );
                typed_call!(
                    crate::scene::FAMILY,
                    0x004b_45b0,
                    crate::scene::maths::inverse(
                        e,
                        crate::word_as(orientation),
                        crate::word_as(inverse)
                    )
                );
                let rotated = typed_call!(
                    crate::dispatch::FAMILY,
                    0x004b_4500,
                    crate::dispatch::math::rotate(
                        e,
                        crate::word_as(inverse),
                        crate::word_as(result_a),
                        crate::word_as(offset)
                    )
                )
                .addr();
                copy_vector(e, rotated, offset);
                let scale = typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0056_7400,
                    crate::cell_refs::refr_ownership::scale(e, crate::word_as(this))
                )
                .into_ret()
                .f32();
                let factor = (1.0f64 / f64::from(scale)) as f32;
                let scaled = typed_call!(
                    crate::dispatch::FAMILY,
                    0x0045_bb20,
                    crate::dispatch::math::times(
                        e,
                        crate::word_as(offset),
                        crate::word_as(result_b),
                        crate::word_as(factor)
                    )
                )
                .addr();
                copy_vector(e, scaled, offset);
                let start = typed_call!(
                    crate::extra_data::FAMILY,
                    0x0041_4430,
                    crate::extra_data::records::color_new(
                        e,
                        crate::word_as(colour_a),
                        crate::word_as(0.0f32),
                        crate::word_as(0.0f32),
                        crate::word_as(0.0f32),
                        crate::word_as(1.0f32)
                    )
                )
                .into_ret()
                .u32();
                let end = typed_call!(
                    crate::extra_data::FAMILY,
                    0x0041_4430,
                    crate::extra_data::records::color_new(
                        e,
                        crate::word_as(colour_b),
                        crate::word_as(1.0f32),
                        crate::word_as(1.0f32),
                        crate::word_as(1.0f32),
                        crate::word_as(1.0f32)
                    )
                )
                .into_ret()
                .u32();
                typed_call!(
                    crate::forms::FAMILY,
                    0x004b_3890,
                    crate::forms::impact_records::build_segment(
                        e,
                        crate::word_as(zero),
                        crate::word_as(end),
                        crate::word_as(offset),
                        crate::word_as(start),
                        crate::word_as(1u32)
                    )
                )
                .into_ret()
                .u32()
            });
            if line_node == 0 {
                let block = typed_call!(
                    crate::crt::FAMILY,
                    0x00aa_13e0,
                    crate::crt::ni_file::allocate(e, crate::word_as(LINE_NODE_SIZE))
                )
                .into_ret()
                .u32();
                line_node = if block == 0 {
                    0
                } else {
                    typed_call!(
                        crate::scene::FAMILY,
                        0x00a5_ecb0,
                        crate::scene::node::node_new(
                            e,
                            crate::word_as(block),
                            crate::word_as(0u32)
                        )
                    )
                    .addr()
                };
                e.with_stack(4, |e, fixed| {
                    let name = typed_call!(
                        crate::cell_refs::FAMILY,
                        0x0043_8170,
                        crate::cell_refs::methods::fixed_string_construct(
                            e,
                            crate::word_as(fixed),
                            crate::word_as(ACTIVATE_LINE_NAME)
                        )
                    )
                    .addr();
                    typed_call!(
                        crate::nimain::FAMILY,
                        0x00a5_b950,
                        crate::nimain::object_net::set_name(
                            e,
                            crate::word_as(line_node),
                            crate::word_as(name)
                        )
                    );
                    typed_call!(
                        crate::cell_refs::FAMILY,
                        0x0043_81b0,
                        crate::cell_refs::operations::fixed_string_destruct(
                            e,
                            crate::word_as(fixed)
                        )
                    );
                });
                e.vcall(as_node, SLOT_ATTACH_CHILD, &args![line_node, 1u32]);
            }
            e.vcall(line_node, SLOT_ATTACH_CHILD, &args![made, 1u32]);
            drawn = true;
        }
    }
    if drawn {
        typed_call!(
            crate::scene::FAMILY,
            0x00a5_a040,
            crate::scene::properties::update_properties(e, crate::word_as(as_node))
        );
        set_velocity(e, as_node, 0.0, 0, 0);
    }
}

// Typed from 0056a290
/// Not named in the Xbox PDB: for every activate child record (`0041eda0`)
/// the child's timer for this reference (`0041e9e0`) is stored at +4 of the
/// record; a timer of 0.0 or less (a child that is due) activates the child
/// (`TESObjectREFR::Activate(child, activator, 0, 0, 1)`; the activator is
/// `activator` when this reference's base form is one of the two forms in
/// `011ca27c`/`011ca280`, else this reference); a greater (or NaN) timer
/// leaves the child waiting, and then the parent cell is told to keep this
/// reference activating (`005455c0`).
pub fn fn_0056a290(e: &mut Engine, this: Ptr<TESObjectREFR>, activator: Ptr<TESObjectREFR>) {
    let me = this.addr();
    let mut waiting = false;
    let list = extra_list(e, me);
    let mut node = typed_call!(
        crate::extra_data::FAMILY,
        0x0041_eda0,
        crate::extra_data::links::activate_children(e, crate::word_as(list))
    )
    .into_ret()
    .u32();
    while node != 0 && !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node)) {
        let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        let record = e.mem.u32(slot);
        let child = e.mem.u32(record);
        let child_list = extra_list(e, child);
        let timer = typed_call!(
            crate::extra_data::FAMILY,
            0x0041_e9e0,
            crate::extra_data::links::activate_delay(
                e,
                crate::word_as(child_list),
                crate::word_as(me)
            )
        )
        .into_ret()
        .f32();
        e.mem.set_f32(record + 4, timer);
        let timer = f64::from(e.mem.f32(record + 4));
        let zero: f64 = e.global(ZERO_DOUBLE);
        if timer <= zero {
            // JIP's ash pile test replaces the two compares (`0x56A30A`, step 3.9 G06).
            let by_activator = match jip_ash_pile_test(e, 0x0056_a30a, me) {
                Some(ash_pile) => ash_pile,
                None => {
                    let first = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, me));
                    first == e.global::<u32>(GLOBAL_ACTIVATOR_FORM_A) || {
                        let second =
                            typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, me));
                        second == e.global::<u32>(GLOBAL_ACTIVATOR_FORM_B)
                    }
                }
            };
            let who = if by_activator { activator.addr() } else { me };
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0057_3170,
                crate::cell_refs::object_refr_p4::tes_object_refr_activate(
                    e,
                    crate::word_as(child),
                    crate::word_as(who),
                    crate::word_as(0u32),
                    crate::word_as(0u32),
                    crate::word_as(1u32)
                )
            );
        } else {
            waiting = true;
        }
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
    }
    if waiting {
        let cell = typed_call!(
            crate::ai_queries::FAMILY,
            0x008d_6f30,
            crate::ai_queries::queries::word_at_40(e, crate::word_as(me))
        )
        .into_ret()
        .u32();
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0054_55c0,
            crate::cell_refs::cell_state::tes_object_cell_add_activating_ref(
                e,
                crate::word_as(cell),
                crate::word_as(me)
            )
        );
    }
}

// Typed from 0056a4a0
/// Not named in the Xbox PDB: refreshes the decals (`0056a8d0`), then for
/// every decal reference record of the list (`0041f050`) fills a decal data
/// record (`004a37b0`, 0x80 bytes) and hands it to the parent cell's decal
/// manager (`004a3fe0(cell, data, 4, 0)`). The record takes the position
/// and rotation from the decal record (+4, +0x10), the 3D of this reference
/// and the decal reference's base form. With a holder (`0056a860`) the size
/// comes from random floats, the colour from the bytes of the holder's base
/// form, and the flags and karma from the holder; without one the size is
/// the quotient of the base form's virtuals `+0x98` and `+0x94` (an
/// unsigned division, as the exe does), times 128.0 and the decal
/// reference's scale. The unwinding frames are not translated. The exe
/// pops one stack word it never reads (`RET 4`; its one caller, Load3D at
/// 0056bf95, pushes 0).
pub fn fn_0056a4a0(e: &mut Engine, this: Ptr<TESObjectREFR>, _unused: u32) {
    let me = this.addr();
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0056_a8d0,
        crate::cell_refs::refr_members::drop_decal_nodes(e, crate::word_as(me))
    );
    let list = extra_list(e, me);
    let mut node = typed_call!(
        crate::extra_data::FAMILY,
        0x0041_f050,
        crate::extra_data::links::decal_refs(e, crate::word_as(list))
    )
    .into_ret()
    .u32();
    while node != 0 && !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node)) {
        let slot = typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, node));
        let decal = e.mem.u32(slot);
        node = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, node));
        e.with_stack(DECAL_DATA_SIZE + 0x20, |e, block| {
            let data = block.addr();
            let pointer = data + DECAL_DATA_SIZE;
            typed_call!(
                crate::cell_refs::FAMILY,
                0x004a_37b0,
                crate::cell_refs::bgsdecalmanager::fn_004a37b0(e, crate::word_as(data))
            );
            copy_vector(e, decal + DECAL_RECORD_POSITION, data + DECAL_FIRST_VECTOR);
            copy_vector(e, decal + DECAL_RECORD_ROTATION, data + DECAL_SECOND_VECTOR);
            let node_3d = e.vcall(me, SLOT_GET_3D, &args![]).u32();
            e.mem.set_u32(data + DECAL_NODE, node_3d);
            let decal_reference = e.mem.u32(decal);
            let base = typed_call!(
                leaf::FAMILY,
                0x007a_f430,
                leaf::word_at_20(e, decal_reference)
            );
            e.mem.set_u32(data + DECAL_BASE_FORM, base);
            typed_call!(
                crate::animation::FAMILY,
                0x0063_3c90,
                crate::animation::queued::pointer_init(
                    e,
                    crate::word_as(pointer),
                    crate::word_as(0u32)
                )
            );
            e.vcall(base + 0x30, 0x90, &args![0u32, pointer]);
            let model = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, pointer));
            if typed_call!(
                crate::cell_refs::FAMILY,
                0x0056_a860,
                crate::cell_refs::refr_members::has_word_80(e, crate::word_as(base))
            )
            .into_ret()
            .bool()
            {
                let holder = typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0056_a880,
                    crate::cell_refs::refr_members::word_80_or_default(e, crate::word_as(base))
                )
                .into_ret()
                .u32();
                let a = typed_call!(
                    crate::pathing::FAMILY,
                    0x006b_9130,
                    crate::pathing::search::second_float(e, crate::word_as(holder))
                )
                .into_ret()
                .f32();
                let b = typed_call!(
                    crate::pathing::FAMILY,
                    0x006a_7f50,
                    crate::pathing::search::first_float(e, crate::word_as(holder))
                )
                .into_ret()
                .f32();
                let width = typed_call!(
                    crate::forms::FAMILY,
                    0x0047_6b70,
                    crate::forms::operations::random_float(e, crate::word_as(b), crate::word_as(a))
                )
                .into_ret()
                .f32();
                e.mem.set_f32(data + DECAL_FLOAT_38, width);
                let c = typed_call!(
                    crate::scripts::FAMILY,
                    0x0084_d030,
                    crate::scripts::run::float_at_c(e, crate::word_as(holder))
                )
                .into_ret()
                .f32();
                let d = typed_call!(
                    crate::facegen::FAMILY,
                    0x0048_8d50,
                    crate::facegen::keyframe::get_time(e, crate::word_as(holder))
                )
                .into_ret()
                .f32();
                let height = typed_call!(
                    crate::forms::FAMILY,
                    0x0047_6b70,
                    crate::forms::operations::random_float(e, crate::word_as(d), crate::word_as(c))
                )
                .into_ret()
                .f32();
                e.mem.set_f32(data + DECAL_FLOAT_3C, height);
                let divisor: f64 = e.global(BYTE_DIVISOR);
                let form = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, holder));
                let high = (x87_step(f64::from((form >> 16) & 0xff)) / divisor).single();
                let form = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, holder));
                let middle =
                    (x87_step(f64::from(((form & 0xffff) >> 8) & 0xff)) / divisor).single();
                let form = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, holder));
                let low = (x87_step(f64::from(form & 0xff)) / divisor).single();
                let colour = typed_call!(
                    leaf::FAMILY,
                    0x0041_6870,
                    leaf::point3_new(e, pointer + 0x10, low, middle, high)
                );
                copy_vector(e, colour, data + DECAL_COLOUR);
                let depth = engine_core::typed_call!(
                    crate::havok::FAMILY,
                    0x0062_1b00,
                    crate::havok::decal_caster::float_at_10(e, crate::word_as(holder))
                );
                e.mem.set_f32(data + DECAL_FLOAT_40, depth);
                let karma = typed_call!(
                    crate::forms::FAMILY,
                    0x0047_c860,
                    crate::forms::actor_base_data::karma(e, crate::word_as(holder))
                )
                .into_ret()
                .f32();
                e.mem.set_f32(data + DECAL_FLOAT_54, karma);
                let flag_a = typed_call!(
                    crate::cell_refs::FAMILY,
                    0x004a_41a0,
                    crate::cell_refs::fields::test_bit_2_at_1d(e, crate::word_as(holder))
                )
                .into_ret()
                .u8();
                e.mem.set_u8(data + DECAL_FLAG_A, flag_a);
                let flag_b = typed_call!(
                    crate::cell_refs::FAMILY,
                    0x004a_4160,
                    crate::cell_refs::fields::test_bit_1_at_1d(e, crate::word_as(holder))
                )
                .into_ret()
                .u8();
                e.mem.set_u8(data + DECAL_FLAG_B, flag_b);
                if typed_call!(
                    crate::cell_refs::FAMILY,
                    0x004a_4120,
                    crate::cell_refs::fields::test_bit_0_at_1d(e, crate::word_as(holder))
                )
                .into_ret()
                .bool()
                {
                    e.mem.set_u8(data + DECAL_BYTE_73, 1);
                    let distance = typed_call!(
                        crate::ai::FAMILY,
                        0x004a_7bd0,
                        crate::ai::records::virtual_actor_path_handler_get_distance_traveled(
                            e,
                            crate::word_as(holder)
                        )
                    )
                    .into_ret()
                    .f32();
                    e.mem.set_f32(data + DECAL_FLOAT_4C, distance);
                    let flag_d = typed_call!(
                        crate::cell_refs::FAMILY,
                        0x004a_4200,
                        crate::cell_refs::methods::get_offset_3(e, crate::word_as(holder))
                    )
                    .into_ret()
                    .u8();
                    e.mem.set_u8(data + DECAL_FLAG_D, flag_d);
                }
            } else {
                let width = e.vcall(model, 0x98, &args![]).u32();
                let height = e.vcall(model, 0x94, &args![]).u32();
                // A zero divisor faults in the exe; here it panics.
                let cells = (width / height) as f32;
                let scale = typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0056_7400,
                    crate::cell_refs::refr_ownership::scale(e, crate::word_as(decal_reference))
                )
                .into_ret()
                .f32();
                let factor: f64 = e.global(DECAL_SIZE_FACTOR);
                let size = ((x87_step(f64::from(cells)) * factor) * f64::from(scale)).single();
                e.mem.set_f32(data + DECAL_FLOAT_38, size);
                e.mem.set_f32(data + DECAL_FLOAT_3C, size);
                let depth: f32 = e.global(DECAL_FLOAT_40_DEFAULT);
                e.mem.set_f32(data + DECAL_FLOAT_40, depth);
            }
            let lifetime: f32 = e.global(DECAL_FLOAT_58_SOURCE);
            e.mem.set_f32(data + DECAL_FLOAT_58, lifetime);
            e.mem.set_u8(data + DECAL_BYTE_70, 0xff);
            e.mem.set_u8(data + DECAL_BYTE_72, 0);
            let cell = typed_call!(
                crate::ai_queries::FAMILY,
                0x008d_6f30,
                crate::ai_queries::queries::word_at_40(e, crate::word_as(me))
            )
            .into_ret()
            .u32();
            typed_call!(
                crate::cell_refs::FAMILY,
                0x004a_3fe0,
                crate::cell_refs::methods::bgs_decal_emitter_update_decal_manager_instance(
                    e,
                    crate::word_as(cell),
                    crate::word_as(data),
                    crate::word_as(4u32),
                    crate::word_as(0u32)
                )
            );
            typed_call!(
                crate::dispatch::FAMILY,
                0x0045_cec0,
                crate::dispatch::refs::release_held(e, crate::word_as(pointer))
            );
        });
    }
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(
            0x0056_7f80,
            tes_object_refr_get_marker_used(Ptr<TESObjectREFR>, u32, u8) -> u8
        ),
        entry!(
            0x0056_8020,
            tes_object_refr_set_marker_used(Ptr<TESObjectREFR>, u32, u8)
        ),
        entry!(
            0x0056_8260,
            tes_object_refr_has_free_marker(Ptr<TESObjectREFR>, u8) -> bool
        ),
        entry!(
            0x0056_82c0,
            tes_object_refr_get_first_free_marker_index(Ptr<TESObjectREFR>, u8) -> i32
        ),
        entry!(0x0056_8480, fn_00568480(Ptr<TESObjectREFR>)),
        entry!(
            0x0056_8500,
            tes_object_refr_get_marker_at_index(Ptr<TESObjectREFR>, u32, Ptr) -> bool
        ),
        entry!(
            0x0056_86b0,
            tes_object_refr_get_closest_free_marker(
                Ptr<TESObjectREFR>,
                Ptr,
                u8,
                u8,
                Ptr,
                Ptr,
                u8,
            ) -> bool
        ),
        entry!(
            0x0056_91f0,
            tes_object_refr_get_extra_lock(Ptr<TESObjectREFR>) -> u32
        ),
        entry!(0x0056_92d0, fn_005692d0(Ptr<TESObjectREFR>) -> u32),
        entry!(0x0056_9350, fn_00569350(Ptr<TESObjectREFR>, u32)),
        entry!(0x0056_9410, find_emittance_property(Ptr) -> bool),
        entry!(
            0x0056_94c0,
            tes_object_refr_check_uses_external_emittance(Ptr<TESObjectREFR>) -> bool
        ),
        entry!(0x0056_95a0, fn_005695a0(Ptr<TESObjectREFR>, Ptr) -> bool),
        entry!(0x0056_9670, fn_00569670(Ptr, Ptr, Ptr, u8) -> u8),
        entry!(
            0x0056_9cb0,
            tes_object_refr_redraw_ref_links(Ptr<TESObjectREFR>, u8, Ptr)
        ),
        entry!(
            0x0056_9df0,
            tes_object_refr_draw_activate_ref_link(Ptr<TESObjectREFR>, u8)
        ),
        entry!(
            0x0056_a290,
            fn_0056a290(Ptr<TESObjectREFR>, Ptr<TESObjectREFR>)
        ),
        entry!(0x0056_a4a0, fn_0056a4a0(Ptr<TESObjectREFR>, u32)),
    ]
}
