use super::*;

fn read_events(text: &str) -> Result<VecDeque<Event>, String> {
    read_input(text).map(|(events, _)| events)
}

fn all_events() -> Vec<Event> {
    vec![
        Event::Date(134_000_000_000_000_000),
        Event::Clock(3, 2500),
        Event::Key(0x11, true),
        Event::Motion([-3, 4, 120]),
        Event::Buttons(0b101),
        Event::Pointer([0.1 + 0.2, 1.0 / 3.0]),
        Event::Active(0x0001_0001),
        Event::Mark(2, true),
        Event::Frame(16_667),
    ]
}

fn file(events: &[Event]) -> String {
    let lines: Vec<String> = events.iter().map(|e| format!("{e}\n")).collect();
    format!("{HEADER}\n{}", lines.concat())
}

#[test]
fn every_event_reads_back_as_it_was_written() {
    let events = all_events();
    assert_eq!(read_events(&file(&events)).unwrap(), events);
}

/// The text of kept recordings: a changed letter, order or number format would make them unreadable, and a test
/// that writes and reads with the same code would not see it.
#[test]
fn the_text_of_every_event_is_the_one_recordings_have() {
    let text = "mci-input 2\nt 134000000000000000\nc 3 2500\nk 11 1\nm -3 4 120\nb 5\n\
                p 0.30000000000000004 0.3333333333333333\na 65537\nr 2 1\nf 16667\n";
    assert_eq!(file(&all_events()), text);
    assert_eq!(read_events(text).unwrap(), all_events());
    assert_eq!(
        read_events("mci-input 2\nk ff 0\nr 3 0\n").unwrap(),
        [Event::Key(0xff, false), Event::Mark(3, false)]
    );
    // Windows line ends are read too.
    assert_eq!(
        read_events("mci-input 1\r\nf 5\r\n").unwrap(),
        [Event::Frame(5)]
    );
}

#[test]
fn both_headers_are_read_and_only_the_new_one_has_queries() {
    assert!(read_input("mci-input 2\n").unwrap().1.is_some());
    assert!(read_input("mci-input 1\n").unwrap().1.is_none());
    assert_eq!(
        read_input("mci-input 3\n").unwrap_err(),
        "expected mci-input 2 or mci-input 1"
    );
}

/// One frame's changes in the order they are written; what did not change is not written again.
#[test]
fn a_frame_writes_its_changes_in_a_fixed_order() {
    let mut r = Recorder::new(9);
    assert_eq!(r.text, "mci-input 2\nt 9\n");
    r.text.clear();
    let mut held = [false; 256];
    held[0x02] = true;
    held[0xc8] = true;
    let mouse = Mouse {
        motion: [0, 0, -120],
        buttons: std::array::from_fn(|i| i == 1 || i == 7),
        pointer: Some([0.5, 1.0]),
        reactivated: Some(3),
    };
    for us in [70, 80] {
        r.keys(&held);
        r.mouse(&mouse);
        r.end_frame(None, us);
    }
    assert_eq!(
        r.text,
        "k 02 1\nk c8 1\nm 0 0 -120\nb 130\np 0.5 1.0\na 3\nf 70\n\
         m 0 0 -120\np 0.5 1.0\na 3\nf 80\n"
    );
}

#[test]
fn a_line_cut_short_at_the_end_is_left_out_and_a_broken_one_refused() {
    let text = file(&[Event::Frame(5), Event::Frame(16_667)]);
    let cut = &text[..text.len() - 3];
    assert_eq!(read_events(cut).unwrap(), [Event::Frame(5)]);
    let broken = format!("{HEADER}\nf 5\nk zz 1\nf 5\n");
    assert_eq!(read_events(&broken).unwrap_err(), "line 3 can't be read");
    assert!(read_events("f 5\n").is_err());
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
fn a_key_press_is_written_once_and_not_every_frame() {
    let mut r = Recorder::new(1);
    r.text.clear();
    let mut held = [false; 256];
    held[0x11] = true;
    for _ in 0..5 {
        r.keys(&held);
        r.mouse(&Mouse::default());
    }
    r.keys(&[false; 256]);
    assert_eq!(r.text, "k 11 1\nk 11 0\n");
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
