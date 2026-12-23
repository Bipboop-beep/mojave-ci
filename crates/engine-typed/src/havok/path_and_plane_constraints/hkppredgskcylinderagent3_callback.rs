use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
use engine_core::x87::x87_step;
const DISTANCE_CACHE: u32 = 0x28;

const DISTANCE_CELLS: u32 = 0x44;

const DISTANCE_FLAGS: u32 = 0x20;

const DISTANCE_FRAME: u32 = 0xe4;

const DISTANCE_RECORDS: u32 = 0xc4;

const DISTANCE_SAVED: u32 = 0x0c;

const DISTANCE_SLOTS: u32 = 0x14;

const DISTANCE_VECTOR: u32 = 0x34;

const REMOVE_REFERENCE: u32 = 0x00c9_05b0;

pub(in crate::havok) fn replace_selected_cylinders(
    e: &mut Engine,
    flags: u32,
    saved: u32,
    slots: u32,
    records: u32,
) {
    for index in 0..2u32 {
        if e.mem.u32(flags + 4 * index) == 0 {
            e.mem.set_u32(saved + 4 * index, 0);
        } else {
            let cell = e.mem.u32(slots + 4 * index);
            let body = replace_with_capsule(e, cell, records + 0x10 * index);
            e.mem.set_u32(saved + 4 * index, body);
        }
    }
}

pub(in crate::havok) fn replace_with_capsule(e: &mut Engine, cell: u32, record: u32) -> u32 {
    let shape = e.mem.u32(e.mem.u32(cell));
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let block = e.vcall(allocator, 4, &args![0x40u32]).u32();
    e.mem.set_u16(block + 4, 0x40);
    let radius = x87_quiet(e.mem.f32(shape + 0x10));
    let cylinder_radius = f64::from(typed_call!(
        FAMILY,
        0x00d5_71a0,
        crate::havok::fields::hkp_cylinder_shape_get_cylinder_radius(e, Ptr::new(shape))
    ));
    let margin: f64 = e.global(CAPSULE_MARGIN);
    let capsule_radius = ((x87_step(cylinder_radius) + f64::from(radius)) + margin).single();
    let capsule = engine_core::typed_call!(crate::havok::FAMILY, 0x00d2_2590, crate::havok::hkp_capsule_shape::construct(e,crate::word_as(block),crate::word_as(shape + 0x20),crate::word_as(shape + 0x30),crate::word_as(capsule_radius)); registers block, shape + 0x20, shape + 0x30, capsule_radius)
        .u32();
    if record != 0 {
        let body = e.mem.u32(cell);
        let word2 = e.mem.u32(body + 8);
        e.mem.set_u32(record + 0xc, body);
        e.mem.set_u32(record + 8, word2);
    }
    e.mem.set_u32(record, capsule);
    e.mem.set_u32(record + 4, 0xffff_ffff);
    let saved = e.mem.u32(cell);
    e.mem.set_u32(cell, record);
    saved
}

const CAPSULE_MARGIN: u32 = 0x010c_f218;

// Typed from 00d40be0
pub fn separating_distance_using_capsule_representations(
    e: &mut Engine,
    agent: Ptr,
    entry: Ptr,
    agent_data: Ptr,
) -> f32 {
    e.with_stack(DISTANCE_FRAME, |e, frame| {
        let f = frame.addr();
        let agent = agent.addr();
        typed_call!(
            FAMILY,
            0x00d3_3260,
            crate::havok::convex_geometry::hkpconvexlistagent3_dispatch::copy_record(
                e,
                Ptr::new(f + DISTANCE_CELLS),
                Ptr::new(agent)
            )
        );
        for (from, to) in [
            (0x60, 0xa4),
            (0x70, 0xb4),
            (0x74, 0xb8),
            (0x78, 0xbc),
            (0x7c, 0xc0),
        ] {
            let word = e.mem.u32(agent + from);
            e.mem.set_u32(f + to, word);
        }
        e.mem.set_u32(f + DISTANCE_SLOTS, f + DISTANCE_CELLS);
        e.mem
            .set_u32(f + DISTANCE_SLOTS + 4, f + DISTANCE_CELLS + 4);
        let flags = u32::from(e.mem.u8(agent_data.addr() + 0xb));
        e.mem.set_u32(f + DISTANCE_FLAGS, flags & 1);
        e.mem.set_u32(f + DISTANCE_FLAGS + 4, flags & 2);
        replace_selected_cylinders(
            e,
            f + DISTANCE_FLAGS,
            f + DISTANCE_SAVED,
            f + DISTANCE_SLOTS,
            f + DISTANCE_RECORDS,
        );
        let first = e.mem.u32(e.mem.u32(f + DISTANCE_CELLS));
        let second = e.mem.u32(e.mem.u32(f + DISTANCE_CELLS + 4));
        typed_call!(
            FAMILY,
            0x00da_fcd0,
            crate::havok::gsk_contacts::hkpgskcache_link::hkp_gsk_cache_init(
                e,
                Ptr::new(f + DISTANCE_CACHE),
                Ptr::new(first),
                Ptr::new(second),
                Ptr::new(agent + 0x20)
            )
        );
        engine_core::typed_call!(crate::havok::FAMILY, 0x00d4_1930, crate::havok::path_and_plane_constraints::hkppredgskagent3_conversion::hkp_pred_gsk_agent3_sep_normal(e,crate::word_as(f + DISTANCE_CELLS),crate::word_as(entry),crate::word_as(f + DISTANCE_CACHE),crate::word_as(f + DISTANCE_VECTOR)));
        for index in 0..2u32 {
            let saved = e.mem.u32(f + DISTANCE_SAVED + 4 * index);
            if saved != 0 {
                let cell = e.mem.u32(f + DISTANCE_SLOTS + 4 * index);
                let capsule = e.mem.u32(e.mem.u32(cell));
                e.call(REMOVE_REFERENCE, &args![capsule]);
                e.mem.set_u32(cell, saved);
            }
        }
        x87_quiet(e.mem.f32(f + DISTANCE_VECTOR + 0xc))
    })
}
