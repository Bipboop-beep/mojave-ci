//! Tests for `sound_out`.

use super::*;

/// A list entry of 32-bit float (or not) at one rate.
fn at(rate: u32, channels: u16) -> Range {
    Range {
        f32: true,
        channels,
        min_rate: rate,
        max_rate: rate,
        period: None,
    }
}

fn offer(rate: u32, channels: u16) -> Offer {
    Offer { rate, channels }
}

/// The device's answer asked ahead: the ask runs on a thread of its own, once however often it
/// is asked ahead or needed, and every need after gets its answer.
#[test]
fn an_answer_asked_ahead_is_taken_once_and_kept() {
    static ASKS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    static ASKER: Mutex<Option<std::thread::ThreadId>> = Mutex::new(None);
    fn ask() -> Mix {
        ASKS.fetch_add(1, Ordering::SeqCst);
        *ASKER.lock().unwrap() = Some(std::thread::current().id());
        Some((44100, Layout::STEREO))
    }
    let state = Mutex::new(Answer::Unasked);
    ask_ahead(&state, ask);
    ask_ahead(&state, ask);
    assert_eq!(mix_from(&state, ask), Some((44100, Layout::STEREO)));
    assert_eq!(mix_from(&state, ask), Some((44100, Layout::STEREO)));
    ask_ahead(&state, ask);
    assert_eq!(mix_from(&state, ask), Some((44100, Layout::STEREO)));
    assert_eq!(ASKS.load(Ordering::SeqCst), 1);
    let asker = *ASKER.lock().unwrap();
    assert!(asker.is_some());
    assert_ne!(asker, Some(std::thread::current().id()));
}

/// Nothing asked ahead: the first need asks (on a thread of its own, once) and gets the same
/// answer an ask ahead would have given; asking ahead after that asks nothing.
#[test]
fn the_first_need_asks_when_nothing_was_asked_ahead() {
    static ASKS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    static ASKER: Mutex<Option<std::thread::ThreadId>> = Mutex::new(None);
    const EIGHT: Layout = Layout {
        channels: 8,
        mask: 0x63f,
    };
    fn ask() -> Mix {
        ASKS.fetch_add(1, Ordering::SeqCst);
        *ASKER.lock().unwrap() = Some(std::thread::current().id());
        Some((48000, EIGHT))
    }
    let state = Mutex::new(Answer::Unasked);
    assert_eq!(mix_from(&state, ask), Some((48000, EIGHT)));
    assert_eq!(ASKS.load(Ordering::SeqCst), 1);
    let asker = *ASKER.lock().unwrap();
    assert!(asker.is_some());
    assert_ne!(asker, Some(std::thread::current().id()));
    ask_ahead(&state, ask);
    assert_eq!(mix_from(&state, ask), Some((48000, EIGHT)));
    assert_eq!(ASKS.load(Ordering::SeqCst), 1);
}

/// Through the public functions (the process's own answer, whatever the system says: a device's
/// format or none): asking ahead starts the kept ask, the first need takes that answer and keeps
/// it, and asking ahead again asks nothing. The only test that touches the process's answer.
#[test]
fn the_public_ask_ahead_is_the_answer_the_first_need_takes() {
    let state = || match &*MIX.lock().unwrap_or_else(|e| e.into_inner()) {
        Answer::Unasked => "unasked",
        Answer::Asking(_) => "asking",
        Answer::Known(_) => "known",
    };
    ask_device_mix_ahead();
    assert_ne!(state(), "unasked");
    let first = device_mix();
    assert!(matches!(*MIX.lock().unwrap(), Answer::Known(m) if m == first));
    ask_device_mix_ahead();
    assert_eq!(state(), "known");
    assert_eq!(device_mix(), first);
}

/// A stand-in ask held until `go` is set: at most five seconds, so a wait in the wrong place
/// fails its test instead of hanging it.
fn held_until(go: &AtomicBool) {
    for _ in 0..5000 {
        if go.load(Ordering::SeqCst) {
            return;
        }
        std::thread::sleep(std::time::Duration::from_millis(1));
    }
}

/// Asking ahead returns while the system has not answered yet; the first need then waits for
/// that answer (and asks nothing of its own).
#[test]
fn asking_ahead_does_not_wait_for_the_answer() {
    static GO: AtomicBool = AtomicBool::new(false);
    static ASKS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    fn ask() -> Mix {
        ASKS.fetch_add(1, Ordering::SeqCst);
        held_until(&GO);
        Some((22050, Layout::MONO))
    }
    let state = Mutex::new(Answer::Unasked);
    ask_ahead(&state, ask);
    assert!(matches!(*state.lock().unwrap(), Answer::Asking(_)));
    GO.store(true, Ordering::SeqCst);
    assert_eq!(mix_from(&state, ask), Some((22050, Layout::MONO)));
    assert!(matches!(
        *state.lock().unwrap(),
        Answer::Known(Some((22050, _)))
    ));
    assert_eq!(ASKS.load(Ordering::SeqCst), 1);
}

/// No device is an answer kept like any other (asked once), ahead or at the first need.
#[test]
fn no_device_is_kept_too() {
    static ASKS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    fn ask() -> Mix {
        ASKS.fetch_add(1, Ordering::SeqCst);
        None
    }
    let ahead = Mutex::new(Answer::Unasked);
    ask_ahead(&ahead, ask);
    assert_eq!(mix_from(&ahead, ask), None);
    assert_eq!(mix_from(&ahead, ask), None);
    let first = Mutex::new(Answer::Unasked);
    assert_eq!(mix_from(&first, ask), None);
    assert_eq!(mix_from(&first, ask), None);
    ask_ahead(&first, ask);
    assert_eq!(mix_from(&first, ask), None);
    assert_eq!(ASKS.load(Ordering::SeqCst), 2);
}

/// Asking again (the default device changed) replaces the answer, also one asked ahead and
/// not taken yet, whose late answer is then not used.
#[test]
fn asking_again_replaces_the_answer() {
    static GO: AtomicBool = AtomicBool::new(false);
    fn held() -> Mix {
        held_until(&GO);
        Some((44100, Layout::STEREO))
    }
    fn changed() -> Mix {
        Some((48000, Layout::STEREO))
    }
    fn gone() -> Mix {
        None
    }
    let state = Mutex::new(Answer::Unasked);
    ask_ahead(&state, held);
    assert_eq!(again(&state, changed), Some((48000, Layout::STEREO)));
    GO.store(true, Ordering::SeqCst);
    assert_eq!(mix_from(&state, held), Some((48000, Layout::STEREO)));
    assert_eq!(again(&state, gone), None);
    assert_eq!(mix_from(&state, changed), None);
}

/// A stream is lost only when marked (its thread's, or a stand-in's), and stays so.
#[test]
fn a_stream_is_lost_once_marked() {
    let o = Output::idle(48000, Layout::STEREO);
    assert!(!o.lost());
    o.mark_lost();
    assert!(o.lost());
    assert!(o.lost());
}

/// The default moved off our endpoint only when both ids are known and differ.
#[test]
fn the_default_moved_only_to_another_known_device() {
    let (a, b) = (&[1u16, 2][..], &[1u16, 3][..]);
    assert!(!default_moved(Some(a), Some(a)));
    assert!(default_moved(Some(a), Some(b)));
    assert!(!default_moved(None, Some(b)));
    assert!(!default_moved(Some(a), None));
    assert!(!default_moved::<u16>(None, None));
}

/// A lost stream's owner tries at once, then at most once a second.
#[test]
fn a_new_stream_is_tried_at_once_then_once_a_second() {
    let t = std::time::Instant::now();
    assert!(try_again(None, t));
    assert!(!try_again(Some(t), t));
    assert!(!try_again(
        Some(t),
        t + DEFAULT_CHECK - std::time::Duration::from_millis(1)
    ));
    assert!(try_again(Some(t), t + DEFAULT_CHECK));
    // A clock read before the last try (another thread's) waits, it does not panic.
    assert!(!try_again(Some(t + DEFAULT_CHECK), t));
}

/// Linux: the device's own rate and channels decide the mix: one or two channels as offered
/// (Windows' layout for a mix format without a mask), more as two, never another rate; a
/// stream the device's list does not hold in 32-bit float is refused, named.
#[test]
fn the_device_offer_decides_the_mix() {
    let l = System::Linux;
    let all = [
        at(48000, 1),
        at(48000, 2),
        at(44100, 2),
        at(96000, 2),
        at(96000, 6),
    ];
    assert_eq!(
        mix_of(offer(48000, 2), &all, l),
        Ok((48000, Layout::STEREO))
    );
    assert_eq!(
        mix_of(offer(44100, 2), &all, l),
        Ok((44100, Layout::STEREO))
    );
    assert_eq!(mix_of(offer(48000, 1), &all, l), Ok((48000, Layout::MONO)));
    // Six channels whose speakers are not named: two, at the device's own rate.
    assert_eq!(
        mix_of(offer(96000, 6), &all, l),
        Ok((96000, Layout::STEREO))
    );
    // Not in the list (or not in float): refused, saying why.
    let why = mix_of(offer(22050, 2), &all, l).unwrap_err();
    assert!(
        why.contains("32-bit float") && why.contains("22050"),
        "{why}"
    );
    let int16 = [Range {
        f32: false,
        ..at(48000, 2)
    }];
    assert!(mix_of(offer(48000, 2), &int16, l).is_err());
    let why = mix_of(offer(48000, 8), &[at(48000, 8)], l).unwrap_err();
    assert!(why.contains("8 channels") && why.contains("two"), "{why}");
    assert!(mix_of(offer(48000, 0), &all, l).is_err());
    // A rate range holds every rate in it.
    let wide = [Range {
        min_rate: 8000,
        max_rate: 192000,
        ..at(0, 2)
    }];
    assert_eq!(
        mix_of(offer(44100, 2), &wide, l),
        Ok((44100, Layout::STEREO))
    );
}

/// macOS: the list is not asked (cpal names one channel count there, the sum of the device's
/// output streams). The mix is the offer's (two channels for a larger device), and the stream
/// asked of the device is its own offered channel count at its own rate: 2, 6 and 8 channel
/// offers, and a two-stream device (offer 2, list 4) asked for its first stream's 2.
#[test]
fn on_macos_the_device_is_asked_for_its_own_offer() {
    let a = System::Apple;
    let cases = [
        // (offer rate, offer channels, list, mix layout, stream channels)
        (44100, 2, vec![at(44100, 2)], Layout::STEREO, 2),
        (48000, 6, vec![at(48000, 6)], Layout::STEREO, 6),
        (96000, 8, vec![at(96000, 8)], Layout::STEREO, 8),
        (44100, 2, vec![at(44100, 4)], Layout::STEREO, 2),
        (48000, 1, vec![], Layout::MONO, 1),
    ];
    for (rate, ch, list, layout, channels) in cases {
        let p = plan(offer(rate, ch), &list, a, None).unwrap();
        assert_eq!(p.mix, (rate, layout), "{ch}");
        assert_eq!(
            (p.rate, p.layout, p.channels),
            (rate, layout, channels),
            "{ch}"
        );
        assert_eq!(p.period, None, "macOS asks no period");
        // The game's device asking for the mix's own layout gets the same.
        assert_eq!(plan(offer(rate, ch), &list, a, Some(layout)), Ok(p));
    }
    assert!(mix_of(offer(48000, 0), &[], a).is_err());
    // Another layout than the mix is never asked for on macOS: DirectSound locks to the mix.
    let stereo = (48000, Layout::STEREO);
    assert_eq!(
        open_as(stereo, Some(Layout::MONO), &[at(48000, 6)], a),
        Err(Refused::Layout)
    );
    assert_eq!(
        plan(offer(48000, 6), &[at(48000, 1)], a, Some(Layout::MONO)),
        Err(Refused::Layout)
    );
    // Linux opens the mix's own channels.
    let l = System::Linux;
    assert_eq!(stream_channels(offer(48000, 6), Layout::STEREO, l), 2);
    assert_eq!(stream_channels(offer(48000, 6), Layout::STEREO, a), 6);
    assert_eq!(stream_channels(offer(48000, 1), Layout::STEREO, a), 2);
}

/// Which channels carry the mix: the first ones of each frame, the rest silent.
#[test]
fn the_mix_is_in_the_first_channels() {
    let mix = [1.0, 2.0, 3.0, 4.0];
    let mut out = [9.0f32; 12];
    widen(&mix, 2, &mut out, 6);
    assert_eq!(
        out,
        [1.0, 2.0, 0.0, 0.0, 0.0, 0.0, 3.0, 4.0, 0.0, 0.0, 0.0, 0.0]
    );
    let mut out = [9.0f32; 4];
    widen(&mix, 2, &mut out, 2);
    assert_eq!(out, mix);
    let mut out = [9.0f32; 3];
    widen(&[5.0], 1, &mut out, 3);
    assert_eq!(out, [5.0, 0.0, 0.0]);
}

/// The stream opens as the WASAPI arm's does: the mix as it is, another layout only when the
/// device takes it (else `Layout`, so DirectSound's device locks to the mix), a layout
/// DirectSound does not place sound on refused as a format.
#[test]
fn the_stream_opens_as_on_windows() {
    let l = System::Linux;
    let stereo_only = [at(48000, 2)];
    let both = [at(48000, 1), at(48000, 2)];
    let stereo = (48000, Layout::STEREO);
    let mono = (48000, Layout::MONO);
    assert_eq!(open_as(stereo, None, &stereo_only, l), Ok(stereo));
    assert_eq!(
        open_as(stereo, Some(Layout::STEREO), &stereo_only, l),
        Ok(stereo)
    );
    assert_eq!(open_as(mono, Some(Layout::STEREO), &both, l), Ok(stereo));
    assert_eq!(
        open_as(mono, Some(Layout::STEREO), &[at(48000, 1)], l),
        Err(Refused::Layout)
    );
    let odd = (
        48000,
        Layout {
            channels: 3,
            mask: 0x3,
        },
    );
    assert!(matches!(
        open_as(odd, None, &both, l),
        Err(Refused::Format(_))
    ));
    assert!(matches!(
        open_as(odd, None, &both, System::Apple),
        Err(Refused::Format(_))
    ));
    // Linux's plan: the wanted layout's own list entry gives the period.
    let mut mono_entry = at(48000, 1);
    mono_entry.period = Some((64, 4096));
    let p = plan(
        offer(48000, 2),
        &[mono_entry, at(48000, 2)],
        l,
        Some(Layout::MONO),
    )
    .unwrap();
    assert_eq!(
        (p.layout, p.channels, p.period),
        (Layout::MONO, 1, Some(480))
    );
    let p = plan(offer(48000, 2), &[mono_entry, at(48000, 2)], l, None).unwrap();
    assert_eq!((p.layout, p.channels, p.period), (Layout::STEREO, 2, None));
}

/// A stream the system refuses: another layout than the mix is `Layout` (asked again in the
/// mix), the mix itself not provided, named with the device's offer; anything else no device.
#[test]
fn a_refused_stream_is_named() {
    let mix = (48000, Layout::STEREO);
    let o = offer(48000, 6);
    assert_eq!(
        refused(Kind::UnsupportedConfig, Layout::MONO, mix, o),
        Refused::Layout
    );
    match refused(Kind::UnsupportedConfig, Layout::STEREO, mix, o) {
        Refused::Format(why) => assert!(
            why.contains("offers 6 channels at 48000 Hz") && why.contains("2 channels"),
            "{why}"
        ),
        r => panic!("{r:?}"),
    }
    for k in [
        Kind::Xrun,
        Kind::DeviceNotAvailable,
        Kind::StreamInvalidated,
        Kind::DeviceChanged,
        Kind::Other,
    ] {
        assert_eq!(
            refused(k, Layout::STEREO, mix, o),
            Refused::NoDevice,
            "{k:?}"
        );
    }
}

/// Linux's period: DirectSound's 10 ms where the device takes it, else the system's; the
/// stream's line names the device, the rate and channels asked, the period the system opened
/// (and why a 10 ms request fell back), and says that what the system does after is not
/// measured.
#[test]
fn the_period_is_the_mixers_where_taken() {
    assert_eq!(fixed_period(48000, Some((64, 8192))), Some(480));
    assert_eq!(fixed_period(44100, Some((441, 441))), Some(441));
    assert_eq!(fixed_period(48000, Some((512, 8192))), None);
    assert_eq!(fixed_period(48000, Some((64, 479))), None);
    assert_eq!(fixed_period(48000, None), None);
    let opened = Periods {
        asked: Some(441),
        fell_back: None,
        opened: Some(448),
    };
    let line = opened_line(System::Linux, "HDA Intel PCH", 44100, 2, 2, &opened);
    for piece in [
        "\"HDA Intel PCH\"",
        "44100 Hz",
        "2 channels asked",
        "448 frames opened",
        "441 frames asked",
        "cpal prefers",
        "not measured",
    ] {
        assert!(line.contains(piece), "{piece}: {line}");
    }
    let fell = Periods {
        asked: Some(480),
        fell_back: Some("Buffer size 480 is not in the supported range".into()),
        opened: Some(1024),
    };
    let line = opened_line(System::Linux, "pipewire", 48000, 2, 2, &fell);
    assert!(
        line.contains("1024 frames opened")
            && line.contains("were refused: Buffer size 480 is not in the supported range"),
        "{line}"
    );
    let mac = Periods {
        opened: Some(512),
        ..Periods::default()
    };
    let line = opened_line(System::Apple, "HDMI", 48000, 6, 2, &mac);
    for piece in [
        "6 channels asked",
        "the mix is in the first 2 channels, the other 4 silent",
        "512 frames opened",
        "the system's own",
        "device's own offered channels",
        "not verified on a Mac",
    ] {
        assert!(line.contains(piece), "{piece}: {line}");
    }
    assert!(!line.contains("converts"), "{line}");
}

/// A source that writes a ramp.
#[derive(Default)]
struct Ramp {
    asked: Vec<(u32, u16, usize)>,
    starved: Vec<u64>,
}

impl Source for Ramp {
    fn render(&mut self, rate: u32, channels: u16, out: &mut [f32]) {
        assert!(out.iter().all(|&s| s == 0.0), "given a zeroed period");
        self.asked.push((rate, channels, out.len()));
        for (i, s) in out.iter_mut().enumerate() {
            *s = i as f32 + 1.0;
        }
    }
    fn starved(&mut self, count: u64) {
        self.starved.push(count);
    }
}

/// Each period the device asks for is the mixer's frames as they are (or silence when
/// muted, the mixer still pulled), widened into a larger stream's first channels; once lost,
/// silence and the mixer not pulled.
#[test]
fn a_period_is_the_mixers_frames() {
    let ramp = Arc::new(Mutex::new(Ramp::default()));
    let source: Arc<Mutex<dyn Source>> = ramp.clone();
    let mut out = [9.0f32; 6];
    fill(&source, 44100, 2, &mut out, false);
    assert_eq!(out, [1.0, 2.0, 3.0, 4.0, 5.0, 6.0]);
    let mut out = [9.0f32; 4];
    fill(&source, 44100, 2, &mut out, true);
    assert_eq!(out, [0.0; 4]);
    assert_eq!(ramp.lock().unwrap().asked, [(44100, 2, 6), (44100, 2, 4)]);

    let gate = Gate::default();
    let mut scratch = Vec::new();
    let mut out = [9.0f32; 2];
    period(&gate, &source, 48000, 1, &mut out, 1, &mut scratch, false);
    assert_eq!(out, [1.0, 2.0]);
    assert!(gate.given.load(Ordering::Relaxed));
    // A six-channel stream: two frames of the stereo mix in channels 1 and 2.
    let mut out = [9.0f32; 12];
    period(&gate, &source, 48000, 2, &mut out, 6, &mut scratch, false);
    assert_eq!(
        out,
        [1.0, 2.0, 0.0, 0.0, 0.0, 0.0, 3.0, 4.0, 0.0, 0.0, 0.0, 0.0]
    );
    assert_eq!(ramp.lock().unwrap().asked[3], (48000, 2, 4));
    gate.lost.store(true, Ordering::Relaxed);
    let mut out = [9.0f32; 2];
    period(&gate, &source, 48000, 1, &mut out, 1, &mut scratch, false);
    assert_eq!(out, [0.0; 2]);
    assert_eq!(ramp.lock().unwrap().asked.len(), 4, "not pulled once lost");
    // Not given before the first period.
    assert!(!Gate::default().given.load(Ordering::Relaxed));
}

/// The system's answers by kind: an xrun is an underrun on Linux and an overload on macOS; a
/// device gone or a stream to build again is lost; a changed default device is a change.
#[test]
fn the_systems_answers_are_told_apart() {
    let w = || "why".to_string();
    assert_eq!(event(Kind::Xrun, w(), System::Linux), Event::Underrun);
    assert_eq!(event(Kind::Xrun, w(), System::Apple), Event::Overload);
    for s in [System::Linux, System::Apple] {
        assert_eq!(
            event(Kind::DeviceNotAvailable, w(), s),
            Event::Lost("why".into())
        );
        assert_eq!(
            event(Kind::StreamInvalidated, w(), s),
            Event::Lost("why".into())
        );
        assert_eq!(event(Kind::DeviceChanged, w(), s), Event::Changed);
        assert_eq!(
            event(Kind::UnsupportedConfig, w(), s),
            Event::Other("why".into())
        );
        assert_eq!(event(Kind::Other, w(), s), Event::Other("why".into()));
    }
    assert_eq!(SYSTEM == System::Apple, cfg!(target_os = "macos"));
}

/// Underruns count once frames were given and until the device is lost; a lost device is said
/// once and silences the stream; a changed default device is said and the stream plays on;
/// overloads are counted apart; other reports and the Linux thread line are said once per run,
/// whichever stream says them.
#[test]
fn the_device_reports_as_on_windows() {
    let said = Said::default();
    let mut w = Watch::default();
    assert_eq!(w.on(Event::Underrun, false, &said), Reaction::None);
    assert_eq!(w.on(Event::Underrun, true, &said), Reaction::Starved(1));
    assert_eq!(w.on(Event::Underrun, true, &said), Reaction::Starved(2));
    assert!(
        matches!(w.on(Event::Other("x".into()), true, &said), Reaction::Say(s) if s.contains('x'))
    );
    assert_eq!(w.on(Event::Other("y".into()), true, &said), Reaction::None);
    // A changed default device: said each time, not lost; underruns still counted.
    assert!(
        matches!(w.on(Event::Changed, true, &said), Reaction::Say(s) if s.contains("plays on"))
    );
    assert!(matches!(
        w.on(Event::Changed, true, &said),
        Reaction::Say(_)
    ));
    assert_eq!(w.on(Event::Underrun, true, &said), Reaction::Starved(3));
    assert!(
        matches!(w.on(Event::Lost("gone".into()), true, &said), Reaction::Lose(s) if s.contains("gone"))
    );
    assert_eq!(
        w.on(Event::Lost("gone".into()), true, &said),
        Reaction::None
    );
    assert_eq!(w.on(Event::Changed, true, &said), Reaction::None);
    // Once lost, no more underruns or overloads.
    assert_eq!(w.on(Event::Underrun, true, &said), Reaction::None);
    assert_eq!(w.on(Event::Overload, true, &said), Reaction::None);

    // A second stream of the same run: its own counts, but "other" was said already.
    let mut w = Watch::default();
    assert_eq!(w.on(Event::Other("z".into()), true, &said), Reaction::None);
    // Overloads: counted apart from underruns, said at 1, 10, 100.
    let said_at: Vec<u64> = (1..=150)
        .filter(|_| matches!(w.on(Event::Overload, true, &said), Reaction::Say(_)))
        .collect();
    assert_eq!(said_at.len(), 3);
    assert!(
        matches!(w.on(Event::Overload, true, &said), Reaction::None),
        "the 151st is not said"
    );
    assert_eq!(w.on(Event::Underrun, true, &said), Reaction::Starved(1));

    // The Linux thread line: once per run; none on macOS.
    let run = Said::default();
    assert_eq!(thread_line(System::Apple, &run), None);
    assert_eq!(
        thread_line(System::Linux, &run).as_deref(),
        Some("sound thread: normal priority (no real-time attempt off Windows yet)")
    );
    assert_eq!(thread_line(System::Linux, &run), None);
}

/// A reaction carried out: an underrun told to the source, a lost device silencing the
/// stream's gate, lines handed back to say.
#[test]
fn reactions_reach_the_source_and_the_gate() {
    let ramp = Arc::new(Mutex::new(Ramp::default()));
    let source: Arc<Mutex<dyn Source>> = ramp.clone();
    let gate = Gate::default();
    assert_eq!(react(Reaction::None, &gate, &source), None);
    assert_eq!(react(Reaction::Starved(4), &gate, &source), None);
    assert_eq!(ramp.lock().unwrap().starved, [4]);
    assert_eq!(
        react(Reaction::Say("a".into()), &gate, &source),
        Some("a".into())
    );
    assert!(!gate.lost.load(Ordering::Relaxed));
    assert_eq!(
        react(Reaction::Lose("b".into()), &gate, &source),
        Some("b".into())
    );
    assert!(gate.lost.load(Ordering::Relaxed));
}

/// The thread holding a stream ends as soon as it is released (not after its wait).
#[test]
fn a_held_stream_is_released_at_once() {
    let stop = Arc::new(AtomicBool::new(false));
    let (tx, rx) = std::sync::mpsc::channel();
    let flag = stop.clone();
    let t = std::thread::spawn(move || {
        hold(&flag, std::time::Duration::from_secs(120));
        let _ = tx.send(());
    });
    // Let it park first (a release before the park also ends it: the flag is read first).
    std::thread::sleep(std::time::Duration::from_millis(50));
    release(&stop, t.thread());
    assert!(
        rx.recv_timeout(std::time::Duration::from_secs(20)).is_ok(),
        "still held after release"
    );
    t.join().unwrap();
}

/// Off Windows: cpal's answers and list entries as this module reads them.
#[cfg(not(windows))]
#[test]
fn cpals_answers_are_read_as_its_kinds() {
    use cpal::ErrorKind as K;
    assert_eq!(device::kind_of(K::Xrun), Kind::Xrun);
    assert_eq!(
        device::kind_of(K::DeviceNotAvailable),
        Kind::DeviceNotAvailable
    );
    assert_eq!(
        device::kind_of(K::StreamInvalidated),
        Kind::StreamInvalidated
    );
    assert_eq!(device::kind_of(K::DeviceChanged), Kind::DeviceChanged);
    assert_eq!(
        device::kind_of(K::UnsupportedConfig),
        Kind::UnsupportedConfig
    );
    for k in [K::RealtimeDenied, K::DeviceBusy, K::BackendError, K::Other] {
        assert_eq!(device::kind_of(k), Kind::Other, "{k:?}");
    }
    let r = cpal::SupportedStreamConfigRange::new(
        6,
        44100,
        96000,
        cpal::SupportedBufferSize::Range { min: 64, max: 4096 },
        cpal::SampleFormat::F32,
    );
    assert_eq!(
        device::range_of(&r),
        Range {
            f32: true,
            channels: 6,
            min_rate: 44100,
            max_rate: 96000,
            period: Some((64, 4096)),
        }
    );
    let r = cpal::SupportedStreamConfigRange::new(
        2,
        48000,
        48000,
        cpal::SupportedBufferSize::Unknown,
        cpal::SampleFormat::I16,
    );
    assert_eq!(
        device::range_of(&r),
        Range {
            f32: false,
            channels: 2,
            min_rate: 48000,
            max_rate: 48000,
            period: None,
        }
    );
}
