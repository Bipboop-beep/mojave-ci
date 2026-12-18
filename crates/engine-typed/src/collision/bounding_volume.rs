//! `NiBoundingVolume` base methods (`00e9c7c0`, `00e9cab0`, `00e9cb10`), `NiBox` equality and
//! binary I/O (`00eae520`, `00eae556`, `00eae5d0`, `00eae630`), and `NiCapsule::operator==`
//! (`00eae690`).

use super::bv_common::{
    stream_transfer, stream_transfer_sized, BINARY_STREAM_READ, BINARY_STREAM_WRITE,
    LOAD_THREE_FLOATS, SAVE_THREE_FLOATS, STREAM_INPUT, STREAM_OUTPUT,
};
use super::FAMILY;
use engine_core::ptr::Ptr;
use engine_core::x87::x87_load32;
use engine_core::{args, entry, typed_call, AbiFn, Engine};

/// The six bounding-volume stream loaders indexed by type 0..=5 (`0126fa7c`).
const LOADERS: u32 = 0x0126_fa7c;

// Typed from 00e9c7c0
/// `NiBoundingVolume::Type` (Xbox PDB): base class returns -1.
pub fn ni_bounding_volume_type(_e: &mut Engine, _this: Ptr) -> i32 {
    -1
}

// Typed from 00e9cab0
/// `NiBoundingVolume::CreateFromStream` (Xbox PDB; `cdecl`): reads the 4-byte volume type from
/// the stream's input binary stream and dispatches through `LOADERS` for 0..6, else 0.
pub fn create_from_stream(e: &mut Engine, stream: Ptr) -> u32 {
    let kind = e.with_stack(4, |e, local| {
        let input = e.mem.u32(stream.addr().wrapping_add(STREAM_INPUT));
        stream_transfer(e, input, BINARY_STREAM_READ, local.addr(), 4);
        e.mem.i32(local.addr())
    });
    if (0..6).contains(&kind) {
        let loader = e.global::<u32>(LOADERS + 4 * kind as u32);
        e.call(loader, &args![stream]).u32()
    } else {
        0
    }
}

// Typed from 00e9cb10
/// `NiBoundingVolume::SaveBinary` (Xbox PDB; `thiscall`): queries virtual `Type` (slot `+0xc`)
/// and writes the 4-byte type to the stream's output binary stream.
pub fn save_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    let kind = e.vcall(this.addr(), 0xc, &args![]).u32();
    e.with_stack(4, |e, local| {
        e.mem.set_u32(local.addr(), kind);
        let output = e.mem.u32(stream.addr().wrapping_add(STREAM_OUTPUT));
        stream_transfer(e, output, BINARY_STREAM_WRITE, local.addr(), 4);
    });
}

// Typed from 00eae520
/// `NiBox::operator==` (Xbox PDB; `thiscall`): compares centre floats (`FUCOMPP`, NaN unequal),
/// then delegates to `00eae556` for the three axes and extents.
pub fn box_equal(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    for offset in [0u32, 4, 8] {
        let mine = x87_load32(e.mem.u32(this.addr() + offset));
        let theirs = x87_load32(e.mem.u32(other.addr() + offset));
        if theirs != mine {
            return false;
        }
    }
    typed_call!(
        FAMILY,
        0x00ea_e556,
        box_equal_axes(e, this, other, other.addr())
    )
}

// Typed from 00eae556
/// Second half of `NiBox::operator==`: compares each of the three axes and its extent.
pub fn box_equal_axes(e: &mut Engine, this: Ptr, other: Ptr, _unused_0: u32) -> bool {
    let (this, other) = (this.addr(), other.addr());
    for axis in 0..3u32 {
        let mine = this + 0xc + 0xc * axis;
        let theirs = other + 0xc + 0xc * axis;
        for offset in [0u32, 4, 8] {
            if x87_load32(e.mem.u32(theirs + offset)) != x87_load32(e.mem.u32(mine + offset)) {
                return false;
            }
        }
        let mine = x87_load32(e.mem.u32(this + 0x30 + 4 * axis));
        let theirs = x87_load32(e.mem.u32(other + 0x30 + 4 * axis));
        if theirs != mine {
            return false;
        }
    }
    true
}

// Typed from 00eae5d0
/// `NiBox::LoadBinary` (Xbox PDB; `thiscall`): reads centre, three axes, and three extents.
pub fn box_load_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    e.call(LOAD_THREE_FLOATS, &args![this, stream]);
    for axis in 0..3u32 {
        e.call(
            LOAD_THREE_FLOATS,
            &args![this.addr() + 0xc + 0xc * axis, stream],
        );
    }
    let input = e.mem.u32(stream.addr().wrapping_add(STREAM_INPUT));
    stream_transfer_sized(
        e,
        input,
        BINARY_STREAM_READ,
        this.addr().wrapping_add(0x30),
        0xc,
        4,
    );
}

// Typed from 00eae630
/// `NiBox::SaveBinary` (Xbox PDB; `thiscall`): writes centre, three axes, and three extents.
pub fn box_save_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    e.call(SAVE_THREE_FLOATS, &args![this, stream]);
    for axis in 0..3u32 {
        e.call(
            SAVE_THREE_FLOATS,
            &args![this.addr() + 0xc + 0xc * axis, stream],
        );
    }
    let output = e.mem.u32(stream.addr().wrapping_add(STREAM_OUTPUT));
    stream_transfer_sized(
        e,
        output,
        BINARY_STREAM_WRITE,
        this.addr().wrapping_add(0x30),
        0xc,
        4,
    );
}

// Typed from 00eae690
/// `NiCapsule::operator==` (Xbox PDB; `thiscall`): segments must be equal (`00eb60e0`) and
/// radii (+0x18) equal (`FUCOMPP`, NaN unequal).
pub fn capsule_equal(e: &mut Engine, this: Ptr, other: Ptr) -> bool {
    if !engine_core::typed_call!(crate::collision::FAMILY, 0x00eb_60e0, crate::collision::primitives::segment_equals(e, crate::word_as(this), crate::word_as(other)); registers this, other).bool() {
        return false;
    }
    let mine = x87_load32(e.mem.u32(this.addr().wrapping_add(0x18)));
    let theirs = x87_load32(e.mem.u32(other.addr().wrapping_add(0x18)));
    theirs == mine
}

/// This module's functions, by exe address.
#[rustfmt::skip]
pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00e9_c7c0, ni_bounding_volume_type(Ptr) -> i32),
        entry!(0x00e9_cab0, create_from_stream(Ptr) -> u32),
        entry!(0x00e9_cb10, save_binary(Ptr, Ptr)),
        entry!(0x00ea_e520, box_equal(Ptr, Ptr) -> bool),
        entry!(0x00ea_e556, box_equal_axes(Ptr, Ptr, u32) -> bool),
        entry!(0x00ea_e5d0, box_load_binary(Ptr, Ptr)),
        entry!(0x00ea_e630, box_save_binary(Ptr, Ptr)),
        entry!(0x00ea_e690, capsule_equal(Ptr, Ptr) -> bool),
    ]
}
