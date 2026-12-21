use super::configure::Configure;
use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::task_queue::{parallel, TASK_QUEUE};

use super::{block, ret};
use engine_core::parallel_tasks::{set_thread_count, BSParallelTaskManager};
const TASK: u32 = 0x0333_0000;
const DELETE: u32 = 0x0333_0010;
fn workers(diff: Diff) -> Diff {
    diff.family(&TASK_QUEUE).goes_by_address(&[
        0x00c8_0130,
        0x00c8_0240,
        0x008c_76a0,
        0x0040_6d00,
        0x008c_74b0,
        0x008c_77c0,
    ])
}
fn manager(e: &mut Engine, count: u32) -> (u32, u32, u32) {
    let table = block(e, 4, &[DELETE]);
    let threads = e.mem.alloc(count * 4);
    let data = block(e, 16, &[TASK, 17, 3, 0]);
    let m = block(e, 16, &[threads, TASK, data, 0xaaaaaaaa]);
    set_thread_count(e, Ptr::new(m), count);
    for i in 0..count {
        let t = block(e, 0x5c, &[table]);
        e.mem.set_u32(t + 0x24, 0x753 + i);
        e.mem.set_u32(t + 0x34, 0x100 + i);
        e.mem.set_u32(t + 0x40, 0x200 + i);
        e.mem.set_u32(t + 0x4c, m);
        e.mem.set_u32(threads + 4 * i, t);
    }
    for addr in [
        DELETE,
        0x00c8_0130,
        0x00c8_0240,
        0x008c_74b0,
        0x008c_77c0,
        0x00aa_4060,
        0x00fd_f1b4,
        0x00fd_f1c8,
    ] {
        e.register(addr, |_, _| ret(0));
    }
    for (addr, delta) in [(0x00fd_f1c0, 1), (0x00fd_f1c4, u32::MAX)] {
        e.register_double(addr, move |e, a| {
            let n = e.mem.u32(a[0]).wrapping_add(delta);
            e.mem.set_u32(a[0], n);
            ret(n)
        });
    }
    e.register_double(TASK, move |e, a| {
        let seen = e.mem.u8(m + 12);
        e.mem.set_u32(data + 4, a[0].wrapping_add(u32::from(seen)));
        ret(0)
    });
    (m, e.mem.u32(threads), data)
}
#[test]
fn worker_lifetime() {
    Diff::new(entry!(0x00c4_48f0, parallel::startup(Ptr)))
        .with(workers)
        .setup(|e, _| vec![manager(e, 1).1])
        .run()
        .assert_same();

    Diff::new(entry!(0x00c4_4940, parallel::shutdown(Ptr)))
        .with(workers)
        .setup(|e, _| vec![manager(e, 1).1])
        .run()
        .assert_same();

    Diff::new(entry!(0x00c4_4960, parallel::run_worker(Ptr)))
        .with(workers)
        .setup(|e, _| vec![manager(e, 1).1])
        .run()
        .assert_same();

    Diff::new(entry!(0x00c4_4df0, parallel::delete_worker(Ptr, u32) -> Ptr))
        .with(workers)
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, c| vec![manager(e, 1).1, c.word(0)])
        .run()
        .assert_same();
}
#[test]
fn worker_array() {
    Diff::new(entry!(
        0x00c4_4980,
        parallel::construct(Ptr<BSParallelTaskManager>) -> Ptr<BSParallelTaskManager>
    ))
    .with(workers)
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        let fail = c.word(0) != 0;
        e.map(0x011a_f714, 4);
        e.mem.set_u32(0x011a_f714, 5);
        e.register_double(0x00aa_3e40, move |e, a| {
            if fail && a[1] == 0x5c {
                ret(0)
            } else {
                ret(e.mem.alloc(a[1]))
            }
        });
        for addr in [
            0x008c_76a0,
            0x0040_6d00,
            0x00aa_6430,
            0x00aa_6540,
            0x00aa_6550,
            0x00aa_6560,
        ] {
            e.register(addr, |_, _| ret(0));
        }
        vec![block(e, 16, &[u32::MAX; 4])]
    })
    .goes_by_address(&[0x00aa_6430, 0x00aa_6540, 0x00aa_6550, 0x00aa_6560])
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c4_4b70,
        parallel::destroy(Ptr<BSParallelTaskManager>)
    ))
    .with(workers)
    .inputs(&[Input::Of(&[1, 3]), Input::Flag])
    .setup(|e, c| {
        let (m, _, _) = manager(e, c.word(0));
        if c.word(1) != 0 {
            e.register_double(0x00fd_f1c8, move |e, a| {
                let threads = e.mem.u32(m);
                e.mem.set_u32(threads + 4 * (a[0] - 0x200), 0);
                ret(0)
            });
        }
        vec![m]
    })
    .run()
    .assert_same();
}
#[test]
fn dispatch_and_wait() {
    Diff::new(entry!(
        0x00c4_4c40,
        parallel::dispatch(Ptr<BSParallelTaskManager>, u32, u32)
    ))
    .with(workers)
    .inputs(&[Input::Of(&[1, 3])])
    .setup(|e, c| {
        let (m, _, data) = manager(e, c.word(0));
        vec![m, TASK, data]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c4_4c90,
        parallel::split(Ptr<BSParallelTaskManager>, u32)
    ))
    .with(workers)
    .inputs(&[Input::Of(&[1, 3])])
    .setup(|e, c| {
        let (m, _, data) = manager(e, c.word(0));
        vec![m, data]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c4_4cb0,
        parallel::run_task(Ptr<BSParallelTaskManager>)
    ))
    .with(workers)
    .inputs(&[Input::Of(&[1, 3])])
    .setup(|e, c| {
        let (m, _, _) = manager(e, c.word(0));
        vec![m]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c4_4cd0,
        parallel::start(Ptr<BSParallelTaskManager>)
    ))
    .with(workers)
    .inputs(&[Input::Of(&[1, 3])])
    .setup(|e, c| {
        let (m, _, _) = manager(e, c.word(0));
        vec![m]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00c4_4d30,
        parallel::wait(Ptr<BSParallelTaskManager>)
    ))
    .with(workers)
    .inputs(&[Input::Of(&[1, 3])])
    .setup(|e, c| {
        let (m, _, _) = manager(e, c.word(0));
        vec![m]
    })
    .run()
    .assert_same();
}
