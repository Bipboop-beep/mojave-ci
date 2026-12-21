use engine_core::prelude::*;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

layout! {
    /// `DoorTeleportData` (Xbox PDB), 0x20 bytes (the same on PC: the
    /// record's `XTEL` chunk is read straight into it).
    pub struct DoorTeleportData: 0x20 {
        /// `pLinkedDoor` (Xbox PDB): `TESObjectREFR*`; a form id until
        /// `InitItem` resolves it.
        0x00 pLinkedDoor: u32,
        /// `position` (Xbox PDB): `NiPoint3`, x at +4.
        0x04 position: f32,
        /// `rotation` (Xbox PDB): `NiPoint3`, x at +0x10.
        0x10 rotation: f32,
        /// `cFlags` (Xbox PDB).
        0x1c cFlags: u8,
    }
}

/// The float both points start at (`01016450`, read as the exe loads it).
const START_COORDINATE: u32 = 0x0101_6450;
/// The `TESForm` type descriptor (`01183028`).
const TYPE_TES_FORM: u32 = 0x0118_3028;
/// The `TESObjectREFR` type descriptor (`011841cc`).
const TYPE_TES_OBJECT_REFR: u32 = 0x0118_41cc;
/// `005b5e40` (cdecl: format, arguments...): writes a warning line.
const LOG_WARNING: u32 = 0x005b_5e40;
/// `"MASTERFILE: Could not find linked door (%08X) in teleport data
/// init."` (`01016548`).
const FORMAT_NO_DOOR: u32 = 0x0101_6548;
/// `"MASTERFILE: Linked door (%08X) in teleport data points to invalid
/// object (%s %s(%08X))."` (`010164f0`).
const FORMAT_NOT_A_DOOR: u32 = 0x0101_64f0;
/// The warnings for a position and a rotation that are not finite numbers
/// (`010164a0`, `01016458`).
const FORMAT_BAD_POSITION: u32 = 0x0101_64a0;
const FORMAT_BAD_ROTATION: u32 = 0x0101_6458;
/// The form type a linked door's base must have (0x1c).
const DOOR_FORM_TYPE: u32 = 0x1c;
/// The form type names, three words per type (`01187004` + 12 * type).
const FORM_TYPE_NAMES: u32 = 0x0118_7004;
/// `_finite` (`00ec7595`, cdecl: a double).
const FINITE: u32 = 0x00ec_7595;
/// `_isnan` (`00ec75b1`, cdecl: a double).
const IS_NAN: u32 = 0x00ec_75b1;
/// The point a bad position or rotation is reset to (`011f426c`, three
/// floats).
const ORIGIN: u32 = 0x011f_426c;

// Typed from 0043a160
/// `DoorTeleportData::DoorTeleportData` (Xbox PDB): runs `006815c0` on the
/// position and the rotation, clears the linked door and the flags, and
/// sets both points (through a stack point set by `00416870`) to the float
/// at `01016450` in all three coordinates. Returns `this`.
pub fn door_teleport_data_door_teleport_data(
    e: &mut Engine,
    this: Ptr<DoorTeleportData>,
) -> Ptr<DoorTeleportData> {
    let base = this.addr();
    typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, base + 0x4));
    typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, base + 0x10));
    e.set(this, DoorTeleportData::pLinkedDoor, 0);
    e.set(this, DoorTeleportData::cFlags, 0);
    for target in [base + 0x4, base + 0x10] {
        // FLD float / FSTP float onto the stack, three times.
        let coordinate = x87_quiet_bits(e.mem.u32(START_COORDINATE));
        e.with_stack(0xc, |e, point| {
            let set = typed_call!(
                leaf::FAMILY,
                0x0041_6870,
                leaf::point3_new(e, point, coordinate, coordinate, coordinate)
            );
            for i in 0..3 {
                let word = e.mem.u32(set + 4 * i);
                e.mem.set_u32(target + 4 * i, word);
            }
        });
    }
    this
}

/// `_finite` and `_isnan` on the three floats at `point` (each `FLD float`,
/// `FSTP double`), in the exe's order: true when one is not finite or is a
/// NaN.
fn point_is_bad(e: &mut Engine, point: u32) -> bool {
    for i in 0..3 {
        let value = x87_load32(e.mem.u32(point + 4 * i));
        if typed_call!(
            crate::crt::FAMILY,
            0x00ec_7595,
            crate::crt::math::finite(e, value.to_bits() as u32, (value.to_bits() >> 32) as u32)
        ) == 0
        {
            return true;
        }
    }
    for i in 0..3 {
        let value = x87_load32(e.mem.u32(point + 4 * i));
        if typed_call!(
            crate::crt::FAMILY,
            0x00ec_75b1,
            crate::crt::math::isnan(e, value.to_bits() as u32, (value.to_bits() >> 32) as u32)
        ) != 0
        {
            return true;
        }
    }
    false
}

// Typed from 0043a590
/// `DoorTeleportData::InitItem` (Xbox PDB; the owning form; `RET 4`): the
/// linked door's form id gets the owner's file's compile index and is
/// looked up and cast to `TESObjectREFR`. Without a door it warns and
/// returns false. A door whose base object is not of form type 0x1c is
/// dropped with a warning (its id, its type name from the table at
/// `01187004`, its slot `0x130` and its form id) and false. Otherwise a
/// position and a rotation that are not finite numbers are each reset to
/// the point at `011f426c` with a warning; true.
pub fn door_teleport_data_init_item(
    e: &mut Engine,
    this: Ptr<DoorTeleportData>,
    owner: Ptr,
) -> bool {
    let base = this.addr();
    let door = e.with_stack(4, |e, id| {
        let linked = e.get(this, DoorTeleportData::pLinkedDoor);
        e.mem.set_u32(id.addr(), linked);
        let file = typed_call!(
            crate::forms::FAMILY,
            0x0048_4e60,
            crate::forms::tesform::get_file(
                e,
                crate::word_as(owner),
                crate::word_as(0xffff_ffffu32)
            )
        )
        .into_ret()
        .u32();
        typed_call!(
            crate::forms::FAMILY,
            0x0048_5d50,
            crate::forms::tesform::add_compile_index(e, crate::word_as(id), crate::word_as(file))
        );
        let form_id = e.mem.u32(id.addr());
        let form = typed_call!(
            crate::forms::FAMILY,
            0x0048_39c0,
            crate::forms::tesform::form_by_id(e, crate::word_as(form_id))
        )
        .into_ret()
        .u32();
        let door = typed_call!(
            crate::crt::FAMILY,
            0x00ec_43fb,
            crate::crt::rtti::rt_dyn_cast(
                e,
                crate::word_as(form),
                crate::word_as(0u32),
                crate::word_as(TYPE_TES_FORM),
                crate::word_as(TYPE_TES_OBJECT_REFR),
                crate::word_as(0u32)
            )
        )
        .into_ret()
        .u32();
        e.set(this, DoorTeleportData::pLinkedDoor, door);
        (door, form_id)
    });
    let (door, form_id) = door;
    if door == 0 {
        e.call(LOG_WARNING, &args![FORMAT_NO_DOOR, form_id]);
        return false;
    }
    let object = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, door));
    if typed_call!(
        crate::dispatch::FAMILY,
        0x0040_1170,
        crate::dispatch::form_words::byte_at_4(e, crate::word_as(object))
    )
    .into_ret()
    .u32()
        != DOOR_FORM_TYPE
    {
        let object = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, door));
        let named = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, door));
        let id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, named));
        let editor_id = e.vcall(object, 0x130, &[]).u32();
        let typed = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, door));
        let kind = typed_call!(
            crate::dispatch::FAMILY,
            0x0040_1170,
            crate::dispatch::form_words::byte_at_4(e, crate::word_as(typed))
        )
        .into_ret()
        .u32();
        let type_name = e
            .mem
            .u32(kind.wrapping_mul(0xc).wrapping_add(FORM_TYPE_NAMES));
        e.call(
            LOG_WARNING,
            &args![FORMAT_NOT_A_DOOR, form_id, type_name, editor_id, id],
        );
        e.set(this, DoorTeleportData::pLinkedDoor, 0);
        return false;
    }
    for (offset, format) in [(0x4, FORMAT_BAD_POSITION), (0x10, FORMAT_BAD_ROTATION)] {
        if point_is_bad(e, base + offset) {
            e.call(LOG_WARNING, &args![format]);
            for i in 0..3 {
                let word = e.mem.u32(ORIGIN + 4 * i);
                e.mem.set_u32(base + offset + 4 * i, word);
            }
        }
    }
    true
}

// Typed from 0043a8f0
/// The save size: 0xC + 0xC + 4 = 0x1C (a `u16` summed on the stack).
pub fn fn_0043a8f0(_e: &mut Engine, _this: Ptr<DoorTeleportData>) -> u16 {
    let mut size: u16 = 0;
    size += 0xc;
    size += 0xc;
    size += 4;
    size
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(
            0x0043_a160,
            door_teleport_data_door_teleport_data(Ptr<DoorTeleportData>) -> Ptr<DoorTeleportData>
        ),
        entry!(
            0x0043_a590,
            door_teleport_data_init_item(Ptr<DoorTeleportData>, Ptr) -> bool
        ),
        entry!(0x0043_a8f0, fn_0043a8f0(Ptr<DoorTeleportData>) -> u16),
    ]
}
