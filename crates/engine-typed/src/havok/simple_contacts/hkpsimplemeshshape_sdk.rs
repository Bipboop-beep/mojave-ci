use engine_core::prelude::*;

const MATERIAL_IDS_NAME: u32 = 0x010e_ba18;

const SHAPE_COLLECTION_CLASS: u32 = 0x0126_9198;

const TRIANGLES_NAME: u32 = 0x0101_ebc4;

const VERTICES_NAME: u32 = 0x010e_ba24;

// Typed from 00e3c4e0
pub fn hkp_simple_mesh_shape_calc_content_statistics(
    e: &mut Engine,
    this: Ptr,
    collector: Ptr,
    _unused_2: u32,
) {
    let base = this.addr();
    let verbose = e.mem.u8(collector.addr() + 0x10) != 0;
    // (offset of the array, name, element shift); the size and capacity word follow the data.
    let chunks = [
        (0x18u32, VERTICES_NAME, 4u32),
        (0x24, TRIANGLES_NAME, 4),
        (0x30, MATERIAL_IDS_NAME, 0),
    ];
    for (data_at, name, shift) in chunks {
        let (size_at, capacity_at) = (data_at + 4, data_at + 8);
        let capacity = e.mem.u32(base + capacity_at);
        if (capacity as i32) < 0 && !verbose {
            continue;
        }
        let data = e.mem.u32(base + data_at);
        let allocated = engine_core::typed_call!(crate::havok::FAMILY, 0x00d0_6f80, crate::havok::methods::hk_statistics_collector_get_allocated_size(e,crate::word_as(data),crate::word_as((capacity & 0x3fff_ffff) << shift)); registers data, (capacity & 0x3fff_ffff) << shift)
            .u32();
        let used = e.mem.u32(base + size_at) << shift;
        e.vcall(
            collector.addr(),
            0x14,
            &args![3u32, name, data, used, allocated],
        );
    }
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d2_13e0,
        crate::havok::lifecycle::hkp_shape_collection_calc_content_statistics(
            e,
            crate::word_as(this),
            crate::word_as(collector),
            crate::word_as(SHAPE_COLLECTION_CLASS)
        )
    );
}
