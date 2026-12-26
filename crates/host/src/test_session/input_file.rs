//! What a line of a test session's `input.tsv` says: the text of each [`Event`], how a file is read
//! back ([`read_input`]) and which changes of the keys and the mouse are written ([`Recorder`]). It
//! is given values and text and gives text and values back. The session (`test_session`) reads the
//! devices, the clock and the files.

use super::queries;
use std::collections::VecDeque;
use std::fmt::Write as _;

/// The first line of `input.tsv`.
pub(super) const HEADER: &str = "mci-input 2";
const LEGACY: &str = "mci-input 1";

/// One line of `input.tsv`. Lines before an [`Event::Frame`] belong to that frame.
#[derive(Clone, Debug, PartialEq)]
pub(super) enum Event {
    /// `t FILETIME`: the date files are stamped with when the clock starts.
    Date(u64),
    /// `c CALL US`: at the frame's clock call CALL (from 0) the clock moves on by US.
    Clock(u32, u64),
    /// `k CODE 0|1`: a key goes up or down (DirectInput's code, hexadecimal).
    Key(u8, bool),
    /// `m DX DY DZ`: the mouse's motion and wheel.
    Motion([i32; 3]),
    /// `b MASK`: the mouse buttons held from now on (bit 0 the left one).
    Buttons(u8),
    /// `p X Y`: the menu cursor's place in the window (0 to 1).
    Pointer([f64; 2]),
    /// `a WORD`: the window became active again.
    Active(u32),
    /// `r N 0|1`: recording N ends or starts.
    Mark(u32, bool),
    /// `f US`: the frame ends and the clock moves on by US.
    Frame(u64),
}

impl std::fmt::Display for Event {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Event::Date(t) => write!(f, "t {t}"),
            Event::Clock(call, us) => write!(f, "c {call} {us}"),
            Event::Key(code, down) => write!(f, "k {code:02x} {}", u8::from(*down)),
            Event::Motion([x, y, z]) => write!(f, "m {x} {y} {z}"),
            Event::Buttons(mask) => write!(f, "b {mask}"),
            // `{:?}` gives the shortest text that reads back as the same number.
            Event::Pointer([x, y]) => write!(f, "p {x:?} {y:?}"),
            Event::Active(word) => write!(f, "a {word}"),
            Event::Mark(n, on) => write!(f, "r {n} {}", u8::from(*on)),
            Event::Frame(us) => write!(f, "f {us}"),
        }
    }
}

impl Event {
    fn parse(line: &str) -> Option<Event> {
        let mut words = line.split(' ');
        let kind = words.next()?;
        let mut word = || words.next();
        Some(match kind {
            "t" => Event::Date(word()?.parse().ok()?),
            "c" => Event::Clock(word()?.parse().ok()?, word()?.parse().ok()?),
            "k" => Event::Key(u8::from_str_radix(word()?, 16).ok()?, word()? == "1"),
            "m" => Event::Motion([
                word()?.parse().ok()?,
                word()?.parse().ok()?,
                word()?.parse().ok()?,
            ]),
            "b" => Event::Buttons(word()?.parse().ok()?),
            "p" => Event::Pointer([word()?.parse().ok()?, word()?.parse().ok()?]),
            "a" => Event::Active(word()?.parse().ok()?),
            "r" => Event::Mark(word()?.parse().ok()?, word()? == "1"),
            "f" => Event::Frame(word()?.parse().ok()?),
            _ => return None,
        })
    }
}

/// `input.tsv`'s events. A last line cut short (the run was ended by force) is left out; any
/// other line that can't be read refuses the file.
pub(super) fn read_input(text: &str) -> Result<(VecDeque<Event>, Option<queries::Reads>), String> {
    let mut lines = text.split_inclusive('\n');
    let mut reads = match lines.next().map(str::trim_end) {
        Some(HEADER) => Some(queries::Reads::default()),
        Some(LEGACY) => None,
        _ => return Err(format!("expected {HEADER} or {LEGACY}")),
    };
    let mut frame = 0;
    let mut events = VecDeque::new();
    for (i, line) in lines.enumerate() {
        if !line.ends_with('\n') {
            break;
        }
        if line.starts_with("q ") {
            reads
                .as_mut()
                .and_then(|r| r.parse(line.trim_end(), frame))
                .ok_or_else(|| format!("invalid query in frame {frame} at line {}", i + 2))?;
            continue;
        }
        let event = Event::parse(line.trim_end());
        if matches!(event, Some(Event::Frame(_))) {
            frame += 1;
        }
        events.push_back(event.ok_or_else(|| format!("line {} can't be read", i + 2))?);
    }
    Ok((events, reads))
}

/// The mouse of one frame, as `Host::mouse` hands it to the game.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Mouse {
    pub motion: [i32; 3],
    pub buttons: [bool; 8],
    pub pointer: Option<[f64; 2]>,
    pub reactivated: Option<u32>,
}

fn mask(buttons: &[bool; 8]) -> u8 {
    (0..8).fold(0, |m, i| m | u8::from(buttons[i]) << i)
}

/// What to write: the input's changes and the clock's moves, as lines.
pub(super) struct Recorder {
    keys: [bool; 256],
    buttons: u8,
    /// Lines of `input.tsv` not handed over yet.
    pub(super) text: String,
    /// The recording that runs, and the frame it started in.
    pub(super) running: Option<(u32, u64)>,
    pub(super) recordings: u32,
}

impl Recorder {
    pub(super) fn new(date: u64) -> Recorder {
        Recorder {
            keys: [false; 256],
            buttons: 0,
            text: format!("{HEADER}\n{}\n", Event::Date(date)),
            running: None,
            recordings: 0,
        }
    }

    pub(super) fn add(&mut self, event: &Event) {
        let _ = writeln!(self.text, "{event}");
    }

    pub(super) fn end_frame(&mut self, reads: Option<&mut queries::Reads>, us: u64) {
        if let Some(reads) = reads {
            reads.write(&mut self.text);
        }
        self.add(&Event::Frame(us));
    }

    pub(super) fn keys(&mut self, now: &[bool; 256]) {
        for code in 0..=255u8 {
            let down = now[usize::from(code)];
            if down != self.keys[usize::from(code)] {
                self.add(&Event::Key(code, down));
            }
        }
        self.keys = *now;
    }

    pub(super) fn mouse(&mut self, now: &Mouse) {
        if now.motion != [0; 3] {
            self.add(&Event::Motion(now.motion));
        }
        let held = mask(&now.buttons);
        if held != self.buttons {
            self.buttons = held;
            self.add(&Event::Buttons(held));
        }
        if let Some(at) = now.pointer {
            self.add(&Event::Pointer(at));
        }
        if let Some(word) = now.reactivated {
            self.add(&Event::Active(word));
        }
    }
}

#[cfg(test)]
mod tests {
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

    /// The text of kept recordings: a changed letter, order or number format would make them
    /// unreadable, and a test that writes and reads with the same code would not see it.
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

    #[test]
    fn a_line_cut_short_at_the_end_is_left_out_and_a_broken_one_refused() {
        let text = file(&[Event::Frame(5), Event::Frame(16_667)]);
        let cut = &text[..text.len() - 3];
        assert_eq!(read_events(cut).unwrap(), [Event::Frame(5)]);
        let broken = format!("{HEADER}\nf 5\nk zz 1\nf 5\n");
        assert_eq!(read_events(&broken).unwrap_err(), "line 3 can't be read");
        assert!(read_events("f 5\n").is_err());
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
}
