//! Schedule cues and mix each period from the bank, selected clips and device layout.

#[cfg(test)]
use super::Sounds;
use super::{pick, sound_out, Bank, Cue, Layout, Rand};
use crate::sound_files::loop_start;
use ds_mix::mixer::{render_voice_on, Place, Voice};

/// What plays.
struct Playing {
    cue: Cue,
    voice: Voice,
    frames: usize,
}

impl Playing {
    /// Whether DirectSound would say it stopped (its write cursor at the end).
    fn ended(&self) -> bool {
        match self.voice.position {
            None => true,
            Some(p) => !self.voice.looping && p >= self.frames,
        }
    }
}

/// Whether `cue` is a sound the terminal keeps one handle for (played only when not playing).
pub fn kept(cue: Cue) -> bool {
    matches!(cue, Cue::Hum | Cue::Scroll | Cue::Enter)
}

/// The mix: what plays, what waits for its time, and the frames given so far (its clock).
pub struct Mix {
    rate: u32,
    place: Place,
    banks: Vec<(Cue, Bank)>,
    playing: Vec<Playing>,
    waiting: Vec<(u64, Playing)>,
    frames: u64,
    rand: Rand,
    last_pick: Vec<(Cue, usize)>,
    /// The files of the sounds kept by one handle, picked once ([`Sounds::with_opener`]).
    fixed: Vec<(Cue, usize)>,
    scratch: Vec<f32>,
}

impl Mix {
    /// A mix at the stream's `rate` on its `layout` of `banks`; `seed` the random numbers'
    /// start; `fixed` the files picked once for the sounds kept by one handle.
    pub fn new(
        rate: u32,
        layout: Layout,
        banks: Vec<(Cue, Bank)>,
        seed: u32,
        fixed: Vec<(Cue, usize)>,
    ) -> Option<Mix> {
        Some(Mix {
            rate,
            place: Place::new(layout)?,
            banks,
            playing: Vec::new(),
            waiting: Vec::new(),
            frames: 0,
            rand: Rand(seed),
            last_pick: Vec::new(),
            fixed,
            scratch: Vec::new(),
        })
    }

    /// The file `cue` plays next: its handle's own for a sound kept by one handle (picked once),
    /// else a folder's picked as the game picks it (never the last one twice running).
    fn pick_for(&mut self, cue: Cue, count: usize) -> Option<usize> {
        if let Some(&(_, i)) = self.fixed.iter().find(|(c, _)| *c == cue) {
            return (i < count).then_some(i);
        }
        if count <= 1 {
            return (count == 1).then_some(0);
        }
        let last = self.last_pick.iter().find(|(c, _)| *c == cue).map(|p| p.1);
        let i = pick(&mut self.rand, count, last)?;
        self.last_pick.retain(|(c, _)| *c != cue);
        self.last_pick.push((cue, i));
        Some(i)
    }

    /// A new voice of `cue`, or None without it.
    fn voice(&mut self, cue: Cue) -> Option<Playing> {
        let b = self.banks.iter().position(|(c, _)| *c == cue)?;
        let i = self.pick_for(cue, self.banks[b].1.clips.len())?;
        let bank = &self.banks[b].1;
        let (volume, looping) = (bank.volume, bank.looping);
        let clip = bank.clips.get(i)?;
        let mut v = Voice::new(clip.data.clone(), clip.channels, clip.bits);
        (v.rate, v.device) = (clip.rate, self.rate);
        v.volume = volume;
        v.looping = looping;
        let frames = clip.frames();
        let at = if looping {
            loop_start(&mut self.rand, clip)
        } else {
            0
        };
        v.start(at);
        Some(Playing {
            cue,
            voice: v,
            frames,
        })
    }

    /// Plays `cue` now (at the next device period): a kept sound only when it is not playing.
    pub fn play(&mut self, cue: Cue) {
        if kept(cue) {
            if self.playing.iter().any(|p| p.cue == cue && !p.ended()) {
                return;
            }
            self.playing.retain(|p| p.cue != cue);
        }
        if let Some(p) = self.voice(cue) {
            self.playing.insert(0, p);
        }
    }

    /// Plays `cue` (a new sound) `delay_ms` milliseconds from now (at most 10000).
    pub fn play_after(&mut self, cue: Cue, delay_ms: u64) {
        let at = self.frames + delay_ms.min(10_000) * u64::from(self.rate) / 1000;
        if let Some(p) = self.voice(cue) {
            self.waiting.push((at, p));
        }
    }

    /// Everything stops at once (the hum's hard stop, `~ComputersMenu` 00757a50).
    pub fn stop(&mut self) {
        self.playing.clear();
        self.waiting.clear();
    }

    /// Whether anything plays or waits.
    #[cfg(test)]
    pub fn busy(&self) -> bool {
        !self.playing.is_empty() || !self.waiting.is_empty()
    }

    /// The next frames, `out` holding `channels` a frame (more than the mix's on macOS, where the
    /// mix goes in the first channels).
    pub fn render(&mut self, channels: u16, out: &mut [f32]) {
        out.fill(0.0);
        let width = usize::from(self.place.layout.channels).max(1);
        let frames = out.len() / usize::from(channels).max(1);
        // What waits for this period's start starts now, newest first.
        let now = self.frames;
        let mut i = 0;
        while i < self.waiting.len() {
            if self.waiting[i].0 <= now {
                let (_, p) = self.waiting.remove(i);
                self.playing.insert(0, p);
            } else {
                i += 1;
            }
        }
        let mut mix = std::mem::take(&mut self.scratch);
        mix.clear();
        mix.resize(frames * width, 0.0);
        let mut covered = 0;
        for p in self.playing.iter_mut() {
            covered = covered.max(render_voice_on(
                &mut p.voice,
                &mut mix,
                &self.place,
                covered,
            ));
        }
        // A sound that ended and is kept by no handle goes (a kept one stays to be asked again).
        self.playing
            .retain(|p| p.voice.position.is_some() || kept(p.cue));
        if usize::from(channels) == width {
            let n = mix.len().min(out.len());
            out[..n].copy_from_slice(&mix[..n]);
        } else {
            sound_out::widen(&mix, width as u16, out, channels);
        }
        self.scratch = mix;
        self.frames += frames as u64;
    }
}

#[cfg(test)]
impl Sounds {
    /// The open mix's rate and channels (the tests').
    #[cfg(test)]
    pub(super) fn mix_format(&self) -> Option<(u32, u16)> {
        let mut r = None;
        self.with(|m| r = Some((m.rate, m.place.layout.channels)));
        r
    }
}

#[cfg(test)]
mod tests {
    use super::super::{bank, clip, sounds_on};
    use super::{Bank, Cue, Layout, Mix};

    /// A mix at 48000 Hz on two channels: the scroll a short clip, a single character's sound,
    /// the hum looping.
    fn mix() -> Option<Mix> {
        ds_mix::resampler::tables()?;
        Mix::new(
            48000,
            Layout::STEREO,
            vec![
                (Cue::Scroll, bank(1000, -600, false)),
                (Cue::Single, bank(1000, 0, false)),
                (Cue::Hum, bank(4800, 0, true)),
            ],
            1,
            Vec::new(),
        )
    }

    fn period(m: &mut Mix) -> Vec<f32> {
        let mut out = vec![0f32; 2 * 480];
        m.render(2, &mut out);
        out
    }

    /// The mixer's volume is the bank's: a 48000 Hz clip on a 48000 Hz device is passed through
    /// DirectSound's converter, each sample times the gain of its volume.
    #[test]
    fn a_sound_plays_at_its_volume_through_the_games_mixer() {
        let Some(mut m) = mix() else { return };
        m.play(Cue::Scroll);
        let out = period(&mut m);
        let g = ds_mix::mixer::gain(-600);
        let first = f32::from(50i16) / 32768.0;
        assert_eq!(out[0].to_bits(), (first * g).to_bits());
        assert_eq!(out[0], out[1]);
        // Nothing asked: silence.
        let mut quiet = mix().unwrap();
        assert!(period(&mut quiet).iter().all(|&s| s == 0.0));
    }

    /// A sound the terminal keeps one handle for plays only when it is not playing; once it has
    /// ended it plays again from its start. A character's sound is a new one each time.
    #[test]
    fn a_kept_sound_is_not_restarted_while_it_plays() {
        let Some(mut m) = mix() else { return };
        m.play(Cue::Scroll);
        period(&mut m);
        m.play(Cue::Scroll);
        assert_eq!(m.playing.len(), 1);
        // 1000 frames: the converter has been handed them all after the third period.
        period(&mut m);
        period(&mut m);
        assert!(m.playing[0].ended());
        m.play(Cue::Scroll);
        assert_eq!(m.playing.len(), 1);
        assert_eq!(m.playing[0].voice.position, Some(0));
        m.play(Cue::Single);
        m.play(Cue::Single);
        assert_eq!(m.playing.len(), 3);
        // Newest first, as DirectSound adds them.
        assert_eq!(m.playing[0].cue, Cue::Single);
    }

    /// A kept sound counts as ended once DirectSound's write cursor is at its end (the converter
    /// handed its last frame), before its last converted frames are heard: asked again then, it
    /// starts over at once, as the game's buffer does.
    #[test]
    fn a_kept_sound_ends_when_its_write_cursor_reaches_the_end() {
        let Some(mut m) = mix() else { return };
        m.play(Cue::Scroll);
        // 1340 frames: the third period has been converted (all 1000 frames handed), 100 of its
        // frames are still to be heard.
        let mut out = vec![0f32; 2 * 1340];
        m.render(2, &mut out);
        assert_eq!(m.playing[0].voice.position, Some(1000));
        assert!(m.playing[0].ended());
        m.play(Cue::Scroll);
        assert_eq!(m.playing.len(), 1);
        assert_eq!(m.playing[0].voice.position, Some(0));
    }

    /// A character's sound asked 15 ms later starts with the first period that begins at or
    /// after its time; everything stops at once on `stop`.
    #[test]
    fn a_later_sound_waits_for_its_period_and_stop_is_at_once() {
        let Some(mut m) = mix() else { return };
        m.play_after(Cue::Single, 15);
        assert!(period(&mut m).iter().all(|&s| s == 0.0));
        assert!(period(&mut m).iter().all(|&s| s == 0.0));
        // 15 ms = 720 frames: the period from 960 hears it.
        assert!(period(&mut m).iter().any(|&s| s != 0.0));
        m.play(Cue::Hum);
        assert!(m.busy());
        m.stop();
        assert!(!m.busy());
        assert!(period(&mut m).iter().all(|&s| s == 0.0));
        // A wait is held at 10 s, as the game's PlayAfter holds it.
        m.play_after(Cue::Single, 60_000);
        assert_eq!(m.waiting[0].0, m.frames + 480_000);
    }

    /// The hum loops from a place inside it; a stream wider than the mix gets it in its first
    /// channels.
    #[test]
    fn the_hum_loops_and_a_wider_stream_gets_the_mix_first() {
        let Some(mut m) = mix() else { return };
        m.play(Cue::Hum);
        let at = m.playing[0].voice.position.unwrap();
        assert!(at < 4800);
        for _ in 0..30 {
            period(&mut m);
        }
        assert!(!m.playing[0].ended());
        let mut wide = vec![1f32; 4 * 480];
        m.render(4, &mut wide);
        assert!(wide.chunks(4).all(|f| f[2] == 0.0 && f[3] == 0.0));
        assert!(wide.chunks(4).any(|f| f[0] != 0.0));
    }

    /// The "enter" sound is kept by one handle: its file is picked once and every play uses it;
    /// a typed character's sound picks again each time (REVIEW-834).
    #[test]
    fn the_enter_sound_keeps_its_file_and_a_character_picks_anew() {
        let three = |frames: [usize; 3]| Bank {
            clips: frames.iter().map(|&n| clip(n, 48000)).collect(),
            volume: 0,
            looping: false,
        };
        let banks = vec![
            (Cue::Enter, three([100, 200, 300])),
            (Cue::Single, three([110, 220, 330])),
        ];
        let s = sounds_on(48000, Layout::STEREO, banks.clone());
        assert_eq!(s.fixed.len(), 1);
        assert_eq!(s.fixed[0].0, Cue::Enter);
        let Some(mut m) = Mix::new(48000, Layout::STEREO, banks, 3, s.fixed.clone()) else {
            return;
        };
        let mut enter = Vec::new();
        let mut single = Vec::new();
        for _ in 0..6 {
            m.stop();
            m.play(Cue::Enter);
            enter.push(m.playing[0].frames);
            m.play(Cue::Single);
            single.push(m.playing[0].frames);
        }
        assert!(enter.iter().all(|&f| f == enter[0]), "{enter:?}");
        assert!(single.windows(2).all(|w| w[0] != w[1]), "{single:?}");
    }

    #[test]
    fn simultaneous_voices_start_newest_first_at_the_period_boundary() {
        let mut m = mix().expect("resampler tables");
        m.play_after(Cue::Single, 10);
        m.play_after(Cue::Scroll, 10);
        assert!(period(&mut m).iter().all(|v| v.to_bits() == 0));
        assert_eq!(
            m.waiting
                .iter()
                .map(|(at, p)| (*at, p.cue))
                .collect::<Vec<_>>(),
            [(480, Cue::Single), (480, Cue::Scroll)]
        );
        let out = period(&mut m);
        assert_eq!(
            m.playing.iter().map(|p| p.cue).collect::<Vec<_>>(),
            [Cue::Scroll, Cue::Single]
        );
        assert_eq!(out[0].to_bits(), 0x3b16_b31b);
        let mut immediate = mix().expect("resampler tables");
        immediate.play(Cue::Single);
        immediate.play(Cue::Scroll);
        assert_eq!(
            out.iter().map(|v| v.to_bits()).collect::<Vec<_>>(),
            period(&mut immediate)
                .iter()
                .map(|v| v.to_bits())
                .collect::<Vec<_>>()
        );
        let mut stopped = mix().expect("resampler tables");
        stopped.play_after(Cue::Single, 10);
        stopped.stop();
        for _ in 0..3 {
            assert!(period(&mut stopped).iter().all(|v| v.to_bits() == 0));
        }
    }
}
