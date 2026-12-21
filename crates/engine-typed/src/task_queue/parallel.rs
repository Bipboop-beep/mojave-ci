//! Parallel task workers and their start and completion semaphores.
use super::{parallel, FAMILY};
use crate::{
    ai, crt,
    dispatch::tile::{allocate, deallocate},
    havok,
};
use engine_core::parallel_tasks::{
    capped_threads, requested_threads, set_thread_count, thread_count, BSParallelTaskManager,
    THREAD_COUNT,
};
use engine_core::prelude::*;

const PARALLEL_TASK_THREAD_VTABLE: u32 = 0x010c_1af0;
const THREAD_NAME_FORMAT: u32 = 0x010c_1ad4;
const THREAD_PROCESSORS: u32 = 0x011a_f714;
const PARALLEL_TASK_THREAD_SIZE: u32 = 0x5c;
const THREAD_MANAGER: u32 = 0x4c;
const NAME_SIZE: u32 = 0x104;
const THREAD_STACK_SIZE: u32 = 0x8000;
const THREAD_PRIORITY: u32 = 0xf;
const RELEASE_SEMAPHORE: u32 = 0x00fd_f1b4;
const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
const WAIT_FOR_SINGLE_OBJECT: u32 = 0x00fd_f1c8;
const SPLIT_TASK: u32 = 0x00c4_4d90;
const THREAD_ID: u32 = 0x24;
const START_PROCESSING: u32 = 0x30;
const FINISHED_PROCESSING: u32 = 0x3c;
const HAVOK_THREAD_MEMORY: u32 = 0x50;

fn thread_at(e: &Engine, this: Ptr<BSParallelTaskManager>, index: u32) -> u32 {
    let threads = e.get(this, BSParallelTaskManager::pThreads);
    e.mem.u32(threads.wrapping_add(index.wrapping_mul(4)))
}

fn wait_for_thread(e: &mut Engine, thread: u32) {
    let semaphore = thread.wrapping_add(FINISHED_PROCESSING);
    let handle = e.mem.u32(semaphore.wrapping_add(4));
    e.call(WAIT_FOR_SINGLE_OBJECT, &args![handle, u32::MAX]);
    e.call(INTERLOCKED_DECREMENT, &args![semaphore]);
}

// Typed from 00c448f0
pub fn startup(e: &mut Engine, this: Ptr) {
    let memory = this.addr().wrapping_add(HAVOK_THREAD_MEMORY);
    e.mem.set_u32(memory, 0);
    e.mem.set_u32(memory.wrapping_add(4), 0);
    let id = e.mem.u32(this.addr().wrapping_add(THREAD_ID));
    e.mem.set_u32(memory.wrapping_add(8), id);
    typed_call!(
        havok::FAMILY,
        0x00c8_0130,
        havok::world_queries::do_thread_setup(e, Ptr::new(memory))
    );
}

// Typed from 00c44940
pub fn shutdown(e: &mut Engine, this: Ptr) {
    let memory = this.addr().wrapping_add(HAVOK_THREAD_MEMORY);
    typed_call!(
        havok::FAMILY,
        0x00c8_0240,
        havok::methods::do_thread_shutdown(e, Ptr::new(memory))
    );
}

// Typed from 00c44960
pub fn run_worker(e: &mut Engine, this: Ptr) {
    let manager = e.mem.u32(this.addr().wrapping_add(THREAD_MANAGER));
    typed_call!(FAMILY, 0x00c4_4cb0, run_task(e, Ptr::new(manager)));
}

// Typed from 00c44980
pub fn construct(e: &mut Engine, this: Ptr<BSParallelTaskManager>) -> Ptr<BSParallelTaskManager> {
    e.set(this, BSParallelTaskManager::pThreads, 0);
    e.set(this, BSParallelTaskManager::pTaskFunc, 0);
    e.set(this, BSParallelTaskManager::pData, 0);
    e.set(this, BSParallelTaskManager::bRunningTask, false);
    let count = capped_threads(e, requested_threads());
    let threads = allocate(e, 4 * count);
    e.set(this, BSParallelTaskManager::pThreads, threads);
    set_thread_count(e, this, count);
    for index in 0..count {
        let block = allocate(e, PARALLEL_TASK_THREAD_SIZE);
        if block != 0 {
            typed_call!(
                ai::FAMILY,
                0x008c_76a0,
                ai::process_tasks::bs_linear_task_thread_construct(e, Ptr::new(block))
            );
            e.mem.set_u32(block, PARALLEL_TASK_THREAD_VTABLE);
            e.mem.set_u32(block + THREAD_MANAGER, this.addr());
        }
        let threads = e.get(this, BSParallelTaskManager::pThreads);
        e.mem.set_u32(threads.wrapping_add(index * 4), block);
        // Only the first processor has a table entry. Extra workers follow it in order.
        let processor = |e: &Engine| e.mem.u32(THREAD_PROCESSORS).wrapping_add(index);
        e.with_stack(NAME_SIZE, |e, name| {
            let number = processor(e);
            typed_call!(
                crt::FAMILY, 0x0040_6d00,
                crt::game_wrappers::sprintf_s(e, &args![name, NAME_SIZE, THREAD_NAME_FORMAT, number]);
                words name, NAME_SIZE, THREAD_NAME_FORMAT, number
            );
            let thread = thread_at(e, this, index);
            engine_core::typed_call!(
                crate::bs_core::FAMILY, 0x00aa_6430,
                crate::bs_core::bsthread_xenon::bs_thread_initialize(e,
                    crate::word_as(thread),
                    crate::word_as(THREAD_STACK_SIZE),
                    crate::word_as(name),
                    crate::word_as(0u32)
                ); registers thread, THREAD_STACK_SIZE, name, 0u32
            );
            let thread = thread_at(e, this, index);
            engine_core::typed_call!(crate::bs_core::FAMILY, 0x00aa_6540, crate::bs_core::bsthread_xenon::bs_thread_set_name(e, crate::word_as(thread), crate::word_as(name)));
            let cpu = processor(e);
            let thread = thread_at(e, this, index);
            engine_core::typed_call!(crate::bs_core::FAMILY, 0x00aa_6550, crate::bs_core::bsthread_xenon::bs_thread_set_thread_processor(e, crate::word_as(thread), crate::word_as(cpu)));
            let thread = thread_at(e, this, index);
            engine_core::typed_call!(crate::bs_core::FAMILY, 0x00aa_6560, crate::bs_core::bsthread_xenon::bs_thread_set_thread_priority(e, crate::word_as(thread), crate::word_as(THREAD_PRIORITY)));
        });
    }
    this
}

// Typed from 00c44b70
pub fn destroy(e: &mut Engine, this: Ptr<BSParallelTaskManager>) {
    for index in 0..thread_count(e, this) {
        let thread = thread_at(e, this, index);
        typed_call!(
            ai::FAMILY,
            0x008c_74b0,
            ai::process_tasks::ailineartaskthreadmanager_release(e, Ptr::new(thread))
        );
        let thread = thread_at(e, this, index);
        wait_for_thread(e, thread);
        let thread = thread_at(e, this, index);
        if thread != 0 {
            e.vcall(thread, 0, &args![1u32]);
        }
        let threads = e.get(this, BSParallelTaskManager::pThreads);
        e.mem.set_u32(threads.wrapping_add(index * 4), 0);
    }
    let threads = e.get(this, BSParallelTaskManager::pThreads);
    deallocate(e, threads);
    set_thread_count(e, this, THREAD_COUNT);
}

// Typed from 00c44c40
pub fn dispatch(e: &mut Engine, this: Ptr<BSParallelTaskManager>, function: u32, data: u32) {
    e.set(this, BSParallelTaskManager::bRunningTask, true);
    e.set(this, BSParallelTaskManager::pTaskFunc, function);
    e.set(this, BSParallelTaskManager::pData, data);
    typed_call!(FAMILY, 0x00c4_4cd0, start(e, this));
    typed_call!(FAMILY, 0x00c4_4cb0, run_task(e, this));
    typed_call!(FAMILY, 0x00c4_4d30, wait(e, this));
    e.set(this, BSParallelTaskManager::bRunningTask, false);
}

// Typed from 00c44c90
pub fn split(e: &mut Engine, this: Ptr<BSParallelTaskManager>, work: u32) {
    typed_call!(FAMILY, 0x00c4_4c40, dispatch(e, this, SPLIT_TASK, work));
}

// Typed from 00c44cb0
pub fn run_task(e: &mut Engine, this: Ptr<BSParallelTaskManager>) {
    let data = e.get(this, BSParallelTaskManager::pData);
    let function = e.get(this, BSParallelTaskManager::pTaskFunc);
    e.call(function, &args![data]);
}

// Typed from 00c44cd0
pub fn start(e: &mut Engine, this: Ptr<BSParallelTaskManager>) {
    let mut index = 0u32;
    let count = thread_count(e, this);
    while index < count {
        let thread = thread_at(e, this, index);
        let semaphore = thread.wrapping_add(START_PROCESSING);
        let handle = e.mem.u32(semaphore.wrapping_add(4));
        e.call(RELEASE_SEMAPHORE, &args![handle, 1u32, 0u32]);
        e.call(INTERLOCKED_INCREMENT, &args![semaphore]);
        index += 1;
    }
}

// Typed from 00c44d30
pub fn wait(e: &mut Engine, this: Ptr<BSParallelTaskManager>) {
    let mut index = 0u32;
    let count = thread_count(e, this);
    while index < count {
        let thread = thread_at(e, this, index);
        wait_for_thread(e, thread);
        index += 1;
    }
}

// Typed from 00c44df0
pub fn delete_worker(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(
        ai::FAMILY,
        0x008c_77c0,
        ai::run_008c7790::destroy(e, this.addr())
    );
    if flags & 1 != 0 {
        deallocate(e, this.addr());
    }
    this
}

pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00c4_48f0, parallel::startup(Ptr)),
        entry!(0x00c4_4940, parallel::shutdown(Ptr)),
        entry!(0x00c4_4960, parallel::run_worker(Ptr)),
        entry!(
            0x00c4_4980,
            parallel::construct(Ptr<BSParallelTaskManager>) -> Ptr<BSParallelTaskManager>
        ),
        entry!(0x00c4_4b70, parallel::destroy(Ptr<BSParallelTaskManager>)),
        entry!(
            0x00c4_4c40,
            parallel::dispatch(Ptr<BSParallelTaskManager>, u32, u32)
        ),
        entry!(
            0x00c4_4c90,
            parallel::split(Ptr<BSParallelTaskManager>, u32)
        ),
        entry!(0x00c4_4cb0, parallel::run_task(Ptr<BSParallelTaskManager>)),
        entry!(0x00c4_4cd0, parallel::start(Ptr<BSParallelTaskManager>)),
        entry!(0x00c4_4d30, parallel::wait(Ptr<BSParallelTaskManager>)),
        entry!(0x00c4_4df0, parallel::delete_worker(Ptr, u32) -> Ptr),
    ]
}
