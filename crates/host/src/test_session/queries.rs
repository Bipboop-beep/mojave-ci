//! One line per run of identical GPU reads in a frame. Keep the queue separate from the
//! clock, whose steps can fall inside a polling loop.
//! `q FRAME HANDLE FLAGS RUN STATUS VALUE` uses a single `-` for no status or value.
use super::*;

type Answer = Option<(u32, u32)>;

#[derive(Debug)]
struct Run {
    frame: u64,
    handle: u32,
    flags: u32,
    count: u64,
    answer: Answer,
}

#[derive(Default, Debug)]
pub(super) struct Reads {
    runs: VecDeque<Run>,
    failed: bool,
}

impl Reads {
    pub(super) fn parse(&mut self, line: &str, frame: u64) -> Option<()> {
        let mut words = line.split(' ');
        if words.next()? != "q" || words.next()?.parse::<u64>().ok()? != frame {
            return None;
        }
        let handle = words.next()?.parse().ok()?;
        let flags = words.next()?.parse().ok()?;
        let count = words.next()?.parse().ok()?;
        let answer = match words.next()? {
            "-" => None,
            status => Some((status.parse().ok()?, words.next()?.parse().ok()?)),
        };
        if count == 0 || words.next().is_some() {
            return None;
        }
        self.runs.push_back(Run {
            frame,
            handle,
            flags,
            count,
            answer,
        });
        Some(())
    }

    fn record(&mut self, frame: u64, handle: u32, flags: u32, answer: Answer) {
        if let Some(last) = self.runs.back_mut() {
            if (last.frame, last.handle, last.flags, last.answer) == (frame, handle, flags, answer)
            {
                last.count += 1;
                return;
            }
        }
        self.runs.push_back(Run {
            frame,
            handle,
            flags,
            count: 1,
            answer,
        });
    }

    pub(super) fn write(&mut self, text: &mut String) {
        for r in self.runs.drain(..) {
            let _ = write!(text, "q {} {} {} {} ", r.frame, r.handle, r.flags, r.count);
            match r.answer {
                Some((status, value)) => writeln!(text, "{status} {value}"),
                None => writeln!(text, "-"),
            }
            .unwrap();
        }
    }

    fn replay(&mut self, frame: u64, handle: u32, flags: u32) -> Result<Answer, String> {
        let Some(r) = self.runs.front_mut() else {
            return Err(format!("no recorded answer for {handle:#x} flags {flags}"));
        };
        if (r.frame, r.handle, r.flags) != (frame, handle, flags) {
            return Err(format!(
                "read {handle:#x} flags {flags}, expected {:#x} flags {} in frame {}",
                r.handle, r.flags, r.frame
            ));
        }
        let answer = r.answer;
        r.count -= 1;
        if r.count == 0 {
            self.runs.pop_front();
        }
        Ok(answer)
    }

    /// Whether recorded answers end here, after a mismatch or at the replay's last frame.
    pub(super) fn over(&mut self, frame: u64, frames: u64, to: u64) -> bool {
        !self.check_end(frame) || frames >= to
    }

    fn check_end(&mut self, frame: u64) -> bool {
        if let Some(r) = self
            .runs
            .front()
            .filter(|r| r.frame <= frame && !self.failed)
        {
            self.mismatch(
                frame,
                format!(
                    "{} unused reads of {:#x} flags {}",
                    r.count, r.handle, r.flags
                ),
            );
        }
        !self.failed
    }

    fn mismatch(&mut self, frame: u64, why: String) {
        crate::hitch_log::print_line(format!(
            "test session: query mismatch in frame {frame}: {why}"
        ));
        self.failed = true;
    }

    fn filter(
        &mut self,
        recording: bool,
        frame: u64,
        handle: u32,
        flags: u32,
        actual: Answer,
    ) -> Answer {
        if recording {
            self.record(frame, handle, flags, actual);
        } else if !self.failed {
            match self.replay(frame, handle, flags) {
                Ok(answer) => return answer,
                Err(why) => self.mismatch(frame, why),
            }
        }
        actual
    }
}

pub(super) fn hook(reads: &Option<Reads>) -> Option<engine_platform::d3d9real::QueryFilter> {
    reads.as_ref()?;
    Some(|handle, flags, actual| {
        let Some(mut s) = state() else { return actual };
        let frame = s.frame;
        let recording = matches!(s.side, Side::Record(_));
        let Some(reads) = &mut s.reads else {
            return actual;
        };
        reads.filter(recording, frame, handle, flags, actual)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_polling_loop_takes_two_lines_and_plays_back_in_order() {
        let mut reads = Reads::default();
        for _ in 0..10_000 {
            reads.record(0, 12, 1, Some((1, 0)));
        }
        reads.record(0, 12, 1, Some((0, 500)));
        let mut text = format!("{HEADER}\nc 2 3000\n");
        reads.write(&mut text);
        assert!(text.ends_with("q 0 12 1 10000 1 0\nq 0 12 1 1 0 500\n"));
        assert!(reads.runs.is_empty());
        let (events, reads) = read_input(&format!("{text}f 7\nq 1 14 0 1 -\nf 1\n")).unwrap();
        assert_eq!(
            events,
            [Event::Clock(2, 3000), Event::Frame(7), Event::Frame(1)]
        );
        let mut reads = reads.unwrap();
        for _ in 0..10_000 {
            assert_eq!(reads.replay(0, 12, 1), Ok(Some((1, 0))));
        }
        assert_eq!(reads.replay(0, 12, 1), Ok(Some((0, 500))));
        assert!(reads.check_end(0));
        assert_eq!(reads.replay(1, 14, 0), Ok(None));
        assert!(reads.check_end(1));
    }

    #[test]
    fn two_frames_use_the_file_until_a_mismatch_then_the_real_read() {
        let mut r = Recorder::new(1);
        let mut reads = Reads::default();
        for n in 0..2 {
            let actual = Some((0, n as u32));
            assert_eq!(reads.filter(true, n, 7, 1, actual), actual);
            r.end_frame(Some(&mut reads), 80);
        }
        let (_, reads) = read_input(&r.text).unwrap();
        let mut reads = reads.unwrap();
        assert_eq!(reads.filter(false, 0, 7, 1, None), Some((0, 0)));
        assert!(reads.check_end(0));
        assert_eq!(reads.filter(false, 1, 8, 1, None), None);
        // Even a matching read in the same frame now gives the real answer.
        assert_eq!(reads.filter(false, 1, 7, 1, Some((1, 0))), Some((1, 0)));
        assert!(reads.over(1, 2, 3));
    }

    #[test]
    fn answers_stop_at_the_selected_end_even_when_more_were_recorded() {
        let input = format!("{HEADER}\nq 0 7 1 1 -\nf 80\nq 1 7 1 1 -\nf 80\n");
        let mut reads = read_input(&input).unwrap().1.unwrap();
        assert_eq!(reads.replay(0, 7, 1), Ok(None));
        assert!(!reads.over(0, 1, 2));
        assert!(reads.over(0, 1, 1));
        assert_eq!(reads.replay(1, 7, 1), Ok(None));
        assert!(reads.over(1, 2, 2));
    }

    #[test]
    fn only_old_recordings_have_no_filter() {
        assert!(hook(&read_input("mci-input 1\nf 5\n").unwrap().1).is_none());
        assert!(hook(&read_input("mci-input 2\nf 5\n").unwrap().1).is_some());
        assert!(read_input("mci-input 1\nq 0 2 1 1 -\n").is_err());
    }

    #[test]
    fn missing_extra_and_different_reads_are_errors() {
        for bad in ["q 1 2 1 1 -", "q 0 2 1 0 -", "q 0 2 1 1 0", "q 0 2 1 1 - 4"] {
            assert!(read_input(&format!("{HEADER}\n{bad}\n")).is_err());
        }
        let mut reads = Reads::default();
        reads.record(3, 7, 1, Some((0, 81)));
        assert!(reads.replay(2, 7, 1).is_err());
        assert!(reads.replay(3, 8, 1).is_err());
        assert!(reads.replay(3, 7, 0).is_err());
        assert!(!reads.check_end(3));
        assert_eq!(reads.replay(3, 7, 1), Ok(Some((0, 81))));
        assert!(reads.replay(3, 7, 1).is_err());
    }
}
