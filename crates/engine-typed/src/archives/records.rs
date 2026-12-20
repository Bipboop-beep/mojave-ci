//! Archive header and hash operations, and the owning list of archive pointers.
use super::FAMILY;
use super::{
    file_list::{allocate, free},
    find, finder,
    lookup::{add_ref, release},
    opening::{strcpy_s, strlen},
    tables,
};
use crate::{crt, dispatch};
use engine_core::prelude::*;

const COLLISIONS: u32 = 0x011f_8154;
const NAME_MODES: u32 = 0x011a_cdfc;
const HASH_ARRAY: u32 = 0x010a_469c;

fn release_slot(e: &mut Engine, slot: u32) {
    let held = e.mem.u32(slot);
    if held != 0 {
        release(e, held);
    }
}
fn retain_slot(e: &mut Engine, slot: u32) {
    let held = e.mem.u32(slot);
    if held != 0 {
        add_ref(e, held);
    }
}
fn replace(e: &mut Engine, slot: u32, read_value: impl Fn(&Engine) -> u32) {
    if e.mem.u32(slot) != read_value(e) {
        release_slot(e, slot);
        let next = read_value(e);
        e.mem.set_u32(slot, next);
        retain_slot(e, slot);
    }
}
fn new_node(e: &mut Engine, item: u32) -> u32 {
    let node = allocate(e, 8);
    if node != 0 {
        let archive = e.mem.u32(item);
        e.mem.set_u32(node, archive);
        retain_slot(e, node);
        e.mem.set_u32(node + 4, 0);
    }
    node
}
fn drop_node(e: &mut Engine, node: u32) {
    if node != 0 {
        typed_call!(FAMILY, 0x00af_c7f0, destroy_list(e, Ptr::new(node)));
        free(e, node);
    }
}

// Typed from 00afc720
pub fn destroy_pointer(e: &mut Engine, this: Ptr) {
    release_slot(e, this.addr());
}

// Typed from 00afc770
pub fn copy_pointer(e: &mut Engine, this: Ptr, other: Ptr) -> Ptr {
    replace(e, this.addr(), |e| e.mem.u32(other.addr()));
    this
}

// Typed from 00afd1b0
pub fn assign(e: &mut Engine, this: Ptr, archive: u32) -> Ptr {
    replace(e, this.addr(), |_| archive);
    this
}

// Typed from 00afc7f0
pub fn destroy_list(e: &mut Engine, this: Ptr) {
    typed_call!(FAMILY, 0x00af_caf0, clear(e, this));
    release_slot(e, this.addr());
}

// Typed from 00afc880
pub fn insert_before(e: &mut Engine, this: Ptr, item: Ptr) {
    if e.mem.u32(item.addr()) == 0 {
        return;
    }
    let head = this.addr();
    if e.mem.u32(head) != 0 {
        let node = new_node(e, head);
        let next = e.mem.u32(head + 4);
        e.mem.set_u32(node.wrapping_add(4), next);
        e.mem.set_u32(head + 4, node);
    }
    typed_call!(FAMILY, 0x00af_c770, copy_pointer(e, this, item));
}

// Typed from 00afcc10
pub fn append(e: &mut Engine, this: Ptr, item: Ptr) {
    if e.mem.u32(item.addr()) == 0 {
        return;
    }
    let mut tail = this.addr();
    while e.mem.u32(tail + 4) != 0 {
        tail = e.mem.u32(tail + 4);
    }
    if e.mem.u32(tail) == 0 {
        typed_call!(FAMILY, 0x00af_c770, copy_pointer(e, Ptr::new(tail), item));
    } else {
        let node = new_node(e, item.addr());
        e.mem.set_u32(tail + 4, node);
    }
}

// Typed from 00afc960
pub fn remove(e: &mut Engine, this: Ptr, item: Ptr) {
    let head = this.addr();
    if e.mem.u32(item.addr()) == 0 || (e.mem.u32(head + 4) == 0 && e.mem.u32(head) == 0) {
        return;
    }
    let mut previous = head;
    let mut node = head;
    while node != 0 && e.mem.u32(node) != e.mem.u32(item.addr()) {
        previous = node;
        node = e.mem.u32(node + 4);
    }
    if node == 0 {
        return;
    }
    if node == head {
        if e.mem.u32(head + 4) == 0 {
            typed_call!(FAMILY, 0x00af_d1b0, assign(e, this, 0));
            return;
        }
        node = e.mem.u32(head + 4);
        let next = e.mem.u32(node + 4);
        e.mem.set_u32(head + 4, next);
        typed_call!(FAMILY, 0x00af_c770, copy_pointer(e, this, Ptr::new(node)));
    } else {
        let next = e.mem.u32(node + 4);
        e.mem.set_u32(previous + 4, next);
    }
    e.mem.set_u32(node + 4, 0);
    drop_node(e, node);
}

// Typed from 00afcaf0
pub fn clear(e: &mut Engine, this: Ptr) {
    let link = this.addr() + 4;
    while e.mem.u32(link) != 0 {
        let node = e.mem.u32(link);
        let after = e.mem.u32(node + 4);
        e.mem.set_u32(node + 4, 0);
        let detached = e.mem.u32(link);
        drop_node(e, detached);
        e.mem.set_u32(link, after);
    }
    e.with_stack(4, |e, empty| {
        e.mem.set_u32(empty.addr(), 0);
        retain_slot(e, empty.addr());
        typed_call!(FAMILY, 0x00af_c770, copy_pointer(e, this, empty));
        release_slot(e, empty.addr());
    });
}

// Typed from 00afc680
pub fn delete_archive(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x00af_8e60, tables::destroy(e, this));
    if flags & 1 != 0 {
        typed_call!(
            crt::FAMILY,
            0x00aa_1460,
            crt::ni_file::free_sized(e, this.addr(), 0x1d0)
        );
    }
    this
}

// Typed from 00afce80
pub fn delete_reference(e: &mut Engine, this: u32, flags: u32) -> Ptr {
    let base = this.wrapping_sub(tables::REF_OBJECT);
    typed_call!(
        FAMILY,
        0x00af_c680,
        delete_archive(e, Ptr::new(base), flags)
    )
}

// Typed from 00afcce0
pub fn init_hash_array(e: &mut Engine, this: Ptr) -> Ptr {
    e.mem.set_u32(this.addr(), HASH_ARRAY);
    typed_call!(FAMILY, 0x00af_cde0, finder::array_construct(e, this, 0, 0));
    this
}

// Typed from 00afcdc0
pub fn destroy_hash_array(e: &mut Engine, this: Ptr) -> u32 {
    e.mem.set_u32(this.addr(), HASH_ARRAY);
    typed_call!(
        dispatch::FAMILY,
        0x00a1_bfa0,
        dispatch::menu_arrays::clear_icons(e, this, 1)
    );
    0
}

// Typed from 00afce90
pub fn compare(e: &mut Engine, this: Ptr, other: Ptr) -> i32 {
    find::compare_inline(e, this.addr(), other.addr())
}

// Typed from 00afcf00
pub fn compare_name(e: &mut Engine, this: Ptr, other: Ptr) -> i32 {
    let a = this.addr();
    let b = other.addr();
    if e.mem.u8(a + 3) & 0x7f != b'*' {
        match e.mem.u32(a + 4).cmp(&e.mem.u32(b + 4)) {
            core::cmp::Ordering::Less => return -1,
            core::cmp::Ordering::Greater => return 1,
            core::cmp::Ordering::Equal => {
                if e.mem.u8(a + 2) != e.mem.u8(b + 2) {
                    return 1;
                }
            }
        }
    }
    let first = typed_call!(FAMILY, 0x00af_cfe0, finder::extension_index(e, this));
    let second = typed_call!(FAMILY, 0x00af_cfe0, finder::extension_index(e, other));
    i32::from(first != second)
}

// Typed from 00afb170
pub fn name_mode(_e: &mut Engine, _unused_0: Ptr, value: u8, kind: u32) -> u8 {
    match kind {
        0 => 0,
        1 => value,
        _ => 1,
    }
}

// Typed from 00afd020
pub fn keeps_names(e: &mut Engine, this: Ptr) -> bool {
    let flags = this.addr() + tables::HEADER_FLAGS;
    let enabled = |e: &mut Engine, index: u32| {
        let flag = u8::from(e.mem.u32(flags) & (8 << index) != 0);
        let mode = e.global::<u32>(NAME_MODES + 4 * index);
        typed_call!(FAMILY, 0x00af_b170, name_mode(e, this, flag, mode)) != 0
    };
    let wanted = e.global::<u8>(0x011a_cdf9) != 0
        || e.global::<u8>(COLLISIONS) != 0
        || e.mem.u32(flags) & 0x80 != 0
        || enabled(e, 0)
        || enabled(e, 1)
        || enabled(e, 2);
    wanted
        && (e.mem.u16(this.addr() + super::file_queries::ARCHIVE_TYPE) & 0x10 == 0
            || enabled(e, 1)
            || enabled(e, 2))
}

// Typed from 00afd8b0
pub fn init_header(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    for (offset, value) in [
        (12, 0),
        (0, 0x0041_5342),
        (4, 0x68),
        (8, 0x24),
        (16, 0),
        (20, 0),
        (24, 0),
        (28, 0),
    ] {
        e.mem.set_u32(base + offset, value);
    }
    e.mem.set_u16(base + 32, 0);
    this
}

// Typed from 00afa8e0
pub fn collision(e: &mut Engine, this: Ptr, directory: Ptr, file: Ptr, path: u32) -> u32 {
    let flags = this.addr() + tables::HEADER_FLAGS;
    if e.global::<u8>(COLLISIONS) == 0
        || e.mem.u32(flags) & tables::HAS_DIRECTORY_NAMES == 0
        || e.mem.u32(flags) & tables::HAS_FILE_NAMES == 0
    {
        return 0;
    }
    e.with_stack(0x220, |e, frame| {
        let dir = frame.addr();
        let name = dir + 0x108;
        let d = dir + 0x21c;
        let f = dir + 0x218;
        typed_call!(
            crt::FAMILY,
            0x00ec_7f1e,
            crt::ni_path::splitpath_s(e, path, 0, 0, dir, 0x104, name, 0x104, 0, 0)
        );
        if !typed_call!(
            FAMILY,
            0x00af_9bf0,
            find::find(
                e,
                this,
                directory,
                file,
                Ptr::new(d),
                Ptr::new(f),
                Ptr::new(0)
            )
        ) {
            return 0;
        }
        let index = e.mem.u32(d);
        let stored_dir = typed_call!(FAMILY, 0x00af_94c0, tables::directory_name(e, this, index));
        let file_index = e.mem.u32(f);
        let index = e.mem.u32(d);
        let stored_name = typed_call!(
            FAMILY,
            0x00af_96d0,
            tables::file_name(e, this, index, file_index)
        );
        let length = strlen(e, stored_dir);
        let dir_copy = allocate(e, length.wrapping_add(1));
        let length = strlen(e, stored_name);
        let name_copy = allocate(e, length.wrapping_add(1));
        // Unlike the lookup path, the copy and uppercase calls exclude the terminator.
        for (copy, source) in [(dir_copy, stored_dir), (name_copy, stored_name)] {
            let len = strlen(e, source);
            strcpy_s(e, copy, len, source);
        }
        for text in [dir_copy, name_copy, dir, name] {
            let len = strlen(e, text);
            typed_call!(crt::FAMILY, 0x00ec_bc5b, crt::glue::strupr_s(e, text, len));
        }
        for (copy, part, stored) in [(dir_copy, dir, stored_dir), (name_copy, name, stored_name)] {
            if typed_call!(
                crt::FAMILY,
                0x00ec_68e4,
                crt::string::stricmp(e, copy, part)
            ) != 0
            {
                free(e, dir_copy);
                free(e, name_copy);
                return stored;
            }
        }
        0
    })
}
