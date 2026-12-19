//! The animation keys' shared operations (`NiAnimation`'s key arrays at `00a298f0`'s unit): the
//! create, delete, insert, copy, equal, array and save functions of the float, position, rotation,
//! 20-byte and TCB key types, and the helpers they share. Every key array is `count` keys of `size`
//! bytes with the count in the word before them, from the memory manager; the key readers, the
//! key-type tables' functions and the memory manager stay calls by address (the tables are filled
//! by the registration functions in [`super::key_tables`]).
//!
//! Floats follow ADR-0014's rule: code that runs on main and the AI threads is written once over
//! [`Real`], each operation rounded as the exe's x87 code rounds it on the running thread, and each
//! float the exe stores rounded to a float. The copy functions move float words through
//! `FLD`/`FSTP`, which quiets a signalling NaN ([`x87_quiet_bits`]).

use super::{float_keys, pos_keys, rot_keys, FAMILY};
use engine_core::ptr::Ptr;
use engine_core::x87::{x87_load32, x87_quiet_bits, x87_store32};
use engine_core::{args, typed_call, Engine};

// ---- The addresses the key arrays' code calls ----

/// The memory manager singleton, its `Allocate` (`thiscall`, the size) and `Deallocate`
/// (`thiscall`, the block).
pub(crate) const MEMORY_MANAGER: u32 = 0x011f_6238;
pub(crate) const MEMORY_ALLOCATE: u32 = 0x00aa_3e40;
pub(crate) const MEMORY_DEALLOCATE: u32 = 0x00aa_4060;
/// The compiler's array constructor iterator (`stdcall`, (array, element size, count,
/// constructor)).
pub(crate) const VECTOR_CONSTRUCT: u32 = 0x0040_1050;
/// Non-native key stream and comparison helpers.
const THREE_FLOATS_EQUAL: u32 = 0x0043_90c0;
/// Default byte value returned by `00a291d0`.
const STEP_VALUE: u32 = 0x011f_367d;
/// The byte count of `count` keys of `size` bytes with the count word: `count * size + 4`, all ones
/// when either step overflows.
pub(crate) fn key_array_bytes(count: u32, size: u32) -> u32 {
    count.saturating_mul(size).saturating_add(4)
}

/// The array functions' shared body: `count` keys of `size` bytes from the memory manager (the
/// count in the word before them), built by the array constructor iterator with `constructor` when
/// there is one. Answers the keys (null when the allocation fails).
pub(crate) fn alloc_keys(e: &mut Engine, count: u32, size: u32, constructor: Option<u32>) -> u32 {
    let block = e
        .call(
            MEMORY_ALLOCATE,
            &args![MEMORY_MANAGER, key_array_bytes(count, size)],
        )
        .u32();
    if block == 0 {
        return 0;
    }
    e.mem.set_u32(block, count);
    if let Some(constructor) = constructor {
        typed_call!(
            crate::dispatch::FAMILY,
            0x0040_1050,
            crate::dispatch::math::construct_array(
                e,
                crate::word_as(block + 4),
                crate::word_as(size),
                crate::word_as(count),
                crate::word_as(constructor)
            )
        );
    }
    block + 4
}

/// The create functions' shared body: `count` keys of `size` bytes from the memory manager (the
/// count in the word before them; null when the allocation fails), built by the array constructor
/// iterator with `constructor` when there is one, then each read from the stream by `load_key`.
pub(crate) fn create_keys(
    e: &mut Engine,
    stream: Ptr,
    count: u32,
    size: u32,
    constructor: Option<u32>,
    mut load_key: impl FnMut(&mut Engine, Ptr, Ptr),
) -> u32 {
    let keys = alloc_keys(e, count, size, constructor);
    let mut key = keys;
    for _ in 0..count {
        load_key(e, Ptr::new(key), stream);
        key = key.wrapping_add(size);
    }
    keys
}

/// Reads `size` bytes from the stream's input into `destination`, the byte-count word at `count`
/// set to `size` first.
pub(crate) fn stream_read(e: &mut Engine, stream: Ptr, destination: u32, size: u32, count: u32) {
    // NiStream::m_pkIstr (Xbox PDB) +0x24c; the input's position +4 and read function +8.
    let input = e.mem.u32(stream.addr() + 0x24c);
    let function = e.mem.u32(input + 8);
    e.mem.set_u32(count, size);
    let done = e
        .call(function, &args![input, destination, size, count, 1u32])
        .u32();
    let position = e.mem.u32(input + 4).wrapping_add(done);
    e.mem.set_u32(input + 4, position);
}

/// Writes `size` bytes from `source` to the stream's output, the byte-count word at `count` set to
/// `size` first.
pub(crate) fn stream_write(e: &mut Engine, stream: Ptr, source: u32, size: u32, count: u32) {
    // NiStream::m_pkOstr (Xbox PDB) +0x250; the output's position +4 and write function +0xc.
    let output = e.mem.u32(stream.addr() + 0x250);
    let function = e.mem.u32(output + 0xc);
    e.mem.set_u32(count, size);
    let done = e
        .call(function, &args![output, source, size, count, 1u32])
        .u32();
    let position = e.mem.u32(output + 4).wrapping_add(done);
    e.mem.set_u32(output + 4, position);
}

/// The copy functions' shared body: the `size / 4` words of `source` to `dest` in order, the words
/// at `floats` through the x87 stack (`FLD`/`FSTP`, which quiets a signalling NaN), the others
/// moved.
pub(crate) fn copy_key(e: &mut Engine, dest: Ptr, source: Ptr, size: u32, floats: &[u32]) {
    for offset in (0..size).step_by(4) {
        let bits = e.mem.u32(source.addr() + offset);
        let bits = if floats.contains(&offset) {
            x87_quiet_bits(bits)
        } else {
            bits
        };
        e.mem.set_u32(dest.addr() + offset, bits);
    }
}

/// Allocates `count + 1` keys of `size` bytes (optionally constructed) and copies the prefix and
/// suffix of `old` around `*index_at` via `_memcpy`, re-reading `*count_at` and `*index_at` around
/// calls as the executable does.
pub(crate) fn grow_and_split_keys(
    e: &mut Engine,
    old: u32,
    count_at: Ptr,
    index_at: u32,
    size: u32,
    constructor: Option<u32>,
) -> u32 {
    let grown = e.mem.u32(count_at.addr()).wrapping_add(1);
    let new = alloc_keys(e, grown, size, constructor);
    let index = e.mem.u32(index_at);
    let before = index.wrapping_mul(size);
    typed_call!(
        crate::crt::FAMILY,
        0x00ec_44d0,
        crate::crt::mem::memcpy(
            e,
            crate::word_as(new),
            crate::word_as(old),
            crate::word_as(before)
        )
    );
    let count = e.mem.u32(count_at.addr());
    let index = e.mem.u32(index_at);
    if count > index {
        let offset = index.wrapping_mul(size);
        typed_call!(
            crate::crt::FAMILY,
            0x00ec_44d0,
            crate::crt::mem::memcpy(
                e,
                crate::word_as(offset.wrapping_add(new).wrapping_add(size)),
                crate::word_as(offset.wrapping_add(old)),
                crate::word_as((count - index).wrapping_mul(size))
            )
        );
    }
    new
}

/// Increments `*count_at`, frees `old` (when non-null), and stores `new` into `*keys_at`.
pub(crate) fn commit_inserted_keys(
    e: &mut Engine,
    keys_at: Ptr,
    count_at: Ptr,
    old: u32,
    new: u32,
) {
    let count = e.mem.u32(count_at.addr());
    e.mem.set_u32(count_at.addr(), count.wrapping_add(1));
    if old != 0 {
        e.call(
            MEMORY_DEALLOCATE,
            &args![MEMORY_MANAGER, old.wrapping_sub(4)],
        );
    }
    e.mem.set_u32(keys_at.addr(), new);
}

/// The insert functions' shared body (`cdecl`, (time, &keys, &count)): when `00a3d5d0` finds a
/// free index for `time` (else false), a new array of `count + 1` keys (as [`alloc_keys`]), the
/// keys before the index and those from it copied around the new one (`_memcpy`), the new key's
/// time (through the x87 stack) and the `value_bytes` bytes after it from the buffer `value` fills
/// (`value(e, time, old keys, count, buffer)`), the count one up, the old block given back (when not
/// null) and the new keys stored. Answers true.
#[allow(clippy::too_many_arguments)] // The exe's ABI hands the insert body this many parts.
pub(crate) fn insert_key(
    e: &mut Engine,
    time: f32,
    keys_at: Ptr,
    count_at: Ptr,
    size: u32,
    constructor: Option<u32>,
    value_bytes: u32,
    value: &mut dyn FnMut(&mut Engine, u32, u32, u32, u32),
) -> bool {
    let time_bits = x87_quiet_bits(time.to_bits());
    let old = e.mem.u32(keys_at.addr());
    e.with_stack(4 + value_bytes.next_multiple_of(4), |e, local| {
        let index_at = local.addr();
        let value_at = index_at + 4;
        let count = e.mem.u32(count_at.addr());
        if !typed_call!(
            FAMILY,
            0x00a3_d5d0,
            insert_position(
                e,
                f32::from_bits(time_bits),
                Ptr::new(old),
                count,
                Ptr::new(index_at),
                size
            )
        ) {
            return false;
        }
        let new = grow_and_split_keys(e, old, count_at, index_at, size, constructor);
        let count = e.mem.u32(count_at.addr());
        value(e, time_bits, old, count, value_at);
        let key = new.wrapping_add(e.mem.u32(index_at).wrapping_mul(size));
        e.mem.set_u32(key, time_bits);
        for byte in 0..value_bytes {
            let value = e.mem.u8(value_at + byte);
            e.mem.set_u8(key + 4 + byte, value);
        }
        commit_inserted_keys(e, keys_at, count_at, old, new);
        true
    })
}

// ---- The functions ----

// Typed from 00a2a5a0
/// The 8-byte float keys' create function (`cdecl`, (stream, count)): [`create_keys`] with
/// `00a26eb0` reading each key. Answers the keys.
pub fn create_float_keys(e: &mut Engine, stream: Ptr, count: u32) -> u32 {
    create_keys(e, stream, count, 8, None, |e, key, stream| {
        typed_call!(FAMILY, 0x00a2_6eb0, load_float_key(e, key, stream));
    })
}

// Typed from 00a2a600
/// The shared key delete function (`cdecl`, the keys): gives the block (the count word before the
/// keys) back to the memory manager; nothing for null.
pub fn delete_keys(e: &mut Engine, keys: u32) {
    if keys != 0 {
        e.call(
            MEMORY_DEALLOCATE,
            &args![MEMORY_MANAGER, keys.wrapping_sub(4)],
        );
    }
}

// Typed from 00a2a620
/// The 8-byte float keys' insert function (`cdecl`, (time, &keys, &count)): [`insert_key`], the new
/// key's value from `00a26d70` on the old keys with type 1, stored as a `float`.
pub fn insert_float_key(e: &mut Engine, time: f32, keys_at: Ptr, count_at: Ptr) -> bool {
    insert_key(
        e,
        time,
        keys_at,
        count_at,
        8,
        None,
        4,
        &mut |e, time, old, count, value| {
            let v = typed_call!(
                FAMILY,
                0x00a2_6d70,
                float_keys::gen_interp_default(e, f32::from_bits(time), Ptr::new(old), 1, count, 8)
            );
            e.mem.set_u32(value, x87_store32(v));
        },
    )
}

// Typed from 00a2a7b0
/// The 16-byte position keys' copy function (`cdecl`, (destination, source)): the time through the
/// x87 stack, the position moved.
pub fn copy_position_key(e: &mut Engine, dest: Ptr, source: Ptr) {
    copy_key(e, dest, source, 0x10, &[0]);
}

// Typed from 00a2a7e0
/// The position keys' equal function (a jump to `00a27760`): answers its answer.
pub fn equal_position_keys(e: &mut Engine, first: Ptr, second: Ptr) -> u32 {
    u32::from(typed_call!(
        FAMILY,
        0x00a2_7760,
        equal_pos_keys(e, first, second)
    ))
}

// Typed from 00a2a8e0
/// The 16-byte position keys' create function (`cdecl`, (stream, count)): [`create_keys`] with
/// `00a27430` reading each key. Answers the keys.
pub fn create_position_keys(e: &mut Engine, stream: Ptr, count: u32) -> u32 {
    create_keys(e, stream, count, 0x10, None, |e, key, stream| {
        typed_call!(FAMILY, 0x00a2_7430, load_pos_key(e, key, stream));
    })
}

// Typed from 00a2a940
/// The 16-byte position keys' insert function (`cdecl`, (time, &keys, &count)): [`insert_key`], the
/// new key's position from `00a276a0` on the old keys with type 1.
pub fn insert_position_key(e: &mut Engine, time: f32, keys_at: Ptr, count_at: Ptr) -> bool {
    insert_key(
        e,
        time,
        keys_at,
        count_at,
        0x10,
        None,
        12,
        &mut |e, time, old, count, value| {
            typed_call!(
                FAMILY,
                0x00a2_76a0,
                pos_keys::gen_interp_default(
                    e,
                    Ptr::new(value),
                    f32::from_bits(time),
                    Ptr::new(old),
                    1,
                    count,
                    0x10
                )
            );
        },
    )
}

// Typed from 00a2ab10
/// The 20-byte keys' copy function (`cdecl`, (destination, source)): the time through the x87
/// stack, the four words after it moved.
pub fn copy_key20(e: &mut Engine, dest: Ptr, source: Ptr) {
    copy_key(e, dest, source, 0x14, &[0]);
}

// Typed from 00a2ab40
/// The 20-byte rotation keys' array function (`cdecl`, the count): `count` keys built by
/// `00a2bdb0`.
pub fn array_rotation_keys(e: &mut Engine, count: u32) -> u32 {
    alloc_keys(e, count, 0x14, Some(0x00a2_bdb0))
}

// Typed from 00a2abc0
/// The 20-byte keys' create function (`cdecl`, (stream, count)): [`create_keys`] of 0x14-byte keys
/// built by `00a2bdb0` and read by `00a29640`. Answers the keys.
pub fn create_rotation_keys(e: &mut Engine, stream: Ptr, count: u32) -> u32 {
    create_keys(
        e,
        stream,
        count,
        0x14,
        Some(0x00a2_bdb0),
        |e, key, stream| {
            typed_call!(
                crate::dispatch::FAMILY,
                0x00a2_9640,
                crate::dispatch::lifecycle::ni_color_a_invoke_load_base(e, key, stream)
            );
        },
    )
}

// Typed from 00a2ac30
/// The 20-byte rotation keys' insert function (`cdecl`, (time, &keys, &count)): [`insert_key`] (keys
/// built by `00a2bdb0`), the new key's quaternion from `00a289b0` on the old keys with type 1; after
/// an insert `00a28ab0` runs on the new keys and count.
pub fn insert_rotation_key(e: &mut Engine, time: f32, keys_at: Ptr, count_at: Ptr) -> bool {
    if !insert_key(
        e,
        time,
        keys_at,
        count_at,
        0x14,
        Some(0x00a2_bdb0),
        16,
        &mut |e, time, old, count, value| {
            typed_call!(
                FAMILY,
                0x00a2_89b0,
                rot_keys::gen_interp_default(
                    e,
                    Ptr::new(value),
                    f32::from_bits(time),
                    Ptr::new(old),
                    1,
                    count,
                    0x14
                )
            );
        },
    ) {
        return false;
    }
    let keys = e.mem.u32(keys_at.addr());
    let count = e.mem.u32(count_at.addr());
    typed_call!(
        FAMILY,
        0x00a2_8ab0,
        rot_keys::prepare(e, Ptr::new(keys), count, 0x14u8)
    );
    true
}

// Typed from 00a2ae10
/// The TCB position keys' copy function (`cdecl`, (destination, source)): the 0x4c bytes, the
/// time, tension, continuity and bias through the x87 stack, the rest moved.
pub fn copy_tcb_position_key(e: &mut Engine, dest: Ptr, source: Ptr) {
    copy_key(e, dest, source, 0x4c, &[0, 0x10, 0x14, 0x18]);
}

// Typed from 00a2ae90
/// The TCB position keys' equal function (`cdecl`, two keys): the position keys' equal function
/// (`00a27760`; its answer when false), then tension, continuity and bias compared as floats
/// (`FUCOMPP`: NaN unequal) and the four float triples from +0x1c compared by `004390c0`.
/// Answers 1 or 0.
pub fn equal_tcb_position_keys(e: &mut Engine, first: Ptr, second: Ptr) -> u32 {
    if !typed_call!(FAMILY, 0x00a2_7760, equal_pos_keys(e, first, second)) {
        return 0;
    }
    let (f, s) = (first.addr(), second.addr());
    for offset in [0x10u32, 0x14, 0x18] {
        if f64::from(f32::from_bits(e.mem.u32(s + offset)))
            != f64::from(f32::from_bits(e.mem.u32(f + offset)))
        {
            return 0;
        }
    }
    for offset in [0x1cu32, 0x28, 0x34, 0x40] {
        if !e
            .call(THREE_FLOATS_EQUAL, &args![f + offset, s + offset])
            .bool()
        {
            return 0;
        }
    }
    1
}

// Typed from 00a2af30
/// The TCB position keys' array function (`cdecl`, the count): `count` keys of 0x4c bytes, not
/// constructed.
pub fn array_tcb_position_keys(e: &mut Engine, count: u32) -> u32 {
    alloc_keys(e, count, 0x4c, None)
}

// Typed from 00a2b980
/// The TCB position key's load function (`thiscall` on the key, the stream): the time and position
/// (`00a27430`), then the 4-byte tension (+0x10), continuity (+0x14) and bias (+0x18); the stream
/// argument's stack word is the byte-count word.
pub fn load_tcb_position_key(e: &mut Engine, this: Ptr, stream: Ptr) {
    typed_call!(FAMILY, 0x00a2_7430, load_pos_key(e, this, stream));
    e.with_stack(4, |e, count| {
        for offset in [0x10u32, 0x14, 0x18] {
            stream_read(e, stream, this.addr() + offset, 4, count.addr());
        }
    });
}

// Typed from 00a2ba10
/// The TCB position key's save function (`cdecl`, (stream, key)): the time and position
/// (`00a27450`), then the 4-byte tension (+0x10), continuity (+0x14) and bias (+0x18); the key
/// argument's stack word is the byte-count word.
pub fn save_tcb_position_key(e: &mut Engine, stream: Ptr, key: Ptr) {
    typed_call!(FAMILY, 0x00a2_7450, save_pos_key(e, stream, key));
    e.with_stack(4, |e, count| {
        for offset in [0x10u32, 0x14, 0x18] {
            stream_write(e, stream, key.addr() + offset, 4, count.addr());
        }
    });
}

// Typed from 00a2bb00
/// The TCB position keys' create function (`cdecl`, (stream, count)): [`create_keys`] of 0x4c-byte
/// keys read by `00a2b980`. Answers the keys.
pub fn create_tcb_position_keys(e: &mut Engine, stream: Ptr, count: u32) -> u32 {
    create_keys(e, stream, count, 0x4c, None, |e, key, stream| {
        typed_call!(FAMILY, 0x00a2_b980, load_tcb_position_key(e, key, stream));
    })
}

// Typed from 00a2bb60
/// The TCB position keys' save function (`cdecl`, (stream, keys, count)): `00a2ba10` on each
/// 0x4c-byte key.
pub fn save_tcb_position_keys(e: &mut Engine, stream: Ptr, keys: Ptr, count: u32) {
    let mut key = keys.addr();
    for _ in 0..count {
        typed_call!(
            FAMILY,
            0x00a2_ba10,
            save_tcb_position_key(e, stream, Ptr::new(key))
        );
        key = key.wrapping_add(0x4c);
    }
}

// Typed from 00a2bbf0
/// The TCB rotation keys' copy function (`cdecl`, (destination, source)): the 0x40 bytes, the
/// time, tension, continuity and bias (+0x14..+0x1c) through the x87 stack, the rest moved.
pub fn copy_tcb_rotation_key(e: &mut Engine, dest: Ptr, source: Ptr) {
    copy_key(e, dest, source, 0x40, &[0, 0x14, 0x18, 0x1c]);
}

// ---- gamebryo-016 key operations ----

// Typed from 00a3d520
/// `NiAnimationKey::Equal`: compares two animation keys' times (`FUCOMPP`: NaN unequal).
pub fn times_equal(e: &mut Engine, first: Ptr, second: Ptr) -> u32 {
    let a = x87_load32(e.mem.u32(first.addr()));
    let b = x87_load32(e.mem.u32(second.addr()));
    u32::from(b == a)
}

// Typed from 00a3d5d0
/// Finds the insertion index for `time` among `count` sorted keys of stride `size & 0xff`;
/// returns `false` if a key already exists at `time` (or on NaN).
#[allow(clippy::neg_cmp_op_on_partial_ord)] // NaN-aware as the exe.
pub fn insert_position(
    e: &mut Engine,
    time: f32,
    keys: Ptr,
    count: u32,
    index_at: Ptr,
    size: u32,
) -> bool {
    e.mem.set_u32(index_at.addr(), 0);
    if count == 0 {
        return true;
    }
    let t = x87_load32(time.to_bits());
    let stride = size & 0xff;
    loop {
        let index = e.mem.u32(index_at.addr());
        let key = stride.wrapping_mul(index).wrapping_add(keys.addr());
        let key_time = x87_load32(e.mem.u32(key));
        if !(key_time < t) {
            return key_time > t;
        }
        let index = index.wrapping_add(1);
        e.mem.set_u32(index_at.addr(), index);
        if index >= count {
            return true;
        }
    }
}

// Typed from 00a3da50
pub fn stream_write_u32(e: &mut Engine, stream: Ptr, source: Ptr) {
    e.with_stack(4, |e, count| {
        stream_write(e, stream, source.addr(), 4, count.addr());
    });
}

// Typed from 00a26df0
/// Reads 4 bytes from `stream`'s input binary stream into `destination`.
pub fn stream_read_u32(e: &mut Engine, stream: Ptr, destination: Ptr) {
    e.with_stack(4, |e, count| {
        stream_read(e, stream, destination.addr(), 4, count.addr());
    });
}

// Typed from 00a26eb0
/// Loads a float key's time (`00a3da20`) and 4-byte value (+4).
pub fn load_float_key(e: &mut Engine, this: Ptr, stream: Ptr) {
    typed_call!(
        crate::dispatch::FAMILY,
        0x00a3_da20,
        crate::dispatch::object_callbacks::ni_stream_update_2(e, this, stream)
    );
    e.with_stack(4, |e, count| {
        stream_read(e, stream, this.addr() + 4, 4, count.addr());
    });
}

// Typed from 00a26ef0
/// Saves a float key's time (`00a3da50`) and 4-byte value (+4).
pub fn save_float_key(e: &mut Engine, stream: Ptr, key: Ptr) {
    typed_call!(FAMILY, 0x00a3_da50, stream_write_u32(e, stream, key));
    e.with_stack(4, |e, count| {
        stream_write(e, stream, key.addr().wrapping_add(4), 4, count.addr());
    });
}

// Typed from 00a26f30
/// Compares two 16-byte Bezier float keys (time/value via `00a26b00`, then in/out tangents).
pub fn equal_bez_float_keys(e: &mut Engine, first: Ptr, second: Ptr) -> bool {
    let base = typed_call!(
        crate::dispatch::FAMILY,
        0x00a2_6b00,
        crate::dispatch::runtime_objects::query_offset(e, first.addr(), second.addr())
    );
    if base & 0xff == 0 {
        return false;
    }
    let at = |e: &Engine, key: Ptr, offset: u32| x87_load32(e.mem.u32(key.addr() + offset));
    at(e, first, 8) == at(e, second, 8) && at(e, first, 0xc) == at(e, second, 0xc)
}

// Typed from 00a26f80
/// Copies a 16-byte Bezier float key (all four floats through x87).
pub fn copy_bez_float_key(e: &mut Engine, dest: Ptr, source: Ptr) {
    copy_key(e, dest, source, 0x10, &[0, 4, 8, 0xc]);
}

// Typed from 00a26fa0
/// Compiler vector destructor iterator (`stdcall`): invokes `destructor` on elements from last to
/// first.
pub fn vector_destruct_iterator(
    e: &mut Engine,
    array: u32,
    size: u32,
    count: i32,
    destructor: u32,
) -> u32 {
    let mut eax = size.wrapping_mul(count as u32);
    let mut element = array.wrapping_add(eax);
    let mut left = count.wrapping_sub(1);
    while left >= 0 {
        element = element.wrapping_sub(size);
        eax = e.call(destructor, &args![element]).u32();
        left = left.wrapping_sub(1);
    }
    eax
}

// Typed from 00a27040
/// Allocates `count` uninitialized 16-byte Bezier float keys.
pub fn array_bez_float_keys(e: &mut Engine, count: u32) -> u32 {
    alloc_keys(e, count, 0x10, None)
}

// Typed from 00a27250
/// Allocates and loads `count` 16-byte Bezier float keys from `stream`.
pub fn create_bez_float_keys(e: &mut Engine, stream: Ptr, count: u32) -> u32 {
    let keys = alloc_keys(e, count, 0x10, None);
    e.with_stack(4, |e, local| {
        let mut key = keys;
        for _ in 0..count {
            typed_call!(
                FAMILY,
                0x00a2_6eb0,
                load_float_key(e, Ptr::new(key), stream)
            );
            stream_read(e, stream, key.wrapping_add(8), 4, local.addr());
            stream_read(e, stream, key.wrapping_add(0xc), 4, local.addr());
            key = key.wrapping_add(0x10);
        }
    });
    keys
}

// Typed from 00a27320
/// Saves `count` 16-byte Bezier float keys to `stream`.
pub fn save_bez_float_keys(e: &mut Engine, stream: Ptr, keys: Ptr, count: u32) {
    if count == 0 {
        return;
    }
    e.with_stack(4, |e, word| {
        let mut key = keys.addr();
        for _ in 0..count {
            typed_call!(
                FAMILY,
                0x00a2_6ef0,
                save_float_key(e, stream, Ptr::new(key))
            );
            stream_write(e, stream, key.wrapping_add(8), 4, word.addr());
            stream_write(e, stream, key.wrapping_add(0xc), 4, word.addr());
            key = key.wrapping_add(0x10);
        }
    });
}

// Typed from 00a27430
/// Loads a position key's time (`00a3da20`) and 3D point (+4, via `00a59be0`).
pub fn load_pos_key(e: &mut Engine, this: Ptr, stream: Ptr) {
    typed_call!(
        crate::dispatch::FAMILY,
        0x00a3_da20,
        crate::dispatch::object_callbacks::ni_stream_update_2(e, this, stream)
    );
    engine_core::typed_call!(
        crate::nimain::FAMILY,
        0x00a5_9be0,
        crate::nimain::color::color_load_binary(
            e,
            crate::word_as(this.addr() + 4),
            crate::word_as(stream)
        )
    );
}

// Typed from 00a27450
/// Saves a position key's time (`00a3da50`) and 3D point (+4, via `00a69780`).
pub fn save_pos_key(e: &mut Engine, stream: Ptr, key: Ptr) {
    typed_call!(FAMILY, 0x00a3_da50, stream_write_u32(e, stream, key));
    engine_core::typed_call!(
        crate::nimain::FAMILY,
        0x00a6_9780,
        crate::nimain::color::color_save_binary(
            e,
            crate::word_as(key.addr().wrapping_add(4)),
            crate::word_as(stream)
        )
    );
}

// Typed from 00a27760
/// Compares two position keys (time via `00a3d520` and 3 floats at +4..+0xc).
pub fn equal_pos_keys(e: &mut Engine, first: Ptr, second: Ptr) -> bool {
    if typed_call!(FAMILY, 0x00a3_d520, times_equal(e, first, second)) & 0xff == 0 {
        return false;
    }
    [4u32, 8, 0xc].iter().all(|&offset| {
        x87_load32(e.mem.u32(first.addr() + offset))
            == x87_load32(e.mem.u32(second.addr() + offset))
    })
}

// Typed from 00a27b60
/// Copies a 0x40-byte Bezier position key (time through x87, remaining 15 words plain).
pub fn copy_bez_pos_key(e: &mut Engine, dest: Ptr, source: Ptr) {
    copy_key(e, dest, source, 0x40, &[0]);
}

// Typed from 00a27bd0
/// Compares two 0x40-byte Bezier position keys (time/pos, in-tangent, out-tangent).
pub fn equal_bez_pos_keys(e: &mut Engine, first: Ptr, second: Ptr) -> bool {
    if !typed_call!(FAMILY, 0x00a2_7760, equal_pos_keys(e, first, second)) {
        return false;
    }
    let same = [0x10u32, 0x14, 0x18].iter().all(|&offset| {
        x87_load32(e.mem.u32(first.addr() + offset))
            == x87_load32(e.mem.u32(second.addr() + offset))
    });
    same && e
        .call(
            THREE_FLOATS_EQUAL,
            &args![first.addr() + 0x1c, second.addr() + 0x1c],
        )
        .bool()
}

// Typed from 00a27c40
/// Allocates `count` uninitialized 0x40-byte Bezier position keys.
pub fn array_bez_pos_keys(e: &mut Engine, count: u32) -> u32 {
    alloc_keys(e, count, 0x40, None)
}

// Typed from 00a281e0
/// Allocates and loads `count` 0x40-byte Bezier position keys from `stream`.
pub fn create_bez_pos_keys(e: &mut Engine, stream: Ptr, count: u32) -> u32 {
    let keys = alloc_keys(e, count, 0x40, None);
    let mut key = keys;
    for _ in 0..count {
        typed_call!(FAMILY, 0x00a2_7430, load_pos_key(e, Ptr::new(key), stream));
        engine_core::typed_call!(
            crate::nimain::FAMILY,
            0x00a5_9be0,
            crate::nimain::color::color_load_binary(
                e,
                crate::word_as(key.wrapping_add(0x10)),
                crate::word_as(stream)
            )
        );
        engine_core::typed_call!(
            crate::nimain::FAMILY,
            0x00a5_9be0,
            crate::nimain::color::color_load_binary(
                e,
                crate::word_as(key.wrapping_add(0x1c)),
                crate::word_as(stream)
            )
        );
        key = key.wrapping_add(0x40);
    }
    keys
}

// Typed from 00a28260
/// Saves `count` 0x40-byte Bezier position keys to `stream`.
pub fn save_bez_pos_keys(e: &mut Engine, stream: Ptr, keys: Ptr, count: u32) {
    let mut key = keys.addr();
    for _ in 0..count {
        typed_call!(FAMILY, 0x00a2_7450, save_pos_key(e, stream, Ptr::new(key)));
        engine_core::typed_call!(
            crate::nimain::FAMILY,
            0x00a6_9780,
            crate::nimain::color::color_save_binary(
                e,
                crate::word_as(key.wrapping_add(0x10)),
                crate::word_as(stream)
            )
        );
        engine_core::typed_call!(
            crate::nimain::FAMILY,
            0x00a6_9780,
            crate::nimain::color::color_save_binary(
                e,
                crate::word_as(key.wrapping_add(0x1c)),
                crate::word_as(stream)
            )
        );
        key = key.wrapping_add(0x40);
    }
}

// Typed from 00a28720
/// Saves a rotation key's time (`00a3da50`) and quaternion (+4, via `00a6e4a0`).
pub fn save_rot_key(e: &mut Engine, stream: Ptr, key: Ptr) {
    typed_call!(FAMILY, 0x00a3_da50, stream_write_u32(e, stream, key));
    typed_call!(
        crate::nimain::FAMILY,
        0x00a6_e4a0,
        crate::nimain::quaternion::save_binary(e, Ptr::new(key.addr() + 4), stream)
    );
}

// Typed from 00a28a80
/// Compares two rotation keys (time via `00a3d520`, quaternion at +4 via `00a92660`).
pub fn equal_rot_keys(e: &mut Engine, first: Ptr, second: Ptr) -> bool {
    if typed_call!(FAMILY, 0x00a3_d520, times_equal(e, first, second)) & 0xff == 0 {
        return false;
    }
    typed_call!(
        crate::culling::FAMILY,
        0x00a9_2660,
        crate::culling::update::bound_equal(
            e,
            Ptr::new(first.addr() + 4),
            Ptr::new(second.addr() + 4)
        )
    )
}

// Typed from 00a28d40
/// Copies a 0x24-byte Bezier rotation key (time through x87, remaining 8 words plain).
pub fn copy_bez_rot_key(e: &mut Engine, dest: Ptr, source: Ptr) {
    copy_key(e, dest, source, 0x24, &[0]);
}

// Typed from 00a28ea0
/// Compares two 0x24-byte Bezier rotation keys (time/quat via `00a28a80`, intermediate at +0x14).
pub fn equal_bez_rot_keys(e: &mut Engine, first: Ptr, second: Ptr) -> bool {
    if !typed_call!(FAMILY, 0x00a2_8a80, equal_rot_keys(e, first, second)) {
        return false;
    }
    typed_call!(
        crate::culling::FAMILY,
        0x00a9_2660,
        crate::culling::update::bound_equal(
            e,
            Ptr::new(first.addr() + 0x14),
            Ptr::new(second.addr() + 0x14)
        )
    )
}

// Typed from 00a28ed0
/// Saves `count` 0x24-byte Bezier rotation keys to `stream`.
pub fn save_bez_rot_keys(e: &mut Engine, stream: Ptr, keys: Ptr, count: u32) {
    let mut key = keys.addr();
    for _ in 0..count {
        typed_call!(FAMILY, 0x00a2_8720, save_rot_key(e, stream, Ptr::new(key)));
        key = key.wrapping_add(0x24);
    }
}

// Typed from 00a28f00
/// Allocates `count` constructed 0x24-byte Bezier rotation keys.
pub fn array_bez_rot_keys(e: &mut Engine, count: u32) -> u32 {
    alloc_keys(e, count, 0x24, Some(0x00a2_bdb0))
}

// Typed from 00a290a0
/// Allocates and loads `count` 0x24-byte Bezier rotation keys from `stream`.
pub fn create_bez_rot_keys(e: &mut Engine, stream: Ptr, count: u32) -> u32 {
    create_keys(
        e,
        stream,
        count,
        0x24,
        Some(0x00a2_bdb0),
        |e, key, stream| {
            typed_call!(
                crate::dispatch::FAMILY,
                0x00a2_9640,
                crate::dispatch::lifecycle::ni_color_a_invoke_load_base(e, key, stream)
            );
        },
    )
}

// Typed from 00a291a0
/// Compares two step/bool keys (time via `00a3d520`, byte at +4).
pub fn equal_bool_keys(e: &mut Engine, first: Ptr, second: Ptr) -> bool {
    if typed_call!(FAMILY, 0x00a3_d520, times_equal(e, first, second)) & 0xff == 0 {
        return false;
    }
    e.mem.u8(first.addr() + 4) == e.mem.u8(second.addr() + 4)
}

// Typed from 00a291d0
/// Stores the default step-key byte (`011f367d`) at `result`.
pub fn bool_step_default(
    e: &mut Engine,
    _unused_0: u32,
    _unused_1: u32,
    _unused_2: u32,
    result: Ptr,
) {
    let value = e.mem.u8(STEP_VALUE);
    e.mem.set_u8(result.addr(), value);
}

// Typed from 00a291e0
/// Constant-zero curvature callback for non-curved key types.
pub fn zero_curvature(_e: &mut Engine, _unused_0: u32, _unused_1: u32) -> f32 {
    0.0
}
