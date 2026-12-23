//! `BSMain/bsblastnode.obj` (Xbox PDB source unit), subsystem `BSMain`: its functions in
//! FalloutNV.exe 1.4.0.525, typed.

use super::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;


// Typed from 00c4ab40
/// Load the blast node using the range node format.
pub fn fn_00c4ab40(e: &mut Engine, this: Ptr, stream: Ptr) {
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


// Typed from 00c4ab60
/// Resolve blast node references through the range node linker.
pub fn fn_00c4ab60(e: &mut Engine, this: Ptr, stream: Ptr) {
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x00c4_52a0,
        crate::scene::bsrangenode::fn_00c452a0(e, crate::word_as(this), crate::word_as(stream))
    );
}


// Typed from 00c4abb0
/// Save the blast node as a range node.
pub fn fn_00c4abb0(e: &mut Engine, this: Ptr, stream: Ptr) {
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

// Typed from 00c4ac90
/// Return the blast node descriptor at 0x01202e7c.
pub fn fn_00c4ac90(_e: &mut Engine, _this: Ptr) -> u32 {
    0x0120_2e7c
}

/// `BSBlastNode`'s vtable (its class confirmed by the RTTI before it), `operator new`
/// (`cdecl`, `(size)`), `BSRangeNode::BSRangeNode` (`thiscall`, no arguments) and
/// `BSRangeNode::CopyMembers` (`thiscall`, `(destination, cloning)`).
const BS_BLAST_NODE_VTABLE: u32 = 0x010c_1eb4;

/// A 0xB0-byte block (`operator new`) constructed as a `BSRangeNode` and given
/// `BSBlastNode`'s vtable; null when the allocation fails.
fn new_blast_node(e: &mut Engine) -> Ptr {
    let block = engine_core::typed_call!(crate::crt::FAMILY, 0x00aa_13e0, crate::crt::ni_file::allocate(e,crate::word_as(0xb0u32)); registers 0xb0u32).u32();
    if block == 0 {
        return Ptr::NULL;
    }
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x00c4_50d0,
        crate::scene::bsrangenode::bs_range_node_constructor(e, crate::word_as(block))
    );
    e.mem.set_u32(block, BS_BLAST_NODE_VTABLE);
    Ptr::new(block)
}

// Typed from 00c4ac00
/// Construct a blast node in a new 176-byte block.
// Translation incomplete: 00c4ac00 - SEH exception unwinding is unsupported.
pub fn fn_00c4ac00(e: &mut Engine) -> Ptr {
    new_blast_node(e)
}

// Typed from 00c4aae0
/// Delegate blast member copying to the range node base.
pub fn fn_00c4aae0(e: &mut Engine, this: Ptr, destination: Ptr, cloning: Ptr) {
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

// Typed from 00c4aa40
/// Create and populate a blast node for the cloning context.
// Translation incomplete: 00c4aa40 - SEH exception unwinding is unsupported.
pub fn bs_blast_node_create_clone(e: &mut Engine, this: Ptr, cloning: Ptr) -> Ptr {
    let clone = new_blast_node(e);
    typed_call!(FAMILY, 0x00c4_aae0, fn_00c4aae0(e, this, clone, cloning));
    clone
}

/// `BSBlastNode`'s `NiRTTI` record (its first word is the class name).
const BS_BLAST_NODE_RTTI: u32 = 0x0120_2e7c;

// Typed from 00c4ab00
/// Append the blast class name to the range node description.
pub fn bs_blast_node_get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x00c4_54c0,
        crate::scene::bsrangenode::bs_range_node_get_viewer_strings(
            e,
            crate::word_as(this),
            crate::word_as(strings)
        )
    );
    let class_name = e.global::<u32>(BS_BLAST_NODE_RTTI);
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

// Typed from 00c4ab80
/// Use range node registration for blast nodes.
pub fn fn_00c4ab80(e: &mut Engine, this: Ptr, stream: Ptr) -> bool {
    engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::scene::FAMILY,
        0x00c4_52c0,
        crate::scene::bsrangenode::fn_00c452c0(e, crate::word_as(this), crate::word_as(stream))
    ))
    .u8()
        != 0
}

// Typed from 00c4abd0
/// Compare blast nodes through the range node implementation.
pub fn fn_00c4abd0(e: &mut Engine, this: Ptr, other: Ptr) -> u8 {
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

pub(super) fn registrations() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00c4_ab00, bs_blast_node_get_viewer_strings(Ptr, Ptr)),
        entry!(0x00c4_ab80, fn_00c4ab80(Ptr, Ptr)-> bool),
        entry!(0x00c4_abd0, fn_00c4abd0(Ptr, Ptr)-> u8),
        entry!(0x00c4_ac90, fn_00c4ac90(Ptr)-> u32),
        entry!(0x00c4_ab40, fn_00c4ab40(Ptr, Ptr)),
        entry!(0x00c4_ab60, fn_00c4ab60(Ptr, Ptr)),
        entry!(0x00c4_abb0, fn_00c4abb0(Ptr, Ptr)),
        entry!(0x00c4_ac00, fn_00c4ac00()-> Ptr),
        entry!(0x00c4_aae0, fn_00c4aae0(Ptr, Ptr, Ptr)),
        entry!(0x00c4_aa40, bs_blast_node_create_clone(Ptr, Ptr)-> Ptr),
    ]
}
