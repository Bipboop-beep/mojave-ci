use crate::havok::world_queries::HkpCharacterProxy;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const ROOT_CD_POINT_SIZE: u32 = 0x70;

fn copy_bytes(e: &mut Engine, dst: u32, src: u32, n: u32) {
    let bytes = e.mem.bytes(src, n);
    e.mem.write(dst, &bytes);
}

fn collidable_owner(e: &Engine, collidable: u32, kind: u8) -> u32 {
    if e.mem.u8(collidable + 0x18) == kind {
        collidable.wrapping_add(e.mem.i8(collidable + 0x10) as i32 as u32)
    } else {
        0
    }
}

fn find_pointer(e: &Engine, array: u32, value: u32) -> i32 {
    let size = e.mem.i32(array + 4);
    let data = e.mem.u32(array);
    (0..size)
        .find(|i| e.mem.u32(data.wrapping_add(4 * *i as u32)) == value)
        .unwrap_or(-1)
}

fn copy_points(e: &mut Engine, dst: u32, src: u32, bytes: u32) {
    let mut done = 0;
    while done < bytes {
        let chunk = e.mem.u64(src.wrapping_add(done));
        e.mem.set_u64(dst.wrapping_add(done), chunk);
        done += 8;
    }
}

const CAPACITY_MASK: u32 = 0x3fff_ffff;

const NO_STORAGE: u32 = 0x8000_0000;

fn push_pointer(e: &mut Engine, array: u32, value: u32) {
    reserve_more_if_full(e, array, 4);
    let size = e.mem.u32(array + 4);
    let data = e.mem.u32(array);
    e.mem
        .set_u32(data.wrapping_add(size.wrapping_mul(4)), value);
    e.mem.set_u32(array + 4, size.wrapping_add(1));
}

fn reserve_more_if_full(e: &mut Engine, array: u32, element_size: u32) {
    let router = memory_router(e);
    let capacity = e.mem.u32(array + 8) & CAPACITY_MASK;
    if e.mem.u32(array + 4) == capacity {
        let allocator = e.mem.u32(router + 0x10);
        typed_call!(
            FAMILY,
            0x00c9_0940,
            crate::havok::world::reserve_more(
                e,
                Ptr::new(allocator),
                Ptr::new(array),
                element_size as i32
            )
        );
    }
}

fn memory_router(e: &mut Engine) -> u32 {
    typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e))
}

const FAR_DISTANCE: u32 = 0x0104_da48;

const NEAREST_LIMIT: u32 = 0x0105_6528;

fn append_point(e: &mut Engine, proxy: u32, point: u32) {
    reserve_more_if_full(e, proxy + 0x74, ROOT_CD_POINT_SIZE);
    let size = e.mem.u32(proxy + 0x78);
    let data = e.mem.u32(proxy + 0x74);
    let slot = size.wrapping_mul(ROOT_CD_POINT_SIZE).wrapping_add(data);
    if slot != 0 {
        copy_bytes(e, slot, point, ROOT_CD_POINT_SIZE);
    }
    e.mem.set_u32(proxy + 0x78, size.wrapping_add(1));
}

fn prune_close_points(e: &mut Engine, this: Ptr<HkpCharacterProxy>) {
    let me = this.addr();
    let mut i = e.mem.i32(me + 0x78).wrapping_sub(1);
    let mut offset = (i as u32).wrapping_mul(ROOT_CD_POINT_SIZE);
    while i > 0 {
        let next = i - 1;
        let mut j = next;
        let mut other_offset = offset.wrapping_sub(ROOT_CD_POINT_SIZE);
        while j >= 0 {
            let data = e.mem.u32(me + 0x74);
            let distance = typed_call!(
                FAMILY,
                0x00ca_fd90,
                crate::havok::world_queries::measure_contact_separation(
                    e,
                    this.cast(),
                    Ptr::<()>::new(data.wrapping_add(offset)),
                    Ptr::<()>::new(data.wrapping_add(other_offset))
                )
            );
            let tenth: f64 = e.global(DOUBLE_TENTH);
            if (distance as f64) < tenth {
                let data = e.mem.u32(me + 0x74);
                engine_core::typed_call!(crate::havok::FAMILY, 0x00ca_d4c0, crate::havok::proxy_integration::hkpcharacterproxy_request::notify_listeners_at_slot_12(e,crate::word_as(this),crate::word_as(Ptr::<()>::new(data.wrapping_add(offset)))));
                let size = e.mem.i32(me + 0x78).wrapping_sub(1);
                e.mem.set_i32(me + 0x78, size);
                if size != i {
                    let data = e.mem.u32(me + 0x74);
                    let last = data.wrapping_add((size as u32).wrapping_mul(ROOT_CD_POINT_SIZE));
                    copy_points(e, data.wrapping_add(offset), last, ROOT_CD_POINT_SIZE);
                }
                break;
            }
            j -= 1;
            other_offset = other_offset.wrapping_sub(ROOT_CD_POINT_SIZE);
        }
        i = next;
        offset = offset.wrapping_sub(ROOT_CD_POINT_SIZE);
    }
}

fn rebuild_owner_lists(e: &mut Engine, this: Ptr<HkpCharacterProxy>, keep: bool) {
    let me = this.addr();
    let mut index = 0i32;
    let mut offset = 0u32;
    if e.mem.i32(me + 0x78) <= 0 {
        return;
    }
    loop {
        let entry = e.mem.u32(me + 0x74).wrapping_add(offset);
        let collidable = e.mem.u32(entry + 0x48);
        let body = collidable_owner(e, collidable, 1);
        if body != 0 && find_pointer(e, me + 0x8c, body) == -1 {
            if !keep {
                engine_core::typed_call!(crate::havok::FAMILY, 0x00c9_c5b0, crate::havok::entity_lifecycle::hkpentity_sdk::listener_add_makes_the_block_and_reuses_null_entries(e,crate::word_as(Ptr::<()>::new(body)),crate::word_as(me + 8)));
            }
            push_pointer(e, me + 0x8c, body);
        }
        let entry = e.mem.u32(me + 0x74).wrapping_add(offset);
        let collidable = e.mem.u32(entry + 0x48);
        let phantom = collidable_owner(e, collidable, 2);
        if phantom != 0 && find_pointer(e, me + 0x98, phantom) == -1 {
            if !keep {
                typed_call!(
                    FAMILY,
                    0x00d0_7da0,
                    crate::havok::components::hkpphantom_update_array_reserve_more(
                        e,
                        Ptr::new(phantom),
                        me + 0xc
                    )
                );
            }
            push_pointer(e, me + 0x98, phantom);
        }
        index += 1;
        offset = offset.wrapping_add(ROOT_CD_POINT_SIZE);
        if index >= e.mem.i32(me + 0x78) {
            break;
        }
    }
}

fn stack_allocate(e: &mut Engine, bytes: u32) -> u32 {
    let router = memory_router(e);
    let top = e.mem.u32(router);
    e.mem.set_u32(
        router,
        top.wrapping_add(bytes.wrapping_add(0x7f) & 0xffff_ff80),
    );
    top
}

const DOUBLE_TENTH: u32 = 0x0101_ffa0;

// Typed from 00caf4d0
pub fn hkp_character_proxy_update_manifold(
    e: &mut Engine,
    this: Ptr<HkpCharacterProxy>,
    start_points: Ptr,
    cast_points: Ptr,
    keep: bool,
) {
    let me = this.addr();
    let first = start_points.addr();
    let second = cast_points.addr();
    if !keep {
        let mut index = 0;
        while e.mem.i32(me + 0x90) > index {
            let bodies = e.mem.u32(me + 0x8c);
            let body = e.mem.u32(bodies.wrapping_add(4 * index as u32));
            engine_core::typed_call!(crate::havok::FAMILY, 0x00c9_c670, crate::havok::entity_lifecycle::hkpentity_sdk::listener_remove_writes_before_the_data_when_absent(e,crate::word_as(Ptr::<()>::new(body)),crate::word_as(me + 8)));
            index += 1;
        }
        let mut index = 0;
        while e.mem.i32(me + 0x9c) > index {
            let phantoms = e.mem.u32(me + 0x98);
            let other = e.mem.u32(phantoms.wrapping_add(4 * index as u32));
            e.call(0x00d0_7c10, &args![Ptr::<()>::new(other), me + 0xc]);
            index += 1;
        }
    }
    let mut nearest_overall = x87_quiet(e.global::<f32>(FAR_DISTANCE));
    e.mem.set_u32(me + 0x90, 0);
    e.mem.set_u32(me + 0x9c, 0);
    let first_count = e.mem.i32(first + 0x14);
    let slab = stack_allocate(e, (first_count as u32).wrapping_mul(ROOT_CD_POINT_SIZE));
    let mut temp_count = e.mem.i32(first + 0x14);
    let temp_capacity = (first_count as u32) | NO_STORAGE;
    // Copy the start points to the temporary array, tracking the smallest distance.
    let mut offset = 0u32;
    for _ in 0..temp_count.max(0) {
        let source = e.mem.u32(first + 0x10).wrapping_add(offset);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x0062_12c0,
            crate::havok::camera_caster::root_cd_point_assign(
                e,
                crate::word_as(slab.wrapping_add(offset)),
                crate::word_as(source)
            )
        );
        let distance = e.mem.f32(slab.wrapping_add(offset).wrapping_add(0x1c));
        if nearest_overall > distance {
            nearest_overall = x87_quiet(distance);
        }
        offset = offset.wrapping_add(ROOT_CD_POINT_SIZE);
    }
    // Match each manifold point (last to first) with its closest temporary point.
    let mut entry_index = e.mem.i32(me + 0x78).wrapping_sub(1);
    let mut entry_offset = (entry_index as u32).wrapping_mul(ROOT_CD_POINT_SIZE);
    while entry_index >= 0 {
        let entry = e.mem.u32(me + 0x74).wrapping_add(entry_offset);
        let mut nearest = x87_quiet(e.global::<f32>(NEAREST_LIMIT));
        let mut best = -1i32;
        let mut candidate = slab;
        let mut j = 0i32;
        while j < temp_count {
            let distance = x87_quiet(typed_call!(
                FAMILY,
                0x00ca_fd90,
                crate::havok::world_queries::measure_contact_separation(
                    e,
                    this.cast(),
                    Ptr::new(candidate),
                    Ptr::new(entry)
                )
            ));
            if nearest > distance {
                nearest = distance;
                best = j;
            }
            candidate = candidate.wrapping_add(ROOT_CD_POINT_SIZE);
            j += 1;
        }
        if best >= 0 {
            let matched = slab.wrapping_add((best as u32).wrapping_mul(ROOT_CD_POINT_SIZE));
            if e.mem.u32(matched + 0x48) != e.mem.u32(entry + 0x48) {
                engine_core::typed_call!(crate::havok::FAMILY, 0x00ca_d4c0, crate::havok::proxy_integration::hkpcharacterproxy_request::notify_listeners_at_slot_12(e,crate::word_as(this),crate::word_as(entry)));
                e.call(0x00ca_d480, &args![this, matched]);
            }
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x0062_12c0,
                crate::havok::camera_caster::root_cd_point_assign(
                    e,
                    crate::word_as(entry),
                    crate::word_as(matched)
                )
            );
            temp_count = temp_count.wrapping_sub(1);
            if temp_count != best {
                let last = slab.wrapping_add((temp_count as u32).wrapping_mul(ROOT_CD_POINT_SIZE));
                copy_points(e, matched, last, ROOT_CD_POINT_SIZE);
            }
        } else {
            let entry = e.mem.u32(me + 0x74).wrapping_add(entry_offset);
            engine_core::typed_call!(crate::havok::FAMILY, 0x00ca_d4c0, crate::havok::proxy_integration::hkpcharacterproxy_request::notify_listeners_at_slot_12(e,crate::word_as(this),crate::word_as(entry)));
            let size = e.mem.i32(me + 0x78).wrapping_sub(1);
            e.mem.set_i32(me + 0x78, size);
            if size != entry_index {
                let data = e.mem.u32(me + 0x74);
                let last = data.wrapping_add((size as u32).wrapping_mul(ROOT_CD_POINT_SIZE));
                copy_points(e, data.wrapping_add(entry_offset), last, ROOT_CD_POINT_SIZE);
            }
        }
        entry_index -= 1;
        entry_offset = entry_offset.wrapping_sub(ROOT_CD_POINT_SIZE);
    }
    // Add the remaining temporary points at the smallest distance.
    if temp_count > 0 {
        let mut point = slab;
        for _ in 0..temp_count {
            let distance = e.mem.f32(point + 0x1c);
            if distance == nearest_overall {
                let found = typed_call!(
                    FAMILY,
                    0x00ca_cf10,
                    crate::havok::world_queries::nearest_manifold_point(
                        e,
                        this.cast(),
                        Ptr::new(point)
                    )
                );
                if found >= 0 {
                    let entry = e
                        .mem
                        .u32(me + 0x74)
                        .wrapping_add((found as u32).wrapping_mul(ROOT_CD_POINT_SIZE));
                    if e.mem.u32(point + 0x48) != e.mem.u32(entry + 0x48) {
                        engine_core::typed_call!(crate::havok::FAMILY, 0x00ca_d4c0, crate::havok::proxy_integration::hkpcharacterproxy_request::notify_listeners_at_slot_12(e,crate::word_as(this),crate::word_as(entry)));
                        e.call(0x00ca_d480, &args![this, point]);
                    }
                    engine_core::typed_call!(
                        crate::havok::FAMILY,
                        0x0062_12c0,
                        crate::havok::camera_caster::root_cd_point_assign(
                            e,
                            crate::word_as(entry),
                            crate::word_as(point)
                        )
                    );
                } else {
                    e.call(0x00ca_d480, &args![this, point]);
                    append_point(e, me, point);
                }
            }
            point = point.wrapping_add(ROOT_CD_POINT_SIZE);
        }
    }
    // The first point of the cast, if it is new.
    if e.mem.i32(second + 0x14) > 0 {
        let hit = e.mem.u32(second + 0x10);
        if typed_call!(
            FAMILY,
            0x00ca_cf10,
            crate::havok::world_queries::nearest_manifold_point(e, this.cast(), Ptr::new(hit))
        ) == -1
        {
            e.call(0x00ca_d480, &args![this, hit]);
            append_point(e, me, hit);
        }
    }
    prune_close_points(e, this);
    rebuild_owner_lists(e, this, keep);
    let router = memory_router(e);
    e.mem.set_u32(router, slab);
    let router = memory_router(e);
    let allocator = e.mem.u32(router + 0x10);
    if temp_capacity & NO_STORAGE == 0 {
        let bytes = (temp_capacity & CAPACITY_MASK).wrapping_mul(ROOT_CD_POINT_SIZE);
        e.vcall(allocator, 0x10, &args![slab, bytes]);
    }
}
