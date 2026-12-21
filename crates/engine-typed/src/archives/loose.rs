//! Loose files, directory timestamps and buffered reads.
use super::FAMILY;
use super::{
    file_list, find, find_file,
    opening::{strcat_s, strcpy_s, strlen},
};
use crate::crt;
use engine_core::prelude::*;

const FIRST: u32 = 0x00fd_f070;
const NEXT: u32 = 0x00fd_f068;
const CLOSE: u32 = 0x00fd_f064;
const WRITE_TIME: u32 = 0x14;
const FIND_NAME: u32 = 0x2c;
const MAX_PATH: u32 = 0x104;
fn probe(e: &mut Engine, path: u32, find: u32, time: Option<u32>) -> u8 {
    let handle = e.call(FIRST, &args![path, find]).u32();
    if handle == u32::MAX {
        return 0;
    }
    if let Some(time) = time {
        for offset in [0, 4] {
            let part = e.mem.u32(find + WRITE_TIME + offset);
            e.mem.set_u32(time.wrapping_add(offset), part);
        }
    }
    e.call(CLOSE, &args![handle]);
    1
}

// Typed from 00b01510
pub fn object_exists(e: &mut Engine, this: u32, _unused: u32) -> u8 {
    e.with_stack(0x140, |e, find| {
        let name = e.vcall(this, 0x18, &args![]).u32();
        probe(e, name, find.addr(), None)
    })
}

// Typed from 00b01af0
pub fn exists(e: &mut Engine, path: u32) -> u8 {
    e.with_stack(0x140, |e, find| probe(e, path, find.addr(), None))
}

// Typed from 00b01b60
pub fn last_write(e: &mut Engine, path: u32, time: u32) -> u8 {
    e.with_stack(0x140, |e, find| probe(e, path, find.addr(), Some(time)))
}

// Typed from 00b01bc0
pub fn allow_loose(_e: &mut Engine, _this: Ptr, flags: u32, _unused_2: u32) -> u32 {
    u32::from(flags & 2 == 0)
}

// Typed from 00b01be0
pub fn allow_search(_e: &mut Engine, _this: Ptr, flags: u32, _unused_2: u32) -> u32 {
    u32::from(flags & 4 == 0)
}

// Typed from 00b01590
pub fn count_newer(e: &mut Engine, this: u32, root: u32, folder: u32, time: u32) -> u32 {
    e.with_stack(0x380, |e, frame| {
        let at = |offset: u32| frame.addr().wrapping_add(0x380 - offset);
        let path = at(0x110);
        let find = at(0x370);
        let folder_copy = at(0x218);
        let directory = at(0x224);
        let index = at(0x21c);
        let file = at(0x37c);
        strcpy_s(e, path, MAX_PATH, root);
        strcat_s(e, path, MAX_PATH, folder);
        strcat_s(e, path, MAX_PATH, 0x010a_4830);
        let handle = e.call(FIRST, &args![path, find]).u32();
        if handle == u32::MAX {
            return 0;
        }
        strcpy_s(e, folder_copy, MAX_PATH, folder);
        let len = strlen(e, folder_copy).to_le_bytes()[0];
        if len > 1 {
            e.mem.set_u8(folder_copy + u32::from(len) - 1, 0);
        }
        find_file::construct_hash(e, directory, folder_copy, 2);
        let found = typed_call!(
            FAMILY,
            0x00af_9c50,
            find::find_directory(
                e,
                Ptr::new(this),
                Ptr::new(directory),
                Ptr::new(index),
                Ptr::new(0)
            )
        );
        let mut count = 0u32;
        let name = find + FIND_NAME;
        loop {
            if e.mem.u32(find) & 0x10 != 0 && e.mem.u8(name) != b'.' {
                strcpy_s(e, path, MAX_PATH, folder);
                strcat_s(e, path, MAX_PATH, name);
                strcat_s(e, path, MAX_PATH, 0x010a_4834);
                let sub = typed_call!(FAMILY, 0x00b0_1590, count_newer(e, this, root, path, time));
                count = count.wrapping_add(sub);
            } else if found && e.call(0x00fd_f06c, &args![find + WRITE_TIME, time]).i32() > 0 {
                find_file::construct_hash(e, file, name, 0);
                let directory_index = e.mem.u32(index);
                if e.call(0x00af_ac90, &args![this, directory_index, file, 0u32])
                    .u8()
                    != 0
                {
                    count = count.wrapping_add(1);
                }
            }
            if e.call(NEXT, &args![handle, find]).u32() == 0 {
                break;
            }
        }
        e.call(CLOSE, &args![handle]);
        count
    })
}

// Typed from 00b01930
pub fn add_loose_files(e: &mut Engine, pattern: u32, path: u32, list: u32) {
    e.with_stack(0x17c, |e, frame| {
        let find = frame.addr() + 0x34;
        let name = find + FIND_NAME;
        let slot = frame.addr() + 0x20;
        let handle = e.call(FIRST, &args![pattern, find]).u32();
        if handle == u32::MAX {
            return;
        }
        let mut prefix = strlen(e, path);
        let last = (engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00ec_6e30,
            crate::crt::unplaced_b_g5::strrchr(e, crate::word_as(path), crate::word_as(0x5cu32))
        ))
        .addr();
        if last != 0 {
            prefix = prefix.wrapping_sub(strlen(e, last.wrapping_add(1)));
        }
        loop {
            let size = prefix.wrapping_add(strlen(e, name)).wrapping_add(1);
            let block = file_list::allocate(e, size);
            e.mem.set_u32(slot, block);
            typed_call!(
                crt::FAMILY,
                0x00ec_44d0,
                crt::mem::memcpy(e, block, path, prefix)
            );
            e.mem.set_u8(block.wrapping_add(prefix), 0);
            let slash = (engine_core::typed_call!(
                crate::crt::FAMILY,
                0x00ec_6e30,
                crate::crt::unplaced_b_g5::strrchr(
                    e,
                    crate::word_as(block),
                    crate::word_as(0x5cu32)
                )
            ))
            .addr();
            if slash != 0 {
                let after = slash.wrapping_add(1);
                strcpy_s(e, after, size.wrapping_sub(after.wrapping_sub(block)), name);
                crate::forms::unplaced_a_005::prepend(e, list, slot);
            }
            if e.call(NEXT, &args![handle, find]).u32() == 0 {
                break;
            }
        }
        e.call(CLOSE, &args![handle]);
    })
}

fn copy_buffer(e: &mut Engine, base: u32, destination: u32, bytes: u32) {
    let storage = e.mem.u32(base.wrapping_add(0x20));
    let position = e.mem.u32(base.wrapping_add(0x18));
    typed_call!(
        crt::FAMILY,
        0x00ec_44d0,
        crt::mem::memcpy(e, destination, storage.wrapping_add(position), bytes)
    );
}

// Typed from 00b01800
pub fn buffered_read(e: &mut Engine, this: Ptr, destination: u32, size: u32) -> u32 {
    let base = this.addr();
    let capacity = base.wrapping_add(0x10);
    let filled = base.wrapping_add(0x14);
    let position = base.wrapping_add(0x18);
    let available = e.mem.u32(filled).wrapping_sub(e.mem.u32(position));
    let mut out = destination;
    let mut remaining = size;
    let mut done = 0;
    if remaining > available {
        if available != 0 {
            copy_buffer(e, base, out, available);
            out = out.wrapping_add(available);
            remaining -= available;
            done = available;
        }
        e.mem.set_u32(filled, 0);
        e.mem.set_u32(position, 0);
        if remaining > e.mem.u32(capacity) {
            let read = engine_core::typed_call!(
                crate::archives::FAMILY,
                0x00af_b7a0,
                crate::archives::member::read_at(
                    e,
                    crate::word_as(this),
                    crate::word_as(out),
                    crate::word_as(remaining),
                    crate::word_as(done)
                )
            );
            return read.wrapping_add(done);
        }
        let storage = e.mem.u32(base.wrapping_add(0x20));
        let limit = e.mem.u32(capacity);
        let read = engine_core::typed_call!(
            crate::archives::FAMILY,
            0x00af_b7a0,
            crate::archives::member::read_at(
                e,
                crate::word_as(this),
                crate::word_as(storage),
                crate::word_as(limit),
                crate::word_as(done)
            )
        );
        e.mem.set_u32(filled, read);
        if e.mem.u32(filled) < remaining {
            remaining = e.mem.u32(filled);
        }
    }
    copy_buffer(e, base, out, remaining);
    let end = e.mem.u32(position).wrapping_add(remaining);
    e.mem.set_u32(position, end);
    done.wrapping_add(remaining)
}
