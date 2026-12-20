//! The tasklet manager the archive loaders and pathing queue work on (`BSTaskletManager`): its
//! instance (`00b00a00`), task groups made, started, signalled, flushed and destroyed through the
//! manager's virtual slots, the enter and leave hook arrays the worker threads run, and the
//! destructors of the manager, a group and a hook. Integers, pointers and calls only.

use super::FAMILY;
use crate::crt;
use engine_core::ptr::Ptr;
use engine_core::{args, entry, typed_call, AbiFn, Engine};

/// The manager's function-local static: its guard word (`011f8ae8`, bit 0), the object
/// (`011f8270`), its constructor (`00b01d50`, `thiscall`, the thread count), its destructor
/// (`00fdc400`) and `_atexit` (`00ec658f`, `cdecl`).
const GUARD: u32 = 0x011f_8ae8;
const MANAGER: u32 = 0x011f_8270;
const MANAGER_DESTRUCTOR: u32 = 0x00fd_c400;
/// `MemoryManager` (`011f6238`), its `Allocate` (`00aa3e40`) and `Deallocate` (`00aa4060`).
const MEMORY_MANAGER: u32 = 0x011f_6238;
const ALLOCATE: u32 = 0x00aa_3e40;
const DEALLOCATE: u32 = 0x00aa_4060;
/// The vtables: the base manager (`010a48ac`), the base group (`010a48e8`), the group
/// (`010a48d8`) and the hook (`BSTaskletManagerCallback`, `010a47b8`).
const MANAGER_BASE_VTABLE: u32 = 0x010a_48ac;
const GROUP_BASE_VTABLE: u32 = 0x010a_48e8;
const GROUP_VTABLE: u32 = 0x010a_48d8;
const CALLBACK_VTABLE: u32 = 0x010a_47b8;
/// KERNEL32 import slots.
const CREATE_SEMAPHORE_A: u32 = 0x00fd_f0b4;
const INITIALIZE_CRITICAL_SECTION: u32 = 0x00fd_f054;
const ENTER_CRITICAL_SECTION: u32 = 0x00fd_f05c;
const LEAVE_CRITICAL_SECTION: u32 = 0x00fd_f100;
const WAIT_FOR_SINGLE_OBJECT: u32 = 0x00fd_f1c8;
const RELEASE_SEMAPHORE: u32 = 0x00fd_f1b4;
const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
const CLOSE_HANDLE: u32 = 0x00fd_f07c;
/// The hook arrays' counts (`011f8af0` enter, `011f8af4` leave) and 16 slots each
/// (`011f8af8`, `011f8b38`).
const ENTER_COUNT: u32 = 0x011f_8af0;
const LEAVE_COUNT: u32 = 0x011f_8af4;
const ENTER_HOOKS: u32 = 0x011f_8af8;
const LEAVE_HOOKS: u32 = 0x011f_8b38;

/// This module's functions, by exe address.
#[rustfmt::skip]
pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00b0_0a00, q_instance() -> u32),
        entry!(0x00b0_0a80, create_task_group(Ptr, u32) -> u8),
        entry!(0x00b0_0ae0, group_slot_14(Ptr, u32) -> u8),
        entry!(0x00b0_0b40, group_slot_18(Ptr, u32, u32, u8) -> u8),
        entry!(0x00b0_0bc0, group_slot_1c(Ptr, u32) -> u8),
        entry!(0x00b0_0c20, destroy_task_group(Ptr, u32)),
        entry!(0x00b0_0c90, run_enter_hooks(Ptr)),
        entry!(0x00b0_0cf0, run_leave_hooks(Ptr)),
        entry!(0x00b0_0d50, add_enter_hook(u32) -> u8),
        entry!(0x00b0_0da0, add_leave_hook(u32) -> u8),
        entry!(0x00b0_0df0, signal_group(Ptr)),
        entry!(0x00b0_0e40, callback_construct(u32, u32) -> u32),
        entry!(0x00b0_0e90, callback_deleting_destructor(u32, u32) -> u32),
        entry!(0x00b0_2720, init_manager(Ptr) -> Ptr),
        entry!(0x00b0_1d50, construct_manager(Ptr, u32) -> Ptr),
        entry!(0x00b0_1f00, destroy_manager(u32)),
        entry!(0x00b0_1f50, stop_workers(Ptr)),
        entry!(0x00b0_2130, enqueue(Ptr, u32) -> u8),
        entry!(0x00b0_2220, submit(u32, u32, u32, u32) -> u8),
        entry!(0x00b0_2310, seal_group(u32, u32) -> u8),
        entry!(0x00b0_23b0, start_workers(u32) -> u32),
        entry!(0x00b0_23f0, worker_entry(u32) -> u32),
        entry!(0x00b0_2460, run_worker(Ptr)),
        entry!(0x00b0_2600, is_worker(u32, u32) -> u8),
        entry!(0x00b0_2670, complete_task(Ptr)),
        entry!(0x00b0_2860, destroy_group(u32)),
        entry!(0x00b0_2920, join_group(u32, u32)),
        entry!(0x00b0_2010, make_group(Ptr, u32) -> u8),
        entry!(0x00b0_20a0, start_group(Ptr, u32) -> u8),
        entry!(0x00b0_2780, manager_deleting_destructor(u32, u32) -> u32),
        entry!(0x00b0_27c0, group_construct(Ptr) -> Ptr),
        entry!(0x00b0_29c0, group_data_deleting_destructor(u32, u32) -> u32),
    ]
}

// Typed from 00b00a00
/// `BSTaskletManager::QInstance` (`cdecl`, no arguments): the first time (guard bit 0 clear) the
/// manager at `011f8270` is built with 6 threads and its destructor given to `_atexit`. Answers
/// `011f8270`.
pub fn q_instance(e: &mut Engine) -> u32 {
    if e.mem.u32(GUARD) & 1 == 0 {
        let guard = e.mem.u32(GUARD);
        e.mem.set_u32(GUARD, guard | 1);
        engine_core::typed_call!(
            crate::archives::FAMILY,
            0x00b0_1d50,
            crate::archives::tasklets::construct_manager(e, crate::word_as(MANAGER), 6u32)
        );
        typed_call!(
            crt::FAMILY,
            0x00ec_658f,
            crt::runtime::atexit(e, Ptr::new(MANAGER_DESTRUCTOR))
        );
    }
    MANAGER
}

// Typed from 00b00a80
/// `BSTaskletManager::CreateTaskGroup` (`thiscall`, `RET 4`: where to put the group). While the
/// manager runs (byte `+4`), its slot `+0x10` makes the group into a local, copied to `*out`;
/// otherwise `*out` is 0. Answers slot `+0x10`'s byte, or 0.
pub fn create_task_group(e: &mut Engine, this: Ptr, out: u32) -> u8 {
    if e.mem.u8(this.addr() + 4) == 0 {
        e.mem.set_u32(out, 0);
        return 0;
    }
    e.with_stack(4, |e, group| {
        let made = e.vcall(this.addr(), 0x10, &args![group]).u8();
        let value = e.mem.u32(group.addr());
        e.mem.set_u32(out, value);
        made
    })
}

/// Whether the manager runs (byte `+4`) and `*group` is set: the group then.
fn running_group(e: &mut Engine, this: Ptr, group: u32) -> Option<u32> {
    if e.mem.u8(this.addr() + 4) == 0 || e.mem.u32(group) == 0 {
        return None;
    }
    Some(e.mem.u32(group))
}

// Typed from 00b00ae0
/// `thiscall`, `RET 4` (the address of a group pointer): the manager's slot `+0x14` with the
/// group while it runs and the group is set; otherwise 0.
pub fn group_slot_14(e: &mut Engine, this: Ptr, group: u32) -> u8 {
    match running_group(e, this, group) {
        Some(g) => e.vcall(this.addr(), 0x14, &args![g]).u8(),
        None => 0,
    }
}

// Typed from 00b00b40
/// `thiscall`, `RET 0xc` (the address of a group pointer, an object whose word `+4` is the task,
/// a byte): the manager's slot `+0x18` with (group, task, the byte zero-extended) while it runs
/// and both are set; otherwise 0.
pub fn group_slot_18(e: &mut Engine, this: Ptr, group: u32, holder: u32, flag: u8) -> u8 {
    if running_group(e, this, group).is_none() || e.mem.u32(holder.wrapping_add(4)) == 0 {
        return 0;
    }
    let task = e.mem.u32(holder.wrapping_add(4));
    let g = e.mem.u32(group);
    e.vcall(this.addr(), 0x18, &args![g, task, u32::from(flag)])
        .u8()
}

// Typed from 00b00bc0
/// `thiscall`, `RET 4` (the address of a group pointer): the manager's slot `+0x1c` with the
/// group while it runs and the group is set; otherwise 0.
pub fn group_slot_1c(e: &mut Engine, this: Ptr, group: u32) -> u8 {
    match running_group(e, this, group) {
        Some(g) => e.vcall(this.addr(), 0x1c, &args![g]).u8(),
        None => 0,
    }
}

// Typed from 00b00c20
/// `BSTaskletManager::DestroyTaskGroup` (`thiscall`, `RET 4`: the address of a group pointer).
/// A set group whose byte `+4` is clear gets its own slot `+4` with 0; then the manager's slot
/// `+0x20` takes it and the pointer is cleared.
pub fn destroy_task_group(e: &mut Engine, this: Ptr, group: u32) {
    if e.mem.u32(group) == 0 {
        return;
    }
    let g = e.mem.u32(group);
    if g != 0 && e.mem.u8(g + 4) == 0 {
        e.vcall(g, 4, &args![0u32]);
    }
    let g = e.mem.u32(group);
    e.vcall(this.addr(), 0x20, &args![g]);
    e.mem.set_u32(group, 0);
}

/// Slot `+4` of each set hook among the first `[count]` (re-read and compared signed each pass).
fn run_hooks(e: &mut Engine, count: u32, hooks: u32) {
    let mut i: i32 = 0;
    while i < e.mem.i32(count) {
        let hook = e.mem.u32(hooks.wrapping_add((i as u32).wrapping_mul(4)));
        if hook != 0 {
            e.vcall(hook, 4, &args![]);
        }
        i = i.wrapping_add(1);
    }
}

// Typed from 00b00c90
/// `thiscall` (`ECX` unused), plain `RET`: the enter hooks, as a worker thread starts.
pub fn run_enter_hooks(e: &mut Engine, _this: Ptr) {
    run_hooks(e, ENTER_COUNT, ENTER_HOOKS);
}

// Typed from 00b00cf0
/// `thiscall` (`ECX` unused), plain `RET`: the leave hooks, as a worker thread ends.
pub fn run_leave_hooks(e: &mut Engine, _this: Ptr) {
    run_hooks(e, LEAVE_COUNT, LEAVE_HOOKS);
}

/// Adds `hook` while the manager's word `+8` is 0 and the array holds fewer than 16 (signed).
fn add_hook(e: &mut Engine, count: u32, hooks: u32, hook: u32) -> u8 {
    let manager = typed_call!(FAMILY, 0x00b0_0a00, q_instance(e));
    if e.mem.u32(manager.wrapping_add(8)) != 0 || e.mem.i32(count) >= 0x10 {
        return 0;
    }
    let n = e.mem.u32(count);
    e.mem.set_u32(hooks.wrapping_add(n.wrapping_mul(4)), hook);
    let n = e.mem.u32(count).wrapping_add(1);
    e.mem.set_u32(count, n);
    1
}

// Typed from 00b00d50
/// `cdecl(hook)`: into the enter-hook array; answers whether it went in.
pub fn add_enter_hook(e: &mut Engine, hook: u32) -> u8 {
    add_hook(e, ENTER_COUNT, ENTER_HOOKS, hook)
}

// Typed from 00b00da0
/// `cdecl(hook)`: into the leave-hook array; answers whether it went in.
pub fn add_leave_hook(e: &mut Engine, hook: u32) -> u8 {
    add_hook(e, LEAVE_COUNT, LEAVE_HOOKS, hook)
}

// Typed from 00b00df0
/// `thiscall`, plain `RET` (a group, its semaphore block at `+8`: count, handle `+0xc`):
/// releases the semaphore once, counts the block up, sets byte `+5`, then its own slot `+0x24`.
pub fn signal_group(e: &mut Engine, this: Ptr) {
    release_counted(e, this.addr() + 8);
    e.mem.set_u8(this.addr() + 5, 1);
    e.vcall(this.addr(), 0x24, &args![]);
}

// Typed from 00b00e40
/// `BSTaskletManagerCallback`'s constructor (`thiscall`, `RET 4`: 0 for an enter hook, else a
/// leave hook): its vtable, then into that hook array. Answers `this`.
pub fn callback_construct(e: &mut Engine, this: u32, leave: u32) -> u32 {
    e.mem.set_u32(this, CALLBACK_VTABLE);
    if leave == 0 {
        typed_call!(FAMILY, 0x00b0_0d50, add_enter_hook(e, this));
    } else {
        typed_call!(FAMILY, 0x00b0_0da0, add_leave_hook(e, this));
    }
    this
}

/// Stores `vtable`, then frees `this` with bit 0 of `flags`. Answers `this`.
fn deleting_destructor(e: &mut Engine, this: u32, flags: u32, vtable: u32) -> u32 {
    e.mem.set_u32(this, vtable);
    if flags & 1 != 0 {
        e.call(DEALLOCATE, &args![MEMORY_MANAGER, this]);
    }
    this
}

// Typed from 00b00e90
/// `BSTaskletManagerCallback`'s scalar deleting destructor (`thiscall`, `RET 4`: the flags).
pub fn callback_deleting_destructor(e: &mut Engine, this: u32, flags: u32) -> u32 {
    deleting_destructor(e, this, flags, CALLBACK_VTABLE)
}

// Typed from 00b02010
/// The manager's slot `+0x10` (`thiscall`, `RET 4`: where to put the group; `this` unread): a
/// 0x3c-byte block from `MemoryManager`, built as a group when there is one; stores the group (or
/// null) and answers whether there is one.
pub fn make_group(e: &mut Engine, _this: Ptr, out: u32) -> u8 {
    let block = e.call(ALLOCATE, &args![MEMORY_MANAGER, 0x3cu32]).u32();
    let group = if block == 0 {
        0
    } else {
        let built: Ptr = typed_call!(FAMILY, 0x00b0_27c0, group_construct(e, Ptr::new(block)));
        built.addr()
    };
    e.mem.set_u32(out, group);
    u8::from(group != 0)
}

// Typed from 00b020a0
/// `thiscall`, `RET 4` (a group; `this` unread): under the group's lock (`+0x14`), a group not yet
/// started (byte `+0x2c` clear) polls its semaphore (`+0xc`, no wait), is marked started, its
/// byte `+4` cleared, `+0x2d` set, `+0x2e` cleared and words `+0x34`, `+0x38` cleared: answers 1;
/// a started group answers 0.
pub fn start_group(e: &mut Engine, _this: Ptr, group: u32) -> u8 {
    e.call(ENTER_CRITICAL_SECTION, &args![group + 0x14]);
    let started = if e.mem.u8(group + 0x2c) == 0 {
        let semaphore = e.mem.u32(group + 0xc);
        e.call(WAIT_FOR_SINGLE_OBJECT, &args![semaphore, 0u32]);
        e.mem.set_u8(group + 0x2c, 1);
        e.mem.set_u8(group + 4, 0);
        e.mem.set_u8(group + 0x2d, 1);
        e.mem.set_u8(group + 0x2e, 0);
        e.mem.set_u32(group + 0x34, 0);
        e.mem.set_u32(group + 0x38, 0);
        1
    } else {
        0
    };
    e.call(LEAVE_CRITICAL_SECTION, &args![group + 0x14]);
    started
}

// Typed from 00b02780
/// `BSTaskletManager`'s scalar deleting destructor (`thiscall`, `RET 4`: the flags): the base
/// vtable, `CloseHandle` of the handle at `+0xc`, then freed with bit 0.
pub fn manager_deleting_destructor(e: &mut Engine, this: u32, flags: u32) -> u32 {
    e.mem.set_u32(this, MANAGER_BASE_VTABLE);
    let handle = e.mem.u32(this.wrapping_add(0xc));
    e.call(CLOSE_HANDLE, &args![handle]);
    if flags & 1 != 0 {
        e.call(DEALLOCATE, &args![MEMORY_MANAGER, this]);
    }
    this
}

// Typed from 00b027c0
/// A task group's constructor (`thiscall`, plain `RET`; answers `this`): base vtable and byte
/// `+4` = 1, its own vtable; the semaphore block at `+8` (count 0, limit `+0x10` = 1, handle
/// `+0xc` from `CreateSemaphoreA(NULL, 0, 1, NULL)`); the lock at `+0x14`; bytes `+0x2c..+0x2e`
/// and words `+0x30..+0x38` cleared.
pub fn group_construct(e: &mut Engine, this: Ptr) -> Ptr {
    let t = this.addr();
    e.mem.set_u32(t, GROUP_BASE_VTABLE);
    e.mem.set_u8(t + 4, 1);
    e.mem.set_u32(t, GROUP_VTABLE);
    init_semaphore(e, t + 8, 1);
    e.call(INITIALIZE_CRITICAL_SECTION, &args![t + 0x14]);
    e.mem.set_u8(t + 0x2c, 0);
    e.mem.set_u8(t + 0x2d, 0);
    e.mem.set_u8(t + 0x2e, 0);
    e.mem.set_u32(t + 0x30, 0);
    e.mem.set_u32(t + 0x34, 0);
    e.mem.set_u32(t + 0x38, 0);
    this
}

// Typed from 00b029c0
/// `BSTaskletGroupData`'s scalar deleting destructor (`thiscall`, `RET 4`: the flags).
pub fn group_data_deleting_destructor(e: &mut Engine, this: u32, flags: u32) -> u32 {
    deleting_destructor(e, this, flags, GROUP_BASE_VTABLE)
}

const CREATE_THREAD: u32 = 0x00fd_f124;
const EXIT_THREAD: u32 = 0x00fd_f148;
const SLEEP: u32 = 0x00fd_f104;
const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
const INFINITE: u32 = 0xffff_ffff;
const CREATE_SUSPENDED: u32 = 4;
const MANAGER_VTABLE: u32 = 0x010a_4880;
const WORKER_START: u32 = 0x00b0_23f0;
const STARTER_START: u32 = 0x00b0_23b0;
const STARTER: u32 = 0x14;
const THREAD_LIMIT: u32 = 0x18;
const THREAD_COUNT: u32 = 0x1c;
const THREAD_HANDLES: u32 = 0x20;
const THREAD_IDS: u32 = 0x38;
const STOPPING: u32 = 0x50;
const LOCK: u32 = 0x54;
const LISTS: u32 = 0x6c;
const TAILS: u32 = 0x16c;
const WORK: u32 = 0x26c;
const WAIT_FOR_MULTIPLE_OBJECTS: u32 = 0x00fd_f108;
const DELETE_CRITICAL_SECTION: u32 = 0x00fd_f058;
const INTERLOCKED_COMPARE_EXCHANGE: u32 = 0x00fd_f1bc;

fn init_semaphore(e: &mut Engine, record: u32, maximum: u32) {
    e.mem.set_u32(record, 0);
    e.mem.set_u32(record + 8, maximum);
    let limit = e.mem.u32(record + 8);
    let initial = e.mem.u32(record);
    let handle = e
        .call(CREATE_SEMAPHORE_A, &args![0u32, initial, limit, 0u32])
        .u32();
    e.mem.set_u32(record + 4, handle);
}
fn release_counted(e: &mut Engine, record: u32) {
    let handle = e.mem.u32(record + 4);
    e.call(RELEASE_SEMAPHORE, &args![handle, 1u32, 0u32]);
    e.call(INTERLOCKED_INCREMENT, &args![record]);
}
fn wait_counted(e: &mut Engine, record: u32) {
    let handle = e.mem.u32(record.wrapping_add(4));
    e.call(WAIT_FOR_SINGLE_OBJECT, &args![handle, INFINITE]);
    e.call(INTERLOCKED_DECREMENT, &args![record]);
}

// Typed from 00b02720
pub fn init_manager(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    e.mem.set_u32(base, MANAGER_BASE_VTABLE);
    e.mem.set_u8(base + 4, 0);
    e.mem.set_u8(base + 5, 0);
    init_semaphore(e, base + 8, 1);
    this
}

// Typed from 00b01d50
pub fn construct_manager(e: &mut Engine, this: Ptr, threads: u32) -> Ptr {
    let base = this.addr();
    typed_call!(FAMILY, 0x00b0_2720, init_manager(e, this));
    e.mem.set_u32(base, MANAGER_VTABLE);
    e.mem.set_u32(base + STARTER, 0);
    e.mem.set_u32(base + THREAD_LIMIT, threads.min(6));
    e.mem.set_u32(base + THREAD_COUNT, 0);
    e.mem.set_u8(base + STOPPING, 0);
    e.call(INITIALIZE_CRITICAL_SECTION, &args![base + LOCK]);
    init_semaphore(e, base + WORK, i32::MAX as u32);
    for i in 0..64 {
        e.mem.set_u32(base + LISTS + 4 * i, 0);
    }
    for i in 0..6 {
        e.mem.set_u32(base + THREAD_HANDLES + 4 * i, 0);
        e.mem.set_u32(base + THREAD_IDS + 4 * i, 0);
    }
    let mut i = 0;
    while i < e.mem.u32(base + THREAD_LIMIT) {
        let slot = base + THREAD_HANDLES + 4 * i;
        let id = base + THREAD_IDS + 4 * i;
        let handle = e
            .call(
                CREATE_THREAD,
                &args![0u32, 0u32, WORKER_START, base, CREATE_SUSPENDED, id],
            )
            .u32();
        e.mem.set_u32(slot, handle);
        if e.mem.u32(slot) == 0 {
            break;
        }
        let count = e.mem.u32(base + THREAD_COUNT);
        e.mem.set_u32(base + THREAD_COUNT, count.wrapping_add(1));
        i += 1;
    }
    let running = e.mem.u32(base + THREAD_COUNT) != 0;
    e.mem.set_u8(base + 4, u8::from(running));
    if e.mem.u8(base + 4) != 0 {
        e.with_stack(4, |e, id| {
            let starter = e
                .call(
                    CREATE_THREAD,
                    &args![0u32, 0u32, STARTER_START, base, 0u32, id],
                )
                .u32();
            e.mem.set_u32(base + STARTER, starter);
        });
    }
    this
}

// Typed from 00b01f00
pub fn destroy_manager(e: &mut Engine, this: u32) {
    e.mem.set_u32(this, MANAGER_VTABLE);
    let work = e.mem.u32(this.wrapping_add(WORK + 4));
    e.call(CLOSE_HANDLE, &args![work]);
    e.call(DELETE_CRITICAL_SECTION, &args![this.wrapping_add(LOCK)]);
    e.mem.set_u32(this, MANAGER_BASE_VTABLE);
    let start = e.mem.u32(this.wrapping_add(12));
    e.call(CLOSE_HANDLE, &args![start]);
}

// Typed from 00b01f50
pub fn stop_workers(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.mem.set_u8(base + STOPPING, 1);
    if e.mem.u8(base + 5) != 0 {
        let mut i = 0;
        while i < e.mem.u32(base + THREAD_COUNT) {
            release_counted(e, base + WORK);
            i += 1;
        }
        let count = e.mem.u32(base + THREAD_COUNT);
        e.call(
            WAIT_FOR_MULTIPLE_OBJECTS,
            &args![count, base + THREAD_HANDLES, 1u32, INFINITE],
        );
    }
    let mut i = 0;
    while i < e.mem.u32(base + THREAD_COUNT) {
        let handle = e.mem.u32(base + THREAD_HANDLES + 4 * i);
        e.call(CLOSE_HANDLE, &args![handle]);
        i += 1;
    }
    let starter = e.mem.u32(base + STARTER);
    e.call(CLOSE_HANDLE, &args![starter]);
}

// Typed from 00b02130
pub fn enqueue(e: &mut Engine, this: Ptr, task: u32) -> u8 {
    if e.mem.u32(task + 8) == 0 {
        return 0;
    }
    let base = this.addr();
    e.call(ENTER_CRITICAL_SECTION, &args![base + LOCK]);
    let group = e.mem.u32(task + 8);
    let offset = 4 * e.mem.u32(group + 0x30).min(63);
    let head = base + LISTS + offset;
    let tail = base + TAILS + offset;
    if e.mem.u32(head) == 0 {
        e.mem.set_u32(tail, head);
    }
    let link = e.mem.u32(tail);
    e.mem.set_u32(link, task);
    e.mem.set_u32(tail, task + 0x14);
    e.mem.set_u32(task + 0x14, 0);
    e.mem.set_u8(task + 4, 0);
    e.call(LEAVE_CRITICAL_SECTION, &args![base + LOCK]);
    release_counted(e, base + WORK);
    1
}

// Typed from 00b02220
pub fn submit(e: &mut Engine, this: u32, group: u32, task: u32, flag: u32) -> u8 {
    let lock = group.wrapping_add(0x14);
    let claim = task.wrapping_add(0x10);
    e.call(ENTER_CRITICAL_SECTION, &args![lock]);
    let previous = e
        .call(INTERLOCKED_COMPARE_EXCHANGE, &args![claim, 1u32, 0u32])
        .u32();
    let answer = if previous != 0 {
        0
    } else if e.mem.u8(group.wrapping_add(0x2c)) != 0
        && e.mem.u8(group.wrapping_add(0x2d)) != 0
        && e.mem.u32(task.wrapping_add(8)) == 0
    {
        e.mem.set_u32(task.wrapping_add(8), group);
        e.mem.set_u8(task.wrapping_add(4), 0);
        if flag.to_le_bytes()[0] != 0 {
            e.mem.set_u8(group.wrapping_add(0x2d), 0);
        }
        let queued = typed_call!(FAMILY, 0x00b0_2130, enqueue(e, Ptr::new(this), task));
        let count = group.wrapping_add(0x34);
        let total = e.mem.u32(count).wrapping_add(1);
        e.mem.set_u32(count, total);
        queued
    } else {
        e.mem.set_u32(claim, 0);
        0
    };
    e.call(LEAVE_CRITICAL_SECTION, &args![lock]);
    answer
}

// Typed from 00b02310
pub fn seal_group(e: &mut Engine, _this: u32, group: u32) -> u8 {
    let lock = group.wrapping_add(0x14);
    e.call(ENTER_CRITICAL_SECTION, &args![lock]);
    let running = e.mem.u8(group.wrapping_add(0x2c)) != 0;
    if running {
        e.mem.set_u8(group.wrapping_add(0x2d), 0);
    }
    e.call(LEAVE_CRITICAL_SECTION, &args![lock]);
    u8::from(running)
}

// Typed from 00b023b0
pub fn start_workers(e: &mut Engine, manager: u32) -> u32 {
    wait_counted(e, manager + 8);
    typed_call!(
        crate::dispatch::FAMILY,
        0x00b0_2420,
        crate::dispatch::callbacks::resume_workers(e, Ptr::new(manager))
    );
    e.call(EXIT_THREAD, &args![0u32]);
    0
}

// Typed from 00b023f0
pub fn worker_entry(e: &mut Engine, manager: u32) -> u32 {
    let this = Ptr::new(manager);
    typed_call!(FAMILY, 0x00b0_0c90, run_enter_hooks(e, this));
    typed_call!(FAMILY, 0x00b0_2460, run_worker(e, this));
    typed_call!(FAMILY, 0x00b0_0cf0, run_leave_hooks(e, this));
    e.call(EXIT_THREAD, &args![0u32]);
    0
}

fn run_next(e: &mut Engine, manager: Ptr) {
    let base = manager.addr();
    let mut task = 0;
    let mut group = 0;
    e.call(ENTER_CRITICAL_SECTION, &args![base + LOCK]);
    for priority in 0..64 {
        let head = base + LISTS + 4 * priority;
        task = e.mem.u32(head);
        if task != 0 {
            let next = e.mem.u32(task + 0x14);
            e.mem.set_u32(head, next);
            group = e.mem.u32(task + 8);
            break;
        }
    }
    e.call(LEAVE_CRITICAL_SECTION, &args![base + LOCK]);
    if task == 0 || group == 0 {
        return;
    }
    if e.mem.u8(group + 0x2e) == 0
        && (e.mem.u8(task + 12) == 0 || e.vcall(task, 4, &args![]).u8() != 0)
    {
        e.mem.set_u8(task + 12, 0);
        e.vcall(task, 8, &args![]);
    }
    if e.mem.u8(task + 4) != 0 && e.mem.u8(group + 0x2e) == 0 {
        typed_call!(FAMILY, 0x00b0_2130, enqueue(e, manager, task));
    } else {
        e.vcall(task, 12, &args![]);
        e.mem.set_u32(task + 8, 0);
        e.mem.set_u32(task + 16, 0);
        typed_call!(FAMILY, 0x00b0_2670, complete_task(e, Ptr::new(group)));
    }
}

// Typed from 00b02460
pub fn run_worker(e: &mut Engine, this: Ptr) {
    let stopping = this.addr() + STOPPING;
    while e.mem.u8(stopping) == 0 {
        wait_counted(e, this.addr() + WORK);
        if e.mem.u8(stopping) == 0 {
            run_next(e, this);
        }
        e.call(SLEEP, &args![0u32]);
    }
}

// Typed from 00b02600
pub fn is_worker(e: &mut Engine, this: u32, value: u32) -> u8 {
    u8::from((0..6).any(|i| e.mem.u32(this.wrapping_add(THREAD_IDS + 4 * i)) == value))
}

// Typed from 00b02670
pub fn complete_task(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.call(ENTER_CRITICAL_SECTION, &args![base + 0x14]);
    let done = e.mem.u32(base + 0x38).wrapping_add(1);
    e.mem.set_u32(base + 0x38, done);
    let finished = e.mem.u8(base + 0x2d) == 0 && e.mem.u32(base + 0x38) == e.mem.u32(base + 0x34);
    e.call(LEAVE_CRITICAL_SECTION, &args![base + 0x14]);
    if finished {
        release_counted(e, base + 8);
    }
}

// Typed from 00b02860
pub fn destroy_group(e: &mut Engine, this: u32) {
    e.mem.set_u32(this, GROUP_VTABLE);
    if this != 0 && e.mem.u8(this.wrapping_add(4)) == 0 {
        e.vcall(this, 4, &args![0u32]);
    }
    e.call(DELETE_CRITICAL_SECTION, &args![this.wrapping_add(0x14)]);
    let handle = e.mem.u32(this.wrapping_add(12));
    e.call(CLOSE_HANDLE, &args![handle]);
    e.mem.set_u32(this, GROUP_BASE_VTABLE);
}

// Typed from 00b02920
pub fn join_group(e: &mut Engine, this: u32, _unused: u32) {
    if e.mem.u32(this.wrapping_add(0x38)) != e.mem.u32(this.wrapping_add(0x34)) {
        wait_counted(e, this.wrapping_add(8));
    }
    e.mem.set_u8(this.wrapping_add(4), 1);
    e.mem.set_u8(this.wrapping_add(0x2c), 0);
}
