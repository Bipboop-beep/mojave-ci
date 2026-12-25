//! Tests for `hitch_log`.

use super::*;
use Verdict::{Hitch, Normal};

fn warm(d: &mut Detector, ms: f64, n: usize) {
    for _ in 0..n {
        assert_eq!(d.frame(ms), Normal);
    }
}

/// A frame of twice the typical one and at least 8 ms (6 ms under a 4 ms typical frame) is a hitch; one just
/// under either is not; the first frames (no typical frame yet) are never judged.
#[test]
fn a_hitch_is_twice_the_typical_frame_and_at_least_8_ms() {
    let mut d = Detector::default();
    assert_eq!(d.frame(100.0), Normal, "nothing judged before the warm-up");
    let mut d = Detector::default();
    warm(&mut d, 5.0, 40);
    assert_eq!(d.typical(), 5.0);
    assert_eq!(d.frame(9.9), Normal, "under twice the typical");
    assert_eq!(d.frame(10.0), Hitch(5.0));
    let mut d = Detector::default();
    warm(&mut d, 3.4, 40);
    assert_eq!(d.frame(6.7), Normal, "under twice the typical");
    assert_eq!(d.frame(6.8), Hitch(3.4));
    let mut d = Detector::default();
    warm(&mut d, 2.5, 40);
    assert_eq!(d.frame(5.9), Normal, "under the fast floor");
    assert_eq!(d.frame(6.0), Hitch(2.5));
    let mut d = Detector::default();
    warm(&mut d, 3.9, 40);
    assert_eq!(
        d.frame(7.9),
        Hitch(3.9),
        "a typical frame under 4 ms: the 6 ms floor"
    );
    let mut d = Detector::default();
    warm(&mut d, 4.0, 40);
    assert_eq!(d.frame(7.9), Normal, "4 ms and over: the 8 ms floor");
    assert_eq!(d.frame(8.0), Hitch(4.0));
    let mut d = Detector::default();
    warm(&mut d, 12.0, 40);
    assert_eq!(d.frame(23.9), Normal);
    assert_eq!(d.frame(24.0), Hitch(12.0));
}

/// The typical frame follows the last 128 frames (the median, so single long frames do not move it), and is
/// worked out again every 16 frames.
#[test]
fn the_typical_frame_is_the_median_of_the_last_128() {
    let mut d = Detector::default();
    warm(&mut d, 5.0, 128);
    for _ in 0..10 {
        assert_eq!(
            d.frame(60.0),
            Hitch(5.0),
            "single long frames, each a hitch"
        );
        warm(&mut d, 5.0, 9);
    }
    assert_eq!(d.typical(), 5.0, "they do not move it");
    for _ in 0..128 {
        d.frame(9.0);
    }
    assert_eq!(d.typical(), 9.0, "the window moved on");
    assert_eq!(d.frame(17.9), Normal);
    assert_eq!(d.frame(18.0), Hitch(9.0));
    assert_eq!(median(&[3.0, 1.0, 2.0, 10.0]), 3.0);
    assert_eq!(median(&[]), 0.0);
}

/// A lasting change of rate (an 8 ms interior, then a 20 ms exterior; an alt-tab) is a few hitches and then a
/// new typical frame, not a hitch every frame until the window moves on.
#[test]
fn a_lasting_change_of_rate_is_a_few_lines_then_a_new_typical_frame() {
    let mut d = Detector::default();
    warm(&mut d, 5.0, 200);
    let verdicts: Vec<Verdict> = (0..200).map(|_| d.frame(20.0)).collect();
    let hitches = verdicts.iter().filter(|v| matches!(v, Hitch(_))).count();
    assert_eq!(hitches, LASTING - 1, "{verdicts:?}");
    assert_eq!(verdicts[LASTING - 1], Verdict::Slowed(5.0, 20.0));
    assert!(verdicts[LASTING..].iter().all(|v| *v == Normal));
    assert_eq!(d.typical(), 20.0);
    // Judged again on the new rate: a jump from 20 ms is a hitch.
    assert_eq!(d.frame(45.0), Hitch(20.0));
    // Back to 5 ms: faster frames are never hitches.
    let verdicts: Vec<Verdict> = (0..200).map(|_| d.frame(5.0)).collect();
    assert!(verdicts.iter().all(|v| *v == Normal));
    assert_eq!(d.typical(), 5.0);
    // A stutter now and then (one in eight frames) stays a hitch each time.
    for _ in 0..20 {
        assert_eq!(d.frame(30.0), Hitch(5.0));
        warm(&mut d, 5.0, 7);
    }
}

/// At most 20 lines in any 10 s; the first line after a burst says how many were left out and the longest of
/// them; a big frame (16 ms or more) is always written, even after a full window.
#[test]
fn the_cap_writes_20_lines_in_10_s_and_every_big_frame() {
    let mut c = Cap::default();
    for i in 0..20 {
        assert_eq!(c.admit(i as f64 * 0.1, 9.0), Some((0, 0.0)));
    }
    assert_eq!(c.admit(2.0, 9.5), None);
    assert_eq!(c.admit(5.0, 12.0), None);
    // A 300 ms freeze after the window is full: written, with the two left out before it.
    assert_eq!(c.admit(5.5, 300.0), Some((2, 12.0)));
    assert_eq!(c.admit(6.0, 15.9), None);
    assert_eq!(c.admit(6.1, 16.0), Some((1, 15.9)));
    // 10 s after the first lines they leave the window: small ones fit again.
    assert_eq!(c.admit(11.0, 9.0), Some((0, 0.0)));
    assert_eq!(c.left_out_in_all, 3);
}

fn shown(menu: bool) -> Shown {
    Shown {
        loading_screen: false,
        menu,
        loads: 0,
        presents: 1,
    }
}

/// The menu/play split and the loads, as `HitchLog::record` drives them.
#[test]
fn play_menus_and_loads_are_judged_apart() {
    let mut j = Judge::default();
    assert_eq!(j.frame(None, shown(false)), None, "the run's first frame");
    let verdict = |r: Option<Judged>| r.map(|r| r.verdict);
    for _ in 0..100 {
        assert_eq!(verdict(j.frame(Some(5.0), shown(false))), Some(Normal));
    }
    // The frame that opens a menu is judged against play.
    assert_eq!(verdict(j.frame(Some(30.0), shown(true))), Some(Hitch(5.0)));
    // The menu at its own limit (120 fps), then a 12 ms and a 30 ms menu frame: judged against the menu.
    for _ in 0..100 {
        assert_eq!(verdict(j.frame(Some(8.3), shown(true))), Some(Normal));
    }
    assert_eq!(verdict(j.frame(Some(12.0), shown(true))), Some(Normal));
    assert_eq!(verdict(j.frame(Some(30.0), shown(true))), Some(Hitch(8.3)));
    // Back to play: the frame that closes the menu is the menu's, the next ones play's.
    assert_eq!(verdict(j.frame(Some(5.0), shown(false))), Some(Normal));
    assert_eq!(verdict(j.frame(Some(10.0), shown(false))), Some(Hitch(5.0)));
    // A load (the loading screen's frames inside a frame, a loading screen, a game loaded): not judged, and
    // neither typical frame moves; the frame after it is judged and marked.
    let loading = Shown {
        presents: 14,
        ..shown(false)
    };
    assert_eq!(j.frame(Some(1500.0), loading), None);
    let screen = Shown {
        loading_screen: true,
        ..shown(false)
    };
    assert_eq!(j.frame(Some(900.0), screen), None);
    let after = j.frame(Some(30.0), shown(false)).expect("judged");
    assert_eq!((after.verdict, after.after_load), (Hitch(5.0), true));
    let next = j.frame(Some(5.0), shown(false)).expect("judged");
    assert!(!next.after_load);
    let load = Shown {
        loads: 1,
        ..shown(true)
    };
    assert_eq!(
        j.frame(Some(2000.0), load),
        None,
        "a game loaded from a menu"
    );
    assert!(j.frame(Some(5.0), shown(false)).expect("judged").after_load);
}

/// A loading screen or a load in the frame is not judged; the next frame is, as the first after a load.
#[test]
fn loads_are_not_judged_and_the_frame_after_one_is() {
    assert_eq!(judge(false, 0, 1, false), (true, false));
    assert_eq!(judge(true, 0, 1, false), (false, false));
    assert_eq!(
        judge(false, 1, 1, false),
        (false, false),
        "a load from a menu"
    );
    assert_eq!(
        judge(false, 0, 2, false),
        (true, false),
        "two presents: not yet a loading screen"
    );
    assert_eq!(
        judge(false, 0, 14, false),
        (false, false),
        "a coc: the loading screen's frames"
    );
    assert_eq!(judge(false, 0, 1, true), (true, true));
    assert_eq!(judge(true, 0, 1, true), (false, false));
}

fn frame() -> Frame {
    Frame {
        ms: 64.0,
        typical: 11.9,
        frame: 15431,
        secs: 312.4,
        place: "GoodspringsWorld? WastelandNV (0x000da726) grid (-19, 1)".into(),
        stages: Some([40.1, 0.2, 3.1, 6.0, 1.2, 2.3, 11.0, 0.0, 0.0]),
        game: vec![0; COUNTS],
        stream: vec![0; engine_platform::stream_hitch::COUNTS],
        ..Frame::default()
    }
}

/// The background-load and cell timers are written in the work list with the longest task's type.
#[test]
fn the_load_finish_and_cell_timers_are_written() {
    let mut f = frame();
    f.game[Count::LoadFinishNs as usize] = 9_400_000;
    f.game[Count::LoadFinishTasks as usize] = 3;
    f.longest_task = (8_100_000, 0x0101_6a4c);
    f.game[Count::GridUpdateNs as usize] = 50_000;
    f.game[Count::CellAttachNs as usize] = 6_200_000;
    let line = f.line();
    assert!(
        line.contains(
            "finished 3 background loads on main in 9.4 ms (the longest 8.1 ms, type 01016a4c)"
        ),
        "{line}"
    );
    assert!(line.contains("cell attach 6.2 ms"), "{line}");
    assert!(!line.contains("grid shift parts"), "none counted: {line}");
    f.game[Count::GridShiftNs as usize] = 3_800_000;
    f.game[Count::GridLoadNs as usize] = 5_100_000;
    f.game[Count::GridTerrainNs as usize] = 20_000;
    let line = f.line();
    assert!(
        line.contains("grid shift parts ms: shift 3.8, load 5.1"),
        "{line}"
    );
    assert!(!line.contains("grid cell parts"), "none counted: {line}");
    f.game[Count::GridCellFindNs as usize] = 4_200_000;
    f.game[Count::GridWaterNs as usize] = 300_000;
    f.game[Count::GridCellsMade as usize] = 2;
    let line = f.line();
    // The per-cell parts are their own entry: LoadGridCell also runs outside a grid shift.
    assert!(
        line.contains(
            "grid shift parts ms: shift 3.8, load 5.1, grid cell parts ms: cell find 4.2, water 0.3, "
        ),
        "{line}"
    );
    assert!(line.contains("2 grid cells made"), "{line}");
    // The grid array load's parts come between the shift's and the cells', in the load's order.
    assert!(!line.contains("grid load parts"), "none counted: {line}");
    f.game[Count::GridLoadCellsNs as usize] = 600_000;
    f.game[Count::GridLoadHavokNs as usize] = 1_700_000;
    f.game[Count::GridLoadPassNs as usize] = 90_000;
    f.game[Count::GridLoadRefsNs as usize] = 2_500_000;
    f.game[Count::GridLoad3dNs as usize] = 400_000;
    let line = f.line();
    assert!(
        line.contains(
            "load 5.1, grid load parts ms: cells 0.6, Havok drop 1.7, references 2.5, 3D update 0.4, \
             grid cell parts ms: cell find 4.2"
        ),
        "{line}"
    );
    // The queued Havok bodies added on main: with their count, from a tenth of a millisecond.
    f.game[Count::HavokBodiesAdded as usize] = 100;
    f.game[Count::HavokBodiesAddNs as usize] = 90_000;
    assert!(!f.line().contains("Havok bodies"), "{}", f.line());
    f.game[Count::HavokBodiesAddNs as usize] = 1_300_000;
    let line = f.line();
    assert!(
        line.contains("2 grid cells made, 100 queued Havok bodies added on main in 1.3 ms, "),
        "{line}"
    );
    assert!(
        !line.contains("grid update"),
        "under a tenth of a ms: {line}"
    );
    assert!(!line.contains("cell detach"), "{line}");
}

/// The cause rules: the counted work that explains the most of the frame's excess is named, with the save, a
/// load's first frame and cells attached always said; with nothing counted, the stage that took the time.
#[test]
fn the_cause_names_what_explains_the_frame() {
    let mut f = frame();
    f.game[Count::FreesMain as usize] = 22_093;
    f.game[Count::AllocsMain as usize] = 7_177;
    f.after_load = true;
    assert_eq!(
        f.cause(),
        "first frame after a load; freed 22,093 memory blocks; the update took 40 ms"
    );

    let mut f = frame();
    f.game[Count::ObjectWaitNs as usize] = 33_000_000;
    f.game[Count::ObjectWaits as usize] = 1;
    f.longest_wait = (33_000_000, WaitKind::Object, 0x00c3_dfa0);
    f.game[Count::CellsAttached as usize] = 3;
    assert_eq!(
        f.cause(),
        "waited 33 ms for another game thread (a loader or a task) (at 00c3dfa0); attached 3 cells"
    );

    let mut f = frame();
    f.game[Count::Saves as usize] = 1;
    assert_eq!(f.cause(), "saved the game");

    let mut f = frame();
    f.stream[engine_platform::stream_hitch::Count::Pipelines as usize] = 3;
    f.stream[engine_platform::stream_hitch::Count::PipelineNs as usize] = 18_000_000;
    f.stream[engine_platform::stream_hitch::Count::PresentWaitNs as usize] = 20_000_000;
    assert_eq!(
        f.cause(),
        "waited 20 ms for the render thread; made 3 pipelines and 0 shader modules (18 ms)"
    );

    // A small wait that explains little: the stage instead.
    let mut f = frame();
    f.game[Count::SectionWaitNs as usize] = 1_000_000;
    assert_eq!(
        f.cause(),
        "the update took 40 ms with no one-off work counted"
    );
    f.stages = None;
    assert_eq!(f.cause(), "no one-off work counted");
    // The time outside the stages (the host between two of main's frames) named when it is the most.
    let mut f = frame();
    f.ms = 30.0;
    f.typical = 10.0;
    f.stages = Some([2.0, 0.0, 1.0, 1.0, 0.5, 0.2, 0.3, 0.0, 0.0]);
    assert_eq!(
        f.cause(),
        "25 ms fell outside the measured stages with no one-off work counted"
    );
    // The host's own time between two frames.
    f.stages = Some([2.0, 0.0, 1.0, 1.0, 0.5, 0.2, 0.3, 0.5, 24.0]);
    assert_eq!(
        f.cause(),
        "the host between frames took 24 ms with no one-off work counted"
    );
    // Split at its marks (the frame log and a report not passed): the longest part named, and for the game's
    // window messages the longest message; the parts in the line.
    let mut parts = [None; engine_core::stage_time::HOST_PARTS];
    parts[0] = Some(300_000);
    parts[3] = Some(100_000);
    parts[4] = Some(200_000);
    parts[5] = Some(10_000);
    parts[6] = Some(23_540_000);
    f.host_gap = Some(engine_core::stage_time::HostGap {
        parts,
        messages: 2,
        messages_ns: 23_500_000,
        longest_message: Some((6, 23_400_000)),
    });
    assert_eq!(
        f.cause(),
        "the host between frames took 24 ms (most in the game's window messages and its loop to OnIdle, 23.5 ms; \
         the longest message WM_ACTIVATE 23.4 ms) with no one-off work counted"
    );
    let line = f.line();
    assert!(
        line.contains(
            "; host between frames parts ms: the hitch log's line 0.3, the host's own steps and the hand-over \
             0.1, main's thread waking 0.2, main taking the platform lock back 0.0, the game's window messages \
             and its loop to OnIdle 23.5 (2 messages run by the game's window procedure in 23.5 ms, the longest \
             WM_ACTIVATE 23.4 ms)"
        ),
        "{line}"
    );
    // Main's thread waking the longest: named without a message.
    parts[4] = Some(23_000_000);
    parts[6] = Some(500_000);
    f.host_gap = Some(engine_core::stage_time::HostGap {
        parts,
        messages: 0,
        messages_ns: 0,
        longest_message: None,
    });
    assert_eq!(
        f.cause(),
        "the host between frames took 24 ms (most in main's thread waking, 23.0 ms) with no one-off work counted"
    );
    assert!(
        f.line()
            .contains("the game's window messages and its loop to OnIdle 0.5"),
        "{}",
        f.line()
    );
    // Under the split's threshold: no parts in the line.
    f.stages = Some([2.0, 0.0, 1.0, 1.0, 0.5, 0.2, 0.3, 0.5, 1.9]);
    assert!(!f.line().contains("host between frames parts"));

    let mut f = frame();
    f.game[Count::ReadNsMain as usize] = 30_000_000;
    f.game[Count::BytesReadMain as usize] = 3 << 20;
    f.largest_read = (2 << 20, "Fallout - Meshes.bsa".into());
    assert_eq!(
        f.cause(),
        "read 3.0 MB from disk on the main thread (30 ms, the largest 2.0 MB of Fallout - Meshes.bsa)"
    );
}

/// The new names: the kernel lock's holder (who, in which call, working or pushed off the processor), the heap's
/// measured time in place of the per-block estimate, and main's timed work (cells, the hand-over, the physics,
/// scripts) named in the cause when it explains the frame and listed in the work.
#[test]
fn the_line_names_the_lock_holder_the_heap_time_and_main_s_timed_work() {
    use engine_core::hitch::LockHolder;
    let holder = LockHolder {
        section: 0,
        thread: 3,
        start: 0x00aa_8430,
        call: 0x00fd_f080,
        call_name: "ReadFile".into(),
        wait_ns: 286_000_000,
        measured_ns: 285_000_000,
        cpu_ns: Some(280_000_000),
        site: String::new(),
        handoffs: 0,
        render_wait: 0,
    };
    let mut f = frame();
    f.stages = Some([2.8, 0.1, 4.7, 5.7, 1.3, 0.3, 405.1, 3.0, 0.0]);
    f.ms = 423.1;
    f.typical = 18.1;
    f.game[Count::KernelWaitNs as usize] = 399_100_000;
    f.game[Count::KernelWaits as usize] = 4;
    f.lock_holder = Some(holder.clone());
    assert_eq!(
        f.cause(),
        "waited 399 ms for the platform's locks (the IO thread (game thread 3) in ReadFile, main waited 286.0 ms; \
         it ran 280.0 of the last 285.0 ms waited (working under the lock))"
    );
    assert!(
        f.line().contains("the kernel lock's holder: the IO thread"),
        "{}",
        f.line()
    );
    let off_cpu = LockHolder {
        thread: 5,
        start: 0x0084_0000,
        call: 0,
        call_name: String::new(),
        cpu_ns: Some(3_000_000),
        ..holder.clone()
    };
    assert_eq!(
        holder_words(&off_cpu),
        "game thread 5 (starts at 00840000) outside a platform call, main waited 286.0 ms; it ran 3.0 of the last \
         285.0 ms waited (mostly off the processor)"
    );
    let unknown = LockHolder {
        cpu_ns: None,
        thread: 0,
        ..holder
    };
    assert_eq!(
        holder_words(&unknown),
        "the host or main in ReadFile, main waited 286.0 ms"
    );

    // Taken outside a platform call by the port's own code (a `kernel_guard` site), and many short holds.
    let replying = LockHolder {
        thread: 4,
        start: 0x00aa_8430,
        call: 0x00fd_f2a0,
        call_name: "D3DXCreateTextureFromFileInMemory".into(),
        wait_ns: 18_300_000,
        render_wait: 1,
        ..LockHolder::default()
    };
    assert_eq!(
        holder_words(&replying),
        "the IO thread (game thread 4) in D3DXCreateTextureFromFileInMemory, main waited 18.3 ms; it was waiting for \
         a reply from the render thread"
    );
    let guarded = LockHolder {
        site: "crates/engine-core/src/units/platform.rs:1765".into(),
        handoffs: 3,
        wait_ns: 18_300_000,
        ..LockHolder::default()
    };
    assert_eq!(
        holder_words(&guarded),
        "the host or main in crates/engine-core/src/units/platform.rs:1765, main waited 18.3 ms; not one hold: the lock \
         changed hands 3 times while main waited"
    );

    // A game critical section's owner, named in the section wait's cause.
    let mut f = frame();
    f.ms = 72.0;
    f.typical = 16.7;
    f.stages = Some([22.0, 0.0, 2.9, 44.7, 0.4, 0.3, 0.0, 0.0, 0.1]);
    f.game[Count::SectionWaitNs as usize] = 35_200_000;
    f.game[Count::SectionWaits as usize] = 48;
    f.longest_wait = (3_600_000, WaitKind::Section, 0x00b6_6520);
    f.section_holder = Some(LockHolder {
        section: 0x0120_0010,
        thread: 4,
        start: 0x00aa_8430,
        call: 0x00fd_f2a0,
        call_name: "D3DXCreateTextureFromFileInMemory".into(),
        wait_ns: 3_600_000,
        measured_ns: 3_600_000,
        cpu_ns: Some(3_400_000),
        site: String::new(),
        handoffs: 0,
        render_wait: 0,
    });
    assert_eq!(
        f.cause(),
        "waited 35 ms for a lock another game thread held (at 00b66520) (section 01200010 owned by the IO thread \
         (game thread 4) in D3DXCreateTextureFromFileInMemory, main waited 3.6 ms; it ran 3.4 of the last 3.6 ms \
         waited (working under the lock))"
    );
    assert!(
        f.line()
            .contains("the critical section's owner: section 01200010"),
        "{}",
        f.line()
    );

    // A wait for the render thread named by what its present waited on.
    let mut f = frame();
    f.ms = 35.2;
    f.typical = 16.4;
    f.stages = Some([1.6, 0.1, 3.8, 4.3, 0.4, 19.9, 2.4, 2.7, 0.1]);
    {
        use engine_platform::stream_hitch::Count as S;
        f.stream[S::PresentWaitNs as usize] = 19_700_000;
        f.stream[S::AcquireNs as usize] = 16_200_000;
        f.stream[S::RenderSyncNs as usize] = 2_100_000;
        f.stream[S::SwapNs as usize] = 300_000;
    }
    assert_eq!(
        f.cause(),
        "waited 20 ms for the render thread (it waited for the window's next frame 16 ms, the queue thread's last \
         frame 2 ms)"
    );
    assert!(
        f.line().contains(
            "the render thread waited 16.2 ms for the window's frame, 2.1 for the queue thread"
        ),
        "{}",
        f.line()
    );

    // The maintainer's 181 ms wait in Present with the render thread's own waits near nothing: where its frame
    // went (a poll held behind the queue thread's submit, in this made-up split) and the longest calls by name.
    let mut f = frame();
    f.ms = 194.1;
    f.typical = 10.6;
    f.stages = Some([2.0, 0.1, 2.5, 3.2, 0.6, 180.8, 3.3, 1.6, 0.0]);
    {
        use engine_platform::stream_hitch::{Call, Count as S};
        f.stream[S::PresentWaitNs as usize] = 180_600_000;
        f.stream[S::RenderBusyNs as usize] = 182_000_000;
        f.stream[S::RenderPollNs as usize] = 150_000_000;
        f.stream[S::RenderCreateNs as usize] = 40_000;
        f.stream[S::QueueBusyNs as usize] = 152_000_000;
        f.stream[S::QueueSubmitNs as usize] = 149_800_000;
        f.stream[S::QueueUploadNs as usize] = 400_000;
        f.longest_calls = [
            Some((Call::Poll, 150_100_000)),
            Some((Call::Submit, 149_800_000)),
        ];
    }
    assert_eq!(
        f.cause(),
        "waited 181 ms for the render thread (busy with polls 150 ms, the game's commands 32 ms; the longest \
         call: a poll on the render thread 150.1 ms, a submit on the queue thread 149.8 ms)"
    );
    assert!(
        f.line().contains(
            "the render thread on the game's commands 182.0 ms (its own work 32.0, polls 150.0), the queue \
             thread on its jobs 152.0 ms (submits 149.8, uploads 0.4), the longest call a poll on the render \
             thread 150.1 ms, a submit on the queue thread 149.8 ms"
        ),
        "{}",
        f.line()
    );
    // Its present's waits are not its own work: counted apart, as before.
    {
        use engine_platform::stream_hitch::Count as S;
        f.stream[S::AcquireNs as usize] = 20_000_000;
        f.stream[S::RenderSyncNs as usize] = 2_000_000;
    }
    assert_eq!(f.render_own(), 9_960_000);
    assert!(
        f.cause().starts_with(
            "waited 181 ms for the render thread (it waited for the window's next frame 20 ms, the queue \
             thread's last frame 2 ms; busy with polls 150 ms, the game's commands 10 ms;"
        ),
        "{}",
        f.cause()
    );
    // The sun shadows' caster pipelines made on the render thread: counted and named apart from the game's.
    {
        use engine_platform::stream_hitch::{Call, Count as S};
        f.stream[S::ShadowPipelines as usize] = 24;
        f.stream[S::ShadowPipelineNs as usize] = 160_000_000;
        f.longest_calls[0] = Some((Call::ShadowPipeline, 31_000_000));
    }
    assert!(
        f.cause().contains(
            "made 0 pipelines, 24 sun-shadow caster pipelines and 0 shader modules (160 ms)"
        ),
        "{}",
        f.cause()
    );
    assert!(
        f.line()
            .contains("24 sun-shadow caster pipelines made (160.0 ms)"),
        "{}",
        f.line()
    );
    // Those made on threads of their own while play goes on: named apart, no part of the wait.
    {
        use engine_platform::stream_hitch::Count as S;
        f.stream[S::ShadowPipelinesAhead as usize] = 3;
        f.stream[S::ShadowPipelineAheadNs as usize] = 21_000_000;
    }
    assert!(
        f.line()
            .contains("3 sun-shadow caster pipelines made on threads of their own (21.0 ms)"),
        "{}",
        f.line()
    );
    assert!(
        f.cause()
            .contains("24 sun-shadow caster pipelines and 0 shader modules (160 ms)"),
        "{}",
        f.cause()
    );
    assert!(
        f.line().contains(
            "the longest call a sun-shadow caster pipeline made on the render thread 31.0 ms"
        ),
        "{}",
        f.line()
    );
    // Main hardly waited for the render thread: its frame is not written out.
    let mut f = frame();
    {
        use engine_platform::stream_hitch::Count as S;
        f.stream[S::PresentWaitNs as usize] = 900_000;
        f.stream[S::RenderBusyNs as usize] = 8_000_000;
        f.stream[S::QueueBusyNs as usize] = 3_000_000;
    }
    assert!(f.render_frame_words().is_none());
    assert!(!f.line().contains("on the game's commands"), "{}", f.line());

    // The pause menu's open: the heap's measured time instead of the estimate, and the tiles made.
    let mut f = frame();
    f.stages = Some([1.8, 0.1, 2.2, 3.2, 0.5, 0.2, 1.8, 104.3, 0.0]);
    f.ms = 114.0;
    f.typical = 13.8;
    f.game[Count::AllocsMain as usize] = 80_640;
    f.game[Count::FreesMain as usize] = 15_963;
    f.game[Count::HeapNsMain as usize] = 61_000_000;
    f.game[Count::TilesMade as usize] = 2_100;
    assert_eq!(
        f.cause(),
        "allocated 80,640 memory blocks (61 ms in the heap)"
    );
    let l = f.line();
    assert!(l.contains("main in the heap 61.0 ms"), "{l}");
    assert!(
        l.contains("interface tiles 2100 made, 0 destroyed, 0 hibernating"),
        "{l}"
    );

    // Cells attached on a running route: their time, the hand-over and the references given their 3D.
    let mut f = frame();
    f.ms = 21.0;
    f.typical = 10.0;
    f.stages = Some([12.6, 0.1, 3.2, 2.8, 0.8, 0.3, 1.0, 0.2, 0.0]);
    f.game[Count::CellsAttached as usize] = 9;
    f.game[Count::CellAttachNs as usize] = 6_400_000;
    f.game[Count::LoadFinishNs as usize] = 3_100_000;
    f.game[Count::Refs3dAttached as usize] = 140;
    f.game[Count::HavokNsMain as usize] = 1_200_000;
    f.game[Count::HavokSteps as usize] = 2;
    f.game[Count::ScriptNsMain as usize] = 900_000;
    f.game[Count::ScriptRuns as usize] = 310;
    assert_eq!(
        f.cause(),
        "6 ms attaching cells; 3 ms finishing background loads on main; attached 9 cells"
    );
    let l = f.line();
    for part in [
        "cell attach 6.4 ms",
        "140 references given their 3D",
        "background loads on main in 3.1 ms",
        "the physics update 1.2 ms (2 steps)",
        "scripts 0.9 ms (310 runs)",
    ] {
        assert!(l.contains(part), "{part}: {l}");
    }
}

/// Main's reference changes that took Havok's global lock are named with their wait, and its wait for the
/// lock taken whole (the world's lock); with none of them (the lock-free row on) neither part is there.
#[test]
fn main_s_havok_lock_waits_are_named() {
    let mut f = frame();
    f.ms = 18.0;
    f.typical = 5.4;
    f.game[Count::HavokRefLocks as usize] = 412;
    f.game[Count::HavokRefWaitNs as usize] = 7_000_000;
    f.game[Count::HavokLockAllWaitNs as usize] = 1_300_000;
    let l = f.line();
    for part in [
        "412 Havok reference changes on main took the global lock (waited 7.0 ms)",
        "main waited 1.3 ms for the Havok world lock",
    ] {
        assert!(l.contains(part), "{part}: {l}");
    }
    let mut f = frame();
    f.ms = 18.0;
    f.typical = 5.4;
    let l = f.line();
    assert!(!l.contains("Havok reference changes"), "{l}");
    assert!(!l.contains("Havok world lock"), "{l}");
}

/// The line: the frame against the typical one, big from 16 ms, the place, the stages, only the counts that are
/// not zero, the cause, and the lines the cap left out.
#[test]
fn the_line_says_the_frame_the_place_the_stages_the_work_and_the_cause() {
    let mut f = frame();
    f.game[Count::FreesMain as usize] = 22_093;
    f.game[Count::Textures as usize] = 4;
    f.left_out = 3;
    let l = f.line();
    assert!(
        l.starts_with("hitch: 64.0 ms big (typical 11.9) frame 15431 at 312.4 s, GoodspringsWorld"),
        "{l}"
    );
    assert!(l.contains("; stages ms: update 40.1, before draw 0.2, culling and set-up 3.1, world draw 6.0, after world 1.2, present 2.3, after present 11.0"), "{l}");
    assert!(
        l.contains("; work: main's memory blocks 0 allocated, 22,093 freed, 4 textures created;"),
        "{l}"
    );
    assert!(!l.contains("pipelines"), "zero counts are left out: {l}");
    assert!(
        l.contains(
            "; likely cause: freed 22,093 memory blocks; the update took 40 ms (3 hitches before this one not written"
        ),
        "{l}"
    );
    let mut f = frame();
    f.ms = 9.0;
    f.typical = 3.4;
    f.menu = true;
    f.stages = None;
    let l = f.line();
    assert!(
        l.starts_with("hitch: 9.0 ms (typical 3.4) frame 15431 at 312.4 s in a menu, "),
        "{l}"
    );
    assert!(!l.contains("stages"), "{l}");
}

/// A long frame tail is split into its parts in the order main runs them, with what the two task queues' drains
/// ran (the three kinds that took longest, the time outside the tasks, the turns spent waiting for another
/// thread's input) and the free-list sort's pool; the cause names the longest part. A short tail is not split.
#[test]
fn a_long_frame_tail_is_split_into_its_parts() {
    use engine_core::stage_time::{DrainStats, Tail};
    let mut f = frame();
    f.ms = 14.0;
    f.typical = 5.7;
    f.stages = Some([1.0, 0.0, 0.8, 2.5, 0.3, 0.1, 0.8, 8.1, 0.0]);
    let first = Some(DrainStats {
        ns: 100_000,
        tasks: 2,
        kinds: [
            (0x14, 2, 60_000),
            (0, 0, 0),
            (0, 0, 0),
            (0, 0, 0),
            (0, 0, 0),
            (0, 0, 0),
        ],
        ..DrainStats::default()
    });
    let secondary = Some(DrainStats {
        ns: 7_590_000,
        tasks: 12,
        waits: 1_500,
        kinds: [
            (0x07, 3, 300_000),
            (0x22, 2, 200_000),
            (0x14, 4, 100_000),
            (0x0e, 1, 7_000_000),
            (0, 0, 0),
            (0, 0, 0),
        ],
        other: (2, 50_000),
    });
    f.tail = Some(Tail {
        parts: [
            Some(100_000),
            Some(60_000),
            Some(20_000),
            Some(30_000),
            Some(10_000),
            Some(90_000),
            Some(0),
            Some(0),
            Some(20_000),
            Some(10_000),
            Some(7_600_000),
            Some(10_000),
            Some(100_000),
            Some(10_000),
            Some(40_000),
            Some(0),
            Some(10_000),
        ],
        drains: [first, secondary],
        tick: Some((37, Some(1_203))),
        havok_sync: Some(engine_core::stage_time::HavokSync {
            actors_ns: 20_000,
            actors: 3,
            nodes_ns: 40_000,
            nodes: 40,
            cells_ns: 10_000,
            runs: 1,
        }),
        main_share: Some(250),
    });
    let l = f.line();
    assert!(
        l.contains(
            "; frame tail parts ms: AI tasks: projectiles and explosions 0.1, AI tasks: animation scene graphs \
             (bones) 0.1, AI tasks: detection lists 0.0, AI tasks: actors' process and ragdolls 0.0, AI tasks: \
             Pip-Boy and child attaches 0.0, AI tasks: first task queue 0.1 (2 tasks: tag 0x14 x2 0.1 ms; 0.0 \
             ms outside the tasks; tag 0x04 is the physics results applied: 3 actors' Havok sync 0.0 ms, 40 \
             nodes updated 0.0 ms, the cells' update 0.0 ms), AI tasks: queued node updates 0.0, AI tasks: the \
             rest 0.0, delayed script actions 0.0, task queue end input 0.0, task queue drain 7.6 (12 tasks: tag \
             0x0e x1 7.0 ms, tag 0x07 x3 0.3 ms, tag 0x22 x2 0.2 ms and 2 more kinds; 0.0 ms outside the tasks, \
             1,500 turns on an empty queue waiting for another thread's input), task queue begin input 0.0, \
             queued menu open, support menus and prints 0.1, other steps 0.0, free-list sort 0.0 (pool 37, 1,203 \
             in its free list), the end of OnIdle 0.0, the game's loop to the host 0.0; main was on the \
             processor for 2.0 of the 8.1 ms to OnIdle's end;"
        ),
        "{l}"
    );
    assert!(
        l.contains(
            "likely cause: the frame tail took 8 ms (most in the task queue drain, 7.6 ms; main on the \
             processor for 25% of the tail) with no one-off work counted"
        ),
        "{l}"
    );
    // A part not passed (one processor: no task queue) is left out; a pool not in the table is said so.
    let t = f.tail.as_mut().unwrap();
    t.parts[9..12].fill(None);
    t.drains[1] = None;
    t.tick = Some((5, None));
    let l = f.line();
    assert!(
        l.contains("delayed script actions 0.0, queued menu open"),
        "{l}"
    );
    assert!(
        l.contains("free-list sort 0.0 (pool 5: none in the table)"),
        "{l}"
    );
    // A short tail is not split.
    f.stages = Some([1.0, 0.0, 0.8, 2.5, 0.3, 0.1, 0.8, 1.9, 0.0]);
    assert!(!f.line().contains("frame tail parts"));
}

/// A section's owner in no locked platform call is said so (it may be running game code, in a sync import or a
/// device call, which it does not note), and a low share of processor time as blocked or off the processor.
#[test]
fn a_section_owner_in_no_locked_call_is_said_so() {
    let h = engine_core::hitch::LockHolder {
        section: 0x0120_0010,
        thread: 4,
        start: 0,
        call: 0,
        call_name: String::new(),
        wait_ns: 5_000_000,
        measured_ns: 5_000_000,
        cpu_ns: Some(500_000),
        site: String::new(),
        handoffs: 0,
        render_wait: 0,
    };
    assert_eq!(
        holder_words(&h),
        "section 01200010 owned by game thread 4 in no locked platform call, main waited 5.0 ms; it ran 0.5 of \
         the last 5.0 ms waited (blocked or off the processor)"
    );
}

#[test]
fn stages_come_from_the_stage_columns() {
    let mut v = vec![(0.0, 0u64); engine_core::stage_time::COLUMNS];
    v[Column::U as usize] = (4000.0, 1);
    v[Column::PassTail as usize] = (500.0, 1);
    v[Column::AfterPass as usize] = (250.0, 1);
    v[Column::P1 as usize] = (1000.0, 1);
    v[Column::W as usize] = (2000.0, 1);
    v[Column::GameTail as usize] = (1500.0, 1);
    v[Column::HostGap as usize] = (250.0, 1);
    assert_eq!(
        stages_of(&v),
        [4.0, 0.0, 0.0, 0.0, 0.75, 0.0, 3.0, 1.5, 0.25]
    );
    assert_eq!(thousands(1_234_567), "1,234,567");
    assert_eq!(thousands(999), "999");
    assert_eq!(bytes(1536), "2 KB");
}

/// The cost of a normal frame's work (`--ignored`, release: `cargo test --release -p host --lib
/// a_normal_frame_costs -- --ignored --nocapture`): the snapshots, the differences and the detector.
#[test]
#[ignore]
fn a_normal_frame_costs_microseconds() {
    let mut d = Detector::default();
    let mut g = engine_core::hitch::snapshot();
    let n = 100_000;
    let t = Instant::now();
    for i in 0..n {
        let now = engine_core::hitch::snapshot();
        let s = engine_platform::stream_hitch::snapshot();
        std::hint::black_box(engine_core::hitch::since(&now, &g));
        std::hint::black_box(s);
        g = now;
        std::hint::black_box(engine_core::stage_time::take());
        std::hint::black_box(d.frame(5.0 + (i % 7) as f64 * 0.1));
    }
    println!(
        "{:.2} µs a frame",
        t.elapsed().as_secs_f64() * 1e6 / n as f64
    );
}

/// A stream whose writes wait until the test opens it (a pipe whose reader a busy machine starves, a console or
/// file that holds the write): each write call it took, in order.
struct HeldStream {
    open: Arc<(Mutex<bool>, Condvar)>,
    took: Arc<Mutex<Vec<String>>>,
}

impl Write for HeldStream {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        let (open, wake) = &*self.open;
        let mut o = open.lock().unwrap();
        while !*o {
            o = wake.wait(o).unwrap();
        }
        self.took
            .lock()
            .unwrap()
            .push(String::from_utf8_lossy(bytes).into_owned());
        Ok(bytes.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

/// The lines [`keep_for_test`] kept.
static KEPT: Mutex<Vec<String>> = Mutex::new(Vec::new());

fn keep_for_test(line: String) {
    KEPT.lock().unwrap().push(line);
}

/// A write that blocks (one hitch line's write took 360 ms in a route run) does not hold up main: each line is
/// kept (the report's copy) and handed over at once while the stream holds every write, nothing is written
/// meanwhile, and once the stream takes writes again each line is written in one call, text and newline together,
/// in order, and a flush waits for them.
#[test]
fn a_write_that_blocks_does_not_hold_up_main() {
    let open = Arc::new((Mutex::new(false), Condvar::new()));
    let took = Arc::new(Mutex::new(Vec::new()));
    let lines = Lines::new(
        Box::new(HeldStream {
            open: open.clone(),
            took: took.clone(),
        }),
        keep_for_test,
    );
    // The stream opens by itself after 5 s, so a send that waited for the write would show as a slow send
    // (not a test that never ends).
    let (done, ended) = std::sync::mpsc::channel::<()>();
    let opener = {
        let open = open.clone();
        std::thread::spawn(move || {
            let _ = ended.recv_timeout(Duration::from_secs(5));
            *open.0.lock().unwrap() = true;
            open.1.notify_all();
        })
    };
    let t = Instant::now();
    for i in 0..3 {
        lines.send(format!("hitch {i}"));
    }
    let sent_in = t.elapsed();
    assert!(
        sent_in < Duration::from_secs(2),
        "the sends waited for the write: {sent_in:?}"
    );
    assert_eq!(
        *KEPT.lock().unwrap(),
        ["hitch 0", "hitch 1", "hitch 2"],
        "kept on the sending thread before any write"
    );
    assert!(
        !lines.flush(Duration::from_millis(100)),
        "nothing written while the stream holds its writes"
    );
    assert!(took.lock().unwrap().is_empty());
    *open.0.lock().unwrap() = true;
    open.1.notify_all();
    let _ = done.send(());
    assert!(lines.flush(Duration::from_secs(30)), "all written");
    assert_eq!(
        *took.lock().unwrap(),
        ["hitch 0\n", "hitch 1\n", "hitch 2\n"],
        "one write a line"
    );
    opener.join().unwrap();
}

/// The run's writer's stream held ([`hold_point`]; the global writer's test sets it).
static HOLD: (Mutex<bool>, Condvar) = (Mutex::new(false), Condvar::new());

/// [`ErrStream`]'s writes wait here while [`HOLD`] is set.
pub(super) fn hold_point() {
    let mut held = HOLD.0.lock().unwrap_or_else(PoisonError::into_inner);
    while *held {
        held = HOLD.1.wait(held).unwrap_or_else(PoisonError::into_inner);
    }
}

/// The run's own writer ([`lines`]): a line sent is in the F12 report's hitch lines at once, while its write to the
/// standard error stream is still held; and the platform layer's end of the process (its end hooks, which
/// `end_process` runs first) waits for the held write before it goes on.
#[test]
fn the_run_s_lines_are_in_the_report_at_once_and_written_at_the_end() {
    engine_platform::d3d9real::set_report_hitch_totals(Some((0, 0, 0)));
    let line = format!("hitch log test line {}", std::process::id());
    *HOLD.0.lock().unwrap() = true;
    lines().send(line.clone());
    assert!(
        engine_platform::d3d9real::report_hitches_for_test().contains(&line),
        "in the report while its write is held"
    );
    let writer = LINES.get().expect("the run's writer");
    assert!(!writer.flush(Duration::ZERO), "its write is held");
    // The stream lets the write go 300 ms from now; the end hooks wait for it.
    let opener = std::thread::spawn(|| {
        std::thread::sleep(Duration::from_millis(300));
        *HOLD.0.lock().unwrap() = false;
        HOLD.1.notify_all();
    });
    let t = Instant::now();
    engine_platform::run_end_hooks();
    assert!(
        writer.flush(Duration::ZERO),
        "written when the end hooks return (after {:?})",
        t.elapsed()
    );
    opener.join().unwrap();
}
