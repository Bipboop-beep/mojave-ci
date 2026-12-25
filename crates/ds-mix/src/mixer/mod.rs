//! The platform's sound mixer: what DirectSound sends to the device for the game's buffers, as
//! measured on the player's machine (`scripts/dsmix-measure`: DirectSound 8 played known buffers
//! with known settings and WASAPI loopback recorded what reached a device without audio
//! enhancements, "Virtual Desktop Audio", 48000 Hz 32-bit float stereo; 2026-10-24,
//! `build43-scratch/measure/dsmix-*`).
//!
//! Exact (every sample bit for bit):
//! - A sample becomes `x / 32768` (16-bit) or `(b - 128) * 256 / 32768` (8-bit) as `f32`; a mono
//!   buffer goes unchanged to both channels; a stereo buffer's channels to their own.
//! - Volume and pan are one `f32` multiply per channel by [`gain`] of the channel's attenuation
//!   in hundredths of a decibel: the volume on both, a negative pan on the right only, a positive
//!   pan on the left only. Volume and pan 0 multiply by exactly 1. All 429 volumes and the 25
//!   pans measured.
//!
//! - A 3D buffer's channels are multiplied by the 3D stage's two multipliers
//!   ([`Voice::spatial`], `super::ds3d`) in place of the volume and pan, one `f32` multiply each.
//! - A buffer with the distortion effect is mixed from its processed copy ([`Voice::fx`],
//!   `super::dsfx`), processed just ahead of what is read.
//!
//! - Every buffer goes through DirectSound's converter (`super::resampler`, [`Converted`]) in 10
//!   ms periods (the first one passes the samples through at the device's rate), and the volume
//!   and pan multiply what it gives (measured, `DSMIX_HOOK` captures of 2026-10-28, every
//!   sample).
//!
//! - Several buffers playing at once are added in `f32`, the buffer started last first (each
//!   one's gained sample added to the sum of those started after it): 47996 of 48000 samples
//!   for 3 and 4 voices at mixed volumes and pans, and near full scale, where play order or an
//!   `f64` sum differ (`dsmix-multi-2026-10-24`; buffers made and started in the same order, so
//!   whether "last" means made or started is not separated). The 4 other samples: voices
//!   started 2 frames into a device period lost their last 2 frames (they stop on the period
//!   grid); voices started on a period boundary, as [`render`]'s callers start them, are heard
//!   whole.
//!
//! - On a device layout other than two channels (`super::speakers`: a 5.1 or 7.1 endpoint once
//!   the game's device has made its first 3D buffer) every voice goes through DirectSound's
//!   matrix and its general kernel ([`render_voice_on`]), a gain change ramped over 4 ms at the
//!   next period: what DirectSound hands the audio engine on 8 channels, sample for sample
//!   (`DSMIX_SURROUND` as `FalloutNV.exe`, 2026-11-03, docs/SOUND.md). The two-channel path
//!   above is unchanged (its own kernels' ramps are not provided: gains change at once).

use super::speakers::{
    default_matrix, Layout, Matrix, FRONT_CENTER, FRONT_LEFT, FRONT_RIGHT, MAX_CHANNELS,
};

/// The amplitude factor for an attenuation of `millibels` (hundredths of a decibel, 0 down to
/// -10000): exactly 1 for 0, else `floor(65536 * 10^(d / 2000))` as `f32` times `f32(1 / 65535)`
/// with `d = min(10 * round((millibels + 10) / 10), -10)` (halves away from zero), 0 at -10000.
pub fn gain(millibels: i32) -> f32 {
    if millibels >= 0 {
        return 1.0;
    }
    if millibels <= -10000 {
        return 0.0;
    }
    let tenth = ((millibels + 10) as f64 / 10.0).round() * 10.0;
    let d = tenth.min(-10.0);
    let k = (65536.0 * 10f64.powf(d / 2000.0)).floor() as f32;
    k * (1.0f32 / 65535.0)
}

/// A sample as the mixer reads it.
pub fn sample(bytes: &[u8], bits: u16, at: usize) -> f32 {
    if bits == 16 {
        let v = i16::from_le_bytes([bytes[2 * at], bytes[2 * at + 1]]);
        f32::from(v) / 32768.0
    } else {
        ((i32::from(bytes[at]) - 128) * 256) as f32 / 32768.0
    }
}

/// The left and right gains for a buffer's volume and pan.
pub fn channel_gains(volume: i32, pan: i32) -> (f32, f32) {
    let left = volume + if pan > 0 { -pan } else { 0 };
    let right = volume + if pan < 0 { pan } else { 0 };
    (gain(left.max(-10000)), gain(right.max(-10000)))
}

/// One buffer as the mixer plays it.
#[derive(Debug, Clone)]
pub struct Voice {
    /// The buffer's samples (a copy kept up to date at each `Unlock`).
    pub data: Vec<u8>,
    pub channels: u16,
    pub bits: u16,
    pub volume: i32,
    pub pan: i32,
    pub looping: bool,
    /// The frame the next output frame reads (for a converted voice, the next frame its
    /// converter is handed); `None` when not playing. Set it with [`Voice::start`].
    pub position: Option<usize>,
    /// The frequency it is heard at and the device's rate (0 and 0: the device's rate).
    pub rate: u32,
    pub device: u32,
    /// The device has turned on DirectSound's second converter (`super::resampler::Apl`).
    pub apl: bool,
    /// The converter, made when the voice starts (`super::resampler`); `None` before and on the
    /// exact path.
    pub converter: Option<Box<Converted>>,
    /// A 3D buffer's multiplier for each device channel from the 3D stage (`super::ds3d::hear`),
    /// in place of the volume and pan.
    pub spatial: Option<[f32; MAX_CHANNELS]>,
    /// A stream of a platform layer's own DirectSound device (Bink's, DirectShow's: stereo 2D
    /// buffers only), not the game's device: mixed in a stream of its own on an endpoint that is
    /// not two channels (`super::dsound`).
    pub stream: bool,
    /// On a layout mixed by DirectSound's general kernel ([`render_voice_on`]): the matrix in
    /// effect (`None` until the first period after the voice is connected, which takes its matrix
    /// as it is), and the ramp of the period under way to it from the one before (its first
    /// matrix and its step per frame).
    pub matrix_now: Option<Matrix>,
    pub ramp: Option<(Matrix, Matrix)>,
    /// The distortion effect's chain, for a buffer with it: `data` is then its processed copy.
    pub fx: Option<Box<super::dsfx::Chain>>,
    /// A stream whose samples another thread decodes ([`Feed`], `super::dshow`'s music): `data`
    /// has the stream's length, and holds its samples in `fed` (frames taken from the feed);
    /// what is read elsewhere is taken first, and waited for if it is not decoded yet.
    pub feed: Option<std::sync::Arc<Feed>>,
    pub fed: std::ops::Range<usize>,
}

/// The most frames a fed voice takes from its [`Feed`] at a time (about 1.4 s at 48000 Hz).
const TAKE: usize = 1 << 16;

/// A stream's samples while another thread decodes them (`super::dshow`'s music, which Windows'
/// MP3 Decoder DMO decodes while its graph runs): room for all of its frames (`frame_bytes`
/// each), the runs of them decoded so far, and the frame a reader is waiting for. A reader that
/// needs frames not decoded yet asks for them and waits until they are ([`Feed::take`]); the
/// decoder decodes them next, so what is heard is always the stream's own samples.
#[derive(Debug, Default)]
pub struct Feed {
    frames: usize,
    frame_bytes: usize,
    state: std::sync::Mutex<Fed>,
    changed: std::sync::Condvar,
}

#[derive(Debug, Default)]
struct Fed {
    data: Vec<u8>,
    /// The runs of frames decoded, in order and apart.
    runs: Vec<std::ops::Range<usize>>,
    /// The frame to decode next: one a reader waits for, or where the stream was sent.
    wanted: Option<usize>,
    /// The decoder waits before it starts (the tests' switch, [`Feed::hold`]).
    held: bool,
    /// Nothing holds the samples any more: the decoder stops.
    let_go: bool,
    /// The decoder stopped (all of it decoded, let go, or failed).
    ended: bool,
}

impl Feed {
    /// Room for `frames` frames of `frame_bytes` bytes, none of them decoded.
    pub fn new(frames: usize, frame_bytes: usize) -> Feed {
        Feed {
            frames,
            frame_bytes,
            state: std::sync::Mutex::new(Fed {
                data: vec![0; frames * frame_bytes],
                ..Fed::default()
            }),
            changed: std::sync::Condvar::new(),
        }
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, Fed> {
        // A decoder that failed passes its panic on elsewhere; the samples stay usable.
        self.state.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn wait<'a>(&self, f: std::sync::MutexGuard<'a, Fed>) -> std::sync::MutexGuard<'a, Fed> {
        self.changed.wait(f).unwrap_or_else(|e| e.into_inner())
    }

    /// The stream's frames.
    pub fn frames(&self) -> usize {
        self.frames
    }

    /// Bytes a frame (all its channels).
    pub fn frame_bytes(&self) -> usize {
        self.frame_bytes
    }

    /// Holds the decoder at its start ([`Feed::started`]) until [`Feed::start`].
    pub fn hold(&self) {
        self.lock().held = true;
    }

    /// Lets a held decoder start.
    pub fn start(&self) {
        self.lock().held = false;
        self.changed.notify_all();
    }

    /// The decoder's start: waits while it is held; false when the samples were let go.
    pub fn started(&self) -> bool {
        let mut f = self.lock();
        while f.held && !f.let_go {
            f = self.wait(f);
        }
        !f.let_go
    }

    /// Nothing holds the samples any more (the graph was let go): the decoder stops.
    pub fn let_go(&self) {
        self.lock().let_go = true;
        self.changed.notify_all();
    }

    /// Whether the samples were let go.
    pub fn is_let_go(&self) -> bool {
        self.lock().let_go
    }

    /// The decoder gives the samples of frames `at..` (`bytes`, whole frames).
    pub fn put(&self, at: usize, bytes: &[u8]) {
        let n = (bytes.len() / self.frame_bytes).min(self.frames.saturating_sub(at));
        if n == 0 {
            return;
        }
        let mut f = self.lock();
        let from = at * self.frame_bytes;
        f.data[from..from + n * self.frame_bytes].copy_from_slice(&bytes[..n * self.frame_bytes]);
        let runs = &mut f.runs;
        // The runs that touch the new one become one with it.
        let mut new = at..at + n;
        let first = runs.partition_point(|r| r.end < new.start);
        let mut last = first;
        while last < runs.len() && runs[last].start <= new.end {
            new = new.start.min(runs[last].start)..new.end.max(runs[last].end);
            last += 1;
        }
        runs.splice(first..last, [new]);
        drop(f);
        self.changed.notify_all();
    }

    /// The decoder takes the frame to decode next, if one was asked for.
    pub fn wanted(&self) -> Option<usize> {
        self.lock().wanted.take()
    }

    /// The decoder stopped: readers no longer wait.
    pub fn end(&self) {
        self.lock().ended = true;
        self.changed.notify_all();
    }

    /// The stream goes on from frame `at` (a `Run` or a seek there): the decoder decodes there
    /// next if it has not yet.
    pub fn want(&self, at: usize) {
        self.lock().wanted = Some(at);
    }

    /// The runs of frames decoded so far.
    pub fn runs(&self) -> Vec<std::ops::Range<usize>> {
        self.lock().runs.clone()
    }

    /// Whether frame `at` is decoded.
    pub fn decoded(&self, at: usize) -> bool {
        self.lock().runs.iter().any(|r| r.contains(&at))
    }

    /// Frames `at..` as far as they are decoded (at most `most` of them) copied to the same
    /// place in `to`, which has the stream's length; if frame `at` is not decoded yet, asked for
    /// and waited for first. Answers the frames copied: none when the decoder stopped without
    /// it (it failed; its panic goes on to the game's next call on the graph, `super::dshow`).
    pub fn take(&self, at: usize, to: &mut [u8], most: usize) -> std::ops::Range<usize> {
        if at >= self.frames {
            return at..at;
        }
        let mut f = self.lock();
        loop {
            let i = f.runs.partition_point(|r| r.end <= at);
            if let Some(run) = f.runs.get(i).filter(|r| r.start <= at) {
                let end = run.end.min(at.saturating_add(most));
                let bytes = at * self.frame_bytes..end * self.frame_bytes;
                to[bytes.clone()].copy_from_slice(&f.data[bytes]);
                return at..end;
            }
            if f.ended {
                return at..at;
            }
            f.wanted = Some(at);
            f = self.wait(f);
        }
    }
}

impl Voice {
    /// A voice of `data` that is not playing, with volume, pan and frequency at their defaults.
    pub fn new(data: Vec<u8>, channels: u16, bits: u16) -> Voice {
        Voice {
            data,
            channels,
            bits,
            volume: 0,
            pan: 0,
            looping: false,
            position: None,
            rate: 0,
            device: 0,
            apl: false,
            converter: None,
            spatial: None,
            stream: false,
            matrix_now: None,
            ramp: None,
            fx: None,
            feed: None,
            fed: 0..0,
        }
    }

    /// A voice of the 16-bit stream `feed` decodes, not playing.
    pub fn fed_by(feed: std::sync::Arc<Feed>, channels: u16) -> Voice {
        let mut v = Voice::new(vec![0; feed.frames() * feed.frame_bytes()], channels, 16);
        v.feed = Some(feed);
        v
    }

    fn frames(&self) -> usize {
        self.data.len() / (usize::from(self.channels) * usize::from(self.bits) / 8)
    }

    /// Plays from frame `at`: a new converter (DirectSound connects the buffer anew).
    pub fn start(&mut self, at: usize) {
        self.position = Some(at);
        self.converter = None;
        self.matrix_now = None;
        self.ramp = None;
    }

    /// A playing voice goes on from frame `at` (`SetCurrentPosition`, measured with
    /// `DSMIX_SETPOS`: every capture sample for sample): what was converted already is heard
    /// first, then the converter, kept with all it holds, is handed `at` and the frames after it.
    pub fn move_to(&mut self, at: usize) {
        if let Some(c) = self.converter.as_mut() {
            // The next frame handed is `origin + base + fed`: `at`.
            c.origin = at;
            c.base = 0u64.wrapping_sub(c.converter.fed());
            c.ending = false;
        }
        self.position = Some(at);
    }

    /// A playing voice is connected again (the device's layout locked: DirectSound disconnects
    /// every buffer and connects it again with its play state, `10053984`). DirectSound mixes
    /// whole periods into each packet, so what its converter gave was all sent before the stream
    /// closed and the buffer goes on at the frame after those it was handed (measured,
    /// `k_lock_2d_then_3d`: nothing skipped or repeated). The output here asks for frames that
    /// need not end on a period: what the converter gave and the output has not taken yet is
    /// heard first, then a new converter (the one the device chooses now) goes on from the frame
    /// after those the old one was handed, its first period taking its matrix as it is.
    pub fn reconnect(&mut self) {
        if let Some(c) = self.converter.as_mut() {
            c.restart = true;
        }
        self.matrix_now = None;
        self.ramp = None;
    }

    /// Source frames per output frame.
    pub fn step(&self) -> f64 {
        if self.rate == 0 || self.device == 0 {
            1.0
        } else {
            f64::from(self.rate) / f64::from(self.device)
        }
    }

    /// Whether the voice is on the exact path: no device rate given (the tests' voices).
    pub fn exact(&self) -> bool {
        self.device == 0
    }

    /// The left and right multipliers on two channels: the 3D stage's for a 3D buffer, else the
    /// volume and pan's.
    pub fn gains(&self) -> (f32, f32) {
        self.spatial
            .map_or_else(|| channel_gains(self.volume, self.pan), |g| (g[0], g[1]))
    }

    /// The voice's matrix on a device of `place` (`10057d90` for a 2D buffer, `10057be0` for a
    /// 3D one: each device channel's multiplier, the same for both inputs of a stereo buffer,
    /// which DirectSound 8 does not make 3D).
    pub fn matrix(&self, place: &Place) -> Matrix {
        match self.spatial {
            Some(g) => g.map(|x| [x, x]),
            None => {
                let default = if self.channels == 1 {
                    &place.mono
                } else {
                    &place.stereo
                };
                super::speakers::matrix_2d(default, place.layout, self.volume, self.pan)
            }
        }
    }
}

/// For a fed voice ([`Voice::feed`], its parts): makes frame `at` of `data` the stream's own,
/// taking it from the feed with those after it, and waiting for it if it is not decoded yet.
fn take_fed(
    feed: &Option<std::sync::Arc<Feed>>,
    fed: &mut std::ops::Range<usize>,
    data: &mut [u8],
    at: usize,
) {
    if let Some(feed) = feed {
        if !fed.contains(&at) {
            *fed = feed.take(at, data, TAKE);
        }
    }
}

/// Adds `voices` into `out` (interleaved stereo, `out.len() / 2` frames). A voice with no device
/// rate (the tests' voices) is on the exact path, one frame per output frame; every other goes
/// through DirectSound's converter (`super::resampler`, [`Converted`]) in 10 ms periods, the
/// first one passing the samples through at the device's rate. Each voice's channels are
/// multiplied by [`Voice::gains`] (after the converter, measured). A voice with the distortion
/// effect has its processed copy brought ahead of what this call reads first
/// ([`super::dsfx::Chain::keep_ahead`]). A non-looping voice stops at its end; a voice whose
/// converter cannot be made (another build of `RESAMPLEDMO.DLL`) is not heard. `voices` come
/// newest first (the measured order of the sum, module documentation).
///
/// A fed voice ([`Voice::feed`]) reads only frames its feed has decoded: one it reads that is
/// not decoded yet is asked for and waited for ([`Feed::take`]), the decoder going there next
/// (`super::dshow`, which decodes it bit for bit as from the stream's start). Host code: on
/// Windows the graph's renderer plays what its decoder has given (its position moves from 36 to
/// 58 ms after `Run`, `super::dshow`); the wait here, only where a stream plays from a place
/// not decoded yet, lasts while the decoder decodes that place and the few frames before it.
pub fn render(voices: &mut [&mut Voice], out: &mut [f32]) {
    for v in voices.iter_mut() {
        render_voice(v, out);
    }
}

/// One voice of [`render`] added into `out` (each voice's sum is its own: rendering the voices
/// one after another in the same order is the same mix).
pub fn render_voice(v: &mut Voice, out: &mut [f32]) {
    let (gl, gr) = v.gains();
    render_frames(v, out, 2, |frame, l, r, _, _| {
        frame[0] += if gl == 1.0 { l } else { l * gl };
        frame[1] += if gr == 1.0 { r } else { r * gr };
    });
}

/// A device's layout and the default matrices of its mono and stereo buffers
/// (`super::speakers::default_matrix`, made once per layout).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Place {
    pub layout: Layout,
    pub mono: Matrix,
    pub stereo: Matrix,
}

impl Default for Place {
    /// Two channels.
    fn default() -> Place {
        Place::new(Layout::STEREO).expect("the two-channel matrices")
    }
}

impl Place {
    /// `None` when the DLL cannot make the default matrices for `layout`.
    pub fn new(layout: Layout) -> Option<Place> {
        Some(Place {
            layout,
            mono: default_matrix(1, FRONT_CENTER, layout).ok()?,
            stereo: default_matrix(2, FRONT_LEFT | FRONT_RIGHT, layout).ok()?,
        })
    }
}

/// The frames over which DirectSound's general kernel moves a voice to a new matrix at a device
/// rate of `rate` (`10062b60`: `trunc(f32(rate) * 4) / 1000`, 4 ms: 192 at 48000 Hz), at most a
/// period's `period` frames.
pub fn ramp_frames(rate: u32, period: usize) -> usize {
    (((rate as f32 * 4.0) as i64 / 1000) as usize).min(period)
}

/// One voice added into `out` on a device of `place` (interleaved, the layout's channels a
/// frame); answers how many frames of `out` it reached. On two channels [`render_voice`] (the
/// measured stereo kernels, gains changed at once). On any other layout DirectSound's general
/// kernel (`10065690`), measured on 8 channels (`DSMIX_SURROUND` as `FalloutNV.exe`,
/// 2026-11-03): for each device channel `acc = in[0] * m[0]`, then `acc = acc + in[1] * m[1]`
/// for a stereo buffer, in `f32`, with the voice's [`Voice::matrix`]; the first voice of the
/// period writes `acc` and the others add it to what is there (`10062b60`; here: the frames
/// before `covered`, reached by a voice before it, are added to), so a channel the first voice
/// does not reach holds `in * 0`, -0 for a negative sample. A new matrix is reached at the start
/// of the voice's next period, over its first [`ramp_frames`] frames: frame `n` of the period
/// takes `f32(f32(f32(n) * step) + old)`, `step = f32(f32(new - old) / f32(N))`; the first period
/// after the voice is connected (played, or the device's layout locked) takes its matrix as it
/// is. A voice on the exact path (the tests', no periods) takes its matrix at once.
pub fn render_voice_on(v: &mut Voice, out: &mut [f32], place: &Place, covered: usize) -> usize {
    if place.layout == Layout::STEREO {
        render_voice(v, out);
        return out.len() / 2;
    }
    let target = v.matrix(place);
    let width = usize::from(place.layout.channels);
    let two = v.channels == 2;
    let n = ramp_frames(v.device, (v.device / 100) as usize);
    let (mut now, mut ramp) = (v.matrix_now, v.ramp);
    let mut reached = 0;
    render_frames(v, out, width, |frame, l, r, i, k| {
        let along = match k {
            Some(0) => {
                // A new period: a matrix set since the last one is ramped to.
                ramp = match now {
                    Some(old) if old != target => {
                        let mut step = [[0f32; 2]; MAX_CHANNELS];
                        for (s, (o, t)) in step.iter_mut().zip(old.iter().zip(target.iter())) {
                            *s = [(t[0] - o[0]) / n as f32, (t[1] - o[1]) / n as f32];
                        }
                        Some((old, step))
                    }
                    _ => None,
                };
                now = Some(target);
                ramp.map(|r| (r, 0))
            }
            Some(k) if k < n => ramp.map(|r| (r, k)),
            Some(_) => None,
            None => {
                now = Some(target);
                None
            }
        };
        // The period's matrix (a change made during it waits for the next one).
        let m = *now.get_or_insert(target);
        let write = i >= covered;
        for (o, x) in frame.iter_mut().enumerate() {
            let (g0, g1) = match along {
                Some(((old, step), k)) => {
                    let k = k as f32;
                    (k * step[o][0] + old[o][0], k * step[o][1] + old[o][1])
                }
                None => (m[o][0], m[o][1]),
            };
            let mut acc = l * g0;
            if two {
                acc += r * g1;
            }
            *x = if write { acc } else { acc + *x };
        }
        reached = i + 1;
    });
    (v.matrix_now, v.ramp) = (now, ramp);
    reached
}

/// Hands `put` each frame the voice gives (its left and right; a mono voice's sample twice) with
/// the frame of `out` (`width` channels) it goes to, that frame's index in `out`, and its index in
/// the voice's 10 ms period (`None` on the exact path, which has no periods).
fn render_frames(
    v: &mut Voice,
    out: &mut [f32],
    width: usize,
    put: impl FnMut(&mut [f32], f32, f32, usize, Option<usize>),
) {
    let Some(at) = v.position else {
        return;
    };
    if v.fx.is_some() {
        // What this call reads: its frames at the voice's step, a converter's period ahead,
        // and the filter's span.
        let period = (v.device / 100) as usize;
        let ahead = ((out.len() / width + 2 * period) as f64 * v.step()).ceil() as usize + 160;
        if let Some(fx) = v.fx.as_mut() {
            fx.keep_ahead(&mut v.data, at, ahead, v.looping);
        }
    }
    if v.exact() {
        render_exact(v, out, width, put);
    } else if converted(v) {
        render_converted(v, out, width, put);
    } else {
        v.position = None;
    }
}

/// A voice's converter and what it gave that is not mixed yet.
#[derive(Debug, Clone)]
pub struct Converted {
    converter: super::resampler::Converter,
    /// The frame it started from, and the frames earlier converters were handed (DirectSound
    /// replaces the first converter by the second where the buffer is).
    origin: usize,
    base: u64,
    /// The frequency it converts.
    rate: u32,
    held: std::collections::VecDeque<(f32, f32)>,
    /// The buffer's end was reached: no period after the held frames.
    ending: bool,
    /// The voice was connected again ([`Voice::reconnect`]): after the held frames a new
    /// converter goes on from the frame after those this one was handed.
    restart: bool,
    /// A period's output by channel, kept from one period to the next (emptied before each,
    /// so a period allocates nothing once it has grown).
    got: Vec<Vec<f32>>,
}

/// Makes the voice's converter if it has none: the second one when the device has turned it on,
/// else the first one. False when it cannot be made.
fn converted(v: &mut Voice) -> bool {
    use super::resampler::{Apl, Converter};
    let Some(at) = v.position else { return false };
    let (rate, device, channels, lanes) = (v.rate, v.device, usize::from(v.channels), v.lanes());
    if let Some(c) = v.converter.as_mut() {
        if v.apl && matches!(c.converter, Converter::Dmo(_)) {
            // The device turned on its second converter: a new one where the buffer is.
            c.base = c.base.wrapping_add(c.converter.fed());
            c.converter = Converter::Apl(Apl::new(rate, device, channels, lanes));
            c.rate = rate;
        }
        return true;
    }
    let Some(converter) = new_converter(v) else {
        return false;
    };
    v.converter = Some(Box::new(Converted {
        converter,
        origin: at,
        base: 0,
        rate,
        held: Default::default(),
        ending: false,
        restart: false,
        got: Vec::new(),
    }));
    true
}

/// The converter the device gives the voice now: the second one when it has turned it on, else
/// the first one (`None` when that cannot be made). Where the first one's tables are not found
/// (a build of `RESAMPLEDMO.DLL` laid out unlike any read so far, or none) a voice at another rate
/// takes the second one, which is `dsound.dll`'s own and needs no tables, so it is heard: not the
/// same samples as DirectSound's (`dsound::unheard` names it once on stderr).
fn new_converter(v: &Voice) -> Option<super::resampler::Converter> {
    use super::resampler::{tables, Apl, Converter, Dmo};
    let (rate, device, channels) = (v.rate, v.device, usize::from(v.channels));
    Some(if v.apl || (rate != device && tables().is_none()) {
        Converter::Apl(Apl::new(rate, device, channels, v.lanes()))
    } else {
        Converter::Dmo(Box::new(Dmo::new(rate, device, channels)?))
    })
}

impl Voice {
    /// The second converter's four-lane kernel is the 16-bit mono one (`dsound` `10066219`).
    fn lanes(&self) -> bool {
        self.channels == 1 && self.bits == 16
    }
}

fn render_converted(
    v: &mut Voice,
    out: &mut [f32],
    width: usize,
    mut put: impl FnMut(&mut [f32], f32, f32, usize, Option<usize>),
) {
    let frames = v.frames();
    let period = (v.device / 100) as usize;
    let (channels, looping) = (usize::from(v.channels), v.looping);
    let Some(mut c) = v.converter.take() else {
        return;
    };
    let mut ended = false;
    for (i, frame) in out.chunks_mut(width).enumerate() {
        if c.held.is_empty() {
            if c.ending || frames == 0 || period == 0 {
                ended = true;
                break;
            }
            if c.restart {
                // Connected again ([`Voice::reconnect`]): a new converter from the frame after
                // those the old one was handed.
                let Some(converter) = new_converter(v) else {
                    ended = true;
                    break;
                };
                c.converter = converter;
                c.origin = v.position.unwrap_or(0);
                c.base = 0;
                c.rate = v.rate;
                c.restart = false;
            }
            if c.rate != v.rate {
                c.converter.retune(v.rate, v.device);
                c.rate = v.rate;
            }
            let (bits, origin, base) = (v.bits, c.origin, c.base);
            let (data, feed, fed) = (&mut v.data, &v.feed, &mut v.fed);
            let mut input = |k: u64, f: &mut [f32]| {
                let at = (origin as u64).wrapping_add(base).wrapping_add(k);
                let at = if looping {
                    Some((at % frames as u64) as usize)
                } else {
                    (at < frames as u64).then_some(at as usize)
                };
                if let Some(at) = at {
                    take_fed(feed, fed, data, at);
                }
                for (ch, x) in f.iter_mut().enumerate() {
                    *x = at.map_or(0.0, |at| sample(data, bits, at * channels + ch));
                }
            };
            let mut got = std::mem::take(&mut c.got);
            got.resize_with(channels, Vec::new);
            for g in &mut got {
                g.clear();
            }
            c.converter.period(period, &mut input, &mut got);
            for j in 0..period {
                let l = got[0][j];
                c.held
                    .push_back((l, if channels == 2 { got[1][j] } else { l }));
            }
            c.got = got;
            let fed = c.base.wrapping_add(c.converter.fed());
            let next = (origin as u64).wrapping_add(fed);
            if !looping && next >= frames as u64 {
                c.ending = true;
            }
            v.position = Some(if looping {
                (next % frames as u64) as usize
            } else {
                next.min(frames as u64) as usize
            });
        }
        // The frame's place in its period; frames an earlier device's longer period left (a
        // voice connected again at a lower rate, [`Voice::reconnect`]) count from 0.
        let k = period.saturating_sub(c.held.len());
        let (l, r) = c.held.pop_front().expect("a converted frame");
        put(frame, l, r, i, Some(k));
    }
    if ended || (c.ending && c.held.is_empty()) {
        v.position = None;
    } else {
        v.converter = Some(c);
    }
}

fn render_exact(
    v: &mut Voice,
    out: &mut [f32],
    width: usize,
    mut put: impl FnMut(&mut [f32], f32, f32, usize, Option<usize>),
) {
    let Some(mut at) = v.position else { return };
    let frames = v.frames();
    for (i, frame) in out.chunks_mut(width).enumerate() {
        if at >= frames {
            if v.looping && frames > 0 {
                at = 0;
            } else {
                break;
            }
        }
        take_fed(&v.feed, &mut v.fed, &mut v.data, at);
        let (l, r) = if v.channels == 1 {
            let s = sample(&v.data, v.bits, at);
            (s, s)
        } else {
            (
                sample(&v.data, v.bits, 2 * at),
                sample(&v.data, v.bits, 2 * at + 1),
            )
        };
        put(frame, l, r, i, None);
        at += 1;
    }
    v.position = match (at >= frames, v.looping) {
        (false, _) => Some(at),
        (true, true) => Some(0),
        (true, false) => None,
    };
}

#[cfg(test)]
mod tests;
