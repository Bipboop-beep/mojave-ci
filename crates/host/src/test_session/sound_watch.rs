//! What the sound does, said in the program's log: when sound starts, when it falls silent and
//! when the output stands still. A thread of its own reads the end of the recorded sound
//! (`NV_SOUND_RECORD`: 32-bit floats, stereo, 48 kHz), so the mixer and main are left alone.

use super::{live, STOP};
use std::io::{Read as _, Seek as _, SeekFrom};
use std::path::Path;
use std::sync::atomic::Ordering::Relaxed;
use std::sync::{Mutex, PoisonError};
use std::time::Duration;

/// A `RIFF` file's head, left out of the samples.
const HEAD: u64 = 44;
const BYTES_PER_SECOND: u64 = 48_000 * 8;
/// Quieter than this is silence: -66 dB, far below the game's quietest wind.
const SILENT: f32 = 0.0005;
/// Seconds of silence until it is said: between two sounds there are pauses.
const QUIET_FOR: u32 = 5;
/// Looks without new sound until the output counts as stalled. The file is written in pieces.
const STALLED_AFTER: u32 = 3;

/// What the sound was at the last look, and since how many looks.
#[derive(Debug, PartialEq, Clone, Copy)]
enum Sound {
    NotYet,
    Playing,
    Silent,
    Stalled,
}

struct Watch {
    is: Sound,
    quiet: u32,
    still: u32,
}

impl Watch {
    const fn new() -> Watch {
        Watch {
            is: Sound::NotYet,
            quiet: 0,
            still: 0,
        }
    }

    /// One look a second: the loudest sample since the last look, or `None` when none came.
    /// Answers the new state when it changed.
    fn look(&mut self, peak: Option<f32>) -> Option<Sound> {
        let now = match peak {
            None => {
                self.still += 1;
                if self.still < STALLED_AFTER || self.is == Sound::NotYet {
                    return None;
                }
                Sound::Stalled
            }
            Some(peak) => {
                self.still = 0;
                if peak >= SILENT {
                    self.quiet = 0;
                    Sound::Playing
                } else {
                    self.quiet += 1;
                    let ended = self.is == Sound::Playing && self.quiet >= QUIET_FOR;
                    if !ended && self.is != Sound::Stalled {
                        return None;
                    }
                    Sound::Silent
                }
            }
        };
        if now == self.is {
            return None;
        }
        self.is = now;
        Some(now)
    }
}

/// The loudest sample of whole little-endian floats.
fn peak(bytes: &[u8]) -> f32 {
    bytes
        .chunks_exact(4)
        .map(|b| f32::from_le_bytes([b[0], b[1], b[2], b[3]]).abs())
        .fold(0.0, f32::max)
}

pub fn watch(wav: &Path, live: &Mutex<live::Now>) {
    let mut watch = Watch::new();
    let mut at = HEAD;
    let mut file = None;
    while !STOP.load(Relaxed) {
        std::thread::sleep(Duration::from_secs(1));
        if file.is_none() {
            file = std::fs::File::open(wav).ok();
        }
        let Some(f) = &mut file else { continue };
        let mut bytes = Vec::new();
        let read = f.seek(SeekFrom::Start(at)).is_ok() && f.read_to_end(&mut bytes).is_ok();
        let whole = bytes.len() / 4 * 4;
        at += whole as u64;
        let found = (read && whole > 0).then(|| peak(&bytes[..whole]));
        let Some(now) = watch.look(found) else {
            continue;
        };
        let seconds = (at - HEAD) / BYTES_PER_SECOND;
        let (short, line) = match now {
            Sound::Playing => ("playing", "the game's mix has sound"),
            Sound::Silent => ("SILENT", "only silence comes from the game"),
            Sound::Stalled => ("STALLED", "the output stands still"),
            Sound::NotYet => continue,
        };
        crate::hitch_log::print_line(format!(
            "test session: {line} (after {}:{:02} of sound)",
            seconds / 60,
            seconds % 60
        ));
        live.lock().unwrap_or_else(PoisonError::into_inner).sound = short;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn states(looks: &[Option<f32>]) -> Vec<(usize, Sound)> {
        let mut watch = Watch::new();
        let changes = looks.iter().enumerate();
        changes
            .filter_map(|(i, &p)| watch.look(p).map(|s| (i, s)))
            .collect()
    }

    #[test]
    fn a_start_a_loss_and_a_return_are_each_said_once() {
        let mut looks = vec![Some(0.0); 9];
        looks.extend([Some(0.2); 4]);
        looks.extend([Some(0.00004); 20]);
        looks.push(Some(0.1));
        assert_eq!(
            states(&looks),
            [
                (9, Sound::Playing),
                (17, Sound::Silent),
                (33, Sound::Playing)
            ]
        );
    }

    #[test]
    fn a_short_pause_is_no_silence() {
        let looks = [Some(0.2), Some(0.0), Some(0.0), Some(0.0), Some(0.2)];
        assert_eq!(states(&looks), [(0, Sound::Playing)]);
    }

    #[test]
    fn an_output_that_stands_still_is_said() {
        let looks = [
            None,
            None,
            None,
            None,
            Some(0.2),
            None,
            None,
            None,
            None,
            Some(0.0),
        ];
        assert_eq!(
            states(&looks),
            [(4, Sound::Playing), (7, Sound::Stalled), (9, Sound::Silent)]
        );
    }

    #[test]
    fn the_peak_is_the_loudest_sample_of_either_sign() {
        let bytes: Vec<u8> = [0.1f32, -0.4, 0.3]
            .iter()
            .flat_map(|v| v.to_le_bytes())
            .collect();
        assert_eq!(peak(&bytes), 0.4);
    }
}
