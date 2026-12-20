//! Shared differential-test harness for Gamebryo `NiCollision` bounding volumes, distance queries,
//! intersectors, and `NiCollisionData` (`gamebryo-018` and `gamebryo-020`).

use super::{log, logged, object, ret, set_slot, words, LOG};
use engine_core::prelude::*;
use engine_core::typed::diff::Diff;
use engine_core::typed::{MAIN_THREAD, OTHER_THREADS};
use engine_typed::{
    animation, cell_refs, collision, crt, dispatch, draw_f, forms, geometry, nimain, pathing,
    process, scene, shader,
};

/// Control word flag to simulate allocation failure in both `NiAllocator` and `MemoryManager`.
pub(super) const OOM_FLAG: u32 = LOG + 0x3e00;
/// Stream backing buffer address, cursor, and length for `NiBinaryStream` read/write stand-ins.
pub(super) const STREAM_BUF_ADDR: u32 = LOG + 0x3e04;
pub(super) const STREAM_CURSOR: u32 = LOG + 0x3e08;
pub(super) const STREAM_LEN: u32 = LOG + 0x3e0c;

/// Default both-thread control words (main thread 24-bit and other threads 53-bit).
pub(super) const BOTH_THREADS: [u16; 2] = [MAIN_THREAD, OTHER_THREADS];

/// All four rounding modes on both the main thread (24-bit) and other threads (53-bit).
pub(super) const ALL_ROUNDING_CWS: [u16; 8] = [
    MAIN_THREAD,
    MAIN_THREAD | 0x0400,
    MAIN_THREAD | 0x0800,
    MAIN_THREAD | 0x0c00,
    OTHER_THREADS,
    OTHER_THREADS | 0x0400,
    OTHER_THREADS | 0x0800,
    OTHER_THREADS | 0x0c00,
];

/// Extension trait adding `NiCollision` families and standard thread/rounding presets to a `Diff`.
pub(super) trait BvDiffExt {
    fn bv(self) -> Self;
    fn both_threads(self) -> Self;
    fn rounding_by_thread(self) -> Self;
    fn rounding_by_thread_nearest(self) -> Self;
}

impl BvDiffExt for Diff {
    fn bv(self) -> Self {
        self.family(&collision::COLLISION)
            .family(&pathing::PATHING)
            .family(&forms::FORMS)
            .family(&dispatch::DISPATCH)
            .family(&leaf::LEAVES)
            .family(&crt::CRT)
            .family(&scene::SCENE)
            .family(&geometry::GEOMETRY)
            .family(&nimain::NIMAIN)
            .family(&process::PROCESS)
            .family(&animation::ANIMATION)
            .family(&cell_refs::CELL_REFS)
            .family(&draw_f::DRAW_F)
            .family(&shader::SHADER)
            .ignore_calls(&[0x00ed_2808, 0x00ed_27c5, 0x00ec_605d])
            .translation_calls_plainly(&[0x0040_19d0])
    }

    fn both_threads(self) -> Self {
        self.control_words(&BOTH_THREADS).allow_nan_payloads()
    }

    fn rounding_by_thread(self) -> Self {
        self.control_words(&ALL_ROUNDING_CWS).float_sweep(0)
    }

    fn rounding_by_thread_nearest(self) -> Self {
        self.control_words(&BOTH_THREADS).float_sweep(0)
    }
}

/// Writes a NUL-terminated C string into guest memory at `addr`.
pub(super) fn write_cstr(e: &mut Engine, addr: u32, text: &[u8]) {
    for (i, &b) in (0u32..).zip(text) {
        e.mem.set_u8(addr + i, b);
    }
    e.mem.set_u8(addr + u32::try_from(text.len()).unwrap(), 0);
}

/// Writes an `[f32; 3]` at `addr`.
pub(super) fn write_pt(e: &mut Engine, addr: u32, p: [f32; 3]) {
    words(e, addr, &p.map(f32::to_bits));
}

/// Allocates a `NiPoint3` initialized to `p`.
pub(super) fn alloc_pt(e: &mut Engine, p: [f32; 3]) -> u32 {
    let a = e.mem.alloc(12);
    write_pt(e, a, p);
    a
}

/// Allocates a 6-float `NiSegment` (origin + direction).
pub(super) fn alloc_segment(e: &mut Engine, origin: [f32; 3], dir: [f32; 3]) -> u32 {
    let a = e.mem.alloc(24);
    write_pt(e, a, origin);
    write_pt(e, a + 12, dir);
    a
}

/// Allocates a 9-float `NiTrigon` (origin + edge0 + edge1).
pub(super) fn alloc_trigon(e: &mut Engine, origin: [f32; 3], e0: [f32; 3], e1: [f32; 3]) -> u32 {
    let a = e.mem.alloc(36);
    write_pt(e, a, origin);
    write_pt(e, a + 12, e0);
    write_pt(e, a + 24, e1);
    a
}

/// Allocates an `NiBoxBV` (0x40 bytes) with vtable `010f1814`, center, axes, extents.
pub(super) fn alloc_box_bv(
    e: &mut Engine,
    center: [f32; 3],
    axes: [[f32; 3]; 3],
    extents: [f32; 3],
) -> u32 {
    let a = e.mem.alloc(0x40);
    e.mem.set_u32(a, 0x010f_1814);
    write_pt(e, a + 0x04, center);
    write_pt(e, a + 0x10, axes[0]);
    write_pt(e, a + 0x1c, axes[1]);
    write_pt(e, a + 0x28, axes[2]);
    write_pt(e, a + 0x34, extents);
    a
}

/// Allocates an `NiCapsuleBV` (0x3c bytes) with vtable `010f17d0`, center, axis, extent, radius,
/// and computes `m_kCapsule` (origin = center - axis * extent, dir = 2 * extent * axis).
pub(super) fn alloc_capsule_bv(
    e: &mut Engine,
    center: [f32; 3],
    axis: [f32; 3],
    extent: f32,
    radius: f32,
) -> u32 {
    let a = e.mem.alloc(0x3c);
    e.mem.set_u32(a, 0x010f_17d0);
    write_pt(e, a + 0x04, center);
    write_pt(e, a + 0x10, axis);
    e.mem.set_u32(a + 0x1c, extent.to_bits());
    e.mem.set_u32(a + 0x38, radius.to_bits());
    let origin = [
        center[0] - axis[0] * extent,
        center[1] - axis[1] * extent,
        center[2] - axis[2] * extent,
    ];
    let dir = [
        2.0 * extent * axis[0],
        2.0 * extent * axis[1],
        2.0 * extent * axis[2],
    ];
    write_pt(e, a + 0x20, origin);
    write_pt(e, a + 0x2c, dir);
    a
}

/// Allocates an `NiSphereBV` (0x14 bytes) with vtable `010f1854`, center, radius.
pub(super) fn alloc_sphere_bv(e: &mut Engine, center: [f32; 3], radius: f32) -> u32 {
    let a = e.mem.alloc(0x14);
    e.mem.set_u32(a, 0x010f_1854);
    write_pt(e, a + 0x04, center);
    e.mem.set_u32(a + 0x10, radius.to_bits());
    a
}

/// Allocates a `NiTransform` (0x34 bytes: 3x3 rotation, translation, scale).
pub(super) fn alloc_transform(e: &mut Engine, rot: [f32; 9], trans: [f32; 3], scale: f32) -> u32 {
    let a = e.mem.alloc(0x34);
    words(e, a, &rot.map(f32::to_bits));
    write_pt(e, a + 0x24, trans);
    e.mem.set_u32(a + 0x30, scale.to_bits());
    a
}

/// Allocates a `NiTPrimitiveArray<char*>` (`NiViewerStringsArray`) of capacity `cap`.
pub(super) fn alloc_viewer_strings(e: &mut Engine, cap: u16, len: u16, grow: u16) -> u32 {
    let arr = e.mem.alloc(0x10);
    let data = if cap > 0 {
        e.mem.alloc(4 * u32::from(cap))
    } else {
        0
    };
    e.mem.set_u32(arr + 4, data);
    e.mem.set_u16(arr + 8, cap);
    e.mem.set_u16(arr + 10, len);
    e.mem.set_u16(arr + 12, len);
    e.mem.set_u16(arr + 14, grow);
    arr
}

/// Allocates a mock `NiStream` (version at `+0xd8`, reader at `+0x24c`, writer at `+0x250`) backed
/// by `bytes` in `STREAM_BUF_ADDR`.
pub(super) fn alloc_stream(e: &mut Engine, version: u32, initial_bytes: &[u8]) -> u32 {
    let stream = object(e, 0x5c4);
    let links = e.mem.alloc(4);
    e.mem.set_u32(stream + 0x254, links);
    e.mem.set_u32(stream + 0x258, 1);
    e.mem.set_u32(stream + 0xd8, version);
    let buf = e.mem.alloc(initial_bytes.len().max(256) as u32);
    for (i, &b) in (0u32..).zip(initial_bytes) {
        e.mem.set_u8(buf + i, b);
    }
    e.mem.set_u32(STREAM_BUF_ADDR, buf);
    e.mem.set_u32(STREAM_CURSOR, 0);
    e.mem
        .set_u32(STREAM_LEN, u32::try_from(initial_bytes.len()).unwrap());

    let reader = e.mem.alloc(0x10);
    e.mem.set_u32(reader + 4, 0);
    e.mem.set_u32(reader + 8, 0x00ff_5000);
    e.mem.set_u32(reader + 0xc, 0x00ff_5004);
    e.mem.set_u32(stream + 0x24c, reader);

    let writer = e.mem.alloc(0x10);
    e.mem.set_u32(writer + 4, 0);
    e.mem.set_u32(writer + 8, 0x00ff_5000);
    e.mem.set_u32(writer + 0xc, 0x00ff_5004);
    e.mem.set_u32(stream + 0x250, writer);
    stream
}

fn stream_read(e: &mut Engine, a: &[u32]) -> Ret {
    // cdecl(stream_obj, dst, total_bytes, sizes_ptr, count)
    let dst = a[1];
    let total = a[2];
    log(e, 0x5100, total);
    let buf = e.mem.u32(STREAM_BUF_ADDR);
    let cur = e.mem.u32(STREAM_CURSOR);
    let len = e.mem.u32(STREAM_LEN);
    let n = total.min(len.saturating_sub(cur));
    for i in 0..n {
        let b = e.mem.u8(buf + cur + i);
        e.mem.set_u8(dst + i, b);
    }
    e.mem.set_u32(STREAM_CURSOR, cur + n);
    ret(n)
}

fn stream_write(e: &mut Engine, a: &[u32]) -> Ret {
    let src = a[1];
    let total = a[2];
    log(e, 0x5101, total);
    let buf = e.mem.u32(STREAM_BUF_ADDR);
    let cur = e.mem.u32(STREAM_CURSOR);
    for i in 0..total {
        let b = e.mem.u8(src + i);
        e.mem.set_u8(buf + cur + i, b);
    }
    e.mem.set_u32(STREAM_CURSOR, cur + total);
    ret(total)
}

fn mem_alloc(e: &mut Engine, a: &[u32]) -> Ret {
    let size = a[1];
    log(e, 0x3e40, size);
    if e.mem.u32(OOM_FLAG) != 0 {
        return ret(0);
    }
    ret(e.mem.alloc(size.max(4)))
}

fn mem_dealloc(e: &mut Engine, a: &[u32]) -> Ret {
    log(e, 0x4060, a[1]);
    ret(0)
}

fn ni_allocator_alloc(e: &mut Engine, a: &[u32]) -> Ret {
    let size = e.mem.u32(a[1]);
    log(e, 0x6081, size);
    if e.mem.u32(OOM_FLAG) != 0 {
        return ret(0);
    }
    ret(e.mem.alloc(size.max(4)))
}

fn ni_allocator_free(e: &mut Engine, a: &[u32]) -> Ret {
    log(e, 0x6082, a[1]);
    log(e, 0x6083, a[3]);
    ret(0)
}

fn viewer_strings_grow(e: &mut Engine, a: &[u32]) -> Ret {
    let arr = a[0];
    let new_cap = a[1];
    log(e, 0xad30, new_cap);
    let old_data = e.mem.u32(arr + 4);
    let old_cap = u32::from(e.mem.u16(arr + 8));
    let new_data = if new_cap > 0 {
        let block = e.mem.alloc(4 * new_cap);
        for i in 0..old_cap.min(new_cap) {
            let w = e.mem.u32(old_data + 4 * i);
            e.mem.set_u32(block + 4 * i, w);
        }
        block
    } else {
        0
    };
    e.mem.set_u32(arr + 4, new_data);
    e.mem.set_u16(arr + 8, new_cap as u16);
    ret(0)
}

/// Maps all static data pages, constants, intersector vtables, allocator, and non-native stand-ins
/// needed by `NiCollision` differential tests.
pub(super) fn setup_bv(e: &mut Engine) {
    super::crt_thread::install(e);
    e.map(LOG, 0x4000);
    for page in [
        0x0101_1000,
        0x0101_2000,
        0x0101_3000,
        0x0101_4000,
        0x0101_6000,
        0x0101_7000,
        0x0101_d000,
        0x0101_e000,
        0x0102_9000,
        0x0104_0000,
        0x0104_d000,
        0x0106_d000,
        0x0107_1000,
        0x0109_5000,
        0x0109_9000,
        0x0109_a000,
        0x0109_b000,
        0x010c_9000,
        0x010d_5000,
        0x010f_1000,
        0x011a_9000,
        0x011a_a000,
        0x011c_1000,
        0x011f_4000,
        0x011f_6000,
        0x0126_f000,
    ] {
        e.map(page, 0x1000);
    }

    // Exact static float/double constants from FalloutNV.exe.
    e.mem.set_u64(0x0101_1588, 0x3fe0_0000_0000_0000); // 0.5
    e.mem.set_u64(0x0101_1590, 0x4000_0000_0000_0000); // 2.0
    e.mem.set_u32(0x0101_1d78, 0x0000_0000); // 0.0
    e.mem.set_u64(0x0101_2060, 0); // 0.0
    e.mem.set_u64(0x0101_2070, 0x3ff0_0000_0000_0000); // 1.0
    e.mem.set_u32(0x0101_3ea4, 0x3c23_d70a); // 0.01
    e.mem.set_u32(0x0101_41cc, 0x38d1_b717); // 1e-4
    e.mem.set_u32(0x0101_6248, 0x3f00_0000); // 0.5
    e.mem.set_u64(0x0101_6978, 0x3f50_624d_e000_0000); // 0.001
    e.mem.set_u64(0x0101_7cf8, 0x3eb0_c6f7_a000_0000); // 1e-6
    e.mem.set_u32(0x0101_7d00, 0x3a83_126f); // 0.001
    e.mem.set_u64(0x0101_dae8, 0x3ee4_f8b5_8000_0000); // 1e-5
    e.mem.set_f64(0x0101_db80, 4.0);
    e.mem.set_u32(0x0101_e2bc, 0x3dcc_cccd); // 0.1 smallest box extent
    e.mem.set_u64(0x0102_90b0, 0x3fd0_0000_0000_0000); // 0.25 (NiOBBNode covariance)
    e.mem.set_u32(0x0104_da4c, 0x3400_0000); // FLT_EPSILON = 2^-23
    e.mem.set_u64(0x0106_d508, 0x3fef_ae14_8000_0000); // 0.99
    e.mem.set_u32(0x0107_18c0, 0x3727_c5ac); // 1e-5
    e.mem.set_u32(0x0109_59f4, 0x3586_37bd); // 1e-6
    e.mem.set_u64(0x0109_9ee0, 0x3fd5_5555_6000_0000); // widened float 1/3
    e.mem.set_f32(0x0109_afc4, 1.0e-8);
    e.mem.set_u64(0x010c_9300, 0x3e80_0000_0000_0000); // 2^-23
    e.mem.set_u32(0x010d_5368, 0xb727_c5ac); // -1e-5
    e.mem.set_u32(0x011c_1340, 0x3eaa_aaab); // 1/3

    // Default basis axes + extents + zero point + default sphere (011f4288) + zero matrix (011f4248).
    write_pt(e, 0x011a_946c, [1.0, 0.0, 0.0]);
    write_pt(e, 0x011a_9478, [0.0, 1.0, 0.0]);
    write_pt(e, 0x011a_9484, [0.0, 0.0, 1.0]);
    write_pt(e, 0x011a_9490, [1.0, 1.0, 1.0]);
    words(e, 0x011f_4248, &[0; 9]);
    write_pt(e, 0x011f_426c, [0.0, 0.0, 0.0]);
    words(e, 0x011f_4288, &[0, 0, 0, 1.0f32.to_bits()]);

    // Intersector vtables & FLT_MAX initializers at 010f1a7c..010f1b24.
    words(
        e,
        0x010f_1a7c,
        &[
            0x7f7f_ffff,
            0x0113_e3ac,
            0x00ea_e770,
            0x00ea_e6e0,
            0x00ea_e7a0,
            0x00ec_60fa,
            0x00ec_60fa,
            0x7f7f_ffff,
            0x0113_e3f4,
            0x00ea_ee30,
            0x00ea_e6e0,
            0x00ea_e7a0,
            0x00ea_ea50,
            0x00ea_eb50,
            0x7f7f_ffff,
            0x0113_e440,
            0x00ea_ee30,
            0x00ea_e6e0,
            0x00ea_e7a0,
            0x00ea_ee50,
            0x00ea_ef80,
            0x7f7f_ffff,
            0x0113_e48c,
            0x00ea_ee30,
            0x00ea_e6e0,
            0x00ea_e7a0,
            0x00eb_3640,
            0x00eb_5ce0,
            0x7f7f_ffff,
            0x0113_e4d8,
            0x00ea_ee30,
            0x00ea_e6e0,
            0x00ea_e7a0,
            0x00eb_38f0,
            0x00eb_3a00,
            0x7f7f_ffff,
            0x0113_e524,
            0x00ea_ee30,
            0x00ea_e6e0,
            0x00ea_e7a0,
            0x00eb_3ca0,
            0x00eb_3d90,
            0x7f7f_ffff,
        ],
    );

    // Real 12-word vtables for NiCapsuleBV (010f17d0) and NiBoxBV (010f1814) from FalloutNV.exe.
    words(
        e,
        0x010f_17d0,
        &[
            0x00ea_0540,
            0x00ea_05c0,
            0x00ea_c1d0,
            0x00c1_ba40,
            0x00e7_cd40,
            0x00e9_f2c0,
            0x00ea_0690,
            0x00ea_0700,
            0x00e9_f280,
            0x00e9_f170,
            0x00e9_e840,
            0x00ea_0730,
        ],
    );
    words(
        e,
        0x010f_1814,
        &[
            0x00ea_07e0,
            0x00ea_0800,
            0x00ea_c1d0,
            0x00b6_f470,
            0x00e7_cd40,
            0x00ea_08c0,
            0x00ea_74f0,
            0x00ea_7d10,
            0x00ea_08a0,
            0x00ea_07a0,
            0x00e9_e840,
            0x00ea_b7b0,
        ],
    );

    // Viewer-string label C strings in 01040000 and 010f1000.
    write_cstr(e, 0x0104_08ec, b"this");
    write_cstr(e, 0x010f_17b0, b"   child %i");
    write_cstr(e, 0x010f_17bc, b"%s = UNION_BV");
    write_cstr(e, 0x010f_1800, b"%s = CAPSULE_BV");
    write_cstr(e, 0x010f_1844, b"%s = BOX_BV");
    write_cstr(e, 0x010f_1a68, b"m_ePropagationMode");
    write_cstr(e, 0x010f_1a54, b"m_eCollisionMode");
    write_cstr(e, 0x010f_1a40, b"m_pkModelABV->Type");
    write_cstr(e, 0x010f_1a2c, b"m_kLocalVelocity");
    write_cstr(e, 0x010f_1a18, b"m_kWorldVelocity");

    // NiCollisionData RTTI name pointer + parent.
    e.map(0x0109_d000, 0x1000);
    write_cstr(e, 0x0109_dca0, b"--- %s ---");
    e.map(0x0109_e000, 0x1000);
    write_cstr(e, 0x0109_e214, b"m_pkSceneObject");
    let rtti_name = e.mem.alloc(0x80);
    write_cstr(e, rtti_name, b"NiCollisionData");
    e.mem.set_u32(0x0126_fab4, rtti_name);
    write_cstr(e, rtti_name + 0x40, b"NiObject");
    write_cstr(e, rtti_name + 0x60, b"NiCollisionObject");
    e.mem.set_u32(0x011f_4418, rtti_name + 0x40);
    e.mem.set_u32(0x011f_4ad4, rtti_name + 0x60);
    e.mem.set_u32(0x0126_fab8, 0);

    // NiAllocator at 011f6080 (used by crt::ni_file and dispatch::runtime_objects).
    let alloc_obj = object(e, 0x10);
    set_slot(e, alloc_obj, 4, 0x00ff_5010);
    set_slot(e, alloc_obj, 8, 0x00ff_5014);
    let alloc_ref = e.mem.alloc(4);
    e.mem.set_u32(alloc_ref, alloc_obj);
    e.mem.set_u32(0x011f_6080, alloc_ref);

    // Stand-ins for stream IO, allocator, MemoryManager, viewer strings, NiCollisionObject.
    e.register(0x00fd_f1c0, |e, a| {
        let next = e.mem.u32(a[0]).wrapping_add(1);
        e.mem.set_u32(a[0], next);
        ret(next)
    });
    e.register(0x00fd_f1c4, |e, a| {
        let next = e.mem.u32(a[0]).wrapping_sub(1);
        e.mem.set_u32(a[0], next);
        ret(next)
    });
    e.register(0x00ff_5000, stream_read);
    e.register(0x00ff_5004, stream_write);
    e.register(0x00ff_5010, ni_allocator_alloc);
    e.register(0x00ff_5014, ni_allocator_free);
    e.register(0x00aa_3e40, mem_alloc);
    e.register(0x00aa_4060, mem_dealloc);
    e.register(0x0096_ad30, viewer_strings_grow);
    // The loader map `ms_pkLoaders` (`011f4784`), empty at first: `NiStream::RegisterLoader` and
    // `UnregisterLoader` (`00a64900`, `00a63520`, the nimain family's) and the map's `SetAt` and
    // `RemoveAt` (the dispatch family's) run on both sides. The hash (slot 4) logs the class name and
    // answers bucket 0; the key comparison (slot 8) logs both keys and answers no match, so a
    // registration always adds a node and an unregistration finds none; the node set-up (slot 0xc) logs
    // the creation function and keeps the key and it. New nodes come from the list node pool (the
    // draw_f family's allocation, under the dispatch family's lock), here a free list of eight.
    let loader_vt = e.mem.alloc(0x10);
    e.mem.set_u32(loader_vt + 4, 0x00ff_5f00);
    e.mem.set_u32(loader_vt + 8, 0x00ff_5f04);
    e.mem.set_u32(loader_vt + 0xc, 0x00ff_5f08);
    e.register(0x00ff_5f00, |e, a| {
        log(e, 0x2e, a.get(1).copied().unwrap_or(0));
        ret(0)
    });
    e.register(0x00ff_5f04, |e, a| {
        log(e, 0x2d, a.get(1).copied().unwrap_or(0));
        log(e, 0x2d, a.get(2).copied().unwrap_or(0));
        ret(0)
    });
    e.register(0x00ff_5f08, |e, a| {
        log(e, 0x2c, a.get(3).copied().unwrap_or(0));
        e.mem.set_u32(a[1].wrapping_add(4), a[2]);
        e.mem.set_u32(a[1].wrapping_add(8), a[3]);
        ret(0)
    });
    e.map(0x011c_5000, 0x1000);
    let mut free = 0;
    for _ in 0..8 {
        let node = e.mem.alloc(0xc);
        e.mem.set_u32(node, free);
        free = node;
    }
    e.mem.set_u32(0x011c_5f58, free);
    e.register(0x00fd_f1d0, |_, _| ret(0x11));
    e.register(0x00fd_f1bc, |e, a| {
        let old = e.mem.u32(a[0]);
        if old == a[2] {
            e.mem.set_u32(a[0], a[1]);
        }
        ret(old)
    });
    let loader_buckets = e.mem.alloc(4);
    let loaders = e.mem.alloc(0x14);
    e.mem.set_u32(loaders, loader_vt);
    e.mem.set_u32(loaders + 4, 1);
    e.mem.set_u32(loaders + 8, loader_buckets);
    e.mem.set_u32(0x011f_4784, loaders);
    e.register(0x00e9_8aa0, logged::<0x2f>);
    e.register(0x00a8_1020, logged::<0x24>);
    e.register(0x00a8_1050, logged::<0x26>);
    e.register(0x00ff_5020, logged::<0x2a>);
    e.mem.set_u32(0x011a_a050, 0x00ff_5020);
    for s in (0..super::VT_SLOTS).step_by(4) {
        e.register(super::VT_FN + s, super::any_slot);
    }
}
