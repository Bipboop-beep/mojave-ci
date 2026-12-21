//! BSShader: render workers.
use super::FAMILY;
use engine_core::prelude::*;

const SECOND_THREAD_ENABLED: u32 = 0x011f_94b4;

const THREAD_ARGUMENT: u32 = 0x0120_0080;

const THREAD_CODE: u32 = 0x00ba_3190;

const THREAD_NAME: u32 = 0x010b_7f84;

const RELEASE_SEMAPHORE: u32 = 0x00fd_f1b4;

const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;

const VECTOR_CONSTRUCT: u32 = 0x00ec_782f;

const SEMAPHORE_CONSTRUCT: u32 = 0x00ba_2d40;

const SEMAPHORE_DESTRUCT: u32 = 0x00ba_2d70;

const TASK_CONSTRUCT: u32 = 0x00ba_30e0;

const TASK_DESTRUCT: u32 = 0x00ba_3030;

const FRUSTUM_ALLOCATOR: u32 = 0x011f_6238;

const ALLOCATOR_ALLOCATE: u32 = 0x00aa_3e40;

const BS_CULLING_PROCESS_VTABLE: u32 = 0x0101_e2ec;

const RENDERING_THREAD_VTABLE: u32 = 0x010b_7f50;

const DEFAULT_THREAD_NAME_FORMAT: u32 = 0x010b_7f64;

const MEMORY_DEALLOCATE: u32 = 0x00aa_4060;

const CLOSE_HANDLE: u32 = 0x00fd_f07c;

const RENDERING_SYSTEM: u32 = 0x0120_0088;

const TASK_1_LIST: u32 = 0x0120_00f0;

const TASKS_END: u32 = 0x0120_03d0;

const THREAD_1_STAGE_COUNT: u32 = 0x0120_00ac;

const THREAD_1_STAGE_HANDLE: u32 = 0x0120_00b0;

const TLS_ALLOCATION_CONTEXT: u32 = 0x2bc;

fn clear_reference(e: &mut Engine, slot: u32) {
    let object = e.mem.u32(slot);
    if object != 0 {
        super::bs_shader::release_reference(e, object);
        e.mem.set_u32(slot, 0);
    }
}
// Typed from 00ba2e00
pub fn add_thread(
    e: &mut Engine,
    this: Ptr,
    index: i32,
    processor: u32,
    code: u32,
    name: u32,
    stack_size: u32,
) {
    if index >= 2 {
        return;
    }
    let slot = this
        .addr()
        .wrapping_add((u32::from_ne_bytes(index.to_ne_bytes())).wrapping_mul(4));
    if e.mem.u32(slot) != 0 {
        return;
    }
    let block = e
        .call(ALLOCATOR_ALLOCATE, &args![FRUSTUM_ALLOCATOR, 0x50u32])
        .u32();
    let thread = if block != 0 {
        typed_call!(
            crate::ai::FAMILY,
            0x008c_76a0,
            crate::ai::process_tasks::bs_linear_task_thread_construct(e, crate::word_as(block))
        );
        e.mem.set_u32(block, RENDERING_THREAD_VTABLE);
        e.mem.set_u32(block + 0x4c, code);
        block
    } else {
        0
    };
    e.mem.set_u32(slot, thread);
    engine_core::typed_call!(
        crate::bs_core::FAMILY, 0x00aa_6430,
        crate::bs_core::bsthread_xenon::bs_thread_initialize(e,
            crate::word_as(thread),
            crate::word_as(stack_size),
            crate::word_as(name),
            crate::word_as(0u32)
        ); registers thread, stack_size, name, 0u32
    );
    let thread = e.mem.u32(slot);
    engine_core::typed_call!(
        crate::bs_core::FAMILY,
        0x00aa_6550,
        crate::bs_core::bsthread_xenon::bs_thread_set_thread_processor(
            e,
            crate::word_as(thread),
            crate::word_as(processor)
        )
    );
    let thread = e.mem.u32(slot);
    engine_core::typed_call!(
        crate::bs_core::FAMILY,
        0x00aa_6560,
        crate::bs_core::bsthread_xenon::bs_thread_set_thread_priority(
            e,
            crate::word_as(thread),
            crate::word_as(0u32)
        )
    );
    if name == 0 {
        e.with_stack(0x104, |e, buffer| {
            typed_call!(crate::crt::FAMILY, 0x0040_6d00, crate::crt::game_wrappers::sprintf_s(e,&args![buffer, 0x104u32, DEFAULT_THREAD_NAME_FORMAT, index]); words buffer, 0x104u32, DEFAULT_THREAD_NAME_FORMAT, index);
            let thread = e.mem.u32(slot);
            engine_core::typed_call!(crate::bs_core::FAMILY, 0x00aa_6540, crate::bs_core::bsthread_xenon::bs_thread_set_name(e, crate::word_as(thread), crate::word_as(buffer)));
        });
    }
}

// Typed from 00ba2ff0
pub fn delete(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    let base = this.addr();
    let handle = e.mem.u32(base + 0x40);
    e.call(CLOSE_HANDLE, &args![handle]);
    let handle = e.mem.u32(base + 0x34);
    e.call(CLOSE_HANDLE, &args![handle]);
    engine_core::typed_call!(
        crate::bs_core::FAMILY,
        0x00aa_63c0,
        crate::bs_core::bsthread_xenon::fn_00aa63c0(e, crate::word_as(base))
    );
    if flags & 1 != 0 {
        e.call(MEMORY_DEALLOCATE, &args![FRUSTUM_ALLOCATOR, base]);
    }
    this
}

// Typed from 00ba3190
pub fn run(e: &mut Engine) {
    let mut stage = 1i32;
    let mut task = TASK_1_LIST;
    loop {
        typed_call!(
            FAMILY,
            0x00ba_3130,
            crate::shader::tasks::wait_thread_stage(
                e,
                crate::word_as(RENDERING_SYSTEM),
                crate::word_as(0i32),
                crate::word_as(stage)
            )
        );
        if e.mem.u32(task + 8) != 0 {
            let tls = e.tls();
            let last = e.mem.u32(task + 0x10);
            e.mem.set_u32(tls + TLS_ALLOCATION_CONTEXT, last);
            e.with_stack(0xc8, |e, process| {
                let process = process.addr();
                typed_call!(
                    crate::culling::FAMILY,
                    0x00a6_9400,
                    crate::culling::process::process_new(e, crate::word_as(process), 0)
                );
                e.mem.set_u32(process, BS_CULLING_PROCESS_VTABLE);
                e.mem.set_u32(process + 0x90, 0);
                e.mem.set_u32(process + 0xbc, 0);
                e.mem.set_u32(process + 0xc0, 0);
                e.mem.set_u32(process + 0xc4, 0);
                let object = e.mem.u32(task + 8);
                if object != 0 {
                    e.mem.set_u32(process + 0xc4, object);
                    e.call(INTERLOCKED_INCREMENT, &args![object + 4]);
                }
                let scene = e.mem.u32(task - 4);
                let value = e.mem.u32(task + 0xc);
                let frustum = e.mem.u32(task - 8);
                e.mem.set_u32(process + 0x90, value);
                e.mem.set_u32(process + 0xc0, frustum);
                if scene != 0 {
                    let camera = e.mem.u32(task - 0xc);
                    engine_core::typed_call!(
                        crate::shader::FAMILY,
                        0x00b6_bee0,
                        crate::shader::shader_util::accumulate_scene(
                            e,
                            crate::word_as(camera),
                            crate::word_as(scene),
                            crate::word_as(process)
                        )
                    );
                }
                let list = e.mem.u32(task);
                if list != 0 {
                    let camera = e.mem.u32(task - 0xc);
                    engine_core::typed_call!(
                        crate::shader::FAMILY,
                        0x00b6_bfc0,
                        crate::shader::shader_util::accumulate_list(
                            e,
                            crate::word_as(camera),
                            crate::word_as(list),
                            crate::word_as(process)
                        )
                    );
                }
                let second = e.mem.u32(task + 4);
                if second != 0 {
                    let camera = e.mem.u32(task - 0xc);
                    engine_core::typed_call!(
                        crate::shader::FAMILY,
                        0x00b6_bfc0,
                        crate::shader::shader_util::accumulate_list(
                            e,
                            crate::word_as(camera),
                            crate::word_as(second),
                            crate::word_as(process)
                        )
                    );
                }
                e.mem.set_u32(task + 0x10, 0);
                e.mem.set_u32(task, 0);
                e.mem.set_u32(task + 4, 0);
                clear_reference(e, task + 8);
                clear_reference(e, task - 0xc);
                clear_reference(e, task - 4);
                let frustum = e.mem.u32(task - 8);
                if frustum != 0 {
                    typed_call!(
                        crate::culling::FAMILY,
                        0x00c4_7770,
                        crate::culling::compound_arrays::destroy(e, crate::word_as(frustum))
                    );
                    e.call(MEMORY_DEALLOCATE, &args![FRUSTUM_ALLOCATOR, frustum]);
                    e.mem.set_u32(task - 8, 0);
                }
                typed_call!(
                    crate::scene::FAMILY,
                    0x004a_0f60,
                    crate::scene::frame::culling_process_destruct(e, crate::word_as(process))
                );
            });
        }
        if e.global::<u8>(SECOND_THREAD_ENABLED) != 0 {
            let handle = e.mem.u32(THREAD_1_STAGE_HANDLE);
            e.call(RELEASE_SEMAPHORE, &args![handle, 1u32, 0u32]);
            e.call(INTERLOCKED_INCREMENT, &args![THREAD_1_STAGE_COUNT]);
        }
        task += 0x20;
        stage += 1;
        if (i32::from_ne_bytes(task.to_ne_bytes())) >= i32::from_ne_bytes(TASKS_END.to_ne_bytes()) {
            break;
        }
    }
}

// Typed from 00ba3620
pub fn destroy_arrays(e: &mut Engine, this: Ptr) {
    typed_call!(
        crate::crt::FAMILY,
        0x00ec_5fce,
        crate::crt::runtime::eh_vector_destructor_iterator(
            e,
            crate::word_as(this.addr() + 0x3c),
            0x20,
            crate::word_as(0x18u32),
            crate::word_as(TASK_DESTRUCT)
        )
    );
    typed_call!(
        crate::crt::FAMILY,
        0x00ec_5fce,
        crate::crt::runtime::eh_vector_destructor_iterator(
            e,
            crate::word_as(this.addr() + 0x18),
            0xc,
            crate::word_as(3u32),
            crate::word_as(SEMAPHORE_DESTRUCT)
        )
    );
}

// Typed from 00ba3690
pub fn construct(e: &mut Engine, this: Ptr) -> Ptr {
    e.call(
        VECTOR_CONSTRUCT,
        &args![
            this.addr() + 0x18,
            0xcu32,
            3u32,
            SEMAPHORE_CONSTRUCT,
            SEMAPHORE_DESTRUCT
        ],
    );
    e.call(
        VECTOR_CONSTRUCT,
        &args![
            this.addr() + 0x3c,
            0x20u32,
            0x18u32,
            TASK_CONSTRUCT,
            TASK_DESTRUCT
        ],
    );
    for index in 0..3u32 {
        e.mem.set_u32(this.addr() + 4 * index, 0);
        e.mem.set_u32(this.addr() + 4 * index + 0xc, 0);
    }
    this
}

// Typed from 00ba3720
pub fn create_threads(e: &mut Engine, this: Ptr) {
    if e.global::<u8>(SECOND_THREAD_ENABLED) != 0 {
        let word = e.global::<u32>(THREAD_ARGUMENT);
        typed_call!(
            FAMILY,
            0x00ba_2e00,
            crate::shader::render_workers::add_thread(
                e,
                crate::word_as(this.addr()),
                crate::word_as(1u32),
                crate::word_as(word),
                crate::word_as(THREAD_CODE),
                crate::word_as(THREAD_NAME),
                0x20000
            )
        );
    }
}
