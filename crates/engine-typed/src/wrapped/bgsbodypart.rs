use engine_core::prelude::*;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

// Typed from 005e4810
/// `BSDismemberSkinInstance::SetBodyPartEnabled`: shows or hides one body part's partitions.
pub fn bs_dismember_skin_instance_set_body_part_enabled(
    e: &mut Engine,
    this: Ptr,
    part: u16,
    enabled: u8,
) {
    let base = this.addr();
    // BSDismemberSkinInstance::bVisiblePartitions (Xbox PDB) +0x3C
    e.mem.set_u8(base + 0x3c, 0);
    let mut index = 0u32;
    // uiPartitionDataArraySize (Xbox PDB) +0x34
    while index < e.mem.u32(base + 0x34) {
        // pPartitionDataArray (Xbox PDB) +0x38: 4-byte PartitionData
        // (bEnabled +0, usBodyPartNum +2).
        let partition = e.mem.u32(base + 0x38).wrapping_add(index.wrapping_mul(4));
        if e.mem.u16(partition + 2) == part {
            e.mem.set_u8(partition, enabled);
        }
        let partition = e.mem.u32(base + 0x38).wrapping_add(index.wrapping_mul(4));
        let visible = e.mem.u8(base + 0x3c) | e.mem.u8(partition);
        e.mem.set_u8(base + 0x3c, visible);
        index += 1;
    }
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![entry!(
        0x005e_4810,
        bs_dismember_skin_instance_set_body_part_enabled(Ptr, u16, u8)
    )]
}
