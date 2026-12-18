//! The Havok constraints: `bhkBallAndSocketConstraint` (its destructor, cinfo scale, constructor,
//! cinfo clone and creation, clone, cinfo creation, cinfo release and cinfo binary load and save)
//! and `bhkBallSocketConstraintChain` (its cinfo viewer strings, destructor, RTTI and cinfo size,
//! deleting destructors, constructor, cinfo binary load and save, cinfo data creation, clone,
//! cinfo copy, cinfo clone, array holder releases and cinfo creation).
//!
//! **Threads.** Constraints are built and streamed on the thread that owns the world and solved
//! on the Havok threads: [`Threads::Both`] as the family. **Floats.** The cinfo scale copies go
//! through the x87 (`FLD`/`FSTP`) and multiply with the exe's SSE single-precision `MULSS`.

use super::actions::count_up;
use super::actions::enter_scope;
use super::blend::transfer;
use engine_core::ptr::Ptr;
use engine_core::sse;
use engine_core::x87::x87_quiet;
use engine_core::{args, typed_call, Engine};

use super::FAMILY;

/// `MemoryManager` allocation (`00aa3e40`) and free (`00aa4060`): `this` = the manager at
/// `011f6238`.
const MEMORY_ALLOCATE: u32 = 0x00aa_3e40;
const MEMORY_FREE: u32 = 0x00aa_4060;
const MEMORY_MANAGER: u32 = 0x011f_6238;

// ---- bhkBallAndSocketConstraint ----

/// `hkConstraintCinfo` functions (Xbox PDB): `CloneData` (`(this, data, cinfo)`),
/// `LoadBinary` and `SaveBinary` (`(this, stream)`).
const CONSTRAINT_CINFO_CLONE_DATA: u32 = 0x00c8_a1b0;
/// Class vtable and the base-class vtable the inlined constructor stores before it, with the
/// object counters.
const VTABLE_CLASS: u32 = 0x010c_8b0c;
const VTABLE_BASE: u32 = 0x0108_febc;
const COUNT_CLASS: u32 = 0x0126_8648;
const COUNT_BASE: u32 = 0x0126_8188;
/// The vtable of the 0x14-byte block `CreateCinfo` builds.
const VTABLE_CINFO_BLOCK: u32 = 0x010c_8cc8;

/// The inlined `new bhkBallAndSocketConstraint`: a 0x10-byte block from the game heap, the
/// base constructors and the two counters; 0 when the allocation fails.
fn construct_constraint(e: &mut Engine) -> u32 {
    let object = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, 0x10u32)
    );
    if object == 0 {
        return 0;
    }
    typed_call!(
        crate::havok::FAMILY,
        0x00c8_7c30,
        crate::havok::lifecycle::construct(e, crate::word_as(object))
    );
    e.mem.set_u32(object, VTABLE_BASE);
    e.mem.set_u32(object + 0xc, 0);
    count_up(e, COUNT_BASE);
    e.mem.set_u32(object, VTABLE_CLASS);
    count_up(e, COUNT_CLASS);
    object
}

/// A 0x50-byte `hkpBallAndSocketConstraintData` from the Havok allocator (memory-size word at
/// `+4` = 0x50), constructed by `00d54290`.
fn new_constraint_data(e: &mut Engine) -> u32 {
    let router = typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let allocator = e.mem.u32(router + 0x10);
    let block = e.vcall(allocator, 4, &args![0x50u32]).u32();
    e.mem.set_u16(block + 4, 0x50);
    engine_core::typed_call!(crate::havok::FAMILY, 0x00d5_4290, crate::havok::box_contacts::hkpballandsocketconstraintdata_sdk::hkp_ball_and_socket_constraint_data_construct(e,crate::word_as(block)); registers block).u32()
}

// Typed from 00cc9640
pub fn bhk_ball_and_socket_constraint_destructor(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), VTABLE_CLASS);
    typed_call!(
        crate::havok::FAMILY,
        0x00c8_76a0,
        crate::havok::methods::bhk_serializable_kill(e, crate::word_as(this))
    );
    let count: u32 = e.global(COUNT_CLASS);
    e.set_global(COUNT_CLASS, count.wrapping_sub(1));
    typed_call!(
        crate::havok::FAMILY,
        0x00c8_9640,
        crate::havok::bhk_constraint::bhk_constraint_destructor(e, crate::word_as(this))
    );
}

// Typed from 00cc96b0
pub fn hk_ball_and_socket_constraint_cinfo_apply_scale(e: &mut Engine, scale: u32, cinfo: Ptr) {
    if cinfo.addr() == 0 {
        return;
    }
    let scale = f32::from_bits(scale);
    if scale == 1.0 {
        return;
    }
    for lane in 0..8u32 {
        let address = cinfo.addr() + 0x20 + 4 * lane;
        let value = e.mem.f32(address);
        e.mem.set_f32(address, sse::mul(scale, value));
    }
}

// Typed from 00cc9700
pub fn fn_00cc9700(e: &mut Engine) -> u32 {
    construct_constraint(e)
}

// Typed from 00cc9790
pub fn hk_ball_and_socket_constraint_cinfo_clone_data(
    e: &mut Engine,
    this: Ptr,
    data: Ptr,
    info: Ptr,
) -> u32 {
    let (word, saved) = enter_scope(e);
    let source = e.mem.u32(this.addr() + 4);
    let destination = if data.addr() == 0 {
        new_constraint_data(e)
    } else {
        data.addr()
    };
    for offset in (0x20..0x40u32).step_by(4) {
        let value = e.mem.u32(source + offset);
        e.mem.set_u32(destination + offset, value);
    }
    let scale = x87_quiet(e.mem.f32(info.addr() + 0x10));
    if scale != 1.0 {
        typed_call!(
            FAMILY,
            0x00cc_96b0,
            hk_ball_and_socket_constraint_cinfo_apply_scale(
                e,
                scale.to_bits(),
                Ptr::new(destination)
            )
        );
    }
    let answer = e
        .call(CONSTRAINT_CINFO_CLONE_DATA, &args![this, destination, info])
        .u32();
    e.mem.set_u32(word, saved);
    answer
}

// Typed from 00cc9890
pub fn hk_ball_and_socket_constraint_cinfo_create_data(e: &mut Engine, this: Ptr) -> u32 {
    let (word, saved) = enter_scope(e);
    if e.mem.u32(this.addr() + 4) == 0 {
        let data = new_constraint_data(e);
        e.mem.set_u32(this.addr() + 4, data);
    }
    e.mem.set_u32(word, saved);
    0x50
}

// Typed from 00cc9940
pub fn bhk_ball_and_socket_constraint_create_clone(e: &mut Engine, this: Ptr, process: u32) -> u32 {
    let (word, saved) = enter_scope(e);
    typed_call!(
        crate::dispatch::FAMILY,
        0x00c8_76f0,
        crate::dispatch::forward::bhk_serializable_clone_crit_lock(e)
    );
    let clone = construct_constraint(e);
    typed_call!(
        crate::havok::FAMILY,
        0x00c8_9730,
        crate::havok::bhk_constraint::bhk_constraint_copy_members(
            e,
            crate::word_as(this),
            crate::word_as(clone),
            crate::word_as(process)
        )
    );
    typed_call!(
        crate::dispatch::FAMILY,
        0x00c8_7700,
        crate::dispatch::forward::bhk_serializable_clone_crit_unlock(e)
    );
    e.mem.set_u32(word, saved);
    clone
}

// Typed from 00cc9a20
pub fn bhk_ball_and_socket_constraint_create_cinfo(e: &mut Engine, this: Ptr, created: Ptr) -> u32 {
    let (word, saved) = enter_scope(e);
    let missing = e.mem.u32(this.addr() + 0xc) == 0;
    e.mem.set_u8(created.addr(), u8::from(missing));
    if missing {
        let block = e
            .call(MEMORY_ALLOCATE, &args![MEMORY_MANAGER, 0x14u32])
            .u32();
        let cinfo = if block == 0 {
            0
        } else {
            e.mem.set_u32(block + 8, 1);
            e.mem.set_u32(block + 0xc, 0);
            e.mem.set_u32(block + 0x10, 0);
            e.mem.set_u32(block, VTABLE_CINFO_BLOCK);
            e.mem.set_u32(block + 4, 0);
            block + 4
        };
        e.mem.set_u32(this.addr() + 0xc, cinfo);
        if e.mem.u32(this.addr() + 8) != 0 {
            let argument = if cinfo == 0 { 0 } else { cinfo - 4 };
            typed_call!(
                crate::havok::FAMILY,
                0x00c8_9c80,
                crate::havok::bhk_constraint::bhk_constraint_copy_cinfo(
                    e,
                    crate::word_as(this),
                    crate::word_as(argument)
                )
            );
        }
    }
    let cinfo = e.mem.u32(this.addr() + 0xc);
    e.mem.set_u32(word, saved);
    cinfo
}

// Typed from 00cc9af0
#[allow(clippy::cast_possible_truncation)] // The exe reads only the low byte.
pub fn fn_00cc9af0(e: &mut Engine, this: Ptr, flag: u32) {
    let (word, saved) = enter_scope(e);
    if flag as u8 != 0 {
        let cinfo = e.mem.u32(this.addr() + 0xc);
        if cinfo != 0 && cinfo != 4 {
            e.vcall(cinfo - 4, 0, &args![1u32]);
        }
        e.mem.set_u32(this.addr() + 0xc, 0);
    }
    e.mem.set_u32(word, saved);
}

// Typed from 00cc9b80
pub fn hk_ball_and_socket_constraint_cinfo_load_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    typed_call!(
        crate::havok::FAMILY,
        0x00c8_a230,
        crate::havok::bhk_constraint::hk_constraint_cinfo_load_binary(
            e,
            crate::word_as(this),
            crate::word_as(stream)
        )
    );
    let data = e.mem.u32(this.addr() + 4);
    for offset in [0x20u32, 0x30] {
        let file = e.mem.u32(stream.addr() + 0x24c);
        let read = e.mem.u32(file + 8);
        let count = e.with_stack(4, |e, size| {
            e.mem.set_u32(size.addr(), 0x10);
            e.call(read, &args![file, data + offset, 0x10u32, size, 1u32])
                .u32()
        });
        let position = e.mem.u32(file + 4);
        e.mem.set_u32(file + 4, position.wrapping_add(count));
    }
}

// Typed from 00cc9bf0
pub fn hk_ball_and_socket_constraint_cinfo_save_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    typed_call!(
        crate::havok::FAMILY,
        0x00c8_a280,
        crate::havok::bhk_constraint::hk_constraint_cinfo_save_binary(
            e,
            crate::word_as(this),
            crate::word_as(stream)
        )
    );
    let data = e.mem.u32(this.addr() + 4);
    for offset in [0x20u32, 0x30] {
        let file = e.mem.u32(stream.addr() + 0x250);
        let write = e.mem.u32(file + 0xc);
        let count = e.with_stack(4, |e, size| {
            e.mem.set_u32(size.addr(), 0x10);
            e.call(write, &args![file, data + offset, 0x10u32, size, 1u32])
                .u32()
        });
        let position = e.mem.u32(file + 4);
        e.mem.set_u32(file + 4, position.wrapping_add(count));
    }
}

// ---- bhkBallSocketConstraintChain ----

const CHAIN_COPY_MEMBERS: u32 = 0x00d5_3a80;
/// `bhkStream::LoadBinary` / `bhkStream::SaveBinary` (Xbox PDB): `(stream, array)` of 16-byte
/// vectors, cdecl.
/// `hkConstraintCinfo::CloneData` (Xbox PDB): `(this, data, cinfo)`.
const CHAIN_CINFO_CLONE_DATA: u32 = 0x00c8_a1b0;
/// Class vtable and the two base-class vtables the inlined constructor stores before it, with
/// the object counters.
const VTABLE_CHAIN_CLASS: u32 = 0x010c_a06c;
const VTABLE_CHAIN: u32 = 0x010c_a14c;
const VTABLE_CHAIN_BASE: u32 = 0x0108_febc;
const COUNT_CHAIN_CLASS: u32 = 0x0126_863c;
const COUNT_CHAIN: u32 = 0x0126_8f80;
const COUNT_CHAIN_BASE: u32 = 0x0126_8188;
/// The vtable of the cinfo block `CreateCinfo` builds and the vtable the array holder takes
/// when its arrays are freed.
const VTABLE_CHAIN_CINFO_BLOCK: u32 = 0x010c_a22c;
const VTABLE_ARRAY_HOLDER: u32 = 0x0108_ffb4;
/// Capacity words carry flags in the top two bits; this is the empty, unowned value.
const EMPTY_CAPACITY: u32 = 0x8000_0000;

/// The inlined `new bhkBallSocketConstraintChain`: a 0x10-byte block from the game heap, the
/// base constructors and the three counters; 0 when the allocation fails.
fn construct_chain(e: &mut Engine) -> u32 {
    let object = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, 0x10u32)
    );
    if object == 0 {
        return 0;
    }
    typed_call!(
        crate::havok::FAMILY,
        0x00c8_7c30,
        crate::havok::lifecycle::construct(e, crate::word_as(object))
    );
    e.mem.set_u32(object, VTABLE_CHAIN_BASE);
    e.mem.set_u32(object + 0xc, 0);
    count_up(e, COUNT_CHAIN_BASE);
    e.mem.set_u32(object, VTABLE_CHAIN);
    count_up(e, COUNT_CHAIN);
    e.mem.set_u32(object, VTABLE_CHAIN_CLASS);
    count_up(e, COUNT_CHAIN_CLASS);
    object
}

/// A 0x34-byte `hkpBallSocketChainData` from the Havok allocator (memory-size word at `+4` =
/// 0x34), constructed by `00d53d90`.
fn new_chain_data(e: &mut Engine) -> u32 {
    let router = typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let allocator = e.mem.u32(router + 0x10);
    let block = e.vcall(allocator, 4, &args![0x34u32]).u32();
    e.mem.set_u16(block + 4, 0x34);
    typed_call!(
        crate::havok::FAMILY,
        0x00d5_3d90,
        crate::havok::methods::hkp_ball_socket_chain_data_construct(e, crate::word_as(block))
    )
    .addr()
}

/// Grows the array at `array` (data, size, capacity-with-flags) to hold `wanted` elements of
/// `element_size` bytes when its capacity (the low 30 bits of the word at `+8`) is smaller:
/// twice the capacity, or `wanted` when that is not smaller (signed comparisons).
fn reserve_elements(e: &mut Engine, array: u32, wanted: u32, element_size: u32) {
    let router = typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let allocator = e.mem.u32(router + 0x10);
    let capacity = e.mem.u32(array + 8) & 0x3fff_ffff;
    if (capacity as i32) < (wanted as i32) {
        let doubled = capacity.wrapping_add(capacity);
        let new_capacity = if (wanted as i32) < (doubled as i32) {
            doubled
        } else {
            wanted
        };
        typed_call!(
            crate::havok::FAMILY,
            0x00c9_08c0,
            crate::havok::world::reserve(
                e,
                crate::word_as(allocator),
                crate::word_as(array),
                crate::word_as(new_capacity),
                crate::word_as(element_size)
            )
        );
    }
}

/// The four words of the chain data that the stream carries after the constraint pairs.
const CHAIN_DATA_WORDS: [u32; 4] = [0x28, 0x24, 0x2c, 0x30];

// Typed from 00cc8cd0
pub fn hk_ball_socket_chain_cinfo_get_viewer_strings(
    e: &mut Engine,
    this: Ptr,
    strings: Ptr,
) -> u32 {
    typed_call!(
        crate::dispatch::FAMILY,
        0x00cc_5080,
        crate::dispatch::forward::bhkprismaticconstraint_forward_cinfo_get_viewer_strings(
            e,
            crate::word_as(this),
            crate::word_as(strings)
        )
    ; registers this, strings)
    .u32()
}

// Typed from 00cc8ce0
pub fn bhk_ball_socket_constraint_chain_destructor(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), VTABLE_CHAIN_CLASS);
    typed_call!(
        crate::havok::FAMILY,
        0x00c8_76a0,
        crate::havok::methods::bhk_serializable_kill(e, crate::word_as(this))
    );
    let count: u32 = e.global(COUNT_CHAIN_CLASS);
    e.set_global(COUNT_CHAIN_CLASS, count.wrapping_sub(1));
    typed_call!(
        crate::havok::FAMILY,
        0x00d5_3220,
        crate::havok::constraint_chain::bhk_constraint_chain_destructor(e, crate::word_as(this))
    );
}

// Typed from 00cc8d50
pub fn bhk_ball_socket_constraint_chain_get_r_t_t_i(_e: &mut Engine) -> u32 {
    0x0126_8640
}

// Typed from 00cc8d60
pub fn bhk_ball_socket_constraint_chain_q_cinfo_size(_e: &mut Engine) -> u32 {
    0x2c
}

// Typed from 00cc8d70
pub fn bhk_constraint_chain_get_r_t_t_i(_e: &mut Engine) -> u32 {
    0x0126_8f84
}

// Typed from 00cc8d80
pub fn bhk_constraint_chain_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    typed_call!(
        crate::havok::FAMILY,
        0x00d5_3220,
        crate::havok::constraint_chain::bhk_constraint_chain_destructor(e, crate::word_as(this))
    );
    if flags & 1 != 0 {
        typed_call!(
            crate::crt::FAMILY,
            0x00aa_1460,
            crate::crt::ni_file::free_sized(e, crate::word_as(this), 0x10u32)
        );
    }
    this
}

// Typed from 00cc8da0
pub fn bhk_ball_socket_constraint_chain_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    typed_call!(
        FAMILY,
        0x00cc_8ce0,
        bhk_ball_socket_constraint_chain_destructor(e, this)
    );
    if flags & 1 != 0 {
        typed_call!(
            crate::crt::FAMILY,
            0x00aa_1460,
            crate::crt::ni_file::free_sized(e, crate::word_as(this), 0x10u32)
        );
    }
    this
}

// Typed from 00cc8dc0
pub fn fn_00cc8dc0(e: &mut Engine) -> u32 {
    construct_chain(e)
}

// Typed from 00cc8e60
pub fn hk_ball_socket_chain_cinfo_load_binary(e: &mut Engine, this: Ptr, stream: Ptr) -> u32 {
    let me = this.addr();
    e.vcall(me, 0x10, &args![]);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cf_0f40,
        crate::havok::shape_queries_and_streams::bhkstream_dispatch::bhk_stream_load_binary(
            e,
            crate::word_as(stream),
            crate::word_as(me + 0x20)
        )
    );
    let data = e.mem.u32(me + 4);
    if (e.mem.u32(me + 0x24) as i32) > 0 {
        let mut index = 0i32;
        let mut offset = 0u32;
        loop {
            let first = e.mem.u32(me + 0x20).wrapping_add(offset);
            engine_core::typed_call!(crate::havok::FAMILY, 0x00d5_3d30, crate::havok::box_contacts::hkpballsocketchaindata_dispatch::push_pair_copies_both_vectors_after_the_last_element(e,crate::word_as(data),crate::word_as(first),crate::word_as(first + 0x10)));
            offset += 0x20;
            index += 2;
            if index >= e.mem.u32(me + 0x24) as i32 {
                break;
            }
        }
    }
    for word in CHAIN_DATA_WORDS {
        transfer(e, stream.addr(), 0x24c, 8, data + word, 4);
    }
    typed_call!(
        crate::havok::FAMILY,
        0x00d5_3200,
        crate::havok::constraint_chain::hk_constraint_chain_cinfo_load_binary(
            e,
            crate::word_as(this),
            crate::word_as(stream)
        )
    )
}

// Typed from 00cc8f60
pub fn hk_ball_socket_chain_cinfo_save_binary(e: &mut Engine, this: Ptr, stream: Ptr) -> u32 {
    let me = this.addr();
    let data = e.mem.u32(me + 4);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cf_0cf0,
        crate::havok::shape_queries_and_streams::bhkstream_shape_actions::bhk_stream_save_binary(
            e,
            crate::word_as(stream),
            crate::word_as(me + 0x20)
        )
    );
    for word in CHAIN_DATA_WORDS {
        transfer(e, stream.addr(), 0x250, 0xc, data + word, 4);
    }
    typed_call!(
        crate::havok::FAMILY,
        0x00d5_3360,
        crate::havok::constraint_chain::hk_constraint_chain_cinfo_save_binary(
            e,
            crate::word_as(this),
            crate::word_as(stream)
        )
    )
}

// Typed from 00cc9020
pub fn hk_ball_socket_chain_cinfo_create_data(e: &mut Engine, this: Ptr) -> u32 {
    let (word, saved) = enter_scope(e);
    if e.mem.u32(this.addr() + 4) == 0 {
        let data = new_chain_data(e);
        e.mem.set_u32(this.addr() + 4, data);
    }
    e.mem.set_u32(word, saved);
    0x34
}

// Typed from 00cc90d0
pub fn bhk_ball_socket_constraint_chain_create_clone(
    e: &mut Engine,
    this: Ptr,
    process: u32,
) -> u32 {
    let (word, saved) = enter_scope(e);
    typed_call!(
        crate::dispatch::FAMILY,
        0x00c8_76f0,
        crate::dispatch::forward::bhk_serializable_clone_crit_lock(e)
    );
    let clone = construct_chain(e);
    e.call(CHAIN_COPY_MEMBERS, &args![this, clone, process]);
    typed_call!(
        crate::dispatch::FAMILY,
        0x00c8_7700,
        crate::dispatch::forward::bhk_serializable_clone_crit_unlock(e)
    );
    e.mem.set_u32(word, saved);
    clone
}

// Typed from 00cc91c0
pub fn bhk_ball_socket_constraint_chain_copy_cinfo(e: &mut Engine, this: Ptr, out: Ptr) {
    typed_call!(
        crate::havok::FAMILY,
        0x00d5_3900,
        crate::havok::constraint_chain::bhk_constraint_chain_copy_cinfo(
            e,
            crate::word_as(this),
            crate::word_as(out)
        )
    );
    let constraint = if this.addr() == 0 {
        0
    } else {
        e.mem.u32(this.addr() + 8)
    };
    let array = out.addr() + 0x20;
    e.mem.set_u32(out.addr() + 0x24, 0);
    let source = e.mem.u32(constraint + 0xc);
    let count = e.mem.u32(source + 0x1c);
    let wanted = count.wrapping_add(count);
    reserve_elements(e, array, wanted, 0x10);
    e.mem.set_u32(array + 4, wanted);
    let mut index = 0i32;
    while index < e.mem.u32(source + 0x1c) as i32 {
        let from = e.mem.u32(source + 0x18) + 0x20 * index as u32;
        let to = e.mem.u32(array) + 0x20 * index as u32;
        for lane in 0..4u32 {
            let value = e.mem.u32(from + 4 * lane);
            e.mem.set_u32(to + 4 * lane, value);
        }
        for lane in 0..4u32 {
            let value = e.mem.u32(from + 0x10 + 4 * lane);
            e.mem.set_u32(to + 0x10 + 4 * lane, value);
        }
        index += 1;
    }
}

// Typed from 00cc9270
pub fn hk_ball_socket_chain_cinfo_clone_data(
    e: &mut Engine,
    this: Ptr,
    data: Ptr,
    info: Ptr,
) -> u32 {
    let (word, saved) = enter_scope(e);
    let source = e.mem.u32(this.addr() + 4);
    let destination = if data.addr() == 0 {
        new_chain_data(e)
    } else {
        data.addr()
    };
    let wanted = e.mem.u32(source + 0x1c);
    let array = destination + 0x18;
    reserve_elements(e, array, wanted, 0x20);
    e.mem.set_u32(array + 4, wanted);
    let count = e.mem.u32(source + 0x1c);
    let from = e.mem.u32(source + 0x18);
    let to = e.mem.u32(array);
    if (count as i32) > 0 {
        for index in 0..count {
            for lane in 0..8u32 {
                let value = e.mem.u32(from + 0x20 * index + 4 * lane);
                e.mem.set_u32(to + 0x20 * index + 4 * lane, value);
            }
        }
    }
    let scale = x87_quiet(e.mem.f32(info.addr() + 0x10));
    if scale != 1.0 {
        let mut index = 0u32;
        while (index as i32) < e.mem.u32(destination + 0x1c) as i32 {
            let element = e.mem.u32(array) + 0x20 * index;
            for lane in 0..8u32 {
                let address = element + 4 * lane;
                let value = e.mem.f32(address);
                e.mem.set_f32(address, scale * value);
            }
            index += 1;
        }
    }
    let answer = e
        .call(CHAIN_CINFO_CLONE_DATA, &args![this, destination, info])
        .u32();
    e.mem.set_u32(word, saved);
    answer
}

// Typed from 00cc9410
pub fn fn_00cc9410(e: &mut Engine, this: Ptr) {
    let me = this.addr();
    let router = typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let allocator = e.mem.u32(router + 0x10);
    let capacity = e.mem.u32(me + 0x1c);
    e.mem.set_u32(me + 0x18, 0);
    if (capacity as i32) >= 0 {
        let data = e.mem.u32(me + 0x14);
        e.vcall(allocator, 0x10, &args![data, (capacity & 0x3fff_ffff) << 2]);
    }
    e.mem.set_u32(me + 0x14, 0);
    e.mem.set_u32(me + 0x1c, EMPTY_CAPACITY);
    e.mem.set_u32(me, VTABLE_ARRAY_HOLDER);
    typed_call!(
        crate::havok::FAMILY,
        0x00c8_9ac0,
        crate::havok::bhk_constraint::hk_constraint_cinfo_set_data(
            e,
            crate::word_as(this),
            engine_core::Ptr::new(0)
        )
    );
}

// Typed from 00cc94b0
pub fn fn_00cc94b0(e: &mut Engine, this: Ptr) {
    let me = this.addr();
    let router = typed_call!(
        crate::havok::FAMILY,
        0x00c8_5750,
        crate::havok::agents::memory_router(e)
    );
    let allocator = e.mem.u32(router + 0x10);
    let capacity = e.mem.u32(me + 0x28);
    e.mem.set_u32(me + 0x24, 0);
    if (capacity as i32) >= 0 {
        let data = e.mem.u32(me + 0x20);
        e.vcall(allocator, 0x10, &args![data, (capacity & 0x3fff_ffff) << 4]);
    }
    e.mem.set_u32(me + 0x20, 0);
    e.mem.set_u32(me + 0x28, EMPTY_CAPACITY);
    typed_call!(FAMILY, 0x00cc_9410, fn_00cc9410(e, this));
}

// Typed from 00cc9540
pub fn hk_ball_socket_chain_cinfo_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    typed_call!(FAMILY, 0x00cc_94b0, fn_00cc94b0(e, this));
    if flags & 1 != 0 {
        e.call(MEMORY_FREE, &args![MEMORY_MANAGER, this]);
    }
    this
}

// Typed from 00cc9560
pub fn bhk_ball_socket_constraint_chain_create_cinfo(
    e: &mut Engine,
    this: Ptr,
    created: Ptr,
) -> u32 {
    let (word, saved) = enter_scope(e);
    let missing = e.mem.u32(this.addr() + 0xc) == 0;
    e.mem.set_u8(created.addr(), u8::from(missing));
    if missing {
        let block = e
            .call(MEMORY_ALLOCATE, &args![MEMORY_MANAGER, 0x2cu32])
            .u32();
        let cinfo = if block == 0 {
            0
        } else {
            e.mem.set_u32(block + 4, 0);
            e.mem.set_u32(block + 8, 1);
            e.mem.set_u32(block + 0xc, 0);
            e.mem.set_u32(block + 0x10, 0);
            e.mem.set_u32(block + 0x14, 0);
            e.mem.set_u32(block + 0x18, 0);
            e.mem.set_u32(block + 0x1c, EMPTY_CAPACITY);
            e.mem.set_u32(block, VTABLE_CHAIN_CINFO_BLOCK);
            e.mem.set_u32(block + 0x20, 0);
            e.mem.set_u32(block + 0x24, 0);
            e.mem.set_u32(block + 0x28, EMPTY_CAPACITY);
            block + 4
        };
        e.mem.set_u32(this.addr() + 0xc, cinfo);
        if e.mem.u32(this.addr() + 8) != 0 {
            let argument = if cinfo == 0 { 0 } else { cinfo - 4 };
            typed_call!(
                FAMILY,
                0x00cc_91c0,
                bhk_ball_socket_constraint_chain_copy_cinfo(e, this, Ptr::new(argument))
            );
        }
    }
    let cinfo = e.mem.u32(this.addr() + 0xc);
    e.mem.set_u32(word, saved);
    cinfo
}
