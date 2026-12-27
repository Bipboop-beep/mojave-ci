//! What a replay gives the game in each frame ([`Player`]): the keys, the mouse and the clock's
//! steps from recorded events, where it ends and which keys are typed after that. It is given the
//! events, the end asked for and a save's name. The session (`test_session`) reads the file, moves
//! the clock and says what happened.

use super::input_file::{Event, Mouse};
use std::collections::VecDeque;

/// A frame after the recorded ones: a 60th of a second.
const AFTER_US: u64 = 16_667;

/// Keys pressed after the recorded frames: the console's `save NAME`, in frames from the end.
fn save_keys(name: &str) -> Vec<(u64, u8, u64)> {
    const CONSOLE: u8 = 0x29;
    const ENTER: u8 = 0x1c;
    let mut keys = vec![(30, CONSOLE, 3)];
    let mut at = 80;
    for c in format!("save {name}").chars() {
        if let Some(code) = code_of(c) {
            keys.push((at, code, 3));
            at += 8;
        }
    }
    keys.push((at, ENTER, 3));
    keys
}

/// The DirectInput code of a letter, a digit or a space.
fn code_of(c: char) -> Option<u8> {
    let rows = [
        (0x02, "1234567890"),
        (0x10, "qwertyuiop"),
        (0x1e, "asdfghjkl"),
        (0x2c, "zxcvbnm"),
    ];
    if c == ' ' {
        return Some(0x39);
    }
    rows.iter()
        .find_map(|(first, row)| row.find(c).map(|i| first + i as u8))
}

/// Plays recorded events again.
pub(super) struct Player {
    events: VecDeque<Event>,
    /// The recorded run's date ([`Event::Date`]).
    pub(super) date: Option<u64>,
    keys: [bool; 256],
    pub(super) mouse: Mouse,
    /// The frame the replay ends after (`NV_TEST_REPLAY_TO`), or the last recorded one.
    pub(super) to: u64,
    /// The first frame past the recorded ones, once reached.
    ended: Option<u64>,
    /// Frames to run after that, and the keys pressed in them.
    after: u64,
    after_keys: Vec<(u64, u8, u64)>,
    /// The first frame whose clock calls were not the recorded ones.
    pub(super) differs: Option<u64>,
}

impl Player {
    pub(super) fn new(mut events: VecDeque<Event>, to: Option<u64>, save: Option<&str>) -> Player {
        // The clock's first moves lie right behind it: the game reads its clock before main's
        // first frame.
        let date = match events.front() {
            Some(&Event::Date(date)) => {
                events.pop_front();
                Some(date)
            }
            _ => None,
        };
        let frames = events
            .iter()
            .filter(|e| matches!(e, Event::Frame(_)))
            .count() as u64;
        let after_keys = save.map(save_keys).unwrap_or_default();
        Player {
            events,
            date,
            keys: [false; 256],
            mouse: Mouse::default(),
            to: to.unwrap_or(frames).min(frames),
            ended: None,
            after: after_keys.last().map_or(60, |k| k.0 + 300),
            after_keys,
            differs: None,
        }
    }

    /// How far the clock moves at clock call `call` of this frame.
    pub(super) fn step(&mut self, call: u32) -> u64 {
        match self.events.front() {
            Some(&Event::Clock(at, us)) if at == call && self.ended.is_none() => {
                self.events.pop_front();
                us
            }
            _ => 0,
        }
    }

    /// The input main's frame `frame` starts with. The clock moves of a frame lie behind its
    /// input, so it is read up to the first other line.
    pub(super) fn input(&mut self, frame: u64) -> ([bool; 256], Mouse) {
        self.mouse = Mouse {
            buttons: self.mouse.buttons,
            ..Mouse::default()
        };
        if self.ended.is_none() && frame >= self.to {
            self.ended = Some(frame);
        }
        if let Some(end) = self.ended {
            let mut keys = [false; 256];
            for &(at, code, hold) in &self.after_keys {
                if (end + at..end + at + hold).contains(&frame) {
                    keys[usize::from(code)] = true;
                }
            }
            return (keys, Mouse::default());
        }
        while let Some(event) = self.events.front() {
            match *event {
                Event::Key(code, down) => self.keys[usize::from(code)] = down,
                Event::Motion(motion) => self.mouse.motion = motion,
                Event::Buttons(held) => {
                    self.mouse.buttons = std::array::from_fn(|i| held & (1 << i) != 0);
                }
                Event::Pointer(at) => self.mouse.pointer = Some(at),
                Event::Active(word) => self.mouse.reactivated = Some(word),
                Event::Mark(..) | Event::Date(_) => {}
                Event::Clock(..) | Event::Frame(_) => break,
            }
            self.events.pop_front();
        }
        (self.keys, self.mouse)
    }

    /// The end of frame `frame`: how far the clock moves. Clock moves whose call never came are
    /// made up for here, and the frame is remembered as the first that differs.
    pub(super) fn frame_end(&mut self, frame: u64) -> u64 {
        if self.ended.is_some() {
            return AFTER_US;
        }
        let mut left = 0;
        while let Some(event) = self.events.pop_front() {
            match event {
                Event::Frame(us) => return left + us,
                Event::Clock(_, us) => {
                    left += us;
                    self.differs.get_or_insert(frame);
                }
                // The next frame's input can't stand before this frame's end.
                _ => {}
            }
        }
        left + AFTER_US
    }

    pub(super) fn done(&self, frame: u64) -> bool {
        self.ended.is_some_and(|end| frame >= end + self.after)
    }
}

#[cfg(test)]
mod tests {
    use super::super::input_file::{read_input, Recorder};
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

    /// After the recorded frames the game gets the keys for the save, then the run ends.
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

    /// The console's keys as frames after the end, codes and lengths; what no key types is left
    /// out.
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

    /// 60 frames after the recorded ones without a save, 300 after the last key with one; each a
    /// 60th of a second. The end asked for is never later than the recorded one.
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

    /// A key typed after the end is down for three frames; motion is one frame's, held buttons and
    /// keys stay.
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
        // After the last frame input returns an empty mouse, but the game reads the buttons
        // from the player, where they stay held. The console key comes 30 frames later.
        assert_eq!(p.input(2), ([false; 256], Mouse::default()));
        assert_eq!(p.mouse.buttons, buttons);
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
}
