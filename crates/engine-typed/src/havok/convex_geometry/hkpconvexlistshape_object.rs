use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const CHILD_PTRS_LABEL: u32 = 0x010c_c3a4;

const SHAPE_CLASS_RECORD: u32 = 0x0126_8940;

// Typed from 00d5e480
pub fn calc_content_statistics(e: &mut Engine, this: Ptr, collector: Ptr, _unused_0: u32) {
    let (this, collector) = (this.addr(), collector.addr());
    let capacity = e.mem.u32(this + 0x4c);
    if (capacity as i32) >= 0 || e.mem.u8(collector + 0x10) != 0 {
        let array = e.mem.u32(this + 0x44);
        let allocated = engine_core::typed_call!(crate::havok::FAMILY, 0x00d0_6f80, crate::havok::methods::hk_statistics_collector_get_allocated_size(e,crate::word_as(array),crate::word_as((capacity & 0x3fff_ffff).wrapping_mul(4))); registers array, (capacity & 0x3fff_ffff).wrapping_mul(4))
            .u32();
        let array = e.mem.u32(this + 0x44);
        let used = e.mem.u32(this + 0x48).wrapping_mul(4);
        e.vcall(
            collector,
            0x14,
            &args![3u32, CHILD_PTRS_LABEL, array, used, allocated],
        );
    }
    let mut index = 0u32;
    while (e.mem.u32(this + 0x48) as i32) > index as i32 {
        let array = e.mem.u32(this + 0x44);
        let child = e.mem.u32(array + 4 * index);
        e.vcall(collector, 0xc, &args![0u32, child, 0u32]);
        index = index.wrapping_add(1);
    }
    typed_call!(
        FAMILY,
        0x00c9_0360,
        crate::havok::entity_simulation::calc_content_statistics(
            e,
            Ptr::new(this),
            Ptr::new(collector),
            Ptr::new(SHAPE_CLASS_RECORD)
        )
    );
}
