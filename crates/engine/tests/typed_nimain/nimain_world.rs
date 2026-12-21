pub(super) use super::pointer_map::make_pointer_map;
use super::shared_math::SNAP_EPSILON;
pub(super) use super::shared_math::{constants, crt};
use engine_core::prelude::*;

/// Control words covering main thread (24-bit), worker thread (53-bit), and directed rounding.
pub(super) const ROUNDING_BY_THREAD: &[u16] = &[0x007f, 0x027f, 0x047f, 0x087f, 0x0c7f];
pub(super) const WORKER_THREAD: u16 = 0x027f;

/// Runs `f` with x87 control word `cw`, restoring the previous control word afterwards.
pub(super) fn with_cw<T>(cw: u16, f: impl FnOnce() -> T) -> T {
    let saved = engine_core::x87::control_word();
    engine_core::x87::set_control_word(cw);
    let out = f();
    engine_core::x87::set_control_word(saved);
    out
}

const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
const ENTER_CRITICAL_SECTION: u32 = 0x00fd_f05c;
const LEAVE_CRITICAL_SECTION: u32 = 0x00fd_f100;
const INITIALIZE_CRITICAL_SECTION: u32 = 0x00fd_f054;
const DELETE_CRITICAL_SECTION: u32 = 0x00fd_f058;

/// Registers working interlocked ref-count and critical-section doubles.
pub(super) fn sync_doubles(e: &mut Engine) {
    e.register(INTERLOCKED_INCREMENT, |e, a| {
        let next = e.mem.u32(a[0]).wrapping_add(1);
        e.mem.set_u32(a[0], next);
        next.into_ret()
    });
    e.register(INTERLOCKED_DECREMENT, |e, a| {
        let next = e.mem.u32(a[0]).wrapping_sub(1);
        e.mem.set_u32(a[0], next);
        next.into_ret()
    });
    for slot in [
        INITIALIZE_CRITICAL_SECTION,
        DELETE_CRITICAL_SECTION,
        ENTER_CRITICAL_SECTION,
        LEAVE_CRITICAL_SECTION,
    ] {
        e.register(slot, |_, _| Ret::default());
    }
}

/// Maps `NiObject`/`NiObjectNET` globals and registers sync doubles so native base methods run.
pub(super) fn object_world(e: &mut Engine) {
    sync_doubles(e);
    e.map(0x0109_a000, 0x2000);
    e.mem.set_u32(SNAP_EPSILON, 0x322b_cc77);
    e.map(0x011f_4000, 0x3000);
    e.map(0x5151_0000, 0x10000);
    e.mem.set_u32(0x0109_b220, 0);
    e.mem.set_u32(0x011f_4400, 10);
    e.mem.set_u32(0x011f_4418, 0x5151_0000);
    e.mem.set_u32(0x011f_4304, 0x5151_0001);
    e.mem.set_u32(0x011f_4420, 0x5151_0002);
    e.mem.set_u32(0x011f_4424, 0x5151_0003);
    e.mem.set_u32(0x011f_4428, 0x5151_0004);
    e.mem.set_u32(0x011f_4988, 0x5151_000b);
    e.mem.set_u32(0x011f_4a30, 0x5151_0005);
    e.mem.set_u32(0x011f_4a68, 0x5151_000c);
    e.mem.set_u32(0x011f_4a80, 0x5151_000d);
    e.mem.set_u32(0x011f_4a98, 0x5151_0006);
    e.mem.set_u32(0x011f_4aa0, 0x5151_0007);
    e.mem.set_u32(0x011f_4ab0, 0x5151_0008);
    e.mem.set_u32(0x011f_4acc, 0x5151_000e);
    e.mem.set_u32(0x011f_4b54, 0x5151_0009);
    e.mem.set_u32(0x011f_5a38, 0x5151_000a);
    e.mem.set_u32(0x011f_5b60, 0x5151_000f);
    e.mem.set_u32(0x011f_5f34, 0x5151_0010);
    e.mem.set_u32(0x011f_5f40, 0x5151_0011);
    e.mem.set_u32(0x011f_5f48, 0x5151_0012);
    e.mem.set_u32(0x011f_5f64, 0x5151_0013);
    e.mem.set_u32(0x011f_4280, 0x5151_0014);
    e.mem.set_u32(0x011f_4884, 0x5151_0015);
    e.mem.set_u32(0x011f_4a28, 0x5151_0016);
    e.mem.set_u32(0x011f_4a48, 0x5151_0017);
    e.mem.set_u32(0x011f_5b88, 0x5151_0018);
    e.mem.set_u32(0x011f_5ef0, 0x5151_0019);
    e.mem.set_u32(0x011f_5f1c, 0x5151_001a);
    e.mem.set_u32(0x011f_5f24, 0x5151_001b);
    e.mem.set_u32(0x011f_5f2c, 0x5151_001c);
    e.mem.set_u32(0x011f_5f6c, 0x5151_001d);
    e.mem.set_u32(0x011f_6050, 0x5151_001e);
    e.mem.set_u32(0x011f_450c, 0x5151_001f);
    e.mem.set_u32(0x011f_5b70, 0x5151_0020);
    e.mem.set_u32(0x011f_5b90, 0x5151_0021);
    e.mem.set_u32(0x011f_4a40, 0x5151_0022);
    e.mem.set_u32(0x011f_5eac, 0x5151_0023);
    e.mem.set_u32(0x011f_5eb4, 0x5151_0024);
    e.mem.set_u32(0x011f_5e94, 0x5151_0025);
    e.mem.set_u32(0x011f_49e4, 0x5151_0026);
    e.mem.set_u32(0x011f_4430, 0x5151_0027);
    e.mem.set_u32(0x011f_443c, 0x5151_0028);
    e.mem.set_u32(0x011f_5e84, 0x5151_0029);
    e.mem.set_u32(0x011f_5b78, 0x5151_002a);
    e.mem.set_u32(0x011f_4a88, 0x5151_002b);
    e.mem.set_u32(0x011f_5af4, 0x5151_002c);
    e.mem.set_u32(0x011f_4a20, 0x5151_002d);
    e.mem.set_u32(0x011f_4a70, 0x5151_002e);
    e.mem.set_u32(0x011f_5b58, 0x5151_0030);
    e.mem.set_u32(0x011f_4a04, 0x5151_0031);
    e.mem.set_u32(0x011f_5e8c, 0x5151_002f);
}

/// Maps `.rdata` label pages and registers allocator, `NiSprintf` and array-append doubles
/// needed by native `NiGetViewerString` (`00a7d330`..`00a7d5e0`).
pub(super) fn object_viewer_doubles(e: &mut Engine) {
    e.map(0x5151_0000, 0x10000);
    e.map(0x0101_0000, 0x10000);
    e.map(0x0103_a000, 0x3000);
    e.map(0x0104_0000, 0x5000);
    e.map(0x0109_5000, 0xd000);
    e.register(0x00aa_1070, |e, a| e.mem.alloc(a[0].max(1)).into_ret());
    e.register(0x00a3_05b0, |_, _| Ret::default());
    e.register(0x0096_ad30, |e, a| {
        e.mem.set_u16(a[0] + 8, a[1].to_le_bytes()[0] as u16);
        Ret::default()
    });
    e.register(0x0096_ae90, |e, a| {
        let next = e.mem.u16(a[0] + 0xa).wrapping_add(1);
        e.mem.set_u16(a[0] + 0xa, next);
        Ret::default()
    });
}

/// Registers all viewer-string allocator, array-append and bound-viewer doubles used by `NiMain`.
pub(super) fn all_viewer_doubles(e: &mut Engine) {
    object_viewer_doubles(e);
    e.register(0x0096_a610, |e, a| {
        let idx = e.mem.u16(a[0] + 0xa);
        e.mem.set_u16(a[0] + 0xa, idx.wrapping_add(1));
        u32::from(idx).into_ret()
    });
}

/// Allocates a minimal `NiTPrimitiveArray<char*>` header suitable for `GetViewerStrings`.
pub(super) fn make_viewer_strings(e: &mut Engine, cap: u16, grow: u16) -> u32 {
    let strings = e.mem.alloc(0x10);
    let base = e.mem.alloc(u32::from(cap.max(4)) * 4);
    e.mem.set_u32(strings + 4, base);
    e.mem.set_u16(strings + 8, cap);
    e.mem.set_u16(strings + 0xa, 0);
    e.mem.set_u16(strings + 0xc, 0);
    e.mem.set_u16(strings + 0xe, grow);
    strings
}

pub(super) const FAKE_STREAM_REG_STR: u32 = 0x00ff_2000;
pub(super) const FAKE_STREAM_REG_OBJ: u32 = 0x00ff_2004;

/// Registers the doubles of what `NiObjectNET`'s and `NiAVObject`'s stream functions reach outside the
/// family: the pooled string from a C string (the empty string) and the
/// primitive set's growth. `NiStream`'s fixed-string and link-id functions (`LoadFixedString`,
/// `LoadCStringAsFixedString`, `SaveFixedString`, `ReadLinkID`, `ReadMultipleLinkIDs`) are the
/// family's and run on both sides, on the tables [`make_stream`] gives the stream.
pub(super) fn register_stream_doubles(e: &mut Engine) {
    e.register(0x00a5_b690, |_, _| Ret::default());
    // `NiTPrimitiveSet::Realloc(set, size)`: a new base of `size` words with the used ones copied.
    e.register(0x00a3_11e0, |e, a| {
        let size = a[1].max(1);
        let base = e.mem.alloc(size * 4);
        let old = e.mem.u32(a[0]);
        for i in 0..e.mem.u32(a[0] + 8).min(size) {
            let word = e.mem.u32(old + 4 * i);
            e.mem.set_u32(base + 4 * i, word);
        }
        e.mem.set_u32(a[0], base);
        e.mem.set_u32(a[0] + 4, size);
        Ret::default()
    });
}

/// Fixed strings in a stream's table ([`make_stream`]): pooled handles (a count word before each).
pub(super) const STREAM_FIXED_STRINGS: u32 = 0x100;

/// Allocates a `NiStream` with version, binary input/output callbacks, and stream vtable slots, and
/// the tables `NiStream`'s own functions read ([`stream_tables`]).
pub(super) fn make_stream(
    e: &mut Engine,
    version: u32,
    read_fn: u32,
    write_fn: u32,
    save_link_fn: u32,
) -> u32 {
    e.register(FAKE_STREAM_REG_STR, |_, _| 1u32.into_ret());
    e.register(FAKE_STREAM_REG_OBJ, |_, _| 1u32.into_ret());
    let vt = e.mem.alloc(0x40);
    e.mem.set_u32(vt + 0x20, FAKE_STREAM_REG_STR);
    e.mem.set_u32(vt + 0x24, FAKE_STREAM_REG_OBJ);
    e.mem.set_u32(vt + 0x30, save_link_fn);
    let stream = e.mem.alloc(0x5c4);
    let input = e.mem.alloc(0x10);
    e.mem.set_u32(input + 4, 4);
    e.mem.set_u32(input + 8, read_fn);
    let output = e.mem.alloc(0x10);
    e.mem.set_u32(output + 4, 4);
    e.mem.set_u32(output + 0xc, write_fn);
    e.mem.set_u32(stream, vt);
    e.mem.set_u32(stream + 0xd8, version);
    e.mem.set_u32(stream + 0x24c, input);
    e.mem.set_u32(stream + 0x250, output);
    stream_tables(e, stream);
    stream
}

/// The tables `NiStream`'s own functions read, in a stream block of at least 0x5c4 bytes:
/// [`STREAM_FIXED_STRINGS`] pooled fixed strings, room for 0x100 link ids and link-id blocks, and
/// 0x100 empty groups and objects.
pub(super) fn stream_tables(e: &mut Engine, stream: u32) {
    let strings = e.mem.alloc(4 * STREAM_FIXED_STRINGS);
    let pooled = e.mem.alloc(0x10);
    e.mem.set_u32(pooled, 2);
    for i in 0..STREAM_FIXED_STRINGS {
        e.mem.set_u32(strings + 4 * i, pooled + 8);
    }
    e.mem.set_u32(stream + 0x238, strings);
    e.mem.set_u32(stream + 0x23c, STREAM_FIXED_STRINGS);
    e.mem.set_u32(stream + 0x240, STREAM_FIXED_STRINGS);
    e.mem.set_u32(stream + 0x244, STREAM_FIXED_STRINGS);
    for set in [0x254u32, 0x264] {
        let base = e.mem.alloc(0x400);
        e.mem.set_u32(stream + set, base);
        e.mem.set_u32(stream + set + 4, 0x100);
        e.mem.set_u32(stream + set + 8, 0);
    }
    // The groups (`m_kGroups` +0xc8) and objects (`m_kObjects` +0x1ec): 0x100 empty slots each, so
    // `GetGroupFromID` and `GetObjectFromLinkID` (the family's) answer null for the ids a read gives.
    let groups = e.mem.alloc(0x400);
    e.mem.set_u32(stream + 0xcc, groups);
    e.mem.set_u16(stream + 0xd0, 0x100);
    let objects = e.mem.alloc(0x400);
    e.mem.set_u32(stream + 0x1f0, objects);
    e.mem.set_u32(stream + 0x1f4, 0x100);
    e.mem.set_u32(stream + 0x1f8, 0x100);
}

pub(super) const STREAM_LIFECYCLE: &[u32] = &[
    0x00a6_44a0,
    0x00aa_1070,
    0x00aa_10f0,
    0x00ec_61c0,
    0x00a4_7600,
    0x00b6_01a0,
    0x00c1_d790,
];

/// What `NiStream`'s constructor, destructor and `RemoveAllObjects` (the family's) reach outside it:
/// the Ni allocation (a fresh block) and free, the register map's `RemoveAll`, and the object and
/// fixed-string arrays' storage frees (nothing). The clean-up critical section is [`sync_doubles`]';
/// the versions the constructor reads (`011a9b08`..`011a9b10`) are on a mapped page.
pub(super) fn stream_lifecycle_doubles(e: &mut Engine) {
    sync_doubles(e);
    e.map(0x011a_9000, 0x1000);
    e.map(0x011f_4000, 0x1000);
    e.register(0x00ec_61c0, |e, a| {
        e.mem.write(a[0], &vec![a[1] as u8; a[2] as usize]);
        a[0].into_ret()
    });
    e.register(0x00c1_d790, |e, a| e.mem.alloc(a[0] * 4).into_ret());
    e.register(0x00aa_1070, |e, a| e.mem.alloc(a[0].max(1)).into_ret());
    for addr in [0x00aa_10f0u32, 0x00b6_01a0, 0x00a4_7600, 0x00a6_44a0] {
        e.register(addr, |_, _| Ret::default());
    }
}

/// The stream's own reads of `NiObject`'s and `NiObjectNET`'s load, before a class's own fields: the
/// group id (versions `0x05000006` up to `0x0a010072`), the name (a fixed-string index, or a C string's
/// length), and the extra data and controller links (two words: two links, or a count and a link).
/// `NiStream`'s functions that read them are the family's, so they run on both sides and read from the
/// file: [`absorb_net_reads`] answers these with 0 and passes the rest on, so the class's own reads
/// see what the test's read function gives, as before.
pub(super) fn net_reads(version: u32) -> u32 {
    let group = u32::from((0x0500_0006..0x0a01_0072).contains(&version));
    group + 3
}

/// The read function of a [`make_stream`] stream wrapped: its first [`net_reads`] four-byte reads
/// answer 0 (the counts and links of `NiObjectNET`'s load are then none), the others go to the read
/// function it had.
pub(super) fn absorb_net_reads(e: &mut Engine, stream: u32) {
    const WRAPPER: u32 = 0x00ff_2f10;
    let input = e.mem.u32(stream + 0x24c);
    let inner = e.mem.u32(input + 8);
    let left = std::cell::Cell::new(net_reads(e.mem.u32(stream + 0xd8)));
    e.register_double(WRAPPER, move |e, a| {
        if left.get() > 0 && a[2] == 4 {
            left.set(left.get() - 1);
            e.mem.set_u32(a[1], 0);
            return 4u32.into_ret();
        }
        e.call(inner, a)
    });
    e.mem.set_u32(input + 8, WRAPPER);
}

/// A [`make_stream`] stream's link tables in the order `GetNumberOfLinkIDs` and `GetObjectFromLinkID`
/// (the family's) take them: the block counts `counts` then `count_rest`, the link ids 0, 1, 2... and
/// the objects they name `objects` then `object_rest`.
pub(super) fn stream_links(
    e: &mut Engine,
    stream: u32,
    counts: &[u32],
    count_rest: u32,
    objects: &[u32],
    object_rest: u32,
) {
    let blocks = e.mem.u32(stream + 0x264);
    let ids = e.mem.u32(stream + 0x254);
    let table = e.mem.u32(stream + 0x1f0);
    for (k, i) in (0..0x100u32).zip(0usize..) {
        let count = counts.get(i).copied().unwrap_or(count_rest);
        e.mem.set_u32(blocks + 4 * k, count);
        e.mem.set_u32(ids + 4 * k, k);
        let object = objects.get(i).copied().unwrap_or(object_rest);
        e.mem.set_u32(table + 4 * k, object);
    }
}

/// Every slot of a [`make_stream`] stream's objects table holds `object`: `GetObjectFromLinkID`
/// answers it for any link id.
pub(super) fn stream_objects_all(e: &mut Engine, stream: u32, object: u32) {
    let objects = e.mem.u32(stream + 0x1f0);
    for i in 0..0x100 {
        e.mem.set_u32(objects + 4 * i, object);
    }
}

/// Every slot of a [`make_stream`] stream's groups table holds `group(id)`: `GetGroupFromID` answers
/// it.
pub(super) fn stream_groups_all(e: &mut Engine, stream: u32, group: impl Fn(u32) -> u32) {
    let groups = e.mem.u32(stream + 0xcc);
    for i in 0..0x100 {
        e.mem.set_u32(groups + 4 * i, group(i));
    }
}

/// The loader map `NiStream::ms_pkLoaders` (`011f4784`) for `NiStream::CreateObject` (the family's):
/// empty with no `creator` (it finds no class and answers null), else holding one class whose
/// creation function is `creator` (the key comparison, slot 8, matches any name). The hash (slot 4)
/// answers bucket 0; `RegisterLoader`'s `SetAt` stores into the first item, or makes one from the list
/// node pool ([`pool_world`]). [`object_world`] maps its page.
pub(super) fn loader_map(e: &mut Engine, creator: Option<u32>) {
    const HASH: u32 = 0x00ff_2f00;
    const IS_KEY_EQUAL: u32 = 0x00ff_2f04;
    const SET_VALUE: u32 = 0x00ff_2f08;
    let vt = e.mem.alloc(0x10);
    e.mem.set_u32(vt + 4, HASH);
    e.mem.set_u32(vt + 8, IS_KEY_EQUAL);
    e.mem.set_u32(vt + 0xc, SET_VALUE);
    e.register(HASH, |_, _| Ret::default());
    e.register(IS_KEY_EQUAL, |_, _| 1u32.into_ret());
    // A new item's key and value (`SetAt`, for `NiStream::RegisterLoader`).
    e.register(SET_VALUE, |e, a| {
        e.mem.set_u32(a[1] + 4, a[2]);
        e.mem.set_u32(a[1] + 8, a[3]);
        Ret::default()
    });
    let buckets = e.mem.alloc(4);
    if let Some(creator) = creator {
        let item = e.mem.alloc(0xc);
        e.mem.set_u32(item + 8, creator);
        e.mem.set_u32(buckets, item);
    }
    let map = e.mem.alloc(0x10);
    e.mem.set_u32(map, vt);
    e.mem.set_u32(map + 4, 1);
    e.mem.set_u32(map + 8, buckets);
    e.mem.set_u32(0x011f_4784, map);
}

/// [`loader_map`] with no class.
pub(super) fn empty_loader_map(e: &mut Engine) {
    loader_map(e, None);
}

/// Allocates a `NiRTTI` record pointing to a NUL-terminated name string.
pub(super) fn make_rtti(e: &mut Engine, name: &[u8], parent: u32) -> u32 {
    let text = e.mem.alloc((name.len() + 1) as u32);
    for (i, &b) in name.iter().enumerate() {
        e.mem.set_u8(text + i as u32, b);
    }
    e.mem.set_u8(text + name.len() as u32, 0);
    let rtti = e.mem.alloc(8);
    e.mem.set_u32(rtti, text);
    e.mem.set_u32(rtti + 4, parent);
    rtti
}

/// Builds a doubly-linked `NiTPointerList` at `list_addr` from `elements`.
pub(super) fn build_pointer_list(e: &mut Engine, list_addr: u32, elements: &[u32]) {
    let mut prev = 0u32;
    let mut head = 0u32;
    for &elem in elements {
        let node = e.mem.alloc(0xc);
        e.mem.set_u32(node, 0);
        e.mem.set_u32(node + 4, prev);
        e.mem.set_u32(node + 8, elem);
        if prev != 0 {
            e.mem.set_u32(prev, node);
        } else {
            head = node;
        }
        prev = node;
    }
    e.mem.set_u32(list_addr, head);
    e.mem.set_u32(list_addr + 4, prev);
    e.mem.set_u32(list_addr + 8, elements.len() as u32);
}

/// Registers the shared `NiTPointerList` node-pool lock and refill doubles, with optional initial free nodes.
pub(super) fn pool_world(e: &mut Engine, initial_nodes: usize) {
    e.map(0x011c_5000, 0x1000);
    e.mem.set_u32(0x011c_5f80, 0);
    e.mem.set_u32(0x011c_5f84, 0);
    let mut head = 0u32;
    for _ in 0..initial_nodes {
        let node = e.mem.alloc(0xc);
        e.mem.set_u32(node, head);
        head = node;
    }
    e.mem.set_u32(0x011c_5f58, head);
    e.register(0x0040_fbf0, |e, a| {
        e.mem.set_u32(a[0], 1);
        let cnt = e.mem.u32(a[0] + 4).wrapping_add(1);
        e.mem.set_u32(a[0] + 4, cnt);
        Ret::default()
    });
    e.register(0x0043_a080, |e, _| {
        let node = e.mem.alloc(0xc);
        e.mem.set_u32(node, e.mem.u32(0x011c_5f58));
        e.mem.set_u32(0x011c_5f58, node);
        Ret::default()
    });
}

pub(super) fn cloning_process(e: &mut Engine) -> u32 {
    let process = e.mem.alloc(0x40);
    let clones = make_pointer_map(e, &[]);
    let processed = make_pointer_map(e, &[]);
    e.mem.set_u32(process, clones);
    e.mem.set_u32(process + 4, processed);
    process
}

pub(super) fn stream_object(e: &mut Engine, size: u32, class_name: &[u8]) -> u32 {
    const GET_RTTI: u32 = 0x00ff_b1d0;
    const SET_GROUP: u32 = 0x00ff_b1d4;
    let rtti = make_rtti(e, class_name, 0);
    e.register_double(GET_RTTI, move |_, _| rtti.into_ret());
    e.register(SET_GROUP, |_, _| Ret::default());
    let vt = e.mem.alloc(0x88);
    e.mem.set_u32(vt + 8, GET_RTTI);
    e.mem.set_u32(vt + 0x84, SET_GROUP);
    let obj = e.mem.alloc(size);
    e.mem.set_u32(obj, vt);
    obj
}
