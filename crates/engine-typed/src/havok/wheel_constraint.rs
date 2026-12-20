//! `bhkWheelConstraint`: the destructor, RTTI, deleting destructor and factory of the wheel
//! constraint, the unnamed cinfo-block constructor, and the cinfo's clone/create/load/save.
//! It shares the constraint-construction helpers with the other constraint classes: the base
//! constructor and vtable with its live counter, the clone lock, and the cinfo adoption.
//! Runs on the main and AI threads. Floats: the vector scaling is `f32` lane by lane (SSE); the
//! floats copied through the x87 are quieted as `FLD`/`FSTP` quiets them.

use super::bshavok::{enter_scope, havok_allocate, leave_scope, stream_transfer};
use engine_core::ptr::Ptr;
use engine_core::x87::x87_quiet_bits;
use engine_core::{args, typed_call, Engine};

/// The wheel constraint's vtable and live counter, its cinfo block's vtable, and the data
/// block's constructor (`00d4edc0`, thiscall on the block, answers it).
const WHEEL_VTABLE: u32 = 0x010c_9a14;
const WHEEL_COUNT: u32 = 0x0126_85e8;
const WHEEL_CINFO_BLOCK_VTABLE: u32 = 0x010c_9af0;
/// Size of the data block.
const DATA_SIZE: u32 = 0x160;
/// The data fields the cinfo reads and writes, as `(offset, size)` in stream order.
const STREAMED_FIELDS: [(u32, u32); 10] = [
    (0x20, 0x40),
    (0x60, 0x40),
    (0xd0, 0x30),
    (0x100, 0x30),
    (0x140, 0x10),
    (0x150, 0x10),
    (0xa4, 4),
    (0xa8, 4),
    (0xb0, 4),
    (0xb4, 4),
];
/// The base constraint machinery: the constructor (`00c87c30`), the base vtable, the live
/// constraint counter, the heap allocate (`00aa13e0`), the clone lock and unlock, the memory
/// manager and its allocate, the base copy members (`00c89730`), the cinfo adoption
/// (`00c89c80`), the cinfo base routines and the constraint destructor body (`00c89640`).
const CONSTRAINT_BASE_VTABLE: u32 = 0x0108_febc;
const CONSTRAINT_COUNT: u32 = 0x0126_8188;
const MEMORY_MANAGER: u32 = 0x011f_6238;
const MEMORY_MANAGER_ALLOCATE: u32 = 0x00aa_3e40;

/// `counter += 1`, as `ADD dword ptr [counter], 1` does.
pub(in crate::havok) fn bump(e: &mut Engine, counter: u32) {
    let value = e.mem.u32(counter);
    e.mem.set_u32(counter, value.wrapping_add(1));
}

/// Constructs a constraint object in `block` (when there is one): the base constructor, the
/// base vtable, a zero at `+0xC` and the base counter, then the wheel vtable and its counter.
fn construct_constraint(e: &mut Engine, block: u32) -> u32 {
    if block == 0 {
        return 0;
    }
    typed_call!(
        crate::havok::FAMILY,
        0x00c8_7c30,
        crate::havok::lifecycle::construct(e, crate::word_as(block))
    );
    e.mem.set_u32(block, CONSTRAINT_BASE_VTABLE);
    e.mem.set_u32(block + 0xc, 0);
    bump(e, CONSTRAINT_COUNT);
    e.mem.set_u32(block, WHEEL_VTABLE);
    bump(e, WHEEL_COUNT);
    block
}

/// Allocates a 0x10-byte constraint object from the game heap and constructs it; 0 when the
/// allocation failed.
fn new_constraint(e: &mut Engine) -> u32 {
    let block = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, 0x10u32)
    );
    construct_constraint(e, block)
}

/// Moves the data fields (`STREAMED_FIELDS`) of the holder `this` between its data block and
/// the stream through the stream's endpoint at `stream + endpoint` (function at
/// `function_offset`), each with a length cell initialised to the field size and flag 1.
fn transfer_fields(e: &mut Engine, this: Ptr, stream: u32, endpoint: u32, function_offset: u32) {
    let data = e.mem.u32(this.addr() + 4);
    for (offset, size) in STREAMED_FIELDS {
        let object = e.mem.u32(stream + endpoint);
        stream_transfer(
            e,
            object,
            function_offset,
            data + offset,
            size,
            Some(size),
            1,
        );
    }
}

/// `MULPS` of a broadcast `scale` by the four floats at `address`, stored back.
fn scale_vector(e: &mut Engine, address: u32, scale: f32) {
    for lane in 0..4 {
        let value = e.mem.f32(address + 4 * lane);
        e.mem.set_f32(address + 4 * lane, scale * value);
    }
}

// Typed from 00cc5090
pub fn destruct(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), WHEEL_VTABLE);
    typed_call!(
        crate::havok::FAMILY,
        0x00c8_76a0,
        crate::havok::methods::bhk_serializable_kill(e, crate::word_as(this))
    );
    let count = e.mem.u32(WHEEL_COUNT);
    e.mem.set_u32(WHEEL_COUNT, count.wrapping_sub(1));
    typed_call!(
        crate::havok::FAMILY,
        0x00c8_9640,
        crate::havok::bhk_constraint::bhk_constraint_destructor(e, crate::word_as(this))
    );
}

// Typed from 00cc5100
pub fn get_rtti(_e: &mut Engine) -> u32 {
    0x0126_85ec
}

// Typed from 00cc5110
pub fn scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(super::FAMILY, 0x00cc_5090, destruct(e, this));
    if flags & 1 != 0 {
        typed_call!(
            crate::crt::FAMILY,
            0x00aa_1460,
            crate::crt::ni_file::free_sized(e, crate::word_as(this), 0x10u32)
        );
    }
    this
}

// Typed from 00cc5130
pub fn factory(e: &mut Engine) -> u32 {
    new_constraint(e)
}

// Typed from 00cc51c0
pub fn cinfo_block_construct(e: &mut Engine, this: Ptr) -> Ptr {
    let block = this.addr();
    e.mem.set_u32(block + 4, 0);
    e.mem.set_u32(block + 8, 1);
    e.mem.set_u32(block + 0xc, 0);
    e.mem.set_u32(block + 0x10, 0);
    e.mem.set_u32(block, WHEEL_CINFO_BLOCK_VTABLE);
    this
}

// Typed from 00cc51e0
pub fn cinfo_clone_data(e: &mut Engine, this: Ptr, data: u32, context: u32) -> u32 {
    let saved = enter_scope(e);
    let source = e.mem.u32(this.addr() + 4);
    let data = if data == 0 {
        let block = havok_allocate(e, DATA_SIZE);
        engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00d4_edc0,
            crate::havok::geometry_vectors::hkp_wheel_constraint_data_constructor(
                e,
                crate::word_as(block)
            )
        )
        .addr()
    } else {
        data
    };
    for vector in [0x50, 0x90] {
        for lane in 0..4 {
            let value = e.mem.u32(source + vector + 4 * lane);
            e.mem.set_u32(data + vector + 4 * lane, value);
        }
    }
    for offset in [0xa4, 0xa8, 0xb0, 0xb4] {
        let value = x87_quiet_bits(e.mem.u32(source + offset));
        e.mem.set_u32(data + offset, value);
    }
    let scale = f32::from_bits(x87_quiet_bits(e.mem.u32(context + 0x10)));
    if scale != 1.0 {
        scale_vector(e, data + 0x50, scale);
        scale_vector(e, data + 0x90, scale);
    }
    typed_call!(
        crate::havok::FAMILY,
        0x00c8_a1b0,
        crate::havok::bhk_constraint::hk_constraint_cinfo_clone_data(
            e,
            crate::word_as(this),
            crate::word_as(data),
            crate::word_as(context)
        )
    );
    leave_scope(e, saved);
    // The base CloneData has a void ABI, whose return record has a zero EAX.
    0
}

// Typed from 00cc5340
/// `hkWheelConstraintCinfo::CreateData` (Xbox PDB): builds the holder's data block when it has
/// none (0x160 bytes and the constructor `00d4edc0`). Answers the size, 0x160.
pub fn cinfo_create_data(e: &mut Engine, this: Ptr) -> u32 {
    let saved = enter_scope(e);
    if e.mem.u32(this.addr() + 4) == 0 {
        let block = havok_allocate(e, DATA_SIZE);
        let data = engine_core::typed_call!(
            crate::havok::FAMILY,
            0x00d4_edc0,
            crate::havok::geometry_vectors::hkp_wheel_constraint_data_constructor(
                e,
                crate::word_as(block)
            )
        )
        .addr();
        e.mem.set_u32(this.addr() + 4, data);
    }
    leave_scope(e, saved);
    DATA_SIZE
}

// Typed from 00cc53f0
/// `bhkWheelConstraint::CreateClone` (Xbox PDB): a new wheel constraint filled from `this`
/// under the clone lock. Answers the clone.
pub fn create_clone(e: &mut Engine, this: Ptr, context: u32) -> u32 {
    let saved = enter_scope(e);
    typed_call!(
        crate::dispatch::FAMILY,
        0x00c8_76f0,
        crate::dispatch::forward::bhk_serializable_clone_crit_lock(e)
    );
    let clone = new_constraint(e);
    typed_call!(
        crate::havok::FAMILY,
        0x00c8_9730,
        crate::havok::bhk_constraint::bhk_constraint_copy_members(
            e,
            crate::word_as(this),
            crate::word_as(clone),
            crate::word_as(context)
        )
    );
    typed_call!(
        crate::dispatch::FAMILY,
        0x00c8_7700,
        crate::dispatch::forward::bhk_serializable_clone_crit_unlock(e)
    );
    leave_scope(e, saved);
    clone
}

// Typed from 00cc54d0
/// `bhkWheelConstraint::CreateCinfo` (Xbox PDB): stores whether the cinfo block (`this +
/// 0xC`) is still missing in the byte `created` points to and, when it is, allocates one
/// (0x14 bytes from the memory manager, with the reference count 1 at `+8`, the wheel cinfo
/// block vtable `010c9af0` and the cinfo at `+4`), stores the cinfo's address in `this + 0xC`
/// and hands the block to `00c89c80` if `this + 8` is set. Answers `this + 0xC`.
pub fn create_cinfo(e: &mut Engine, this: Ptr, created: u32) -> u32 {
    let saved = enter_scope(e);
    let object = this.addr();
    let missing = e.mem.u32(object + 0xc) == 0;
    e.mem.set_u8(created, u8::from(missing));
    if missing {
        let block = e
            .call(MEMORY_MANAGER_ALLOCATE, &args![MEMORY_MANAGER, 0x14u32])
            .u32();
        let cinfo = if block != 0 {
            e.mem.set_u32(block + 8, 1);
            e.mem.set_u32(block + 0xc, 0);
            e.mem.set_u32(block + 0x10, 0);
            e.mem.set_u32(block, WHEEL_CINFO_BLOCK_VTABLE);
            e.mem.set_u32(block + 4, 0);
            block + 4
        } else {
            0
        };
        e.mem.set_u32(object + 0xc, cinfo);
        if e.mem.u32(object + 8) != 0 {
            let start = if cinfo == 0 { 0 } else { cinfo - 4 };
            typed_call!(
                crate::havok::FAMILY,
                0x00c8_9c80,
                crate::havok::bhk_constraint::bhk_constraint_copy_cinfo(
                    e,
                    crate::word_as(this),
                    crate::word_as(start)
                )
            );
        }
    }
    let result = e.mem.u32(object + 0xc);
    leave_scope(e, saved);
    result
}

// Typed from 00cc55a0
pub fn load_binary(e: &mut Engine, this: Ptr, stream: u32) {
    typed_call!(
        crate::havok::FAMILY,
        0x00c8_a230,
        crate::havok::bhk_constraint::hk_constraint_cinfo_load_binary(
            e,
            crate::word_as(this),
            crate::word_as(stream)
        )
    );
    transfer_fields(e, this, stream, 0x24c, 8);
}

// Typed from 00cc5730
pub fn save_binary(e: &mut Engine, this: Ptr, stream: u32) {
    typed_call!(
        crate::havok::FAMILY,
        0x00c8_a280,
        crate::havok::bhk_constraint::hk_constraint_cinfo_save_binary(
            e,
            crate::word_as(this),
            crate::word_as(stream)
        )
    );
    transfer_fields(e, this, stream, 0x250, 0xc);
}
