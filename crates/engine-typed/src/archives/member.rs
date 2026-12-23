//! Reading a member of a BSA, optionally through a zlib stream.
use super::FAMILY;
use super::{
    file_list::{allocate, free},
    files::{
        self, add_to as advance, BUFFER, BUFFER_POS, BUFFER_READ_SIZE, BUFFER_SIZE, FILE_NAME,
        FILE_NAME_SIZE, FILE_SIZE, GOOD, PLAIN_WRITE, TRUE_POS,
    },
    lookup::{add_ref, release},
    loose,
    opening::strcpy_s,
    records, search_paths,
};
use crate::{crt, dispatch, shader};
use engine_core::prelude::*;
use engine_core::sync_direct;

const ARCHIVE: u32 = 0x158;
const OFFSET: u32 = 0x15c;
const STREAM: u32 = 0x160;
const OUTPUT: u32 = 0x164;
const UNPACKED: u32 = 0x168;
const CAPACITY: u32 = 0x16c;
const CURSOR: u32 = 0x170;
const PRODUCED: u32 = 0x174;
const LIMIT: u32 = 0x011f_8164;
const FILE_TABLE: u32 = 0x010a_45fc;
const COMPRESSED_TABLE: u32 = 0x010a_464c;

fn change_swap(e: &mut Engine, this: Ptr, swap: bool, read: u32) {
    if swap {
        typed_call!(FAMILY, 0x00af_f990, files::set_endian_swap(e, this, swap));
    } else {
        e.mem.set_u32(this.addr() + 8, read);
        e.mem.set_u32(this.addr() + 12, PLAIN_WRITE);
    }
}

fn enter(e: &mut Engine, base: u32) {
    let owner = e.mem.u32(base + ARCHIVE);
    e.vcall(owner, 0x18, &args![]);
    let owner = e.mem.u32(base + ARCHIVE);
    if owner != 0 {
        sync_direct::enter_critical_section(e, owner.wrapping_add(0x19c));
    }
}
fn leave(e: &mut Engine, base: u32) {
    let owner = e.mem.u32(base + ARCHIVE);
    if owner != 0 {
        sync_direct::leave_critical_section(e, owner.wrapping_add(0x19c));
    }
}
fn copy(e: &mut Engine, dst: u32, src: u32, n: u32) {
    typed_call!(crt::FAMILY, 0x00ec_44d0, crt::mem::memcpy(e, dst, src, n));
}
fn storage(e: &mut Engine, owner: u32) -> u32 {
    typed_call!(
        shader::FAMILY,
        0x00aa_1ac0,
        shader::d3d_shader::get_field_20(e, Ptr::new(owner))
    )
}
fn position(e: &Engine, file: u32) -> u32 {
    match e.mem.u32(file.wrapping_add(0x38)) {
        u32::MAX => e.mem.u32(file + TRUE_POS),
        pos => pos,
    }
}
fn transfer(e: &mut Engine, base: u32, buffer: u32, slot: u32) -> u32 {
    enter(e, base);
    let target = e.mem.u32(base + OFFSET).wrapping_add(position(e, base));
    let owner = e.mem.u32(base + ARCHIVE);
    if position(e, owner) != target {
        e.vcall(owner, 0x14, &args![target, 0u32]);
    }
    let owner = e.mem.u32(base + ARCHIVE);
    let size = e.mem.u32(base + FILE_SIZE);
    let done = e.vcall(owner, slot, &args![buffer, size]).u32();
    advance(e, base + TRUE_POS, done);
    leave(e, base);
    done
}
fn flush(e: &mut Engine, base: u32) {
    typed_call!(crt::FAMILY, 0x00aa_15a0, crt::ni_file::flush(e, base));
}
fn end(e: &mut Engine, stream: u32) {
    typed_call!(
        dispatch::FAMILY,
        0x00b4_5db0,
        dispatch::object_callbacks::update_in_order_2(e, stream)
    );
}

// Typed from 00afbfa0
pub fn set_swap(e: &mut Engine, this: Ptr, swap: bool) {
    change_swap(e, this, swap, 0x00af_bf80);
}

// Typed from 00afc620
pub fn set_compressed_swap(e: &mut Engine, this: Ptr, swap: bool) {
    change_swap(e, this, swap, 0x00af_c660);
}

// Typed from 00afbc70
pub fn transfer_30(e: &mut Engine, this: Ptr, buffer: u32, _unused_2: u32) -> u32 {
    transfer(e, this.addr(), buffer, 0x30)
}

// Typed from 00afbde0
pub fn transfer_2c(e: &mut Engine, this: Ptr, buffer: u32, _unused_2: u32) -> u32 {
    transfer(e, this.addr(), buffer, 0x2c)
}

// Typed from 00afb780
pub fn size(e: &mut Engine, this: Ptr) -> u32 {
    e.mem.u32(this.addr() + FILE_SIZE)
}

// Typed from 00afc0a0
pub fn unpacked_size(e: &mut Engine, this: Ptr) -> u32 {
    e.mem.u32(this.addr() + UNPACKED)
}

// Typed from 00afc0c0
pub fn unpacked_length(e: &mut Engine, this: Ptr) -> u32 {
    e.mem.u32(this.addr() + UNPACKED)
}

// Typed from 00afbf60
pub fn attached(e: &mut Engine, this: Ptr) -> bool {
    e.mem.u32(this.addr() + ARCHIVE) != 0
}

// Typed from 00afc410
pub fn compressed_attached(e: &mut Engine, this: Ptr) -> bool {
    e.mem.u32(this.addr() + ARCHIVE) != 0
}

// Typed from 00afb5f0
pub fn open(e: &mut Engine, this: Ptr, _unused_1: u8, _unused_2: u8) -> bool {
    let base = this.addr();
    if e.mem.u32(base + BUFFER) != 0 {
        return true;
    }
    for field in [BUFFER_POS, BUFFER_READ_SIZE, BUFFER] {
        e.mem.set_u32(base + field, 0);
    }
    if e.mem.u32(base + BUFFER_SIZE) != 0 && e.mem.u32(base + BUFFER) == 0 {
        let size = e.mem.u32(base + BUFFER_SIZE);
        let block = allocate(e, size);
        e.mem.set_u32(base + BUFFER, block);
    }
    e.mem.set_u8(base + GOOD, 1);
    e.mem.u8(base + GOOD) != 0
}

// Typed from 00afc060
pub fn open_compressed(e: &mut Engine, this: Ptr, first: u8, second: u8) -> bool {
    typed_call!(FAMILY, 0x00af_b5f0, open(e, this, first, second))
}

// Typed from 00afb670
pub fn seek(e: &mut Engine, this: Ptr, offset: u32, origin: u32) {
    let base = this.addr();
    let pos = base + TRUE_POS;
    let before = e.mem.u32(pos);
    let size = e.mem.u32(base + FILE_SIZE);
    match origin {
        1 => {
            advance(e, pos, offset);
            if e.mem.u32(pos) > e.mem.u32(base + FILE_SIZE) {
                let end = e.mem.u32(base + FILE_SIZE);
                e.mem.set_u32(pos, end);
            }
        }
        2 => {
            let mut distance = (offset as i32).unsigned_abs();
            if distance > size {
                distance = e.mem.u32(base + FILE_SIZE);
            }
            let end = e.mem.u32(base + FILE_SIZE);
            e.mem.set_u32(pos, end.wrapping_sub(distance));
        }
        _ => {
            let target = if offset > size {
                e.mem.u32(base + FILE_SIZE)
            } else {
                offset
            };
            e.mem.set_u32(pos, target);
        }
    }
    let moved = e.mem.u32(pos).wrapping_sub(before);
    advance(e, base + BUFFER_POS, moved);
    if e.mem.u32(base + BUFFER_POS) >= e.mem.u32(base + BUFFER_READ_SIZE) {
        flush(e, base);
    }
}

// Typed from 00afb520
pub fn destroy(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.mem.set_u32(base, FILE_TABLE);
    let block = e.mem.u32(base + BUFFER);
    if block != 0 {
        free(e, block);
    }
    e.mem.set_u32(base + BUFFER, 0);
    e.mem.set_u8(base + GOOD, 0);
    let owner = e.mem.u32(base + ARCHIVE);
    if owner != 0 {
        release(e, owner);
    }
    typed_call!(FAMILY, 0x00af_f240, files::destruct(e, this));
}

// Typed from 00afbfe0
pub fn destroy_compressed(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.mem.set_u32(base, COMPRESSED_TABLE);
    let stream = e.mem.u32(base + STREAM);
    if stream != 0 {
        end(e, stream);
        free(e, stream);
    }
    let output = e.mem.u32(base + OUTPUT);
    if output != 0 {
        free(e, output);
    }
    typed_call!(FAMILY, 0x00af_b520, destroy(e, this));
}

// Typed from 00afb7a0
pub fn read_at(e: &mut Engine, this: Ptr, buffer: Ptr, count: u32, skip: u32) -> u32 {
    let base = this.addr();
    let owner = |e: &Engine| e.mem.u32(base + ARCHIVE);
    let mut at = e
        .mem
        .u32(base + OFFSET)
        .wrapping_add(e.mem.u32(base + TRUE_POS))
        .wrapping_add(skip);
    enter(e, base);
    let current = e.mem.u32(owner(e) + 0x1c);
    let start = current.wrapping_sub(e.mem.u32(owner(e) + BUFFER_READ_SIZE));
    let mut out = buffer.addr();
    let mut needed = count;
    let mut prefix = 0;
    if (start as i32) <= at as i32 && (at as i32) < current as i32 {
        let offset = at.wrapping_sub(start);
        let left = e.mem.u32(owner(e) + BUFFER_READ_SIZE).wrapping_sub(offset);
        prefix = if (left as i32) > (count as i32) {
            count
        } else {
            left
        };
        let src = storage(e, owner(e)).wrapping_add(offset);
        copy(e, out, src, prefix);
        out = out.wrapping_add(prefix);
        if count == prefix {
            leave(e, base);
            return count;
        }
        needed = needed.wrapping_sub(prefix);
        at = at.wrapping_add(prefix);
    }
    let file = owner(e);
    e.mem.set_u32(file + BUFFER_POS, 0);
    e.mem.set_u32(file + BUFFER_READ_SIZE, 0);
    let delta = at.wrapping_sub(current);
    if delta != 0 {
        let origin = e.global::<u32>(0x010a_2484);
        e.call(0x00aa_16d0, &args![file, delta, origin]);
        e.mem.set_u32(file + TRUE_POS, at);
    }
    let size = e.mem.u32(base + FILE_SIZE);
    if e.mem
        .u32(base + TRUE_POS)
        .wrapping_add(needed)
        .wrapping_add(skip)
        > size
    {
        let used = e.mem.u32(base + TRUE_POS).wrapping_add(skip);
        needed = e.mem.u32(base + FILE_SIZE).wrapping_sub(used);
    }
    let file = owner(e);
    let (read, delivered) = if at >= e.mem.u32(file + FILE_SIZE) {
        (0, 0)
    } else if needed < e.mem.u32(file + BUFFER_SIZE) {
        let dst = storage(e, file);
        let n = typed_call!(
            crt::FAMILY,
            0x00aa_1570,
            crt::ni_file::read_direct(e, file, dst, needed)
        );
        let p = owner(e);
        e.mem.set_u32(p + BUFFER_POS, n);
        let p = owner(e);
        e.mem.set_u32(p + BUFFER_READ_SIZE, n);
        let bytes = n.min(needed);
        let src = storage(e, owner(e));
        copy(e, out, src, bytes);
        (n, bytes)
    } else {
        let n = typed_call!(
            crt::FAMILY,
            0x00aa_1570,
            crt::ni_file::read_direct(e, file, out, needed)
        );
        (n, n)
    };
    let file = owner(e);
    e.mem.set_u32(file + TRUE_POS, at.wrapping_add(read));
    leave(e, base);
    delivered.wrapping_add(prefix)
}

// Typed from 00afbbf0
pub fn read(e: &mut Engine, this: Ptr, buffer: Ptr, size: u32) -> u32 {
    let base = this.addr();
    let end = e.mem.u32(base + FILE_SIZE);
    let bytes = if size.wrapping_add(e.mem.u32(base + TRUE_POS)) > end {
        e.mem
            .u32(base + FILE_SIZE)
            .wrapping_sub(e.mem.u32(base + TRUE_POS))
    } else {
        size
    };
    let n = typed_call!(
        FAMILY,
        0x00b0_1800,
        loose::buffered_read(e, this, buffer.addr(), bytes)
    );
    advance(e, base + TRUE_POS, n);
    n
}

// Typed from 00afbf80
pub fn read_callback(e: &mut Engine, stream: Ptr, buffer: Ptr, size: u32) -> u32 {
    typed_call!(FAMILY, 0x00af_bbf0, read(e, stream, buffer, size))
}

// Typed from 00afc660
pub fn inflate_callback(e: &mut Engine, stream: Ptr, buffer: Ptr, size: u32) -> u32 {
    typed_call!(
        FAMILY,
        0x00af_c0e0,
        read_compressed(e, stream, buffer, size)
    )
}

fn refill(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    let dst = e.mem.u32(base + BUFFER);
    let size = e.mem.u32(base + BUFFER_SIZE);
    let n = typed_call!(
        FAMILY,
        0x00af_b7a0,
        read_at(e, this, Ptr::new(dst), size, 0)
    );
    e.mem.set_u32(base + BUFFER_READ_SIZE, n);
}
fn names_in_data(e: &Engine, base: u32) -> bool {
    let owner = e.mem.u32(base + ARCHIVE);
    e.mem.u32(owner + super::tables::HEADER_FLAGS) & 0x100 != 0
}

// Typed from 00afb300
pub fn construct(
    e: &mut Engine,
    this: Ptr,
    name: Ptr,
    archive: u32,
    offset: u32,
    size: u32,
    whole: u32,
) -> Ptr {
    let base = this.addr();
    typed_call!(
        FAMILY,
        0x00af_f180,
        search_paths::bs_file_construct(e, this)
    );
    e.mem.set_u32(base, FILE_TABLE);
    e.mem.set_u32(base + ARCHIVE, 0);
    let held = e.mem.u32(base + ARCHIVE);
    if held != 0 {
        add_ref(e, held);
    }
    let path = base + FILE_NAME;
    if !name.is_null() {
        strcpy_s(e, path, FILE_NAME_SIZE, name.addr());
    }
    e.mem.set_u32(base + BUFFER, 0);
    typed_call!(
        FAMILY,
        0x00af_d1b0,
        records::assign(e, Ptr::new(base + ARCHIVE), archive)
    );
    e.mem.set_u32(base + OFFSET, offset);
    e.mem.set_u32(base + FILE_SIZE, size);
    typed_call!(FAMILY, 0x00af_bfa0, set_swap(e, this, false));
    let limit = e.global::<u32>(LIMIT);
    let capacity = if size > limit && whole != u32::MAX {
        e.global::<u32>(LIMIT)
    } else {
        size
    };
    e.mem.set_u32(base + BUFFER_SIZE, capacity);
    typed_call!(FAMILY, 0x00af_b5f0, open(e, this, 0, 0));
    if whole == u32::MAX || names_in_data(e, base) {
        refill(e, this);
        if names_in_data(e, base) {
            let cursor = |e: &Engine| {
                e.mem
                    .u32(base + BUFFER)
                    .wrapping_add(e.mem.u32(base + BUFFER_POS))
            };
            let n = u32::from(e.mem.u8(cursor(e)));
            let src = cursor(e).wrapping_add(1);
            copy(e, path, src, n);
            e.mem.set_u8(path.wrapping_add(n), 0);
            advance(e, base + BUFFER_POS, n + 1);
            e.mem.set_u32(base + TRUE_POS, n + 1);
        }
    }
    this
}

// Typed from 00afc430
pub fn construct_compressed(
    e: &mut Engine,
    this: Ptr,
    name: Ptr,
    archive: u32,
    offset: u32,
    size: u32,
    whole: u32,
) -> Ptr {
    let base = this.addr();
    typed_call!(
        FAMILY,
        0x00af_b300,
        construct(e, this, name, archive, offset, size, whole)
    );
    e.mem.set_u32(base, COMPRESSED_TABLE);
    typed_call!(FAMILY, 0x00af_c620, set_compressed_swap(e, this, false));
    typed_call!(
        FAMILY,
        0x00af_bbf0,
        read(e, this, Ptr::new(base + UNPACKED), 4)
    );
    let block = allocate(e, 0x1be0);
    e.mem.set_u32(base + STREAM, block);
    let stream = |e: &Engine| e.mem.u32(base + STREAM);
    for field in [0x20, 0x24, 0x28, 4, 0] {
        let z = stream(e);
        e.mem.set_u32(z + field, 0);
    }
    let z = stream(e);
    e.mem.set_u32(z + 0x1c, block.wrapping_add(0x38));
    let z = stream(e);
    if typed_call!(
        dispatch::FAMILY,
        0x00b4_3fe0,
        dispatch::operations::initialize_inflate_stream(e, z, 0x010a_4590, 0x38)
    ) != 0
    {
        let z = stream(e);
        end(e, z);
        let z = stream(e);
        free(e, z);
        e.mem.set_u32(base + STREAM, 0);
        return this;
    }
    let len = e.mem.u32(base + UNPACKED);
    let cap = e.global::<u32>(LIMIT);
    e.mem.set_u32(base + CAPACITY, len.min(cap));
    let n = e.mem.u32(base + CAPACITY);
    let output = allocate(e, n);
    e.mem.set_u32(base + OUTPUT, output);
    e.mem.set_u32(base + CURSOR, 0);
    e.mem.set_u32(base + PRODUCED, 0);
    this
}

const AVAIL_IN: u32 = 4;
const NEXT_OUT: u32 = 12;
const AVAIL_OUT: u32 = 16;

fn inflate_block(e: &mut Engine, this: Ptr, z: u32, remaining: &mut u32) -> u32 {
    let base = this.addr();
    let cap = e.mem.u32(base + CAPACITY);
    e.mem.set_u32(z + AVAIL_OUT, cap);
    let dst = e.mem.u32(base + OUTPUT);
    e.mem.set_u32(z + NEXT_OUT, dst);
    while e.mem.u32(z + AVAIL_OUT) != 0 {
        let left = e
            .mem
            .u32(base + BUFFER_READ_SIZE)
            .wrapping_sub(e.mem.u32(base + BUFFER_POS));
        e.mem.set_u32(z + AVAIL_IN, left);
        let src = e
            .mem
            .u32(base + BUFFER)
            .wrapping_add(e.mem.u32(base + BUFFER_POS));
        e.mem.set_u32(z, src);
        if left != 0 {
            match engine_core::typed_call!(
                super::FAMILY,
                0x00b4_4000,
                super::unplaced_b_g3::inflate(e, z, 2)
            ) {
                -4..=-2 | 2 => {
                    end(e, z);
                    *remaining = 0;
                    break;
                }
                1 => break,
                _ => {}
            }
        }
        let used = left.wrapping_sub(e.mem.u32(z + AVAIL_IN));
        advance(e, base + BUFFER_POS, used);
        advance(e, base + TRUE_POS, used);
        if e.mem.u32(z + AVAIL_IN) == 0 {
            flush(e, base);
            refill(e, this);
        }
    }
    let n = e
        .mem
        .u32(base + CAPACITY)
        .wrapping_sub(e.mem.u32(z + AVAIL_OUT));
    e.mem.set_u32(base + PRODUCED, n);
    e.mem.u32(base + PRODUCED)
}

// Typed from 00afc0e0
pub fn read_compressed(e: &mut Engine, this: Ptr, buffer: Ptr, count: u32) -> u32 {
    let base = this.addr();
    let z = e.mem.u32(base + STREAM);
    let mut dst = buffer.addr();
    let mut needed = count;
    let mut done = e
        .mem
        .u32(base + PRODUCED)
        .wrapping_sub(e.mem.u32(base + CURSOR));
    if needed <= done || done != 0 {
        if !buffer.is_null() {
            let src = e
                .mem
                .u32(base + OUTPUT)
                .wrapping_add(e.mem.u32(base + CURSOR));
            copy(e, dst, src, needed.min(done));
            dst = dst.wrapping_add(done);
        }
        if needed <= done {
            advance(e, base + CURSOR, needed);
            return needed;
        }
        needed -= done;
    }
    e.mem.set_u32(base + CURSOR, 0);
    e.mem.set_u32(base + PRODUCED, 0);
    while needed != 0 {
        let n = inflate_block(e, this, z, &mut needed);
        if n == 0 {
            break;
        }
        let bytes = n.min(needed);
        if !buffer.is_null() {
            let src = e.mem.u32(base + OUTPUT);
            copy(e, dst, src, bytes);
            dst = dst.wrapping_add(bytes);
        }
        if needed <= n {
            advance(e, base + CURSOR, bytes);
        }
        done = done.wrapping_add(bytes);
        needed -= bytes;
    }
    done
}
