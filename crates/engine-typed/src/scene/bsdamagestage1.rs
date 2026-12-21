//! `BSMain/bsdamagestage1.obj` (Xbox PDB source unit), subsystem `BSMain`: its functions in
//! FalloutNV.exe 1.4.0.525, typed.

use super::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;

// Typed from 00c4b000
/// Read damage stage data using the range node loader.
pub fn fn_00c4b000(e: &mut Engine, this: Ptr, stream: Ptr) {
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x00c4_5220,
        crate::scene::bsrangenode::bs_range_node_load_binary(
            e,
            crate::word_as(this),
            crate::word_as(stream)
        )
    );
}

// Typed from 00c4b020
/// Use the range node linker for damage stage references.
pub fn fn_00c4b020(e: &mut Engine, this: Ptr, stream: Ptr) {
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x00c4_52a0,
        crate::scene::bsrangenode::fn_00c452a0(e, crate::word_as(this), crate::word_as(stream))
    );
}

// Typed from 00c4b070
/// Serialize the damage stage through its range node base.
pub fn fn_00c4b070(e: &mut Engine, this: Ptr, stream: Ptr) {
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x00c4_52f0,
        crate::scene::bsrangenode::bs_range_node_save_binary(
            e,
            crate::word_as(this),
            crate::word_as(stream)
        )
    );
}

// Typed from 00c4b210
/// Return the damage stage descriptor at 0x01202e8c.
pub fn fn_00c4b210(_e: &mut Engine, _this: Ptr) -> u32 {
    0x0120_2e8c
}

/// `BSDamageStage`'s vtable (its class confirmed by the RTTI before it), `operator new`
/// (`cdecl`, `(size)`), `BSRangeNode::BSRangeNode` (`thiscall`, no arguments),
/// `BSRangeNode::CopyMembers` (`thiscall`, `(destination, cloning)`) and
/// `NiNode::UpdateDownwardPass` / `NiNode::UpdateSelectedDownwardPass` (`thiscall`, two
/// words).
const BS_DAMAGE_STAGE_VTABLE: u32 = 0x010c_20d4;

/// A 0xB0-byte block (`operator new`) constructed as a `BSRangeNode` and given
/// `BSDamageStage`'s vtable; null when the allocation fails.
fn new_damage_stage(e: &mut Engine) -> Ptr {
    let block = engine_core::typed_call!(crate::crt::FAMILY, 0x00aa_13e0, crate::crt::ni_file::allocate(e,crate::word_as(0xb0u32)); registers 0xb0u32).u32();
    if block == 0 {
        return Ptr::NULL;
    }
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x00c4_50d0,
        crate::scene::bsrangenode::bs_range_node_constructor(e, crate::word_as(block))
    );
    e.mem.set_u32(block, BS_DAMAGE_STAGE_VTABLE);
    Ptr::new(block)
}

// Typed from 00c4b0c0
/// Allocate and initialize a 176-byte damage stage.
// Translation incomplete: 00c4b0c0 - SEH exception unwinding is unsupported.
pub fn fn_00c4b0c0(e: &mut Engine) -> Ptr {
    new_damage_stage(e)
}

// Typed from 00c4afa0
/// Copy range node members into the target damage stage.
pub fn fn_00c4afa0(e: &mut Engine, this: Ptr, destination: Ptr, cloning: Ptr) {
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x00c4_51b0,
        crate::scene::bsrangenode::bs_range_node_copy_members(
            e,
            crate::word_as(this),
            crate::word_as(destination),
            crate::word_as(cloning)
        )
    );
}

// Typed from 00c4af00
/// Construct a damage stage clone and transfer its members.
// Translation incomplete: 00c4af00 - SEH exception unwinding is unsupported.
pub fn bs_damage_stage_create_clone(e: &mut Engine, this: Ptr, cloning: Ptr) -> Ptr {
    let clone = new_damage_stage(e);
    typed_call!(FAMILY, 0x00c4_afa0, fn_00c4afa0(e, this, clone, cloning));
    clone
}

// Typed from 00c4b150
/// Skip the downward node update when flag bit 0 is set.
pub fn bs_damage_stage_update_downward_pass(e: &mut Engine, this: Ptr, first: u32, second: u32) {
    if e.mem.u32(this.addr() + 0x30) & 1 == 0 {
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00a5_dd70,
            crate::dispatch::scene::update_downward(
                e,
                crate::word_as(this),
                crate::word_as(first),
                crate::word_as(second)
            )
        );
    }
}

// Typed from 00c4b190
/// Gate the selected downward update on the first flag bit.
pub fn bs_damage_stage_update_selected_downward_pass(
    e: &mut Engine,
    this: Ptr,
    first: u32,
    second: u32,
) {
    if e.mem.u32(this.addr() + 0x30) & 1 == 0 {
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00a5_ded0,
            crate::dispatch::scene::update_selected_downward(
                e,
                crate::word_as(this),
                crate::word_as(first),
                crate::word_as(second)
            )
        );
    }
}

/// `BSDamageStage`'s `NiRTTI` record (its first word is the class name).
const BS_DAMAGE_STAGE_RTTI: u32 = 0x0120_2e8c;

// Typed from 00c4afc0
/// Append the damage stage name to the range description.
pub fn bs_damage_stage_get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x00c4_54c0,
        crate::scene::bsrangenode::bs_range_node_get_viewer_strings(
            e,
            crate::word_as(this),
            crate::word_as(strings)
        )
    );
    let class_name = e.global::<u32>(BS_DAMAGE_STAGE_RTTI);
    let text = engine_core::typed_call!(crate::nimain::FAMILY, 0x00a7_d330, crate::nimain::viewer_strings::class_name(e,crate::word_as(class_name)); registers class_name).u32();
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), text);
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0096_a610,
            crate::ai::playercharacter_p4::fn_0096a610(
                e,
                crate::word_as(strings),
                crate::word_as(slot)
            )
        );
    });
}

// Typed from 00c4b040
/// Register damage stage data through the range node base.
pub fn fn_00c4b040(e: &mut Engine, this: Ptr, stream: Ptr) -> bool {
    engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::scene::FAMILY,
        0x00c4_52c0,
        crate::scene::bsrangenode::fn_00c452c0(e, crate::word_as(this), crate::word_as(stream))
    ))
    .u8()
        != 0
}

// Typed from 00c4b090
/// Use the range node comparison for damage stages.
pub fn fn_00c4b090(e: &mut Engine, this: Ptr, other: Ptr) -> u8 {
    engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::scene::FAMILY,
        0x00c4_5380,
        crate::scene::bsrangenode::bs_range_node_is_equal(
            e,
            crate::word_as(this),
            crate::word_as(other)
        )
    ))
    .u8()
}

// Typed from 00c4b1d0
/// Suppress the rigid downward pass when flag bit 0 is set.
pub fn bs_damage_stage_update_rigid_downward_pass(
    e: &mut Engine,
    this: Ptr,
    first: u32,
    second: u32,
) {
    if e.mem.u32(this.addr() + 0x30) & 1 == 0 {
        engine_core::typed_call!(
            crate::scene::FAMILY,
            0x00a5_e1f0,
            crate::scene::passes::node_update_rigid(
                e,
                crate::word_as(this),
                crate::word_as(first),
                crate::word_as(second)
            )
        );
    }
}

pub(super) fn registrations() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00c4_afc0, bs_damage_stage_get_viewer_strings(Ptr, Ptr)),
        entry!(0x00c4_b040, fn_00c4b040(Ptr, Ptr)-> bool),
        entry!(0x00c4_b090, fn_00c4b090(Ptr, Ptr)-> u8),
        entry!(
            0x00c4_b1d0,
            bs_damage_stage_update_rigid_downward_pass(Ptr, u32, u32)
        ),
        entry!(0x00c4_b210, fn_00c4b210(Ptr)-> u32),
        entry!(0x00c4_b000, fn_00c4b000(Ptr, Ptr)),
        entry!(0x00c4_b020, fn_00c4b020(Ptr, Ptr)),
        entry!(0x00c4_b070, fn_00c4b070(Ptr, Ptr)),
        entry!(0x00c4_b0c0, fn_00c4b0c0()-> Ptr),
        entry!(0x00c4_afa0, fn_00c4afa0(Ptr, Ptr, Ptr)),
        entry!(0x00c4_af00, bs_damage_stage_create_clone(Ptr, Ptr)-> Ptr),
        entry!(
            0x00c4_b150,
            bs_damage_stage_update_downward_pass(Ptr, u32, u32)
        ),
        entry!(
            0x00c4_b190,
            bs_damage_stage_update_selected_downward_pass(Ptr, u32, u32)
        ),
    ]
}
