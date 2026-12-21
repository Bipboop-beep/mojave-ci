//! `BSMain/bsrangenode.obj` (Xbox PDB source unit), subsystem `BSMain`: its functions in
//! FalloutNV.exe 1.4.0.525, typed.

use super::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;

// Typed from 00c457d0
/// Return the range node descriptor at 0x01202e0c.
pub fn fn_00c457d0(_e: &mut Engine, _this: Ptr) -> u32 {
    0x0120_2e0c
}

/// `BSRangeNode`'s vtable (its class confirmed by the RTTI before it).
const BS_RANGE_NODE_VTABLE: u32 = 0x010c_1b2c;
/// The callback `SetCurrent` calls when the node's visibility changes (`cdecl`, `(node,
/// visible)`), null when none is set.
const RANGE_CHANGED_CALLBACK: u32 = 0x0120_2e08;

crate::image! {
    /// `BSRangeNode` (Xbox PDB), 0xB0 bytes on PC (its own fields 0x24 lower than the Xbox PDB says).
    pub struct BSRangeNode / BSRangeNodeImage: 0xB0 {
0x0 reserved_0: [u8; 48],
0x30 m_uFlags: u32,
0x34 reserved_34: [u8; 120],
0xAC bEnabled: u8,
0xAD cCurrent: u8,
0xAE cMin: u8,
0xAF cMax: u8,
}
}

// Typed from 00c450d0
/// Initialize the full byte range with index zero selected.
pub fn bs_range_node_constructor(e: &mut Engine, this: Ptr<BSRangeNode>) -> Ptr<BSRangeNode> {
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x00c5_f570,
        crate::scene::bsninode::construct(e, crate::word_as(this))
    );
    e.mem.set_u32(this.addr(), BS_RANGE_NODE_VTABLE);
    e.set(this, BSRangeNode::cMin, 0);
    e.set(this, BSRangeNode::cMax, 0xff);
    e.set(this, BSRangeNode::cCurrent, 0);
    e.set(this, BSRangeNode::bEnabled, 1);
    this
}

// Typed from 00c455a0
/// Update visibility when the index crosses an inclusive range boundary.
pub fn bs_range_node_set_current(e: &mut Engine, this: Ptr<BSRangeNode>, index: u8) -> bool {
    let shown = e.get(this, BSRangeNode::m_uFlags) & 1 == 0;
    let visible =
        !(index < e.get(this, BSRangeNode::cMin) || index > e.get(this, BSRangeNode::cMax));
    if shown != visible {
        let flags = e.get(this, BSRangeNode::m_uFlags);
        let flags = if visible { flags & !1 } else { flags | 1 };
        e.set(this, BSRangeNode::m_uFlags, flags);
        if e.global::<u32>(RANGE_CHANGED_CALLBACK) != 0 {
            let callback = e.global::<u32>(RANGE_CHANGED_CALLBACK);
            e.call(callback, &args![this, u32::from(visible)]);
        }
    }
    visible
}

// Typed from 00c451b0
/// Copy the range settings together with base node data.
pub fn bs_range_node_copy_members(
    e: &mut Engine,
    this: Ptr<BSRangeNode>,
    destination: Ptr<BSRangeNode>,
    cloning: Ptr,
) {
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x00c5_fb60,
        crate::scene::bsninode::copy_members(
            e,
            crate::word_as(this),
            crate::word_as(destination),
            crate::word_as(cloning)
        )
    );
    let low = e.get(this, BSRangeNode::cMin);
    e.set(destination, BSRangeNode::cMin, low);
    let high = e.get(this, BSRangeNode::cMax);
    e.set(destination, BSRangeNode::cMax, high);
    let current = e.get(this, BSRangeNode::cCurrent);
    typed_call!(
        FAMILY,
        0x00c4_55a0,
        bs_range_node_set_current(e, destination, current)
    );
}

// Typed from 00c45220
/// Load minimum, maximum and current indices as separate bytes.
pub fn bs_range_node_load_binary(e: &mut Engine, this: Ptr<BSRangeNode>, stream: Ptr) {
    engine_core::typed_call!(
        crate::nimain::FAMILY,
        0x00a5_dd40,
        crate::nimain::node::load_binary(e, crate::word_as(this), crate::word_as(stream))
    );
    e.with_stack(4, |e, local| {
        engine_core::typed_call!(crate::scene::FAMILY, 0x00a6_43b0, crate::scene::value_node::read_byte(e, crate::word_as(stream), crate::word_as(local)); registers stream, local);
        let low = e.mem.u8(local.addr());
        e.set(this, BSRangeNode::cMin, low);
        engine_core::typed_call!(crate::scene::FAMILY, 0x00a6_43b0, crate::scene::value_node::read_byte(e, crate::word_as(stream), crate::word_as(local)); registers stream, local);
        let high = e.mem.u8(local.addr());
        e.set(this, BSRangeNode::cMax, high);
        engine_core::typed_call!(crate::scene::FAMILY, 0x00a6_43b0, crate::scene::value_node::read_byte(e, crate::word_as(stream), crate::word_as(local)); registers stream, local);
        let current = e.mem.u8(local.addr());
        typed_call!(
            FAMILY,
            0x00c4_55a0,
            bs_range_node_set_current(e, this, current)
        );
    });
}

// Typed from 00c452a0
/// Use the node linker to resolve range node references.
pub fn fn_00c452a0(e: &mut Engine, this: Ptr<BSRangeNode>, stream: Ptr) {
    engine_core::typed_call!(
        crate::nimain::FAMILY,
        0x00a5_e9d0,
        crate::nimain::node::link_object(e, crate::word_as(this), crate::word_as(stream))
    );
}

const BS_RANGE_NODE_SIZE: u32 = 0xb0;
/// The labels `"Min"`, `"Max"`, `"Current"` and `"Enabled"`, and the `"-"` the name parser
/// looks for.
const MIN_LABEL: u32 = 0x010c_1c40;
const MAX_LABEL: u32 = 0x010c_1c3c;
const CURRENT_LABEL: u32 = 0x010c_1c34;
const ENABLED_LABEL: u32 = 0x0109_c7d8;
const DASH: u32 = 0x0103_45e0;

// Typed from 00c45120
// Translation incomplete: 00c45120 - the C++ exception-unwinding frame (FS:[0] chain, handler at 00f2e512, state variable) is not translated
/// Create a 176-byte range node clone and copy its state.
pub fn bs_range_node_create_clone(
    e: &mut Engine,
    this: Ptr<BSRangeNode>,
    cloning: Ptr,
) -> Ptr<BSRangeNode> {
    let block = engine_core::typed_call!(crate::crt::FAMILY, 0x00aa_13e0, crate::crt::ni_file::allocate(e,crate::word_as(BS_RANGE_NODE_SIZE)); registers BS_RANGE_NODE_SIZE).u32();
    let node = if block == 0 {
        Ptr::new(0)
    } else {
        typed_call!(
            FAMILY,
            0x00c4_50d0,
            bs_range_node_constructor(e, Ptr::new(block))
        )
    };
    typed_call!(
        FAMILY,
        0x00c4_51b0,
        bs_range_node_copy_members(e, this, node, cloning)
    );
    node
}

// Typed from 00c452c0
/// Return the node registration status for this range.
pub fn fn_00c452c0(e: &mut Engine, this: Ptr<BSRangeNode>, stream: Ptr) -> bool {
    engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::nimain::FAMILY,
        0x00a5_e5b0,
        crate::nimain::node::register_streamables(e, crate::word_as(this), crate::word_as(stream))
    ))
    .u8()
        != 0
}

// Typed from 00c452f0
/// Save all three index bytes after the node record.
pub fn bs_range_node_save_binary(e: &mut Engine, this: Ptr<BSRangeNode>, stream: Ptr) {
    engine_core::typed_call!(
        crate::nimain::FAMILY,
        0x00a5_e880,
        crate::nimain::node::save_binary(e, crate::word_as(this), crate::word_as(stream))
    );
    e.with_stack(4, |e, local| {
        for field in [BSRangeNode::cMin, BSRangeNode::cMax, BSRangeNode::cCurrent] {
            let byte = e.get(this, field);
            e.mem.set_u8(local.addr(), byte);
            engine_core::typed_call!(crate::scene::FAMILY, 0x00a2_9550, crate::scene::value_node::write_byte(e, crate::word_as(stream), crate::word_as(local)); registers stream, local);
        }
    });
}

// Typed from 00c45380
/// Check the index triplet after matching the underlying nodes.
pub fn bs_range_node_is_equal(
    e: &mut Engine,
    this: Ptr<BSRangeNode>,
    other: Ptr<BSRangeNode>,
) -> bool {
    if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::nimain::FAMILY,
        0x00a5_e600,
        crate::nimain::node::is_equal(e, crate::word_as(this), crate::word_as(other))
    ))
    .u8()
        == 0
    {
        return false;
    }
    e.get(this, BSRangeNode::cMin) == e.get(other, BSRangeNode::cMin)
        && e.get(this, BSRangeNode::cMax) == e.get(other, BSRangeNode::cMax)
        && e.get(this, BSRangeNode::cCurrent) == e.get(other, BSRangeNode::cCurrent)
}

// Typed from 00c45440
// Translation incomplete: 00c45440 - the C++ exception-unwinding frame (FS:[0] chain, handler at 00f2e53f, state variable) is not translated
/// Allocate a default range node for deserialization.
pub fn fn_00c45440(e: &mut Engine) -> Ptr<BSRangeNode> {
    let block = engine_core::typed_call!(crate::crt::FAMILY, 0x00aa_13e0, crate::crt::ni_file::allocate(e,crate::word_as(BS_RANGE_NODE_SIZE)); registers BS_RANGE_NODE_SIZE).u32();
    if block == 0 {
        return Ptr::new(0);
    }
    typed_call!(
        FAMILY,
        0x00c4_50d0,
        bs_range_node_constructor(e, Ptr::new(block))
    )
}

// Typed from 00c454c0
/// Add minimum, maximum and current indices to the viewer.
pub fn bs_range_node_get_viewer_strings(e: &mut Engine, this: Ptr<BSRangeNode>, strings: Ptr) {
    engine_core::typed_call!(
        crate::nimain::FAMILY,
        0x00a5_ea70,
        crate::nimain::node::get_viewer_strings(e, crate::word_as(this), crate::word_as(strings))
    );
    e.with_stack(0x10, |e, slots| {
        let lines = [
            (MIN_LABEL, BSRangeNode::cMin, 0xc),
            (MAX_LABEL, BSRangeNode::cMax, 8),
            (CURRENT_LABEL, BSRangeNode::cCurrent, 4),
        ];
        for (label, field, offset) in lines {
            let value = u32::from(e.get(this, field));
            let text = engine_core::typed_call!(crate::nimain::FAMILY, 0x00a7_d410, crate::nimain::viewer_strings::u8_value(e,crate::word_as(label),crate::word_as(value)); registers label, value)
                .u32();
            let slot = slots.addr().wrapping_add(offset);
            e.mem.set_u32(slot, text);
            engine_core::typed_call!(crate::ai::FAMILY, 0x0096_a610, crate::ai::playercharacter_p4::fn_0096a610(e,crate::word_as(strings),crate::word_as(slot)));
        }
        let enabled = u32::from(e.get(this, BSRangeNode::bEnabled) != 0);
        let text = engine_core::typed_call!(crate::nimain::FAMILY, 0x00a7_d370, crate::nimain::viewer_strings::bool_value(e,crate::word_as(ENABLED_LABEL),crate::word_as(enabled)); registers ENABLED_LABEL, enabled)
            .u32();
        e.mem.set_u32(slots.addr(), text);
        engine_core::typed_call!(crate::ai::FAMILY, 0x0096_a610, crate::ai::playercharacter_p4::fn_0096a610(e,crate::word_as(strings),crate::word_as(slots)));
    });
}

// Typed from 00c45670
/// Scan backward over the numeric range suffix of the node name.
pub fn bs_range_node_parse_name_for_ranges(e: &mut Engine, this: Ptr<BSRangeNode>) {
    let name = e.mem.u32(this.addr().wrapping_add(8));
    let length = engine_core::typed_call!(crate::crt::FAMILY, 0x00ec_6130, crate::crt::string::strlen(e,crate::word_as(name)); registers name).u32();
    let mut back = 1u32;
    loop {
        let at = name.wrapping_add(length.wrapping_sub(back));
        let marker = (e.mem.i8(at) >= 0x30 && e.mem.i8(at) <= 0x39) || e.mem.i8(at) == 0x2d;
        if !marker || back > length {
            break;
        }
        back = back.wrapping_add(1);
    }
    let mut rest = name.wrapping_add(length.wrapping_sub(back)).wrapping_add(1);
    let mut low = 0i32;
    let mut high = 0xffi32;
    let dash = engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_7750,
        crate::crt::unplaced_b_g5::strstr(e, Ptr::new(rest), Ptr::new(DASH))
    )
    .addr();
    if dash != 0 {
        if dash != rest {
            low = engine_core::typed_call!(crate::crt::FAMILY, 0x00ec_a6d3, crate::crt::str2::atol(e,crate::word_as(rest)); registers rest).i32();
        }
        rest = dash.wrapping_add(1);
        if e.mem.u8(rest) != 0 {
            high = engine_core::typed_call!(crate::crt::FAMILY, 0x00ec_a6d3, crate::crt::str2::atol(e,crate::word_as(rest)); registers rest).i32();
        }
    } else if e.mem.u8(rest) != 0 {
        low = engine_core::typed_call!(crate::crt::FAMILY, 0x00ec_a6d3, crate::crt::str2::atol(e,crate::word_as(rest)); registers rest).i32();
        high = low;
    }
    let lower = if low < high { low } else { high };
    e.set(this, BSRangeNode::cMin, lower.to_le_bytes()[0]);
    let higher = if low > high { low } else { high };
    e.set(this, BSRangeNode::cMax, higher.to_le_bytes()[0]);
}

pub(super) fn registrations() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(
            0x00c4_5120,
            bs_range_node_create_clone(Ptr<BSRangeNode>, Ptr) -> Ptr<BSRangeNode>
        ),
        entry!(0x00c4_52c0, fn_00c452c0(Ptr<BSRangeNode>, Ptr) -> bool),
        entry!(
            0x00c4_52f0,
            bs_range_node_save_binary(Ptr<BSRangeNode>, Ptr)
        ),
        entry!(
            0x00c4_5380,
            bs_range_node_is_equal(Ptr<BSRangeNode>, Ptr<BSRangeNode>) -> bool
        ),
        entry!(0x00c4_5440, fn_00c45440()-> Ptr<BSRangeNode>),
        entry!(
            0x00c4_54c0,
            bs_range_node_get_viewer_strings(Ptr<BSRangeNode>, Ptr)
        ),
        entry!(
            0x00c4_5670,
            bs_range_node_parse_name_for_ranges(Ptr<BSRangeNode>)
        ),
        entry!(0x00c4_57d0, fn_00c457d0(Ptr)-> u32),
        entry!(
            0x00c4_50d0,
            bs_range_node_constructor(Ptr<BSRangeNode>) -> Ptr<BSRangeNode>
        ),
        entry!(
            0x00c4_55a0,
            bs_range_node_set_current(Ptr<BSRangeNode>, u8) -> bool
        ),
        entry!(
            0x00c4_51b0,
            bs_range_node_copy_members(Ptr<BSRangeNode>, Ptr<BSRangeNode>, Ptr)
        ),
        entry!(
            0x00c4_5220,
            bs_range_node_load_binary(Ptr<BSRangeNode>, Ptr)
        ),
        entry!(0x00c4_52a0, fn_00c452a0(Ptr<BSRangeNode>, Ptr)),
    ]
}
