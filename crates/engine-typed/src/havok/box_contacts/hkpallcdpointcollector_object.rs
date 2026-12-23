use super::{HkArrayBase, HkpAllCdPointCollector};
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
fn append_hit(e: &mut Engine, hits: Ptr<HkArrayBase>) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let size = e.get(hits, HkArrayBase::m_size);
    let capacity = e.get(hits, HkArrayBase::m_capacityAndFlags) & 0x3fff_ffff;
    if size as u32 == capacity {
        let allocator = e.mem.u32(router + 0x10);
        typed_call!(
            FAMILY,
            0x00c9_0940,
            crate::havok::world::reserve_more(e, Ptr::new(allocator), hits.cast(), HIT_SIZE as i32)
        );
    }
    let size = e.get(hits, HkArrayBase::m_size);
    let data = e.get(hits, HkArrayBase::m_data);
    let slot = (size as u32)
        .wrapping_mul(HIT_SIZE)
        .wrapping_add(data.addr());
    e.set(hits, HkArrayBase::m_size, size.wrapping_add(1));
    slot
}

fn copy_body(e: &mut Engine, hit: u32, body: u32, root_at: u32, keys_at: u32) {
    let mut root = body;
    let mut depth = 0i32;
    let mut parent = e.mem.u32(body + CD_BODY_PARENT);
    while parent != 0 {
        root = parent;
        parent = e.mem.u32(parent + CD_BODY_PARENT);
        depth += 1;
    }
    let own_key = e.mem.u32(body + CD_BODY_SHAPE_KEY);
    e.mem.set_u32(hit + root_at, root);
    e.mem.set_u32(hit + root_at + 4, own_key);

    e.mem.set_u32(hit + keys_at + 4 * depth as u32, 0xffff_ffff);
    let mut walker = body;
    for index in (0..depth).rev() {
        let key = e.mem.u32(walker + CD_BODY_SHAPE_KEY);
        e.mem.set_u32(hit + keys_at + 4 * index as u32, key);
        walker = e.mem.u32(walker + CD_BODY_PARENT);
    }
}

const CD_BODY_PARENT: u32 = 0x0c;

const CD_BODY_SHAPE_KEY: u32 = 0x04;

const HIT_SIZE: u32 = 0x70;

// Typed from 00cab970
pub fn hkp_all_cd_point_collector_add_cd_point(
    e: &mut Engine,
    this: Ptr<HkpAllCdPointCollector>,
    point: Ptr,
) {
    let hits = this.at(HkpAllCdPointCollector::m_hits);
    let hit = append_hit(e, hits);
    let contact = e.mem.bytes(point.addr(), 32);
    e.mem.write(hit, &contact);
    let body_a = e.mem.u32(point.addr() + 0x20);
    copy_body(e, hit, body_a, 0x20, 0x28);
    let body_b = e.mem.u32(point.addr() + 0x24);
    copy_body(e, hit, body_b, 0x48, 0x50);
}
