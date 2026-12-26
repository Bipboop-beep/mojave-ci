use super::*;

fn read_events(text: &str) -> Result<VecDeque<Event>, String> {
    read_input(text).map(|(events, _)| events)
}

/// What a session writes down, played again, gives the game the same keys, mouse and clock.
#[test]
fn a_replay_gives_what_was_entered() {
    let mut r = Recorder::new(7);
    let mut entered = Vec::new();
    let mut held = [false; 256];
    for frame in 0..40u64 {
        held[0x11] = (5..20).contains(&frame);
        held[0x1e] = frame % 3 == 0;
        let mouse = Mouse {
            motion: [frame as i32 % 4, 0, 0],
            buttons: std::array::from_fn(|i| i == 0 && frame % 7 < 3),
            pointer: (frame % 5 == 0).then_some([0.25, frame as f64 / 40.0]),
            reactivated: (frame == 9).then_some(1),
        };
        r.keys(&held);
        r.mouse(&mouse);
        let steps = [(2u32, 3000 + frame), (9, 2000)];
        for (call, us) in steps {
            r.add(&Event::Clock(call, us));
        }
        r.add(&Event::Frame(frame * 10));
        entered.push((held, mouse, steps, frame * 10));
    }
    let mut p = Player::new(read_events(&r.text).unwrap(), None, None);
    for (frame, (keys, mouse, steps, end)) in entered.into_iter().enumerate() {
        let frame = frame as u64;
        assert_eq!(p.input(frame), (keys, mouse), "frame {frame}");
        for call in 0..12 {
            let us = steps.iter().find(|s| s.0 == call).map_or(0, |s| s.1);
            assert_eq!(p.step(call), us, "frame {frame}, call {call}");
        }
        assert_eq!(p.frame_end(frame), end);
    }
    assert_eq!(p.differs, None);
    assert!(!p.done(40));
}

#[test]
fn a_clock_call_that_never_comes_is_made_up_for_and_said() {
    let events = [
        Event::Clock(1, 2000),
        Event::Clock(4, 3000),
        Event::Frame(100),
        Event::Frame(50),
    ];
    let mut p = Player::new(events.into_iter().collect(), None, None);
    p.input(0);
    assert_eq!((p.step(0), p.step(1), p.step(2)), (0, 2000, 0));
    // Call 4 did not come: the frame still ends at the recorded time.
    assert_eq!(p.frame_end(0), 3100);
    assert_eq!(p.differs, Some(0));
    p.input(1);
    assert_eq!(p.frame_end(1), 50);
}

/// After the recorded frames nothing is held, the save is typed and the run ends.
#[test]
fn a_replay_ends_with_its_save() {
    let events = [
        Event::Key(0x11, true),
        Event::Frame(10),
        Event::Frame(10),
        Event::Frame(10),
    ];
    let mut p = Player::new(events.into_iter().collect(), Some(2), Some("ab 1"));
    assert!(p.input(0).0[0x11]);
    p.frame_end(0);
    assert!(p.input(1).0[0x11]);
    p.frame_end(1);
    let mut typed = Vec::new();
    let mut frame = 2;
    let mut before = [false; 256];
    while !p.done(frame) {
        let keys = p.input(frame).0;
        typed.extend((0..256).filter(|&k| keys[k] && !before[k]));
        before = keys;
        assert_eq!(p.frame_end(frame), AFTER_US);
        frame += 1;
        assert!(frame < 2000);
    }
    // The console key, `save ab 1`, Enter.
    let expected = [
        0x29, 0x1f, 0x1e, 0x2f, 0x12, 0x39, 0x1e, 0x30, 0x39, 0x02, 0x1c,
    ];
    assert_eq!(typed, expected);
}

#[test]
fn a_recording_keeps_the_input_from_the_start_and_its_frames() {
    let dir = std::env::temp_dir().join(format!("mci-session-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let out = writer(&dir).unwrap();
    let mut r = Recorder::new(1);
    r.add(&Event::Frame(10));
    let live = Mutex::new(live::Now::new(true));
    let mut track = String::from("track");
    let mut times = String::from("times");
    toggle(&mut r, 1, &out, &live, &mut track, &mut times);
    assert!(live.lock().unwrap().recording.is_some());
    r.add(&Event::Frame(20));
    toggle(&mut r, 2, &out, &live, &mut track, &mut times);
    let (tx, rx) = std::sync::mpsc::channel();
    out.0.send(Job::Flush(tx)).unwrap();
    rx.recv().unwrap();
    let read = |name: &str| std::fs::read_to_string(dir.join("recordings/01").join(name)).unwrap();
    assert_eq!(
        read("input.tsv"),
        format!("{HEADER}\nt 1\nf 10\nr 1 1\nf 20\nr 1 0\n")
    );
    assert_eq!(read("recording.txt"), "from: 1\nto: 2\n");
    assert!(live.lock().unwrap().recording.is_none());
    assert!(writer(&dir).is_err());
    for name in ["track", "times"] {
        assert_eq!(
            std::fs::read_to_string(dir.join(format!("{name}.tsv"))).unwrap(),
            name
        );
    }
    assert_eq!(
        std::fs::read_to_string(dir.join("input.tsv")).unwrap(),
        read("input.tsv")
    );
    std::fs::remove_dir_all(&dir).unwrap();
}

/// The console's keys as frames after the end, codes and lengths; what no key types is left out.
#[test]
fn the_typed_save_has_its_frames_and_codes() {
    assert_eq!(
        save_keys("z-9"),
        [
            (30, 0x29, 3),
            (80, 0x1f, 3),
            (88, 0x1e, 3),
            (96, 0x2f, 3),
            (104, 0x12, 3),
            (112, 0x39, 3),
            (120, 0x2c, 3),
            (128, 0x0a, 3),
            (136, 0x1c, 3),
        ]
    );
    assert_eq!(
        "10qplam ".chars().map(code_of).collect::<Vec<_>>(),
        [0x02, 0x0b, 0x10, 0x19, 0x26, 0x1e, 0x32, 0x39].map(Some)
    );
    assert_eq!(code_of('A'), None);
}

/// 60 frames after the recorded ones without a save, 300 after the last key with one; each a 60th of a second.
/// The end asked for is never later than the recorded one.
#[test]
fn a_replay_runs_on_for_a_fixed_number_of_frames() {
    let play = |to, save| {
        let mut p = Player::new([Event::Frame(10), Event::Frame(20)].into(), to, save);
        for frame in 0..p.to {
            p.input(frame);
            p.frame_end(frame);
        }
        p.input(p.to);
        assert_eq!((p.step(0), p.frame_end(p.to)), (0, 16_667));
        let last = (0..1000).find(|&frame| p.done(frame)).unwrap();
        (p.to, last)
    };
    assert_eq!(play(None, None), (2, 62));
    assert_eq!(play(Some(1), None), (1, 61));
    assert_eq!(play(Some(9), None), (2, 62));
    // `save a`: Enter 128 frames after the end.
    assert_eq!(play(None, Some("a")), (2, 430));
}

/// A key typed after the end is down for three frames; motion is one frame's, held buttons and keys stay.
#[test]
fn motion_lasts_one_frame_and_buttons_stay() {
    let events = [
        Event::Mark(1, true),
        Event::Key(0x11, true),
        Event::Motion([1, 2, 3]),
        Event::Buttons(0b1000_0010),
        Event::Pointer([0.5, 0.25]),
        Event::Active(7),
        Event::Frame(10),
        Event::Frame(10),
    ];
    let mut p = Player::new(events.into(), None, Some(""));
    let buttons = std::array::from_fn(|i| i == 1 || i == 7);
    let (keys, mouse) = p.input(0);
    assert!(keys[0x11]);
    assert_eq!(
        mouse,
        Mouse {
            motion: [1, 2, 3],
            buttons,
            pointer: Some([0.5, 0.25]),
            reactivated: Some(7),
        }
    );
    p.frame_end(0);
    let (keys, mouse) = p.input(1);
    assert!(keys[0x11]);
    assert_eq!(
        mouse,
        Mouse {
            buttons,
            ..Mouse::default()
        }
    );
    p.frame_end(1);
    // Past the end nothing is held but the console key, from the 30th frame for three.
    assert_eq!(p.input(2), ([false; 256], Mouse::default()));
    let console: Vec<u64> = (2..60).filter(|&f| p.input(f).0[0x29]).collect();
    assert_eq!(console, [32, 33, 34]);
}

/// The game reads its clock while it starts, before main's first frame asks for input.
#[test]
fn the_clock_moves_of_the_start_come_before_the_first_input() {
    let mut r = Recorder::new(7);
    r.add(&Event::Clock(0, 2100));
    let mut held = [false; 256];
    held[0x1c] = true;
    r.keys(&held);
    r.add(&Event::Frame(5));
    let mut p = Player::new(read_events(&r.text).unwrap(), None, None);
    assert_eq!(p.date, Some(7));
    assert_eq!(p.step(0), 2100);
    assert!(p.input(0).0[0x1c]);
}
