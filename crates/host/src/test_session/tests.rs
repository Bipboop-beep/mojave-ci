use super::*;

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
