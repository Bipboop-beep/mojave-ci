//! `BSMain/bsdebrisnode.obj` (Xbox PDB source unit), subsystem `BSMain`: its functions in
//! FalloutNV.exe 1.4.0.525, typed.
//!
//! `BSDebrisNode` is a `BSRangeNode` (0xB0 bytes on PC) that adds no members:
//! its methods forward to the `BSRangeNode` ones, and `GetViewerStrings`
//! adds the class name. The C++ exception-unwinding frames of `CreateClone`
//! and of the factory `00c4ae60` are not translated; those two carry the
//! `Translation incomplete` marker.

use super::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;

/// Address of the `BSDebrisNode` vtable.
pub(crate) const BS_DEBRIS_NODE_VTABLE: u32 = 0x010c_1fc4;
/// Address of `BSDebrisNode`'s run-time type information (`GetRTTI`'s
/// result); its first word is the class name the viewer strings use.
pub(crate) const BS_DEBRIS_NODE_RTTI: u32 = 0x0120_2e84;
/// Size of a `BSDebrisNode` on PC (the Xbox build is 0xE0).
pub(crate) const BS_DEBRIS_NODE_SIZE: u32 = 0xb0;

crate::image! {
    /// `BSDebrisNode` (Xbox PDB), 0xB0 bytes on PC: a `BSRangeNode` with no
    /// members of its own.
    pub struct BSDebrisNode / BSDebrisNodeImage: 0xb0 {
0x0 reserved_0: [u8; 176],
}
}

type Node = Ptr<BSDebrisNode>;

/// Allocates and constructs a `BSDebrisNode` (null when the allocation
/// failed), as `CreateClone` and the factory do.
fn new_debris_node(e: &mut Engine) -> Node {
    let block = engine_core::typed_call!(crate::crt::FAMILY, 0x00aa_13e0, crate::crt::ni_file::allocate(e,crate::word_as(BS_DEBRIS_NODE_SIZE)); registers BS_DEBRIS_NODE_SIZE).u32();
    if block == 0 {
        return Ptr::NULL;
    }
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x00c4_50d0,
        crate::scene::bsrangenode::bs_range_node_constructor(e, crate::word_as(block))
    );
    e.mem.set_u32(block, BS_DEBRIS_NODE_VTABLE);
    Ptr::new(block)
}

// Typed from 00c4aca0
/// Construct a range node with debris dispatch for cloning.
// Translation incomplete: 00c4aca0 - C++ exception unwinding frame is not translated.
pub fn bs_debris_node_create_clone(e: &mut Engine, this: Node, clone_process: u32) -> Node {
    let clone = new_debris_node(e);
    typed_call!(
        FAMILY,
        0x00c4_ad40,
        fn_00c4ad40(e, this, clone, clone_process)
    );
    clone
}

// Typed from 00c4ad40
/// Use the range node copy routine for debris members.
pub fn fn_00c4ad40(e: &mut Engine, this: Node, target: Node, clone_process: u32) {
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x00c4_51b0,
        crate::scene::bsrangenode::bs_range_node_copy_members(
            e,
            crate::word_as(this),
            crate::word_as(target),
            crate::word_as(clone_process)
        )
    );
}

// Typed from 00c4ad60
/// Include the debris class name after the range node strings.
pub fn bs_debris_node_get_viewer_strings(e: &mut Engine, this: Node, strings: Ptr) {
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x00c4_54c0,
        crate::scene::bsrangenode::bs_range_node_get_viewer_strings(
            e,
            crate::word_as(this),
            crate::word_as(strings)
        )
    );
    let class_name = e.mem.u32(BS_DEBRIS_NODE_RTTI);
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

// Typed from 00c4ada0
/// The `BSDebrisNode` `LoadBinary`: forwards to `BSRangeNode::LoadBinary`.
pub fn fn_00c4ada0(e: &mut Engine, this: Node, stream: Ptr) {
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

// Typed from 00c4adc0
/// Forwards its one argument to the `BSRangeNode` method `00c452a0`.
pub fn fn_00c4adc0(e: &mut Engine, this: Node, stream: Ptr) {
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x00c4_52a0,
        crate::scene::bsrangenode::fn_00c452a0(e, crate::word_as(this), crate::word_as(stream))
    );
}

// Typed from 00c4ade0
/// Normalize the range node method's byte result for debris.
pub fn fn_00c4ade0(e: &mut Engine, this: Node, stream: Ptr) -> bool {
    engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::scene::FAMILY,
        0x00c4_52c0,
        crate::scene::bsrangenode::fn_00c452c0(e, crate::word_as(this), crate::word_as(stream))
    ))
    .u8()
        != 0
}

// Typed from 00c4ae10
/// The `BSDebrisNode` `SaveBinary`: forwards to `BSRangeNode::SaveBinary`.
pub fn fn_00c4ae10(e: &mut Engine, this: Node, stream: Ptr) {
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

// Typed from 00c4ae30
/// The `BSDebrisNode` `IsEqual`: the byte `BSRangeNode::IsEqual` returns.
pub fn fn_00c4ae30(e: &mut Engine, this: Node, other: Ptr) -> u8 {
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x00c4_5380,
        crate::scene::bsrangenode::bs_range_node_is_equal(
            e,
            crate::word_as(this),
            crate::word_as(other)
        ); registers this, other
    )
    .u8()
}

// Typed from 00c4ae60
/// Create a default debris node using the clone allocation layout.
// Translation incomplete: 00c4ae60 - C++ exception unwinding frame is not translated.
pub fn fn_00c4ae60(e: &mut Engine) -> Node {
    new_debris_node(e)
}

// Typed from 00c4aef0
/// Expose the debris node's type information.
pub fn bs_debris_node_get_rtti(_e: &mut Engine, _this: Node) -> u32 {
    BS_DEBRIS_NODE_RTTI
}

pub(super) fn registrations() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(
            0x00c4_aca0,
            bs_debris_node_create_clone(Ptr<BSDebrisNode>, u32) -> Ptr<BSDebrisNode>
        ),
        entry!(
            0x00c4_ad40,
            fn_00c4ad40(Ptr<BSDebrisNode>, Ptr<BSDebrisNode>, u32)
        ),
        entry!(
            0x00c4_ad60,
            bs_debris_node_get_viewer_strings(Ptr<BSDebrisNode>, Ptr)
        ),
        entry!(0x00c4_ada0, fn_00c4ada0(Ptr<BSDebrisNode>, Ptr)),
        entry!(0x00c4_adc0, fn_00c4adc0(Ptr<BSDebrisNode>, Ptr)),
        entry!(0x00c4_ade0, fn_00c4ade0(Ptr<BSDebrisNode>, Ptr) -> bool),
        entry!(0x00c4_ae10, fn_00c4ae10(Ptr<BSDebrisNode>, Ptr)),
        entry!(0x00c4_ae30, fn_00c4ae30(Ptr<BSDebrisNode>, Ptr) -> u8),
        entry!(0x00c4_ae60, fn_00c4ae60()-> Ptr<BSDebrisNode>),
        entry!(
            0x00c4_aef0,
            bs_debris_node_get_rtti(Ptr<BSDebrisNode>) -> u32
        ),
    ]
}
