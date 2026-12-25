//! Tests for `player_move`.

use super::*;

/// `NV_MOVE_WATCH`: `@N` sets the frame-stamped line's cadence and is no word to show; the
/// words are read at the addresses, through `>` offsets, a null stopping the walk.
#[test]
fn the_move_watch_takes_its_cadence_and_reads_its_words() {
    let w = parse_watch(" 011daac0, @100 ,011dea3c>30");
    assert_eq!(
        w,
        MoveWatch {
            items: vec!["011daac0".into(), "011dea3c>30".into()],
            every: 100,
        }
    );
    assert_eq!(
        parse_watch("011daac0").every,
        0,
        "no @N: the status line only"
    );
    let mut e = Engine::new();
    let block = e.mem.alloc(0x40);
    e.mem.set_u32(block, 0x1234_5678);
    e.mem.set_u32(block + 0x30, 0x4500_0000);
    let at = e.mem.alloc(4);
    e.mem.set_u32(at, block);
    let items = [format!("{block:08x}"), format!("{at:08x}>30"), "zz".into()];
    assert_eq!(
        watch_words(&e, &items),
        format!("{block:08x}=12345678 {at:08x}>30=45000000")
    );
}

/// A guarded run records each untranslated address with its nearest
/// caller and the stage, stops at the first, and comes back as `Err`;
/// the list puts the most reached first.
#[test]
fn misses_are_recorded_with_their_caller_and_counted() {
    let mut e = Engine::new();
    e.register(0x00aa_0000, |e, _| e.call(0x00ab_cdef, &[]));
    let mut m = PlayerMovement::default();
    for _ in 0..3 {
        let out = m.guarded(&mut e, "frame", |e| {
            e.call(0x00aa_0000, &[]);
            Ok(())
        });
        assert!(out.unwrap_err().starts_with("open function 00abcdef"));
    }
    let _ = m.guarded(&mut e, "cell", |e| {
        e.call(0x00ab_0001, &[]);
        Ok(())
    });
    let miss = &m.misses[&0x00ab_cdef];
    assert_eq!(miss.count, 3);
    assert_eq!(miss.stage, "frame");
    assert_eq!(miss.callers[&0x00aa_0000], 3);
    assert!(m.stops.is_empty());
    let tsv = m.missing_tsv(&|_| None);
    let lines: Vec<&str> = tsv.lines().collect();
    assert_eq!(lines[1], "00abcdef\t3\tframe\t00aa0000x3\t0\t\t");
    assert_eq!(lines[2], "00ab0001\t1\tcell\t00000000x1\t1\t\t");
    assert!(e.on_open.is_none() && e.call_stack.is_empty());
}

/// A probe run goes on past a miss with a zero result, records every
/// miss; `step` never moves the player in a probe run.
#[test]
fn a_probe_goes_on_past_misses() {
    let mut e = Engine::new();
    let mut m = PlayerMovement {
        probe: true,
        ..PlayerMovement::default()
    };
    let out = m.guarded(&mut e, "frame", |e| {
        let a = e.call(0x00ab_0001, &[]).u32();
        let b = e.call(0x00ab_0002, &[]).u32();
        Ok(a + b)
    });
    assert_eq!(out, Ok(0));
    assert_eq!(m.misses.len(), 2);
}

/// Without the threads and cell stages the AI threads don't run and the
/// frame is counted as the viewer's.
#[test]
fn the_ai_threads_wait_for_their_stages() {
    let mut e = Engine::new();
    let mut m = PlayerMovement::default();
    assert_eq!(m.run_ai_threads(&mut e, 0.016), None);
    assert_eq!((m.world_frames, m.world_fallback_frames), (0, 1));
    assert!(m
        .summary()
        .contains("0 world steps by the game's code (AI thread 2), 1 by crates/physics"));
}

/// Start-up: `Main::Main` with the window and the module handle into `011dea0c`, the
/// renderer point, `InitSceneGraph` on `Main`, then `InitTES`'s head: the sky into
/// `011dea20`, `InitSky`, the two getters, `TES::TES` (no helper chain when `011dea14` is
/// empty) into `011dea10` and `00450c50` on it. A stop in the scene graph leaves `tes`
/// not tried.
#[test]
fn start_up_runs_main_the_scene_graph_and_tes_in_mains_order() {
    let mut e = Engine::new();
    e.mem.map(MAIN_OBJECT & !0xfff, 0x1000);
    e.register(NEW, |_, a| {
        engine::abi::RetVal::into_ret(0x0200_0000 + a[0])
    });
    e.register(MAIN_CONSTRUCT, |_, a| engine::abi::RetVal::into_ret(a[0]));
    for f in [INIT_SCENE_GRAPH, INIT_SKY, TES_AFTER] {
        e.register(f, |_, _| Ret::default());
    }
    // `main` between `Main::Main` and the scene graph (stage `renderer`).
    e.mem.map(OBJECT_011D8804 & !0xfff, 0x1000);
    e.mem.map(RENDERER_MADE_011F4509 & !0xfff, 0x1000);
    for f in [
        SETTING_GUARD_ENTER,
        SETTING_GUARD_LEAVE,
        ERROR_0040FBE0,
        INIT_RENDERER,
        CALL_004A0370,
        CALL_0086BBD0,
        CALL_0086BAE0,
        CALL_0086BF70,
    ] {
        e.register(f, |_, _| Ret::default());
    }
    e.register(MAKE_011D8804, |_, a| engine::abi::RetVal::into_ret(a[0]));
    e.register(GETTER_0043C4B0, |_, _| {
        engine::abi::RetVal::into_ret(0x0300_0000u32)
    });
    e.register(SKY_GET_INSTANCE, |_, _| {
        engine::abi::RetVal::into_ret(0x5000u32)
    });
    e.register(OBJECT_LOD_ROOT, |_, _| {
        engine::abi::RetVal::into_ret(0x6000u32)
    });
    e.register(LOD_ROOT, |_, _| Ret::default());
    e.register(TES_CONSTRUCT, |_, a| engine::abi::RetVal::into_ret(a[0]));
    e.mem.set_u32(WATER_LOD_NODE, 0x7000);
    e.call_log = Some(vec![]);
    let mut m = PlayerMovement::default();
    let renderer_point = Rc::new(RefCell::new(false));
    let seen = renderer_point.clone();
    m.start_up(&mut e, |_| *seen.borrow_mut() = true);
    assert!(*renderer_point.borrow());
    let log = e.call_log.take().unwrap();
    let order: Vec<(u32, Vec<u32>)> = log
        .into_iter()
        .filter(|(a, _)| {
            [
                MAIN_CONSTRUCT,
                INIT_SCENE_GRAPH,
                SKY_GET_INSTANCE,
                INIT_SKY,
                OBJECT_LOD_ROOT,
                LOD_ROOT,
                TES_CONSTRUCT,
                TES_AFTER,
            ]
            .contains(a)
        })
        .collect();
    let main = 0x0200_0000 + MAIN_SIZE;
    let tes = 0x0200_0000 + TES_SIZE;
    assert_eq!(order[0].0, MAIN_CONSTRUCT);
    assert_eq!(order[0].1[0], main);
    assert_eq!(order[0].1[2], IMAGE_BASE);
    assert_ne!(order[0].1[1], 0, "the window handle");
    assert_eq!(
        order[1..].to_vec(),
        vec![
            (INIT_SCENE_GRAPH, vec![main]),
            (SKY_GET_INSTANCE, vec![]),
            (INIT_SKY, vec![]),
            (OBJECT_LOD_ROOT, vec![]),
            (LOD_ROOT, vec![]),
            (
                TES_CONSTRUCT,
                vec![tes, TES_DATA_PATH, 0x6000, 0, 0x5000, 0x7000]
            ),
            (TES_AFTER, vec![tes]),
        ]
    );
    assert_eq!(e.mem.u32(MAIN_OBJECT), main);
    assert_eq!(e.mem.u32(SKY_OBJECT), 0x5000);
    assert_eq!(e.mem.u32(TES_OBJECT), tes);
    assert_eq!(m.havok, Stage::Done(()));
    assert_eq!(e.mem.u32(OBJECT_011D8804), 0x0200_0008);
    assert_eq!(e.mem.u8(RENDERER_MADE_011F4509), 1);
    assert_eq!(m.renderer, Stage::Done(()));
    // A stop in the scene graph: recorded, and `tes` isn't tried.
    let mut m = PlayerMovement::default();
    e.register(INIT_SCENE_GRAPH, |e, _| e.call(0x00ab_cdef, &[]));
    m.start_up(&mut e, |_| {});
    assert_eq!(m.misses[&0x00ab_cdef].stage, "scenegraph");
    assert_eq!(m.havok, Stage::NotTried);
}

/// `renderer`: `main`'s calls from `0086afa4` to `0086b066`, in its order, with its words.
#[test]
fn main_up_to_the_scene_graph_runs_in_mains_order() {
    let mut e = Engine::new();
    e.mem.map(OBJECT_011D8804 & !0xfff, 0x1000);
    e.mem.map(RENDERER_MADE_011F4509 & !0xfff, 0x1000);
    let glue = [
        SETTING_GUARD_ENTER,
        SETTING_GUARD_LEAVE,
        ERROR_0040FBE0,
        INIT_RENDERER,
        CALL_004A0370,
        CALL_0086BBD0,
        CALL_0086BAE0,
        CALL_0086BF70,
    ];
    for f in glue {
        e.register(f, |_, _| Ret::default());
    }
    e.register(NEW, |_, _| Ret::default());
    e.register(GETTER_0043C4B0, |_, _| {
        engine::abi::RetVal::into_ret(0x0300_0000u32)
    });
    e.mem.set_u32(OBJECT_011D8804, 0x55);
    e.call_log = Some(vec![]);
    run_main_up_to_scene_graph(&mut e, 0x0200_0000);
    let log = e.call_log.take().unwrap();
    let calls: Vec<(u32, Vec<u32>)> = log
        .into_iter()
        .filter(|(a, _)| glue.contains(a) || *a == NEW || *a == MAKE_011D8804)
        .collect();
    let guard = calls[0].1[0];
    assert_eq!(
        calls,
        vec![
            (
                SETTING_GUARD_ENTER,
                vec![guard, 0xd, 1, MAIN_SOURCE_NAME, 0x9f8]
            ),
            (NEW, vec![8]),
            (SETTING_GUARD_LEAVE, vec![guard]),
            (ERROR_0040FBE0, vec![ERROR_TEXT_0108295C]),
            (INIT_RENDERER, vec![0x0200_0000]),
            (CALL_004A0370, vec![0x0300_0000]),
            (CALL_0086BBD0, vec![0x0300_0000, 0x005d_4a40, 0]),
            (CALL_0086BAE0, vec![0x0300_0000, 0x0087_2570, 0]),
            (CALL_0086BF70, vec![]),
        ]
    );
    // `operator new` failed: null stored, `007005d0` not run.
    assert_eq!(e.mem.u32(OBJECT_011D8804), 0);
    assert_eq!(e.mem.u8(RENDERER_MADE_011F4509), 1);
}

/// `threads`: `iNumHWThreads` from the processor count (1 made 2), then
/// the manager's `CreateThreads`.
#[test]
fn the_threads_stage_sets_the_thread_count_and_creates_the_threads() {
    for (processors, threads) in [(1u32, 2u32), (8, 8)] {
        let mut e = Engine::new();
        e.mem.map(NUM_HW_THREADS & !0xfff, 0x1000);
        e.mem.map(0x2000, 0x1000);
        e.mem.set_u32(0x2000, processors);
        e.register(GET_SYSTEM_INFO, |e, a| {
            let processors = e.mem.u32(0x2000);
            e.mem.set_u32(a[0] + SYSTEM_INFO_PROCESSORS, processors);
            Ret::default()
        });
        e.register(SETTING_INT_PTR, |_, a| engine::abi::RetVal::into_ret(a[0]));
        e.register(AI_THREAD_MANAGER, |_, _| {
            engine::abi::RetVal::into_ret(0x2100u32)
        });
        e.register(CREATE_AI_THREADS, |e, a| {
            e.mem.set_u32(0x2004, a[0]);
            Ret::default()
        });
        assert_eq!(start_ai_threads(&mut e), Ok(0x2100));
        assert_eq!(e.mem.u32(NUM_HW_THREADS), threads);
        assert_eq!(e.mem.u32(0x2004), 0x2100);
    }
}

/// A frame: the timer's stand-in (`SetDeltaTime`, the scaled seconds at
/// `011dea30`), `008c80e0(1)`, `StartThreads` and `WaitForThreads` on the
/// manager, in that order; then each reference's root node is read. A
/// stop is recorded under `world` and not tried again.
#[test]
fn a_frame_starts_and_waits_for_the_ai_threads_and_reads_the_nodes() {
    let mut e = Engine::new();
    e.mem.map(FRAME_SECONDS & !0xfff, 0x1000);
    e.mem.map(0x2000, 0x1000);
    e.mem.set_f32(0x2008, 2.0);
    e.register(HAVOK_STEP_FLAG, |_, _| Ret::default());
    e.register(SET_DELTA_TIME, |e, a| {
        e.mem.set_u32(0x0000_2000, a[0]);
        Ret::default()
    });
    e.register(SETTING_FLOAT_PTR, |_, _| {
        engine::abi::RetVal::into_ret(0x2008u32)
    });
    for f in [
        AI_THREADS_RENDER_SAFE,
        START_AI_THREADS,
        WAIT_FOR_AI_THREADS,
    ] {
        e.register(f, |_, _| Ret::default());
    }
    // A reference whose Get3D (+0x1D0) answers a root node at 0x2400.
    let vtable = 0x2100;
    e.mem.set_u32(0x2200, vtable);
    e.mem.set_u32(vtable + GET_3D, 0x00ab_0000);
    e.register(0x00ab_0000, |_, _| engine::abi::RetVal::into_ret(0x2400u32));
    for i in 0..9 {
        e.mem.set_f32(
            0x2400 + WORLD_ROTATION + 4 * i,
            if i % 4 == 0 { 1.0 } else { 0.0 },
        );
    }
    e.mem.set_f32(0x2400 + WORLD_TRANSLATION, 5.0);
    let mut m = PlayerMovement {
        threads: Stage::Done(0x2600),
        cell: Some((FormId(0x1234), Stage::Done(0x3000))),
        cell_refs: vec![(FormId(0x99), 0x2200)],
        ..PlayerMovement::default()
    };
    e.call_log = Some(vec![]);
    let poses = m.run_ai_threads(&mut e, 0.5).expect("ran");
    let log = e.call_log.take().unwrap();
    let order: Vec<(u32, Vec<u32>)> = log
        .into_iter()
        .filter(|(a, _)| {
            [
                AI_THREADS_RENDER_SAFE,
                START_AI_THREADS,
                WAIT_FOR_AI_THREADS,
            ]
            .contains(a)
        })
        .collect();
    assert_eq!(
        order,
        vec![
            (AI_THREADS_RENDER_SAFE, vec![1]),
            (START_AI_THREADS, vec![0x2600]),
            (WAIT_FOR_AI_THREADS, vec![0x2600]),
        ]
    );
    assert_eq!(e.mem.f32(0x2000), 0.5);
    assert_eq!(e.mem.f32(FRAME_SECONDS), 1.0);
    assert_eq!(poses.len(), 1);
    assert_eq!(poses[0].reference, FormId(0x99));
    assert_eq!(poses[0].translation, [5.0, 0.0, 0.0]);
    assert_eq!(poses[0].rotation[1], [0.0, 1.0, 0.0]);
    assert_eq!(m.world_frames, 1);
    // A stop: recorded, and the frame isn't tried again.
    e.register(WAIT_FOR_AI_THREADS, |e, _| e.call(0x00ab_cdef, &[]));
    assert_eq!(m.run_ai_threads(&mut e, 0.5), None);
    assert_eq!(m.misses[&0x00ab_cdef].stage, "world");
    assert_eq!(m.run_ai_threads(&mut e, 0.5), None);
    assert_eq!(m.misses[&0x00ab_cdef].count, 1);
    assert_eq!(m.world_fallback_frames, 2);
}

/// A stop that isn't a missing function (memory nobody made) is kept
/// with its stage.
#[test]
fn other_stops_are_kept_by_stage() {
    let mut e = Engine::new();
    let mut m = PlayerMovement::default();
    let _ = m.guarded(&mut e, "frame", |e| Ok(e.mem.u32(0x0000_1000)));
    assert_eq!(m.stops.len(), 1);
    let ((stage, why), n) = m.stops.iter().next().unwrap();
    assert_eq!((*stage, *n), ("frame", 1));
    assert!(why.contains("00001000"), "{why}");
}

/// A stop of the game's `main` (here an untranslated function `WinMain`, `0086a850`, calls)
/// is reported as one line with the frame it stopped in and where, whatever `NV_MOVE_TRACE`
/// says; main isn't resumed after it, so the line comes once. (The play build reported
/// nothing: the game's window kept its last frame, a freeze to the player.)
#[test]
fn the_summary_counts_the_exceptions_caught() {
    use engine::cxx_exception::{throw, try_catch, write_throw_info};
    let mut e = Engine::new();
    let info = e.mem.alloc(0x10);
    write_throw_info(&mut e, info, 0, &[b".?AVOther@@"]);
    let object = e.mem.alloc(4);
    try_catch(&mut e, |e| throw(e, object, info), |_, _| {});
    let line = PlayerMovement::default().summary();
    assert!(line.contains(" C++ exceptions caught."), "{line}");
}

#[test]
fn a_stop_on_main_is_reported_once() {
    let mut e = Engine::new();
    e.register(WIN_MAIN, |e, _| e.call(0x00ab_cdef, &[]));
    let mut m = PlayerMovement::default();
    // Its start-up is its first frame (frame 0): the stop is there.
    m.start_main(&mut e);
    assert_eq!(m.main_frames, 0);
    let line = m.main_stop.clone().expect("the stop reported");
    assert!(
        line.starts_with("Game's main stopped in frame 0: open function 00abcdef"),
        "{line}"
    );
    assert!(line.ends_with("(in 0086a850)"), "{line}");
    assert!(m.summary().contains("stopped (open function 00abcdef"));
    assert_eq!(m.main_end(), Some(MainEnd::Stopped));
    assert_eq!(MainEnd::Stopped.status(), 3);
    // Stopped: no frame is handed over again, and nothing more is reported.
    assert!(!m.main_frame(&mut e));
    assert!(!m.begin_main_frame(&mut e));
    assert!(!m.finish_main_frame(&mut e));
    assert_eq!(m.main_stop.as_deref(), Some(line.as_str()));
}

/// A clean return of the game's `main` (here `WinMain` returns 7 in its start-up) is said as
/// a return, not as a stop: one line with what it returned and the frame, and the status
/// line says it returned. Its frames end there too, so the line comes once. The host does
/// not end the process (it did with `NV_D3D9=real` in the environment, which ended this
/// test's binary).
#[test]
fn a_return_of_main_is_reported_as_a_return() {
    let mut e = Engine::new();
    e.register(WIN_MAIN, |_, _| Ret {
        eax: 7,
        ..Ret::default()
    });
    let mut m = PlayerMovement::default();
    m.start_main(&mut e);
    assert_eq!(m.main_frames, 0);
    assert_eq!(
        m.main_stop.as_deref(),
        Some("Game's main returned 7 in frame 0")
    );
    let summary = m.summary();
    assert!(summary.contains("main 0 frames; returned 7;"), "{summary}");
    assert!(!summary.contains("stopped"), "{summary}");
    assert_eq!(m.main_end(), Some(MainEnd::Returned(7)));
    assert_eq!(MainEnd::Returned(7).status(), 7);
    // Ended: no frame is handed over again, and nothing more is reported.
    assert!(!m.main_frame(&mut e));
    assert!(!m.begin_main_frame(&mut e));
    assert!(!m.finish_main_frame(&mut e));
    assert_eq!(
        m.main_stop.as_deref(),
        Some("Game's main returned 7 in frame 0")
    );
}

/// The game ending its own process (here `WinMain` does what the warning menu's exit does,
/// `0086a56a`: `PUSH 0; CALL [ExitProcess]`, the import slot `00fdf0ec`, with the
/// platform's `ExitProcess`) is a clean end with the game's own code, not a stop: one line
/// with the code, the frame and where, and the status line says so, never "stopped".
#[test]
fn the_games_own_exit_process_is_an_end_with_its_code() {
    /// KERNEL32's `ExitProcess` import slot (`00fdf0ec`).
    const EXIT_PROCESS: u32 = 0x00fd_f0ec;
    let mut e = Engine::new();
    e.register(EXIT_PROCESS, |e, words| {
        engine_platform::window::exit_process(e, words[0]);
        Ret::default()
    });
    e.register(WIN_MAIN, |e, _| e.call(EXIT_PROCESS, &[0]));
    let mut m = PlayerMovement::default();
    m.start_main(&mut e);
    assert_eq!(m.main_frames, 0);
    let line = m.main_stop.clone().expect("the end reported");
    assert!(
        line.starts_with("The game ended its process in frame 0: ExitProcess(0) (in "),
        "{line}"
    );
    assert!(line.contains("0086a850"), "{line}");
    let summary = m.summary();
    assert!(
        summary.contains("main 0 frames; ended its process (ExitProcess(0));"),
        "{summary}"
    );
    assert!(!summary.contains("stopped"), "{summary}");
    // The original's process ends with the code: 0 here.
    assert_eq!(m.main_end(), Some(MainEnd::ExitProcess(0)));
    assert_eq!(MainEnd::ExitProcess(0).status(), 0);
    // Ended: no frame is handed over again, and nothing more is reported.
    assert!(!m.main_frame(&mut e));
    assert_eq!(m.main_stop.as_deref(), Some(line.as_str()));
}

/// The platform's `ExitProcess` text is recognised at the start of a stop, with the code and
/// where: as main's own stop, as a game thread's (it reaches main with the thread's place
/// and main's after it) and through the CRT's `___crtExitProcess` (`00eccca9` calls the
/// import first). Any other stop is not an `ExitProcess`.
#[test]
fn the_platforms_exit_process_text_gives_its_code() {
    let mut e = Engine::new();
    let payload = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        engine_platform::window::exit_process(&mut e, 255)
    }))
    .expect_err("ExitProcess does not return");
    let text = payload.downcast_ref::<String>().expect("its text").clone();
    assert_eq!(exit_process_stop(&text), Some((255, "")));
    let thread =
        format!("{text} (in 00fdf0ec < 00eccca9) (in game thread 3, start 00abc000) (in 0086a850)");
    assert_eq!(
        exit_process_stop(&thread),
        Some((
            255,
            " (in 00fdf0ec < 00eccca9) (in game thread 3, start 00abc000) (in 0086a850)"
        ))
    );
    assert_eq!(
        exit_process_stop("open function 00abcdef (in 0086a850)"),
        None
    );
    assert_eq!(
        exit_process_stop("read of unmapped memory at 00000008 (in 0044ddc0)"),
        None
    );
}

/// Main's end goes to `Host::at_main_end` once, with how it ended, from the host call in
/// which main's frames ended (here a `Host::join` of a frame begun with
/// `Host::begin_main_frame`); later calls do not call it again. An end in the start-up
/// (`Host::start` runs main's first frame, before the hook can be set) is handed over by
/// `Host::end_if_main_ended`.
#[test]
fn main_end_goes_to_the_host_hook_once() {
    const EXIT_PROCESS: u32 = 0x00fd_f0ec;
    type Ends = Rc<RefCell<Vec<(MainEnd, Option<String>)>>>;
    fn host_with(start: engine::AbiFn) -> crate::Host {
        // Boxed before main starts: its coroutine keeps the engine's address.
        let mut e = Box::new(Engine::new());
        e.register(EXIT_PROCESS, |e, words| {
            engine_platform::window::exit_process(e, words[0]);
            Ret::default()
        });
        e.register(WIN_MAIN, start);
        let mut movement = PlayerMovement::default();
        movement.start_main(&mut e);
        crate::Host {
            engine: e,
            exe: Default::default(),
            static_init: Default::default(),
            movement,
            ni_init: None,
            at_main_end: None,
        }
    }
    fn hook(host: &mut crate::Host) -> Ends {
        let ends = Ends::default();
        let seen = ends.clone();
        host.at_main_end = Some(Box::new(move |host: &crate::Host, end| {
            seen.borrow_mut()
                .push((end, host.movement.main_stop.clone()));
        }));
        ends
    }

    // Two frames, then the game's `ExitProcess(0)` in the third.
    let mut host = host_with(|e, _| {
        engine::thread_host::end_main_frame(e);
        engine::thread_host::end_main_frame(e);
        e.call(EXIT_PROCESS, &[0])
    });
    let ends = hook(&mut host);
    host.end_if_main_ended();
    assert!(ends.borrow().is_empty(), "main's frames go on");
    assert!(host.main_frame());
    assert!(host.begin_main_frame());
    assert!(ends.borrow().is_empty(), "the frame is in flight");
    host.join();
    {
        let ends = ends.borrow();
        assert_eq!(ends.len(), 1);
        assert_eq!(ends[0].0, MainEnd::ExitProcess(0));
        let line = ends[0].1.as_deref().expect("the line, before the hook");
        assert!(
            line.starts_with("The game ended its process in frame 2: ExitProcess(0)"),
            "{line}"
        );
    }
    assert!(!host.main_frame());
    assert!(!host.finish_main_frame());
    host.end_if_main_ended();
    assert_eq!(ends.borrow().len(), 1, "once");

    // A stop in the start-up, with the hook set after it.
    let mut host = host_with(|e, _| e.call(0x00ab_cdef, &[]));
    let ends = hook(&mut host);
    host.end_if_main_ended();
    host.end_if_main_ended();
    assert!(!host.main_frame());
    assert_eq!(ends.borrow().len(), 1, "once");
    assert_eq!(ends.borrow()[0].0, MainEnd::Stopped);
}
