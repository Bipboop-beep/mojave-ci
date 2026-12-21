use engine_core::prelude::*;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

layout! {
    /// `GridCellArray` (Xbox PDB), 0x28 bytes (`GridArray` is the first 0x10).
    pub struct GridCellArray: 0x28 {
        /// The vtable (`01020698`).
        0x00 vfptr: u32,
        /// `GridArray::iCenterX` (Xbox PDB).
        0x04 iCenterX: i32,
        /// `GridArray::iCenterY` (Xbox PDB).
        0x08 iCenterY: i32,
        /// `GridArray::iDimension` (Xbox PDB).
        0x0C iDimension: u32,
        /// `pGridCellA` (Xbox PDB): the cell slots, `dimension * dimension`
        /// pointers.
        0x10 pGridCellA: Ptr,
        /// `WorldCenter.x` (Xbox PDB: `NiPoint3`).
        0x14 WorldCenterX: f32,
        /// `WorldCenter.y`.
        0x18 WorldCenterY: f32,
        /// `WorldCenter.z`.
        0x1C WorldCenterZ: f32,
        /// `bLandAttached` (Xbox PDB).
        0x20 bLandAttached: bool,
        /// `spTexRendered` (Xbox PDB): `NiPointer<BSRenderedTexture>`.
        0x24 spTexRendered: Ptr,
    }
}

/// `GridArray`'s constructor (`004b9e00`, `fallout shared/run_004b9e00`).
const GRID_ARRAY_CTOR: u32 = 0x004b_9e00;
/// `GridCellArray`'s vtable (`01020698`; the RTTI locator in the word before
/// it names `.?AVGridCellArray@@`).
const GRID_CELL_ARRAY_VTABLE: u32 = 0x0102_0698;
/// Smart-pointer constructor from a raw pointer (`00633c90`, `RET 4`).
const SMART_POINTER_CTOR: u32 = 0x0063_3c90;
/// `004bc4c0` (`fallout shared/run_004bc3d0`): no arguments, no `this`.
const FUNCTION_004BC4C0: u32 = 0x004b_c4c0;
/// `Setting` value getter (`0043d4d0`, `__thiscall` on the setting): returns
/// the address of the setting's value.
const SETTING_VALUE: u32 = 0x0043_d4d0;
/// The `uGridsToLoad:General` setting (`Setting` object at `011c63cc`; its
/// static initializer `00f3f190` passes the name at `01020700`).
const SETTING_GRIDS_TO_LOAD: u32 = 0x011c_63cc;
/// Stores a word at `+0xC` (`0041fd00`, `RET 4`; the map names it
/// `NonActorMagicCaster::SetCurrentSpell`, a shared body): here it sets
/// `GridArray::iDimension`.
const SET_WORD_AT_0C: u32 = 0x0041_fd00;
/// `operator new` (`00401000`, cdecl).
const OPERATOR_NEW: u32 = 0x0040_1000;
/// `memset` wrapper (`00403d30`, cdecl: pointer, value, size).
const MEMSET: u32 = 0x0040_3d30;
/// `GridCellArray::bRecreateCanopyShadowMaskTexture` (Xbox PDB, static).
const RECREATE_CANOPY_SHADOW_MASK_TEXTURE: u32 = 0x0118_9184;
/// Smart-pointer assignment from a raw pointer (`0066b0d0`, `RET 4`).
const SMART_POINTER_ASSIGN: u32 = 0x0066_b0d0;

// Typed from 004ba280
/// `GridCellArray`'s constructor (`__thiscall`, plain `RET`; the class is
/// the vtable's RTTI name, the map gives no name). Constructs the
/// `GridArray` base, stores the `GridCellArray` vtable, initializes
/// `WorldCenter` (+0x14) and `spTexRendered` (+0x24, null), runs
/// `004bc4c0`, sets `iDimension` to the value of `uGridsToLoad:General`,
/// allocates `pGridCellA` for `dimension * dimension` pointers and clears
/// it, sets `WorldCenter` to (0, 0, 0), sets the static
/// `bRecreateCanopyShadowMaskTexture`, assigns null to `spTexRendered`
/// again and clears `bLandAttached`. Returns `this`.
pub fn grid_cell_array_ctor(e: &mut Engine, this: Ptr<GridCellArray>) -> Ptr<GridCellArray> {
    let t = this.addr();
    typed_call!(
        crate::forms::FAMILY,
        0x004b_9e00,
        crate::forms::fields::grid_array_ctor(e, crate::word_as(this))
    );
    e.set(this, GridCellArray::vfptr, GRID_CELL_ARRAY_VTABLE);
    // GridCellArray::WorldCenter (Xbox PDB) +0x14
    typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, t + 0x14));
    // GridCellArray::spTexRendered (Xbox PDB) +0x24
    typed_call!(
        crate::animation::FAMILY,
        0x0063_3c90,
        crate::animation::queued::pointer_init(e, crate::word_as(t + 0x24), crate::word_as(0u32))
    );
    typed_call!(
        crate::forms::FAMILY,
        0x004b_c4c0,
        crate::forms::run_004bc3d0::fn_004bc4c0(e)
    );
    let value = typed_call!(
        crate::multibound::FAMILY,
        0x0043_d4d0,
        crate::multibound::getters::setting_value(e, crate::word_as(SETTING_GRIDS_TO_LOAD))
    )
    .into_ret()
    .u32();
    let grids_to_load = e.mem.u32(value);
    typed_call!(
        crate::magic::FAMILY,
        0x0041_fd00,
        crate::magic::fields::non_actor_magic_caster_set_current_spell(
            e,
            crate::word_as(this),
            crate::word_as(grids_to_load)
        )
    );

    // `IMUL` of the two dimensions (32-bit), then an unsigned `MUL` by 4;
    // a carry out of the low word asks for 0xFFFFFFFF bytes (`SETO`, `NEG`,
    // `OR`).
    let first = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, this));
    let second = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, this));
    let bytes = u64::from(first.wrapping_mul(second)) * 4;
    let request = if bytes >> 32 != 0 {
        u32::MAX
    } else {
        bytes as u32
    };
    let cells = typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, crate::word_as(request))
    )
    .into_ret()
    .u32();
    e.set(this, GridCellArray::pGridCellA, Ptr::new(cells));

    // `SHL` by 2, then `IMUL`: both wrap at 32 bits.
    let first = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, this));
    let second = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, this));
    let size = (first << 2).wrapping_mul(second);
    let cells = e.get(this, GridCellArray::pGridCellA);
    typed_call!(
        crate::crt::FAMILY,
        0x0040_3d30,
        crate::crt::mem::memset_wrapper(
            e,
            crate::word_as(cells),
            crate::word_as(0u32),
            crate::word_as(size)
        )
    );

    // A temporary `NiPoint3` (0, 0, 0) on the stack, copied word by word
    // into `WorldCenter`.
    e.with_stack(12, |e, temp| {
        let zero = 0.0f32.to_bits();
        let point = typed_call!(
            leaf::FAMILY,
            0x0041_6870,
            leaf::point3_new(e, temp, zero, zero, zero)
        );
        for offset in [0u32, 4, 8] {
            let word = e.mem.u32(point + offset);
            e.mem.set_u32(t + 0x14 + offset, word);
        }
    });

    e.mem.set_u8(RECREATE_CANOPY_SHADOW_MASK_TEXTURE, 1);
    typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(e, crate::word_as(t + 0x24), crate::word_as(0u32))
    );
    e.set(this, GridCellArray::bLandAttached, false);
    this
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![entry!(
        0x004b_a280,
        grid_cell_array_ctor(Ptr<GridCellArray>) -> Ptr<GridCellArray>
    )]
}
