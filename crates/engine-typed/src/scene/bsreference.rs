//! `BSMain/bsreference.obj` (Xbox PDB source unit), subsystem `BSMain`: its functions in
//! FalloutNV.exe 1.4.0.525, typed.

use engine_core::prelude::*;

// Typed from 00c64b70
/// Register node references through the object base.
pub fn bs_node_references_register_streamables(e: &mut Engine, this: Ptr, stream: Ptr) -> u8 {
    engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::nimain::FAMILY,
        0x00a5_d2f0,
        crate::nimain::object::register_streamables(
            e,
            crate::word_as(this),
            crate::word_as(stream)
        )
    ))
    .u8()
}

/// The global memory manager (`011f6238`), its `Allocate` (`00aa3e40`, `thiscall`,
/// `(size)`) and `Deallocate` (`00aa4060`, `thiscall`, `(block)`).
const MEMORY_MANAGER: u32 = 0x011f_6238;
const MEMORY_MANAGER_ALLOCATE: u32 = 0x00aa_3e40;
const MEMORY_MANAGER_DEALLOCATE: u32 = 0x00aa_4060;
/// `BSStream`'s reference map (`+0x5C4`) and its lookup (`00853130`, `thiscall`, `(name,
/// &found)`).
const REFERENCE_MAP_OFFSET: u32 = 0x5c4;
/// `BSReference` (0xC bytes, vtable `010c1364`; its name, a memory-manager string, at +8).
const BS_REFERENCE_VTABLE: u32 = 0x010c_1364;
const BS_REFERENCE_SIZE: u32 = 0xc;
const NAME: u32 = 0x8;
/// `BSNodeReferences` (0x18 bytes, vtable `010c13f4`): an `NiTArray` at +8 (its vtable
/// `01069d84`; made by `0068ac40`, `thiscall`, `(max, grow_by)`; resized by `00c4c920`,
/// `thiscall`, `(count)`).
const BS_NODE_REFERENCES_VTABLE: u32 = 0x010c_13f4;
const BS_NODE_REFERENCES_SIZE: u32 = 0x18;
const NODE_ARRAY: u32 = 0x8;
const NODE_ARRAY_VTABLE: u32 = 0x0106_9d84;

// Typed from 00c64780
/// Release the old reference name before copying a replacement.
pub fn bs_reference_set_name(e: &mut Engine, this: Ptr, name: u32) {
    let old = e.mem.u32(this.addr().wrapping_add(NAME));
    e.call(MEMORY_MANAGER_DEALLOCATE, &args![MEMORY_MANAGER, old]);
    e.mem.set_u32(this.addr().wrapping_add(NAME), 0);
    if name == 0 {
        return;
    }
    let size = engine_core::typed_call!(crate::crt::FAMILY, 0x00ec_6130, crate::crt::string::strlen(e,crate::word_as(name)); registers name).u32().wrapping_add(1);
    let block = e
        .call(MEMORY_MANAGER_ALLOCATE, &args![MEMORY_MANAGER, size])
        .u32();
    e.mem.set_u32(this.addr().wrapping_add(NAME), block);
    if e.mem.u32(this.addr().wrapping_add(NAME)) != 0 {
        let copy = e.mem.u32(this.addr().wrapping_add(NAME));
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00ec_65a6,
            crate::crt::string_b::strcpy_s(
                e,
                crate::word_as(copy),
                crate::word_as(size),
                crate::word_as(name)
            )
        );
    }
}

// Typed from 00c64810
// Translation incomplete: 00c64810 - the C++ exception-unwinding frame (FS:[0] chain, handler at 00f3054f, state variable) is not translated
/// Construct an empty reference for stream loading.
pub fn fn_00c64810(e: &mut Engine) -> u32 {
    let block = engine_core::typed_call!(crate::crt::FAMILY, 0x00aa_13e0, crate::crt::ni_file::allocate(e,crate::word_as(BS_REFERENCE_SIZE)); registers BS_REFERENCE_SIZE).u32();
    if block == 0 {
        return 0;
    }
    engine_core::typed_call!(
        crate::nimain::FAMILY,
        0x00a5_d3a0,
        crate::nimain::object::construct(e, crate::word_as(block))
    );
    e.mem.set_u32(block, BS_REFERENCE_VTABLE);
    e.mem.set_u32(block.wrapping_add(NAME), 0);
    block
}

// Typed from 00c648a0
/// Load the reference name as a stream string after base data.
pub fn bs_reference_load_binary(e: &mut Engine, this: Ptr, stream: u32) {
    engine_core::typed_call!(
        crate::nimain::FAMILY,
        0x00a5_d610,
        crate::nimain::object::load_binary(e, crate::word_as(this), crate::word_as(stream))
    );
    engine_core::typed_call!(
        crate::nimain::FAMILY,
        0x00a6_4ce0,
        crate::nimain::stream::load_c_string(
            e,
            crate::word_as(stream),
            crate::word_as(this.addr().wrapping_add(NAME))
        )
    );
    let name = e.mem.u32(this.addr().wrapping_add(NAME));
    let found = e.with_stack(4, |e, found| {
        e.mem.set_u32(found.addr(), 0);
        let map_slot = stream.wrapping_add(REFERENCE_MAP_OFFSET);
        if e.mem.u32(map_slot) != 0 && name != 0 {
            let map = e.mem.u32(map_slot);
            engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x0085_3130,
                crate::dispatch::refs::map_lookup(
                    e,
                    crate::word_as(map),
                    crate::word_as(name),
                    crate::word_as(found)
                )
            );
        }
        e.mem.u32(found.addr())
    });
    if found != 0 {
        e.vcall(stream, 0x28, &args![found]);
    }
}

// Typed from 00c64930
/// Consume the link stream argument without resolving anything.
pub fn fn_00c64930(_e: &mut Engine, _this: Ptr, _unused_1: u32) {}

// Typed from 00c64940
/// Accept reference registration unconditionally.
pub fn fn_00c64940(_e: &mut Engine, _this: Ptr, _unused_1: u32) -> bool {
    true
}

// Typed from 00c64950
/// Save the reference name as a null-terminated string.
pub fn bs_reference_save_binary(e: &mut Engine, this: Ptr, stream: u32) {
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x00a8_9af0,
        crate::scene::helpers::nothing(e, crate::word_as(this), crate::word_as(stream))
    );
    let name = e.mem.u32(this.addr().wrapping_add(NAME));
    engine_core::typed_call!(
        crate::nimain::FAMILY,
        0x00a6_4160,
        crate::nimain::stream::save_c_string(e, crate::word_as(stream), name)
    );
}

// Typed from 00c64980
/// Require two present names matching without regard to case after base equality.
pub fn bs_reference_is_equal(e: &mut Engine, this: Ptr, other: u32) -> bool {
    if engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::nimain::FAMILY,
        0x00a5_d470,
        crate::nimain::object::is_equal(e, crate::word_as(this), crate::word_as(other))
    ))
    .u8()
        == 0
    {
        return false;
    }
    let mine_slot = this.addr().wrapping_add(NAME);
    let theirs_slot = other.wrapping_add(NAME);
    if e.mem.u32(mine_slot) == 0 || e.mem.u32(theirs_slot) == 0 {
        return false;
    }
    let theirs = e.mem.u32(theirs_slot);
    let mine = e.mem.u32(mine_slot);
    engine_core::typed_call!(crate::crt::FAMILY, 0x00ec_68e4, crate::crt::string::stricmp(e,crate::word_as(mine),crate::word_as(theirs)); registers mine, theirs).u32() == 0
}

// Typed from 00c649f0
// Translation incomplete: 00c649f0 - the C++ exception-unwinding frame (FS:[0] chain, handler at 00f30581, state variable) is not translated
/// Construct the node reference collection for deserialization.
pub fn fn_00c649f0(e: &mut Engine) -> u32 {
    let block = engine_core::typed_call!(crate::crt::FAMILY, 0x00aa_13e0, crate::crt::ni_file::allocate(e,crate::word_as(BS_NODE_REFERENCES_SIZE)); registers BS_NODE_REFERENCES_SIZE).u32();
    if block == 0 {
        return 0;
    }
    engine_core::typed_call!(
        crate::nimain::FAMILY,
        0x00a5_d3a0,
        crate::nimain::object::construct(e, crate::word_as(block))
    );
    e.mem.set_u32(block, BS_NODE_REFERENCES_VTABLE);
    let array = block.wrapping_add(NODE_ARRAY);
    engine_core::typed_call!(
        crate::magic::FAMILY,
        0x0068_ac40,
        crate::magic::methods::construct_3(
            e,
            crate::word_as(array),
            crate::word_as(0u32),
            crate::word_as(1u32)
        )
    );
    e.mem.set_u32(array, NODE_ARRAY_VTABLE);
    block
}

// Typed from 00c64aa0
/// Read the list of link IDs after the object header.
pub fn bs_node_references_load_binary(e: &mut Engine, this: Ptr, stream: u32) {
    engine_core::typed_call!(
        crate::nimain::FAMILY,
        0x00a5_d610,
        crate::nimain::object::load_binary(e, crate::word_as(this), crate::word_as(stream))
    );
    engine_core::typed_call!(
        crate::nimain::FAMILY,
        0x00a6_4670,
        crate::nimain::stream::read_multiple_link_ids(e, crate::word_as(stream))
    );
}

// Typed from 00c64ad0
/// Size the reference array from the pending links and resolve them.
pub fn bs_node_references_link_object(e: &mut Engine, this: Ptr, stream: u32) {
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x00a8_9af0,
        crate::scene::helpers::nothing(e, crate::word_as(this), crate::word_as(stream))
    );
    let count = engine_core::typed_call!(
        crate::nimain::FAMILY,
        0x00a6_3460,
        crate::nimain::stream::get_number_of_link_ids(e, crate::word_as(stream))
    );
    if count == 0 {
        return;
    }
    engine_core::typed_call!(
        crate::geometry::FAMILY,
        0x00c4_c920,
        crate::geometry::polygon::resize(
            e,
            crate::word_as(this.addr().wrapping_add(NODE_ARRAY)),
            crate::word_as(count)
        )
    );
    let pairs = count >> 1;
    let mut index = 0u32;
    while index < pairs {
        let parent = engine_core::typed_call!(
            crate::nimain::FAMILY,
            0x00a6_3430,
            crate::nimain::stream::get_object_from_link_id(e, crate::word_as(stream))
        );
        let child = engine_core::typed_call!(
            crate::nimain::FAMILY,
            0x00a6_3430,
            crate::nimain::stream::get_object_from_link_id(e, crate::word_as(stream))
        );
        if parent != 0 && child != 0 {
            e.vcall(parent, 0xdc, &args![child, 0u32]);
        }
        index = index.wrapping_add(1);
    }
}

// Typed from 00c64b90
/// Write twice the reference count before serializing links.
pub fn bs_node_references_save_binary(e: &mut Engine, this: Ptr, stream: u32) {
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x00a8_9af0,
        crate::scene::helpers::nothing(e, crate::word_as(this), crate::word_as(stream))
    );
    let count = u32::from(e.mem.u16(this.addr().wrapping_add(0x14)));
    e.with_stack(4, |e, word| {
        e.mem.set_u32(word.addr(), count << 1);
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0044_adf0,
            crate::cell_refs::lifecycle::ni_stream_save_binary_u32(
                e,
                crate::word_as(stream),
                crate::word_as(word)
            )
        );
    });
    let mut index = 0u32;
    while index < count {
        let base = e.mem.u32(this.addr().wrapping_add(0xc));
        let entry = e.mem.u32(base.wrapping_add(index.wrapping_mul(4)));
        if entry != 0 {
            let linked = e.mem.u32(entry.wrapping_add(0x18));
            e.vcall(stream, 0x30, &args![linked]);
            e.vcall(stream, 0x30, &args![entry]);
        }
        index = index.wrapping_add(1);
    }
}

pub(super) fn registrations() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00c6_4b70, bs_node_references_register_streamables(Ptr, Ptr)-> u8),
        entry!(0x00c6_4780, bs_reference_set_name(Ptr, u32)),
        entry!(0x00c6_4810, fn_00c64810()-> u32),
        entry!(0x00c6_48a0, bs_reference_load_binary(Ptr, u32)),
        entry!(0x00c6_4930, fn_00c64930(Ptr, u32)),
        entry!(0x00c6_4940, fn_00c64940(Ptr, u32)-> bool),
        entry!(0x00c6_4950, bs_reference_save_binary(Ptr, u32)),
        entry!(0x00c6_4980, bs_reference_is_equal(Ptr, u32)-> bool),
        entry!(0x00c6_49f0, fn_00c649f0()-> u32),
        entry!(0x00c6_4aa0, bs_node_references_load_binary(Ptr, u32)),
        entry!(0x00c6_4ad0, bs_node_references_link_object(Ptr, u32)),
        entry!(0x00c6_4b90, bs_node_references_save_binary(Ptr, u32)),
    ]
}
