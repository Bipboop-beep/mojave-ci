use super::configure::Configure;
use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::Diff;
use engine_typed::shader::{render_workers, SHADER};

const SECOND_THREAD_ENABLED_011F94B4: u32 = 0x011f_94b4;

const THREAD_ARGUMENT_01200080: u32 = 0x0120_0080;

const ADD_THREAD: u32 = 0x00ba_2e00;

const RENDERING_SYSTEM_01200088: u32 = 0x0120_0088;

const VECTOR_CONSTRUCT: u32 = 0x00ec_782f;

const RELEASE_SEMAPHORE: u32 = 0x00fd_f1b4;

const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;

const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;

const WAIT_FOR_SINGLE_OBJECT: u32 = 0x00fd_f1c8;

const VECTOR_DESTRUCT: u32 = 0x00ec_5fce;

fn eax(value: u32) -> Ret {
    Ret {
        eax: value,
        ..Ret::default()
    }
}

fn engine(e: &mut Engine, enabled: bool) {
    e.map(0x011f_9000, 0x1000);
    e.set_global(SECOND_THREAD_ENABLED_011F94B4, u8::from(enabled));
    for addr in [RELEASE_SEMAPHORE, WAIT_FOR_SINGLE_OBJECT, 0x0000_7004] {
        e.register(addr, |_, _| Ret::default());
    }
    e.register(INTERLOCKED_INCREMENT, |e, a| {
        let value = e.mem.u32(a[0]).wrapping_add(1);
        e.mem.set_u32(a[0], value);
        eax(value)
    });
    e.register(INTERLOCKED_DECREMENT, |e, a| {
        let value = e.mem.u32(a[0]).wrapping_sub(1);
        e.mem.set_u32(a[0], value);
        eax(value)
    });
    e.put_vtable(0x0f00_0000, &[0, 0x0000_7004]);
}

const FORMAT_00406D00: u32 = 0x0040_6d00;

const ALLOCATOR_ALLOCATE: u32 = 0x00aa_3e40;

const CULLING_PROCESS_CONSTRUCT: u32 = 0x00a6_9400;

const ACCUMULATE_SCENE: u32 = 0x00b6_bee0;

const ACCUMULATE_SCENE_LIST: u32 = 0x00b6_bfc0;

const BS_CULLING_PROCESS_DESTRUCT: u32 = 0x004a_0f60;

const THREAD_CONSTRUCT_008C76A0: u32 = 0x008c_76a0;

const BS_THREAD_DESTROY_00AA63C0: u32 = 0x00aa_63c0;

const BS_THREAD_INITIALIZE: u32 = 0x00aa_6430;

const BS_THREAD_SET_THREAD_PROCESSOR: u32 = 0x00aa_6550;

const BS_THREAD_SET_THREAD_PRIORITY: u32 = 0x00aa_6560;

const BS_THREAD_SET_NAME: u32 = 0x00aa_6540;

const MEMORY_DEALLOCATE: u32 = 0x00aa_4060;

const CLOSE_HANDLE: u32 = 0x00fd_f07c;

const TASK_1_LIST_012000F0: u32 = 0x0120_00f0;

const THREAD_1_STAGE_HANDLE_012000B0: u32 = 0x0120_00b0;

const COMPOUND_FRUSTUM_DESTRUCT: u32 = 0x00c4_7770;

fn quiet(e: &mut Engine, addresses: &[u32]) {
    for &addr in addresses {
        e.register(addr, |_, _| Ret::default());
    }
}
fn check(diff: Diff) -> Diff {
    diff.control_words(super::ROUNDING_BY_THREAD)
        .family_with_doubles(&SHADER)
        .family_with_doubles(&engine_typed::ai::AI)
        .family_with_doubles(&engine_typed::crt::CRT)
        .family_with_doubles(&engine_typed::culling::CULLING)
        .family_with_doubles(&engine_typed::scene::SCENE)
}
#[test]
fn create_threads() {
    Diff::new(entry!(0x00ba_3720, render_workers::create_threads(Ptr)))
        .with(check)
        .setup(|e, _| {
            e.map(0x011f_9000, 0x1000);
            e.map(0x0120_0000, 0x1000);
            e.set_global(THREAD_ARGUMENT_01200080, 0x4242u32);
            e.register(ADD_THREAD, |_, _| Ret::default());
            args![RENDERING_SYSTEM_01200088].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00ba_3720, render_workers::create_threads(Ptr)))
        .with(check)
        .setup(|e, _| {
            e.map(0x011f_9000, 0x1000);
            e.map(0x0120_0000, 0x1000);
            e.set_global(THREAD_ARGUMENT_01200080, 0x4242u32);
            e.register(ADD_THREAD, |_, _| Ret::default());
            e.set_global(SECOND_THREAD_ENABLED_011F94B4, 1u8);
            args![RENDERING_SYSTEM_01200088].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn destroy_arrays() {
    Diff::new(entry!(0x00ba_3620, render_workers::destroy_arrays(Ptr)))
        .with(check)
        .setup(|e, _| {
            engine(e, true);
            e.register(VECTOR_DESTRUCT, |_, _| Ret::default());
            let this = e.mem.alloc(0x400);
            args![this].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn construct() {
    Diff::new(entry!(0x00ba_3690, render_workers::construct(Ptr) -> Ptr))
        .with(check)
        .setup(|e, _| {
            engine(e, true);
            e.register(VECTOR_CONSTRUCT, |_, _| Ret::default());
            let this = e.mem.alloc(0x400);
            for offset in (0..0x18).step_by(4) {
                e.mem.set_u32(this + offset, 7);
            }
            args![this].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn add_thread() {
    Diff::new(entry!(
        0x00ba_2e00,
        render_workers::add_thread(Ptr, i32, u32, u32, u32, u32)
    ))
    .with(check)
    .setup(|e, _| {
        e.register(ALLOCATOR_ALLOCATE, |e, a| e.mem.alloc(a[1]).into_ret());
        quiet(
            e,
            &[
                THREAD_CONSTRUCT_008C76A0,
                BS_THREAD_INITIALIZE,
                BS_THREAD_SET_THREAD_PROCESSOR,
                BS_THREAD_SET_THREAD_PRIORITY,
                BS_THREAD_SET_NAME,
                FORMAT_00406D00,
            ],
        );
        let this = e.mem.alloc(8);
        args![this, 1i32, 0x42u32, 0x00ba_3190u32, 0x900u32, 0x20000u32].to_vec()
    })
    .goes_by_address(&[0x00aa_6430, 0x00aa_6550, 0x00aa_6560])
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00ba_2e00,
        render_workers::add_thread(Ptr, i32, u32, u32, u32, u32)
    ))
    .with(check)
    .setup(|e, _| {
        e.register(ALLOCATOR_ALLOCATE, |e, a| e.mem.alloc(a[1]).into_ret());
        quiet(
            e,
            &[
                THREAD_CONSTRUCT_008C76A0,
                BS_THREAD_INITIALIZE,
                BS_THREAD_SET_THREAD_PROCESSOR,
                BS_THREAD_SET_THREAD_PRIORITY,
                BS_THREAD_SET_NAME,
                FORMAT_00406D00,
            ],
        );
        let this = e.mem.alloc(8);
        let _thread = e.mem.u32(this + 4);
        args![this, 1i32, 0x42u32, 0x00ba_3190u32, 0u32, 0x20000u32].to_vec()
    })
    .goes_by_address(&[0x00aa_6430, 0x00aa_6540, 0x00aa_6550, 0x00aa_6560])
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00ba_2e00,
        render_workers::add_thread(Ptr, i32, u32, u32, u32, u32)
    ))
    .with(check)
    .setup(|e, _| {
        e.register(ALLOCATOR_ALLOCATE, |e, a| e.mem.alloc(a[1]).into_ret());
        quiet(
            e,
            &[
                THREAD_CONSTRUCT_008C76A0,
                BS_THREAD_INITIALIZE,
                BS_THREAD_SET_THREAD_PROCESSOR,
                BS_THREAD_SET_THREAD_PRIORITY,
                BS_THREAD_SET_NAME,
                FORMAT_00406D00,
            ],
        );
        let this = e.mem.alloc(8);
        let _thread = e.mem.u32(this + 4);
        args![this, 2i32, 0u32, 0u32, 0u32, 0u32].to_vec()
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00ba_2e00,
        render_workers::add_thread(Ptr, i32, u32, u32, u32, u32)
    ))
    .with(check)
    .setup(|e, _| {
        e.register(ALLOCATOR_ALLOCATE, |e, a| e.mem.alloc(a[1]).into_ret());
        quiet(
            e,
            &[
                THREAD_CONSTRUCT_008C76A0,
                BS_THREAD_INITIALIZE,
                BS_THREAD_SET_THREAD_PROCESSOR,
                BS_THREAD_SET_THREAD_PRIORITY,
                BS_THREAD_SET_NAME,
                FORMAT_00406D00,
            ],
        );
        let this = e.mem.alloc(8);
        let _thread = e.mem.u32(this + 4);
        args![this, 0i32, 0u32, 0u32, 0u32, 0u32].to_vec()
    })
    .goes_by_address(&[0x00aa_6430, 0x00aa_6540, 0x00aa_6550, 0x00aa_6560])
    .run()
    .assert_same();
}
#[test]
fn delete() {
    Diff::new(entry!(0x00ba_2ff0, render_workers::delete(Ptr, u8) -> Ptr))
        .with(check)
        .setup(|e, _| {
            quiet(
                e,
                &[CLOSE_HANDLE, BS_THREAD_DESTROY_00AA63C0, MEMORY_DEALLOCATE],
            );
            let thread = e.mem.alloc(0x50);
            e.mem.set_u32(thread + 0x34, 0x34);
            e.mem.set_u32(thread + 0x40, 0x40);
            args![thread, 0u32].to_vec()
        })
        .goes_by_address(&[0x00aa_63c0])
        .run()
        .assert_same();
    Diff::new(entry!(0x00ba_2ff0, render_workers::delete(Ptr, u8) -> Ptr))
        .with(check)
        .setup(|e, _| {
            quiet(
                e,
                &[CLOSE_HANDLE, BS_THREAD_DESTROY_00AA63C0, MEMORY_DEALLOCATE],
            );
            let thread = e.mem.alloc(0x50);
            e.mem.set_u32(thread + 0x34, 0x34);
            e.mem.set_u32(thread + 0x40, 0x40);
            args![thread, 1u32].to_vec()
        })
        .goes_by_address(&[0x00aa_63c0])
        .run()
        .assert_same();
}
#[test]
fn run() {
    Diff::new(entry!(0x00ba_3190, render_workers::run()))
        .with(check)
        .setup(|e, _| {
            e.map(0x011f_9000, 0x1000);
            e.map(0x0120_0000, 0x1000);
            e.register(INTERLOCKED_INCREMENT, |e, a| {
                let value = e.mem.u32(a[0]).wrapping_add(1);
                e.mem.set_u32(a[0], value);
                value.into_ret()
            });
            e.register(INTERLOCKED_DECREMENT, |e, a| {
                let value = e.mem.u32(a[0]).wrapping_sub(1);
                e.mem.set_u32(a[0], value);
                value.into_ret()
            });
            e.put_vtable(0x0f00_0000, &[0, 0x0000_7004]);
            quiet(
                e,
                &[
                    0x0000_7004,
                    CULLING_PROCESS_CONSTRUCT,
                    ACCUMULATE_SCENE,
                    ACCUMULATE_SCENE_LIST,
                    BS_CULLING_PROCESS_DESTRUCT,
                    COMPOUND_FRUSTUM_DESTRUCT,
                    MEMORY_DEALLOCATE,
                    RELEASE_SEMAPHORE,
                ],
            );
            let object = |e: &mut Engine| {
                let o = e.mem.alloc(8);
                e.mem.set_u32(o, 0x0f00_0000);
                e.mem.set_u32(o + 4, 1);
                o
            };
            let task = TASK_1_LIST_012000F0 + 2 * 0x20 - 0xc;
            let (camera, scene, held) = (object(e), object(e), object(e));
            e.mem.set_u32(task, camera);
            e.mem.set_u32(task + 4, 0x4400);
            e.mem.set_u32(task + 8, scene);
            e.mem.set_u32(task + 0xc, 0xc00);
            e.mem.set_u32(task + 0x10, 0x1000);
            e.mem.set_u32(task + 0x14, held);
            e.mem.set_u32(task + 0x18, 0x18);
            e.mem.set_u32(task + 0x1c, 0x1c);
            vec![]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00ba_3190, render_workers::run()))
        .with(check)
        .setup(|e, _| {
            e.map(0x011f_9000, 0x1000);
            e.map(0x0120_0000, 0x1000);
            e.register(INTERLOCKED_INCREMENT, |e, a| {
                let value = e.mem.u32(a[0]).wrapping_add(1);
                e.mem.set_u32(a[0], value);
                value.into_ret()
            });
            e.register(INTERLOCKED_DECREMENT, |e, a| {
                let value = e.mem.u32(a[0]).wrapping_sub(1);
                e.mem.set_u32(a[0], value);
                value.into_ret()
            });
            e.put_vtable(0x0f00_0000, &[0, 0x0000_7004]);
            quiet(
                e,
                &[
                    0x0000_7004,
                    CULLING_PROCESS_CONSTRUCT,
                    ACCUMULATE_SCENE,
                    ACCUMULATE_SCENE_LIST,
                    BS_CULLING_PROCESS_DESTRUCT,
                    COMPOUND_FRUSTUM_DESTRUCT,
                    MEMORY_DEALLOCATE,
                    RELEASE_SEMAPHORE,
                ],
            );
            let object = |e: &mut Engine| {
                let o = e.mem.alloc(8);
                e.mem.set_u32(o, 0x0f00_0000);
                e.mem.set_u32(o + 4, 1);
                o
            };
            let task = TASK_1_LIST_012000F0 + 2 * 0x20 - 0xc;
            let (camera, scene, held) = (object(e), object(e), object(e));
            e.mem.set_u32(task, camera);
            e.mem.set_u32(task + 4, 0x4400);
            e.mem.set_u32(task + 8, scene);
            e.mem.set_u32(task + 0xc, 0xc00);
            e.mem.set_u32(task + 0x10, 0x1000);
            e.mem.set_u32(task + 0x14, held);
            e.mem.set_u32(task + 0x18, 0x18);
            e.mem.set_u32(task + 0x1c, 0x1c);
            e.mem.set_u32(camera + 4, 2);
            e.set_global(SECOND_THREAD_ENABLED_011F94B4, 1u8);
            e.set_global(THREAD_1_STAGE_HANDLE_012000B0, 0x77u32);
            e.set_global(RENDERING_SYSTEM_01200088 + 0xc, 100u32);
            vec![]
        })
        .run()
        .assert_same();
}
