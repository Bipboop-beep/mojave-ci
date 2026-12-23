//! Queued file tasks, counted parent and child links, and archive lookup.
use super::FAMILY;
use crate::{
    archives, cell_refs, crt,
    extra_data::{
        self,
        arrays::{self, new_buffer, slot_at},
    },
    forms, pathing,
};
use engine_core::{args, typed_call, Engine, Ptr};

const FILE_TABLE: u32 = 0x010c_1524;
const ENTRY_TABLE: u32 = 0x010c_1554;
const TASK_TABLE: u32 = 0x0101_7138;
const ARRAY_TABLE: u32 = 0x010c_14fc;
const CHILDREN_TABLE: u32 = 0x010c_14e8;
const PARENTS_TABLE: u32 = 0x010c_1510;
const MANAGER: u32 = 0x011f_6238;
const IO_MANAGER: u32 = 0x0120_2d98;
const TASK_COUNT: u32 = 0x0120_2d94;
const INC: u32 = 0x00fd_f1c0;
const DEC: u32 = 0x00fd_f1c4;
const REF_COUNT: u32 = 8;
const STATE: u32 = 12;
const PARENT: u32 = 0x1c;
const CHILDREN: u32 = 0x20;
const PARENTS: u32 = 0x24;
const NAME: u32 = 0x28;
const ENTRY: u32 = 0x2c;
const DATA: u32 = 4;
const SIZE: u32 = 8;
const CAPACITY: u32 = 12;

fn retain(e: &mut Engine, task: u32) {
    if task != 0 {
        e.call(INC, &args![task + REF_COUNT]);
    }
}

fn release(e: &mut Engine, task: u32) {
    if task != 0 {
        typed_call!(
            forms::FAMILY,
            0x0044_dd60,
            forms::queued_maps::release_task(e, task)
        );
    }
}

fn store(e: &mut Engine, slot: u32, task: u32) {
    e.mem.set_u32(slot, task);
    let held = e.mem.u32(slot);
    retain(e, held);
}

fn clear_parent(e: &mut Engine, file: u32) {
    let slot = file + PARENT;
    if e.mem.u32(slot) != 0 {
        let held = e.mem.u32(slot);
        release(e, held);
        store(e, slot, 0);
    }
}

fn delete_array(e: &mut Engine, slot: u32) {
    let array = e.mem.u32(slot);
    if array != 0 {
        e.vcall(array, 0, &args![1u32]);
    }
}

fn detach_parents(e: &mut Engine, file: u32) {
    delete_array(e, file + PARENTS);
    e.mem.set_u32(file + PARENTS, 0);
}

fn release_slots(e: &mut Engine, first: u32, count: u32) {
    for i in 0..count {
        let file = e.mem.u32(slot_at(first, i));
        release(e, file);
    }
}

fn release_buffer(e: &mut Engine, array: u32) {
    let old = e.mem.u32(array + DATA);
    e.vcall(array, 8, &args![old]);
    e.mem.set_u32(array + DATA, 0);
}

// Typed from 00c3d780
pub fn init_array(e: &mut Engine, this: u32, reserve: u32, count: u32) {
    pathing::search::init_array(e, Ptr::new(this), reserve, count, |e, buffer, len| {
        for i in 0..len {
            let slot = slot_at(buffer, i);
            if slot != 0 {
                store(e, slot, 0);
            }
        }
    });
}

// Typed from 00c3d870
pub fn resize_links(e: &mut Engine, this: u32, capacity: u32, count: u32) {
    arrays::resize_words(e, this, capacity, count, release_buffer);
}

// Typed from 00c3d6c0
pub fn add_index(e: &mut Engine, this: u32) -> u32 {
    if e.mem.u32(this + SIZE) == e.mem.u32(this + CAPACITY) {
        let reserved = e.mem.u32(this + CAPACITY);
        if reserved == 0 {
            let buffer = new_buffer(e, this, 4);
            e.mem.set_u32(this + DATA, buffer);
            e.mem.set_u32(this + CAPACITY, 4);
        } else {
            let grown = reserved.wrapping_add(reserved.min(0x400));
            let count = e.mem.u32(this + SIZE);
            typed_call!(FAMILY, 0x00c3_d870, resize_links(e, this, grown, count));
            e.mem.set_u32(this + CAPACITY, grown);
        }
    }
    let size = e.mem.u32(this + SIZE).wrapping_add(1);
    e.mem.set_u32(this + SIZE, size);
    e.mem.u32(this + SIZE).wrapping_sub(1)
}

// Typed from 00c3d4f0
pub fn append(e: &mut Engine, this: u32, file: u32) -> u32 {
    let index = typed_call!(FAMILY, 0x00c3_d6c0, add_index(e, this));
    let slot = slot_at(e.mem.u32(this + DATA), index);
    if slot != 0 {
        store(e, slot, 0);
    }
    let slot = slot_at(e.mem.u32(this + DATA), index);
    let wanted = e.mem.u32(file);
    if e.mem.u32(slot) != wanted {
        let old = e.mem.u32(slot);
        release(e, old);
        let new = e.mem.u32(file);
        store(e, slot, new);
    }
    index
}

// Typed from 00c3d5e0
pub fn remove_at(e: &mut Engine, this: u32, index: u32, count: u32) {
    let tail = e
        .mem
        .u32(this + SIZE)
        .wrapping_sub(index)
        .wrapping_sub(count);
    let moved = tail.min(count);
    let gap = slot_at(e.mem.u32(this + DATA), index);
    release_slots(e, gap, count);
    let data = e.mem.u32(this + DATA);
    let source = slot_at(data, e.mem.u32(this + SIZE).wrapping_sub(moved));
    typed_call!(
        extra_data::FAMILY,
        0x0042_fb60,
        arrays::move_words(e, this, slot_at(data, index), source, moved)
    );
    e.mem
        .set_u32(this + SIZE, e.mem.u32(this + SIZE).wrapping_sub(count));
}

// Typed from 00c3d980
pub fn clear(e: &mut Engine, this: u32, free_buffer: u32) {
    if e.mem.u32(this + DATA) == 0 {
        return;
    }
    let count = e.mem.u32(this + SIZE);
    let data = e.mem.u32(this + DATA);
    release_slots(e, data, count);
    if free_buffer.to_le_bytes()[0] != 0 {
        release_buffer(e, this);
        e.mem.set_u32(this + DATA, 0);
        e.mem.set_u32(this + CAPACITY, 0);
    }
    e.mem.set_u32(this + SIZE, 0);
}

// Typed from 00c3d930
pub fn destroy_array(e: &mut Engine, this: u32) {
    e.mem.set_u32(this, ARRAY_TABLE);
    typed_call!(FAMILY, 0x00c3_d980, clear(e, this, 1));
}

// Typed from 00c3c4e0
pub fn new_children(e: &mut Engine, this: u32) -> u32 {
    e.mem.set_u32(this, ARRAY_TABLE);
    typed_call!(FAMILY, 0x00c3_d780, init_array(e, this, 5, 0));
    e.mem.set_u32(this, CHILDREN_TABLE);
    e.mem.set_u32(this + 0x10, 0);
    this
}

// Typed from 00c3c520
pub fn destroy_children(e: &mut Engine, this: u32) {
    e.mem.set_u32(this, CHILDREN_TABLE);
    typed_call!(FAMILY, 0x00c3_d930, destroy_array(e, this));
}

// Typed from 00c3c540
pub fn new_parents(e: &mut Engine, this: u32) -> u32 {
    e.mem.set_u32(this, ARRAY_TABLE);
    typed_call!(FAMILY, 0x00c3_d780, init_array(e, this, 5, 0));
    e.mem.set_u32(this, PARENTS_TABLE);
    this
}

// Typed from 00c3c570
pub fn destroy_parents(e: &mut Engine, this: u32) {
    e.mem.set_u32(this, PARENTS_TABLE);
    typed_call!(FAMILY, 0x00c3_d930, destroy_array(e, this));
}

// Typed from 00c3c590
pub fn construct(e: &mut Engine, this: u32, task_argument: u32) -> u32 {
    typed_call!(
        cell_refs::FAMILY,
        0x0044_0540,
        cell_refs::operations::io_task_construct(e, Ptr::new(this), task_argument)
    );
    e.mem.set_u32(this, FILE_TABLE);
    let parent = this.wrapping_add(PARENT);
    if parent != 0 {
        store(e, parent, 0);
    }
    e.mem.set_u32(this + CHILDREN, 0);
    e.mem.set_u32(this + PARENTS, 0);
    let context = e.tls() + 0x2b4;
    e.mem.set_u32(this + 0x18, e.mem.u32(context));
    this
}

// Typed from 00c3c620
pub fn destroy(e: &mut Engine, this: u32) {
    e.mem.set_u32(this, FILE_TABLE);
    delete_array(e, this + CHILDREN);
    delete_array(e, this + PARENTS);
    let parent = e.mem.u32(this + PARENT);
    release(e, parent);
    e.mem.set_u32(this, TASK_TABLE);
    e.call(DEC, &args![TASK_COUNT]);
}

fn append_file(e: &mut Engine, slot: u32, file: u32) {
    let array = e.mem.u32(slot);
    e.with_stack(4, |e, local| {
        e.mem.set_u32(local.addr(), file);
        retain(e, file);
        typed_call!(FAMILY, 0x00c3_d4f0, append(e, array, local.addr()));
        let held = e.mem.u32(local.addr());
        release(e, held);
    });
}

// Typed from 00c3c700
pub fn add_child(e: &mut Engine, this: u32, child: u32) {
    if e.mem.u32(this + CHILDREN) == 0 {
        let block = e.call(0x00aa_3e40, &args![MANAGER, 0x14u32]).u32();
        let array = if block == 0 {
            0
        } else {
            typed_call!(FAMILY, 0x00c3_c4e0, new_children(e, block))
        };
        e.mem.set_u32(this + CHILDREN, array);
    }
    append_file(e, this + CHILDREN, child);
}

// Typed from 00c3c7e0
pub fn add_parent(e: &mut Engine, this: u32, parent: u32) {
    if e.mem.u32(this + PARENTS) == 0 {
        let block = e.call(0x00aa_3e40, &args![MANAGER, 0x10u32]).u32();
        let array = if block == 0 {
            0
        } else {
            typed_call!(FAMILY, 0x00c3_c540, new_parents(e, block))
        };
        e.mem.set_u32(this + PARENTS, array);
    } else {
        let array = e.mem.u32(this + PARENTS);
        let mut index = 0;
        while index < e.mem.u32(array + SIZE) {
            let data = e.mem.u32(array + DATA);
            if data != 0 && e.mem.u32(slot_at(data, index)) == parent {
                return;
            }
            index += 1;
        }
    }
    append_file(e, this + PARENTS, parent);
    typed_call!(FAMILY, 0x00c3_c700, add_child(e, parent, this));
}

// Typed from 00c3c930
pub fn check_finished(e: &mut Engine, this: u32) {
    if e.mem.u32(this + PARENT) == 0 && e.mem.u32(this + PARENTS) == 0 {
        return;
    }
    if e.mem.i32(this + STATE) < 4 {
        return;
    }
    let children = e.mem.u32(this + CHILDREN);
    if children != 0 && e.mem.u32(children + SIZE) != e.mem.u32(children + 0x10) {
        return;
    }
    e.call(INC, &args![this + REF_COUNT]);
    if e.mem.u32(this + PARENT) != 0 {
        let parent = e.mem.u32(this + PARENT);
        e.vcall(parent, 0x24, &args![this]);
        clear_parent(e, this);
    }
    if e.mem.u32(this + PARENTS) != 0 {
        let mut index = 0;
        loop {
            let array = e.mem.u32(this + PARENTS);
            if index >= e.mem.u32(array + SIZE) {
                break;
            }
            let parent = e.mem.u32(slot_at(e.mem.u32(array + DATA), index));
            e.vcall(parent, 0x24, &args![this]);
            index += 1;
        }
        detach_parents(e, this);
    }
    release(e, this);
}

fn visit_children(e: &mut Engine, file: u32, mut visit: impl FnMut(&mut Engine, u32)) {
    let children = e.mem.u32(file + CHILDREN);
    if children == 0 {
        return;
    }
    let count = e.mem.u32(children + SIZE);
    for i in 0..count {
        let array = e.mem.u32(file + CHILDREN);
        let child = e.mem.u32(slot_at(e.mem.u32(array + DATA), i));
        if child != 0 {
            visit(e, child);
        }
    }
}

// Typed from 00c3cae0
pub fn requeue(e: &mut Engine, this: u32, priority: u32) {
    visit_children(e, this, |e, child| {
        e.vcall(child, 0x1c, &args![priority]);
    });
    let manager = e.mem.u32(IO_MANAGER);
    engine_core::typed_call!(
        crate::io_tasks::FAMILY,
        0x00c3_df40,
        crate::io_tasks::io_manager_requeue_task(
            e,
            crate::word_as(manager),
            crate::word_as(this),
            crate::word_as(priority)
        )
    );
}

// Typed from 00c3cb70
pub fn cancel(e: &mut Engine, this: u32, state: u32, parent: u32) {
    e.call(INC, &args![this + REF_COUNT]);
    if parent == 0 {
        clear_parent(e, this);
        detach_parents(e, this);
    } else if e.mem.u32(this + PARENT) == parent {
        clear_parent(e, this);
    } else if e.mem.u32(this + PARENTS) != 0 {
        let mut i = 0;
        loop {
            let array = e.mem.u32(this + PARENTS);
            if i >= e.mem.u32(array + SIZE) {
                break;
            }
            if e.mem.u32(slot_at(e.mem.u32(array + DATA), i)) == parent {
                typed_call!(FAMILY, 0x00c3_d5e0, remove_at(e, array, i, 1));
                break;
            }
            i += 1;
        }
        let array = e.mem.u32(this + PARENTS);
        if e.mem.u32(array + SIZE) == 0 {
            detach_parents(e, this);
        }
    }
    if e.mem.u32(this + PARENT) != 0 || e.mem.u32(this + PARENTS) != 0 {
        if state == 1 {
            let manager = e.mem.u32(IO_MANAGER);
            e.vcall(manager, 0x48, &args![this]);
        } else {
            let current = e.mem.u32(this + STATE);
            e.call(0x00fd_f1bc, &args![this + STATE, state, current]);
        }
    } else {
        visit_children(e, this, |e, child| {
            let manager = e.mem.u32(IO_MANAGER);
            engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0044_ac40, crate::cell_refs::queue::cancel_task(e, crate::word_as(manager), crate::word_as(child), crate::word_as(this)); words manager, child, this);
        });
    }
    release(e, this);
}

// Typed from 00c3ce60
pub fn construct_entry(e: &mut Engine, this: u32, task_argument: u32) -> u32 {
    typed_call!(FAMILY, 0x00c3_c590, construct(e, this, task_argument));
    e.mem.set_u32(this, ENTRY_TABLE);
    e.mem.set_u32(this + NAME, 0);
    e.mem.set_u32(this + ENTRY, 0);
    this
}

// Typed from 00c3cea0
pub fn destroy_entry(e: &mut Engine, this: u32) {
    e.mem.set_u32(this, ENTRY_TABLE);
    let name = e.mem.u32(this + NAME);
    e.call(0x00aa_4060, &args![MANAGER, name]);
    typed_call!(FAMILY, 0x00c3_c620, destroy(e, this));
}

// Typed from 00c3cee0
pub fn set_name(e: &mut Engine, this: u32, name: u32) {
    if name == 0 {
        return;
    }
    let size = typed_call!(crt::FAMILY, 0x00ec_6130, crt::string::strlen(e, name)).wrapping_add(1);
    let copy = e.call(0x00aa_3e40, &args![MANAGER, size]).u32();
    e.mem.set_u32(this + NAME, copy);
    let copy = e.mem.u32(this + NAME);
    typed_call!(
        crt::FAMILY,
        0x00ec_65a6,
        crt::string_b::strcpy_s(e, Ptr::new(copy), size, Ptr::new(name))
    );
}

// Typed from 00c3cf40
pub fn set_entry(e: &mut Engine, this: u32, entry: u32) {
    e.mem.set_u32(this + ENTRY, entry);
}

// Typed from 00c3d090
pub fn entry_path(e: &mut Engine, this: u32, archive: u32, buffer: u32) {
    let name = Ptr::new(e.mem.u32(this + NAME));
    if archive == 0 {
        typed_call!(
            archives::FAMILY,
            0x00af_4250,
            archives::paths::model_path(e, name, Ptr::new(buffer), 0x104)
        );
    } else {
        typed_call!(
            crt::FAMILY,
            0x00ec_65a6,
            crt::string_b::strcpy_s(e, Ptr::new(buffer), 0x104, name)
        );
    }
}

// Typed from 00c3cf60
pub fn find_entry(e: &mut Engine, this: u32, archive: u32) {
    if e.mem.u32(this + NAME) == 0 {
        return;
    }
    e.with_stack(0x120, |e, frame| {
        let directory = frame.addr() + 0x10c;
        let file = frame.addr() + 0x118;
        typed_call!(FAMILY, 0x00c3_d090, entry_path(e, this, archive, frame.addr()));
        typed_call!(archives::FAMILY, 0x00af_d270, archives::finder::hash_path(e, frame, Ptr::new(directory), Ptr::new(file)));
        let entry = typed_call!(
            archives::FAMILY, 0x00af_6540,
            archives::find_file::entry_of_type(e, crate::word_as(archive), directory, file, frame.addr());
            words archive, directory, file, frame.addr()
        );
        typed_call!(FAMILY, 0x00c3_cf40, set_entry(e, this, entry));
    });
}

// Typed from 00c3cff0
pub fn open(e: &mut Engine, this: u32, archive: u32, mode: u32) -> u32 {
    let entry = e.mem.u32(this + ENTRY);
    let file = if entry == 0 {
        0
    } else {
        typed_call!(
            archives::FAMILY,
            0x00af_6340,
            archives::find_file::file_of_entry(e, archive, Ptr::new(entry), u32::MAX, 0)
        )
    };
    if e.mem.u32(this + NAME) == 0 || file != 0 {
        return file;
    }
    e.with_stack(0x104, |e, buffer| {
        typed_call!(
            FAMILY,
            0x00c3_d090,
            entry_path(e, this, archive, buffer.addr())
        );
        typed_call!(
            archives::FAMILY,
            0x00af_df20,
            archives::finder::get_file_ov2(e, buffer, 0, u32::MAX, mode)
        )
    })
}

// Typed from 00c3da50
pub fn new_io_manager(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    engine_core::typed_call!(
        crate::io_tasks::FAMILY,
        0x00c3_e4f0,
        crate::io_tasks::fn_00c3e4f0(
            e,
            crate::word_as(this),
            crate::word_as(10u32),
            crate::word_as(1u32),
            crate::word_as(0x78u32)
        )
    );
    e.mem.set_u32(base, 0x010c_1604);
    for field in [0x70, 0x78, 0x6c, 0x7c, 0x80] {
        e.mem.set_u32(base + field, 0);
    }
    e.mem.set_u32(base + 0x68, 6);
    let block = e.call(0x00aa_3e40, &args![MANAGER, 0x10u32]).u32();
    let queue = if block != 0 {
        engine_core::typed_call!(
            crate::io_tasks::FAMILY, 0x00c3_e8b0,
            crate::io_tasks::fn_00c3e8b0(e,
                crate::word_as(block),
                crate::word_as(6u32),
                crate::word_as(7u32),
                crate::word_as(8u32)
            ); registers block, 6u32, 7u32, 8u32
        )
        .u32()
    } else {
        0
    };
    e.mem.set_u32(base + 0x64, queue);
    let first = e.mem.u32(e.mem.u32(base + 0x50));
    e.mem.set_u32(base + 0x60, e.mem.u32(first + 8));
    this
}

// Typed from 00c3de80
pub fn enqueue_io_task(e: &mut Engine, this: Ptr, task: Ptr) -> bool {
    let key = task.addr().wrapping_add(0x10);
    let mode = this.addr().wrapping_add(0x68);
    if e.mem.u32(mode) != 6 {
        let packed = e.mem.u64(key);
        let priority = (engine_core::typed_call!(
            crate::crt::FAMILY,
            0x00ec_77e0,
            crate::crt::unplaced_b_g5::allshr(e, packed, crate::word_as(16u8))
        ))
        .to_le_bytes()[0];
        if i32::from(priority) <= e.mem.i32(mode) {
            let base = e.mem.u64(key) & !(0xff << 16);
            let scaled = engine_core::typed_call!(
                crate::crt::FAMILY,
                0x00ec_7810,
                crate::crt::unplaced_b_g5::allshl(e, 0u64, crate::word_as(16u8))
            );
            e.mem.set_u64(key, base.wrapping_add(scaled));
        }
    }
    e.vcall(task.addr(), 0x18, &[]);
    while !engine_core::typed_call!(
        crate::io_tasks::FAMILY, 0x00c3_fb50,
        crate::io_tasks::fn_00c3fb50(e,
            crate::word_as(this),
            crate::word_as(task)
        ); registers this, task
    )
    .bool()
    {
        let sequence = e.call(INC, &args![0x0120_2d9cu32]).u16();
        let packed = e.mem.u64(key);
        e.mem.set_u64(key, (packed & !0xffff) | u64::from(sequence));
    }
    true
}
