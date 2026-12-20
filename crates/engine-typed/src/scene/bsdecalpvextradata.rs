//! `BSMain/bsdecalpvextradata.obj` (Xbox PDB source unit), subsystem `BSMain`: its functions in
//! FalloutNV.exe 1.4.0.525, typed.

use super::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;

// Typed from 00c644b0
/// Route decal vector linking through the extra data link stub.
pub fn fn_00c644b0(e: &mut Engine, this: Ptr, stream: Ptr) {
    engine_core::typed_call!(
        crate::animation::FAMILY,
        0x00a9_af00,
        crate::animation::forwarding::ni_text_key_extra_data_link_object(
            e,
            crate::word_as(this),
            crate::word_as(stream)
        )
    );
}

// Typed from 00c64600
/// Return the decal vector descriptor at 0x012043d4.
pub fn fn_00c64600(_e: &mut Engine, _this: Ptr) -> u32 {
    0x0120_43d4
}

const CREATE_SETUP_ARGUMENT: u32 = 0x011f_49e0;
/// The memory manager (`011f6238`) with its allocate (`00aa3e40`) and free (`00aa4060`),
/// both `thiscall` with one stack word.
const MEMORY_MANAGER: u32 = 0x011f_6238;
const MEMORY_MANAGER_ALLOCATE: u32 = 0x00aa_3e40;
const MEMORY_MANAGER_FREE: u32 = 0x00aa_4060;
/// The virtual tables: the class's (`010c38ac`) and the base extra data class's
/// (`010a0d24`).
const DECAL_PLACEMENT_VECTOR_VTABLE: u32 = 0x010c_38ac;
const BASE_VTABLE: u32 = 0x010a_0d24;
/// The size of a decal placement group (0xC4 bytes).
const GROUP_SIZE: u32 = 0xc4;

crate::image! {
    /// `BSDecalPlacementVectorExtraData` (Xbox PDB), 0x40 bytes.
    pub struct BSDecalPlacementVectorExtraData / BSDecalPlacementVectorExtraDataImage: 0x40 {
0x0 reserved_0: [u8; 16],
0x10 usGroupCount: u16,
0x12 reserved_12: [u8; 2],
0x14 pDecalPlacementGroups: u32,
0x18 reserved_18: [u8; 40],
}
}

/// A new decal placement group: 0xC4 bytes from the memory manager, constructed
/// (`00c64640`) when the allocation succeeded; null otherwise.
fn new_group(e: &mut Engine) -> u32 {
    let block = e
        .call(MEMORY_MANAGER_ALLOCATE, &args![MEMORY_MANAGER, GROUP_SIZE])
        .u32();
    if block == 0 {
        return 0;
    }
    engine_core::typed_call!(
        crate::geometry::FAMILY, 0x00c6_4640,
        crate::geometry::polygon::decal_group(e,
            crate::word_as(block)
        ); registers block
    )
    .u32()
}

// Typed from 00c63b40
// Translation incomplete: 00c63b40 - the compiler's exception frame (FS:[0] unwind states) is not translated
/// Release the placement vector groups during teardown.
pub fn fn_00c63b40(e: &mut Engine, this: Ptr) {
    let object = this.addr();
    e.mem.set_u32(object, DECAL_PLACEMENT_VECTOR_VTABLE);
    for index in 0..8 {
        let slot = object + 0x14 + 4 * index;
        if e.mem.u32(slot) != 0 {
            let group = e.mem.u32(slot);
            e.call(MEMORY_MANAGER_FREE, &args![MEMORY_MANAGER, group]);
        }
        e.mem.set_u32(slot, 0);
    }
    engine_core::typed_call!(
        crate::geometry::FAMILY,
        0x00c6_4710,
        crate::geometry::polygon::clear_list(e, crate::word_as(object + 0x34))
    );
    e.mem.set_u32(object, BASE_VTABLE);
    engine_core::typed_call!(
        crate::nimain::FAMILY,
        0x00a7_b300,
        crate::nimain::extra_data::destruct(e, crate::word_as(this))
    );
}

// Typed from 00c64610
/// Destroy the decal data and optionally release the allocation.
pub fn bs_decal_placement_vector_extra_data_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    typed_call!(FAMILY, 0x00c6_3b40, fn_00c63b40(e, this));
    if flags & 1 != 0 {
        engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00aa_1460,
            crate::crt::ni_file::free_sized(e, crate::word_as(this), crate::word_as(0x40u32))
        );
    }
    this
}

// Typed from 00c640f0
// Translation incomplete: 00c640f0 - the compiler's exception frame (FS:[0] unwind states) is not translated
/// Copy placement vector groups into the destination record.
pub fn bs_decal_placement_vector_extra_data_copy_members(
    e: &mut Engine,
    this: Ptr<BSDecalPlacementVectorExtraData>,
    clone: Ptr<BSDecalPlacementVectorExtraData>,
    cloning: Ptr,
) {
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a9_9c40,
        crate::dispatch::lifecycle::ni_extra_data_update_extra_data_copy_members(
            e,
            crate::word_as(this),
            crate::word_as(clone),
            crate::word_as(cloning)
        )
    );
    let count = e.get(this, BSDecalPlacementVectorExtraData::usGroupCount);
    e.set(clone, BSDecalPlacementVectorExtraData::usGroupCount, count);
    let mut index = 0i32;
    while index < i32::from(e.get(this, BSDecalPlacementVectorExtraData::usGroupCount)) {
        let offset = 0x14 + 4 * index as u32;
        let group = new_group(e);
        e.mem.set_u32(clone.addr() + offset, group);
        let source = e.mem.u32(this.addr() + offset);
        let target = e.mem.u32(clone.addr() + offset);
        let points = e.mem.u16(source);
        e.mem.set_u16(target, points);
        let mut point = 0i32;
        while point < i32::from(e.mem.u16(e.mem.u32(this.addr() + offset))) {
            for base in [0x4u32, 0x64] {
                let source = e.mem.u32(this.addr() + offset);
                let target = e.mem.u32(clone.addr() + offset);
                let at = base.wrapping_add((point as u32).wrapping_mul(12));
                for word in 0..3 {
                    let value = e.mem.u32(source.wrapping_add(at + 4 * word));
                    e.mem.set_u32(target.wrapping_add(at + 4 * word), value);
                }
            }
            point += 1;
        }
        index += 1;
    }
}

// Typed from 00c64060
// Translation incomplete: 00c64060 - the compiler's exception frame (FS:[0] unwind states) is not translated
/// Initialize a 64-byte decal data clone with zero groups.
pub fn bs_decal_placement_vector_extra_data_create_clone(
    e: &mut Engine,
    this: Ptr<BSDecalPlacementVectorExtraData>,
    cloning: Ptr,
) -> Ptr<BSDecalPlacementVectorExtraData> {
    let block = engine_core::typed_call!(crate::crt::FAMILY, 0x00aa_13e0, crate::crt::ni_file::allocate(e,crate::word_as(0x40u32)); registers 0x40u32).u32();
    let clone = if block == 0 {
        0
    } else {
        engine_core::typed_call!(
            crate::geometry::FAMILY, 0x00c6_3ab0,
            crate::geometry::polygon::decal_data(e,
                crate::word_as(block),
                crate::word_as(0u32)
            ); registers block, 0u32
        )
        .u32()
    };
    let clone = Ptr::new(clone);
    typed_call!(
        FAMILY,
        0x00c6_40f0,
        bs_decal_placement_vector_extra_data_copy_members(e, this, clone, cloning)
    );
    clone
}

// Typed from 00c64270
// Translation incomplete: 00c64270 - the compiler's exception frame (FS:[0] unwind states) is not translated
/// Read a 16-bit group count and load each placement group.
pub fn bs_decal_placement_vector_extra_data_load_binary(
    e: &mut Engine,
    this: Ptr<BSDecalPlacementVectorExtraData>,
    stream: Ptr,
) {
    engine_core::typed_call!(
        crate::nimain::FAMILY,
        0x00a9_9d30,
        crate::nimain::float_extra_data::load_binary(
            e,
            crate::word_as(this),
            crate::word_as(stream)
        )
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a3_0370,
        crate::dispatch::object_callbacks::ni_stream_update(
            e,
            crate::word_as(stream),
            crate::word_as(this.addr() + 0x10)
        )
    );
    let mut index = 0i32;
    while index < i32::from(e.get(this, BSDecalPlacementVectorExtraData::usGroupCount)) {
        let offset = 0x14 + 4 * index as u32;
        let group = new_group(e);
        e.mem.set_u32(this.addr() + offset, group);
        let group = e.mem.u32(this.addr() + offset);
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00a3_0370,
            crate::dispatch::object_callbacks::ni_stream_update(
                e,
                crate::word_as(stream),
                crate::word_as(group)
            )
        );
        let group = e.mem.u32(this.addr() + offset);
        let count = u32::from(e.mem.u16(group));
        let group = e.mem.u32(this.addr() + offset);
        engine_core::typed_call!(
            crate::animation::FAMILY,
            0x00a4_1770,
            crate::animation::morph_data::stream_read_floats(
                e,
                crate::word_as(stream),
                crate::word_as(group.wrapping_add(4)),
                crate::word_as(count.wrapping_mul(3))
            )
        );
        let group = e.mem.u32(this.addr() + offset);
        let count = u32::from(e.mem.u16(group));
        let group = e.mem.u32(this.addr() + offset);
        engine_core::typed_call!(
            crate::animation::FAMILY,
            0x00a4_1770,
            crate::animation::morph_data::stream_read_floats(
                e,
                crate::word_as(stream),
                crate::word_as(group.wrapping_add(0x64)),
                crate::word_as(count.wrapping_mul(3))
            )
        );
        index += 1;
    }
}

// Typed from 00c64530
// Translation incomplete: 00c64530 - the compiler's exception frame (FS:[0] unwind states) is not translated
/// Allocate a default placement vector record for the factory.
pub fn fn_00c64530(e: &mut Engine) -> Ptr {
    let block = engine_core::typed_call!(crate::crt::FAMILY, 0x00aa_13e0, crate::crt::ni_file::allocate(e,crate::word_as(0x40u32)); registers 0x40u32).u32();
    let object = if block == 0 {
        0
    } else {
        engine_core::typed_call!(
            crate::geometry::FAMILY, 0x00c6_3ab0,
            crate::geometry::polygon::decal_data(e,
                crate::word_as(block),
                crate::word_as(0u32)
            ); registers block, 0u32
        )
        .u32()
    };
    engine_core::typed_call!(
        crate::nimain::FAMILY,
        0x00a5_b950,
        crate::nimain::object_net::set_name(
            e,
            crate::word_as(object),
            crate::word_as(CREATE_SETUP_ARGUMENT)
        )
    );
    Ptr::new(object)
}

const CLASS_NAME_RECORD: u32 = 0x011f_4428;

// Typed from 00c643d0
/// Write the group count followed by the placement groups.
pub fn bs_decal_placement_vector_extra_data_save_binary(
    e: &mut Engine,
    this: Ptr<BSDecalPlacementVectorExtraData>,
    stream: Ptr,
) {
    engine_core::typed_call!(
        crate::nimain::FAMILY,
        0x00a9_a4e0,
        crate::nimain::float_extra_data::save_binary(
            e,
            crate::word_as(this),
            crate::word_as(stream)
        )
    );
    engine_core::typed_call!(
        crate::scene::FAMILY,
        0x00a3_03a0,
        crate::scene::bsfurnituremarker::ni_stream_save_binary_unsigned_short(
            e,
            crate::word_as(stream),
            crate::word_as(this.addr() + 0x10)
        )
    );
    let mut index = 0i32;
    while index < i32::from(e.get(this, BSDecalPlacementVectorExtraData::usGroupCount)) {
        let slot = this.addr() + 0x14 + 4 * index as u32;
        let group = e.mem.u32(slot);
        engine_core::typed_call!(
            crate::scene::FAMILY,
            0x00a3_03a0,
            crate::scene::bsfurnituremarker::ni_stream_save_binary_unsigned_short(
                e,
                crate::word_as(stream),
                crate::word_as(group)
            )
        );
        let group = e.mem.u32(slot);
        let vertices = u32::from(e.mem.u16(group));
        let group = e.mem.u32(slot);
        engine_core::typed_call!(
            crate::animation::FAMILY,
            0x00a4_17b0,
            crate::animation::morph_data::stream_write_floats(
                e,
                crate::word_as(stream),
                crate::word_as(group + 4),
                crate::word_as(vertices.wrapping_mul(3))
            )
        );
        let group = e.mem.u32(slot);
        let vertices = u32::from(e.mem.u16(group));
        let group = e.mem.u32(slot);
        engine_core::typed_call!(
            crate::animation::FAMILY,
            0x00a4_17b0,
            crate::animation::morph_data::stream_write_floats(
                e,
                crate::word_as(stream),
                crate::word_as(group + 0x64),
                crate::word_as(vertices.wrapping_mul(3))
            )
        );
        index += 1;
    }
}

// Typed from 00c644d0
/// Preserve the comparison result byte from the shared routine.
pub fn fn_00c644d0(e: &mut Engine, this: Ptr, other: Ptr) -> u8 {
    engine_core::typed_call!(
        crate::nimain::FAMILY,
        0x00a7_42a0,
        crate::nimain::string_extra_data::is_equal(e, crate::word_as(this), crate::word_as(other)); registers this, other
    )
    .u8()
}

// Typed from 00c64500
/// Invert the shared registration result for decal vector data.
pub fn fn_00c64500(e: &mut Engine, this: Ptr, stream: Ptr) -> u32 {
    let registered = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::nimain::FAMILY,
        0x00a8_9ae0,
        crate::nimain::binary_extra_data::register_streamables(
            e,
            crate::word_as(this),
            crate::word_as(stream)
        )
    ))
    .u8();
    u32::from(registered == 0)
}

// Typed from 00c645c0
/// Append the name from the record at 0x011f4428 to the viewer strings.
pub fn bs_decal_placement_vector_extra_data_get_viewer_strings(
    e: &mut Engine,
    this: Ptr,
    strings: Ptr,
) {
    engine_core::typed_call!(
        crate::nimain::FAMILY,
        0x00a9_9d70,
        crate::nimain::integer_extra_data::get_viewer_strings(
            e,
            crate::word_as(this),
            crate::word_as(strings)
        )
    );
    let class_name = e.global::<u32>(CLASS_NAME_RECORD);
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

pub(super) fn registrations() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(
            0x00c6_43d0,
            bs_decal_placement_vector_extra_data_save_binary(
                Ptr<BSDecalPlacementVectorExtraData>,
                Ptr,
            )
        ),
        entry!(0x00c6_44d0, fn_00c644d0(Ptr, Ptr)-> u8),
        entry!(0x00c6_4500, fn_00c64500(Ptr, Ptr)-> u32),
        entry!(
            0x00c6_45c0,
            bs_decal_placement_vector_extra_data_get_viewer_strings(Ptr, Ptr)
        ),
        entry!(0x00c6_4600, fn_00c64600(Ptr)-> u32),
        entry!(0x00c6_44b0, fn_00c644b0(Ptr, Ptr)),
        entry!(0x00c6_3b40, fn_00c63b40(Ptr)),
        entry!(0x00c6_4610, bs_decal_placement_vector_extra_data_scalar_deleting_destructor(Ptr, u32)-> Ptr),
        entry!(
            0x00c6_40f0,
            bs_decal_placement_vector_extra_data_copy_members(
                Ptr<BSDecalPlacementVectorExtraData>,
                Ptr<BSDecalPlacementVectorExtraData>,
                Ptr,
            )
        ),
        entry!(
            0x00c6_4060,
            bs_decal_placement_vector_extra_data_create_clone(
                Ptr<BSDecalPlacementVectorExtraData>,
                Ptr,
            ) -> Ptr<
                BSDecalPlacementVectorExtraData,
            >
        ),
        entry!(
            0x00c6_4270,
            bs_decal_placement_vector_extra_data_load_binary(
                Ptr<BSDecalPlacementVectorExtraData>,
                Ptr,
            )
        ),
        entry!(0x00c6_4530, fn_00c64530()-> Ptr),
    ]
}
