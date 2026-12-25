//! The frame-rate counter: a small readout in the top-right corner of the game's window, the
//! port's own (not the game's), off until the player presses F11 or `Fallout.ini`'s
//! `[nv-rs Display] bShowFrameRate=1` turns it on from the start ([`show`]).
//!
//! It shows two lines: the frames a second averaged over about half a second, and the longest
//! time between two frames in about the last second ("max 9.3 ms": a stutter shows there even
//! when the average is high). It counts the frames the window was given: the time is taken on
//! the queue thread right after each frame's `present` returns, where the frame reaches the swap
//! chain ([`Meter`]), not when the game's loop turns or the render thread hands the frame on.
//!
//! It is drawn by the wgpu backend into the window's frame after the game's frame is in it and
//! after the window's capture is taken, just before the present ([`Overlay`]): it is never in the
//! back buffer, so never in an F12 report's picture, an `NV_SHOT` capture of the game's frame or
//! of the window's (`wgpu-window-N.bmp`), nor in anything the comparison tools read. Only a
//! backend on the game's window draws it (offscreen ones never do), and the real Direct3D 9
//! fallback has none.
//!
//! Off, a present costs one atomic read and a branch: nothing is measured, made or written. On,
//! each present takes one timestamp under an uncontended lock and draws one instanced quad list
//! from buffers made once; the text and its quads are made again about four times a second.

use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::time::{Duration, Instant};

/// Whether the counter shows ([`show`], [`window_key`]).
static SHOWN: AtomicBool = AtomicBool::new(false);

/// Shows or hides the counter: the run's default (`Fallout.ini`'s `bShowFrameRate`), set by the
/// host before the game starts.
pub fn show(on: bool) {
    SHOWN.store(on, Ordering::Relaxed);
}

/// Whether the counter shows now.
pub fn shown() -> bool {
    SHOWN.load(Ordering::Relaxed)
}

/// Whether a wgpu device draws the game's window, so the counter can show: set by the device that
/// owns the window ([`window_device`]). Without one (the real Direct3D 9 fallback, offscreen
/// runs) F11 is the game's like any key ([`window_key`]).
static WINDOW_DEVICES: AtomicUsize = AtomicUsize::new(0);

/// A wgpu device on the game's window was made (`true`) or dropped (`false`): counted, as a
/// device made again (a new device before the old one is dropped) keeps the counter.
pub(crate) fn window_device(made: bool) {
    if made {
        WINDOW_DEVICES.fetch_add(1, Ordering::Relaxed);
    } else if WINDOW_DEVICES.load(Ordering::Relaxed) > 0 {
        // Devices are made and dropped on the render thread, one at a time.
        WINDOW_DEVICES.fetch_sub(1, Ordering::Relaxed);
    }
}

/// As if a wgpu device drew the game's window (`true`) or none did (tests).
#[doc(hidden)]
pub fn set_window_device(on: bool) {
    WINDOW_DEVICES.store(usize::from(on), Ordering::Relaxed);
}

/// The window was activated, the display changed or the machine woke (`crate::window_changed`):
/// the time until the next frame is no frame's, as after a minimised window gave none
/// ([`Meter::no_frame`]).
static GAP: AtomicBool = AtomicBool::new(false);

pub(crate) fn gap() {
    GAP.store(true, Ordering::Relaxed);
}

/// Whether a gap ([`gap`]) came since the last call.
pub(crate) fn take_gap() -> bool {
    GAP.swap(false, Ordering::Relaxed)
}

/// `VK_F11`: the counter's key. The game has no default use for it (its quick save and load are
/// F5 and F9, the Pip-Boy's pages F1 to F3), and Windows does not take it as it takes F10.
pub const KEY: usize = 0x7a;

/// `WM_KEYDOWN`, `WM_KEYUP`, `WM_SYSKEYDOWN`, `WM_SYSKEYUP`.
const KEY_MESSAGES: [u32; 4] = [0x100, 0x101, 0x104, 0x105];

/// A key message of the game's window (`message`, `wparam`, `lparam` as the window procedure
/// gets them; `shift`: a Shift key is held): true when it is the counter's key, which then goes no
/// further (the game never sees it go down or up). Its first press toggles the counter, or with
/// Shift switches the new lighting ([`key`]); the repeats Windows sends while it is held (bit 30 of
/// `lparam`, the key was already down) and its release change nothing. While no wgpu device draws
/// the game's window ([`window_device`]: the real Direct3D 9 fallback has no counter) F11 is not
/// taken: false, and it reaches the game.
pub fn window_key(message: u32, wparam: usize, lparam: isize, shift: bool) -> bool {
    if wparam != KEY || !KEY_MESSAGES.contains(&message) {
        return false;
    }
    let down = message == 0x100 || message == 0x104;
    key(down, lparam & (1 << 30) != 0, shift)
}

/// The counter's key (F11) went down (`repeat`: again while held) or up, from any window layer
/// (the Win32 window's messages through [`window_key`], another layer's key events by its own
/// key codes), `shift` while a Shift key is held: true when it is taken, and so goes no further.
/// Its first press toggles the counter; with Shift, while the new lighting can be switched
/// (`crate::scene_light::switch_key`), it switches the new lighting instead (F11 is the port's
/// key either way, so Shift+F11 takes nothing more from the game or from mods). Repeats and the
/// release change nothing. While no wgpu device draws the game's window ([`window_device`]) it is
/// not taken: false, and it reaches the game.
pub fn key(down: bool, repeat: bool, shift: bool) -> bool {
    if WINDOW_DEVICES.load(Ordering::Relaxed) == 0 {
        return false;
    }
    if down && !repeat && !(shift && crate::scene_light::switch_key().is_some()) {
        SHOWN.fetch_xor(true, Ordering::Relaxed);
    }
    true
}

/// How often the numbers are made again; the average is over the last two such periods, the
/// slowest frame over the last four.
const PERIOD: Duration = Duration::from_millis(250);
const AVERAGED: usize = 2;
const KEPT: usize = 4;

/// One period's frames: how many, their time in all, the longest.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Period {
    frames: u32,
    time: Duration,
    longest: Duration,
}

/// What the counter shows: frames a second (whole) and the slowest frame in tenths of a
/// millisecond.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Readout {
    pub fps: u32,
    pub slowest_tenths_ms: u32,
}

/// The presented frames' times: no allocation, a fixed amount of work per frame.
#[derive(Debug, Default)]
pub struct Meter {
    last: Option<Instant>,
    open: Period,
    /// The closed periods, newest at `at - 1` (a ring), `filled` of them.
    done: [Period; KEPT],
    at: usize,
    filled: usize,
    readout: Option<Readout>,
    /// Counts the readouts made: the drawing makes its text again when this changes.
    generation: u64,
    /// Counts the presents timed, kept through a reset (tests: none while the counter is off).
    presents: u64,
}

impl Meter {
    /// A frame reached the swap chain at `now`.
    pub fn presented(&mut self, now: Instant) {
        self.presents += 1;
        if let Some(last) = self.last {
            self.frame(now.saturating_duration_since(last));
        }
        self.last = Some(now);
    }

    /// A frame `time` after the one before.
    pub fn frame(&mut self, time: Duration) {
        let p = &mut self.open;
        p.frames += 1;
        p.time += time;
        p.longest = p.longest.max(time);
        if p.time < PERIOD {
            return;
        }
        self.done[self.at] = std::mem::take(&mut self.open);
        self.at = (self.at + 1) % KEPT;
        self.filled = (self.filled + 1).min(KEPT);
        let newest =
            |n: usize| (1..=n.min(self.filled)).map(|i| self.done[(self.at + KEPT - i) % KEPT]);
        let (frames, nanos) = newest(AVERAGED).fold((0u128, 0u128), |(f, t), p| {
            (f + u128::from(p.frames), t + p.time.as_nanos())
        });
        let longest = newest(KEPT).map(|p| p.longest).max().unwrap_or_default();
        // Rounded to the nearest, halves up.
        let fps = (frames * 2_000_000_000 + nanos) / (2 * nanos.max(1));
        let tenths = (longest.as_nanos() + 50_000) / 100_000;
        self.readout = Some(Readout {
            fps: fps.min(99_999) as u32,
            slowest_tenths_ms: tenths.min(99_999) as u32,
        });
        self.generation += 1;
    }

    /// Everything forgotten: the counter was just turned on, and the time since the last frame
    /// it saw is not a frame's.
    pub fn reset(&mut self) {
        let generation = self.generation + 1;
        *self = Meter {
            generation,
            presents: self.presents,
            ..Meter::default()
        };
    }

    /// The window took no frame (minimised, sized to nothing, lost) or was away ([`gap`]): the
    /// next present only starts the clock, so the time away is not shown as a slow frame. A frame
    /// the game itself was slow to give (a load, a stall) still counts in full: the player saw it.
    pub fn no_frame(&mut self) {
        self.last = None;
    }

    /// The presents timed so far (tests).
    pub fn presents(&self) -> u64 {
        self.presents
    }

    /// The numbers to show (none until the first period ends) and their generation.
    pub fn readout(&self) -> (Option<Readout>, u64) {
        (self.readout, self.generation)
    }
}

/// One line of the readout, made without allocating.
#[derive(Clone, Copy, Default)]
pub struct Line {
    bytes: [u8; 16],
    len: usize,
}

impl Line {
    pub fn as_str(&self) -> &str {
        std::str::from_utf8(&self.bytes[..self.len]).unwrap_or("")
    }
}

impl std::fmt::Write for Line {
    fn write_str(&mut self, s: &str) -> std::fmt::Result {
        let end = self.len + s.len();
        if end > self.bytes.len() {
            return Err(std::fmt::Error);
        }
        self.bytes[self.len..end].copy_from_slice(s.as_bytes());
        self.len = end;
        Ok(())
    }
}

/// The readout's two lines: "144 fps" and "max 9.3 ms".
pub fn lines(r: Readout) -> [Line; 2] {
    use std::fmt::Write;
    let (mut a, mut b) = (Line::default(), Line::default());
    let _ = write!(a, "{} fps", r.fps);
    let t = r.slowest_tenths_ms;
    let _ = write!(b, "max {}.{} ms", t / 10, t % 10);
    [a, b]
}

/// The characters the readout uses, in the glyph strip's order (a space is drawn as nothing).
const GLYPHS: &str = "0123456789.fpsmax";

/// The most quads one readout takes: the plate and two lines of at most 16 characters.
const MAX_QUADS: usize = 1 + 2 * 16;
/// A quad: its rectangle in clip space (x, y, width, height), the glyph strip's part it shows
/// (u, v, width, height; u below 0: no texture, the plate), its colour.
const QUAD_FLOATS: usize = 12;
const QUAD_BYTES: usize = QUAD_FLOATS * 4;

/// The quads for `lines` in a `width` by `height` window with glyph cells `cell` (width, height
/// in pixels) of the strip: the dark plate, then each character right-aligned in the top-right
/// corner. Returns how many of `out` were written.
fn layout(
    lines: &[Line; 2],
    (width, height): (u32, u32),
    cell: (u32, u32),
    out: &mut [[f32; QUAD_FLOATS]; MAX_QUADS],
) -> usize {
    let (fw, fh) = (width.max(1) as f32, height.max(1) as f32);
    let (cw, ch) = (cell.0 as f32, cell.1 as f32);
    let count = GLYPHS.chars().count() as f32;
    let pad = (ch / 3.0).round();
    let margin = (ch / 2.0).round();
    let widest = lines.iter().map(|l| l.len).max().unwrap_or(0) as f32;
    let plate = [
        fw - margin - widest * cw - 2.0 * pad,
        margin,
        widest * cw + 2.0 * pad,
        2.0 * ch + 2.0 * pad,
    ];
    let clip = |[x, y, w, h]: [f32; 4]| {
        [
            x / fw * 2.0 - 1.0,
            1.0 - (y + h) / fh * 2.0,
            w / fw * 2.0,
            h / fh * 2.0,
        ]
    };
    let mut n = 0;
    let mut push = |rect: [f32; 4], uv: [f32; 4], colour: [f32; 4]| {
        let mut q = [0.0; QUAD_FLOATS];
        q[..4].copy_from_slice(&clip(rect));
        q[4..8].copy_from_slice(&uv);
        q[8..].copy_from_slice(&colour);
        out[n] = q;
        n += 1;
    };
    push(plate, [-1.0, 0.0, 0.0, 0.0], [0.0, 0.0, 0.0, 0.6]);
    for (row, line) in lines.iter().enumerate() {
        let right = fw - margin - pad;
        let y = margin + pad + row as f32 * ch;
        for (i, c) in line.as_str().chars().enumerate() {
            let Some(g) = GLYPHS.chars().position(|x| x == c) else {
                continue;
            };
            let x = right - (line.len - i) as f32 * cw;
            push(
                [x, y, cw, ch],
                [g as f32 / count, 0.0, 1.0 / count, 1.0],
                [1.0, 1.0, 0.9, 1.0],
            );
        }
    }
    n
}

/// The glyphs' height for a window `height` pixels high: about a 45th of it, from 14 to 48
/// pixels, whatever the game's own interface size.
pub(crate) fn glyph_height(height: u32) -> u32 {
    (height / 45).clamp(14, 48)
}

const SHADER: &str = "
struct Q { rect: vec4<f32>, uv: vec4<f32>, colour: vec4<f32> }
@group(0) @binding(0) var t: texture_2d<f32>;
@group(0) @binding(1) var s: sampler;
@group(0) @binding(2) var<storage, read> qs: array<Q>;
struct V {
    @builtin(position) p: vec4<f32>,
    @location(0) uv: vec2<f32>,
    @location(1) colour: vec4<f32>,
    @location(2) plate: f32,
}
@vertex fn vs(@builtin(vertex_index) i: u32, @builtin(instance_index) n: u32) -> V {
    let q = qs[n];
    let c = vec2<f32>(f32(i & 1u), f32((i >> 1u) & 1u));
    var v: V;
    v.p = vec4<f32>(q.rect.xy + c * q.rect.zw, 0.0, 1.0);
    v.uv = q.uv.xy + vec2<f32>(c.x, 1.0 - c.y) * q.uv.zw;
    v.colour = q.colour;
    v.plate = select(0.0, 1.0, q.uv.x < 0.0);
    return v;
}
@fragment fn fs(v: V) -> @location(0) vec4<f32> {
    let a = textureSample(t, s, v.uv).a;
    return vec4<f32>(v.colour.rgb, v.colour.a * mix(a, 1.0, v.plate));
}
";

/// The counter's drawing on one device and window format: its pipeline, the quads' buffer and
/// the glyph strip, made once (the strip again when the window's height changes its size).
pub(crate) struct Overlay {
    pipeline: wgpu::RenderPipeline,
    /// The window format the pipeline is made for.
    pub(crate) format: wgpu::TextureFormat,
    layout: wgpu::BindGroupLayout,
    sampler: wgpu::Sampler,
    quads: wgpu::Buffer,
    /// The glyph strip's height and cell, and the bind group on it.
    strip: Option<(u32, (u32, u32), wgpu::BindGroup)>,
    /// What the quads were last made for: the readout's generation and the window's size.
    made_for: Option<(u64, (u32, u32))>,
    count: u32,
    /// Times drawn (tests).
    pub(crate) drawn: u64,
    /// The notes, made ahead ([`Overlay::prepare_notes`]).
    notes: Option<Notes>,
}

/// How long a note shows after it is given ([`Overlay::draw_note`]: the new lighting's switch).
pub const NOTE_TIME: Duration = Duration::from_secs(3);

/// Whether a note given to show until `until` shows at `now`.
pub(crate) fn note_shows(until: std::time::Instant, now: std::time::Instant) -> bool {
    now < until
}

/// The notes' drawing, made ahead for one glyph height (on a thread of the device's, with the
/// overlay: no frame makes a texture or a bind group for a note): each text's image size and the
/// bind group on its image, its quads' buffer and the plate and text quads it was last written for
/// (the text, the window's size, whether the counter showed above it).
struct Notes {
    glyph: u32,
    texts: Vec<(&'static str, (u32, u32), wgpu::BindGroup)>,
    quads: wgpu::Buffer,
    written: Option<(&'static str, (u32, u32), bool)>,
}

/// A note's two quads in a `width` by `height` window: its dark plate and its text (`text`: the
/// text image's width and height in pixels), right-aligned with the counter's plate in the
/// top-right corner, glyphs `glyph` pixels high: in the counter's place, or under it while the
/// counter shows (`below`).
fn note_layout(
    text: (u32, u32),
    (width, height): (u32, u32),
    glyph: u32,
    below: bool,
) -> [[f32; QUAD_FLOATS]; 2] {
    let (fw, fh) = (width.max(1) as f32, height.max(1) as f32);
    let ch = glyph as f32;
    let (tw, th) = (text.0 as f32, text.1 as f32);
    let pad = (ch / 3.0).round();
    let margin = (ch / 2.0).round();
    // The counter's plate is two lines high with its padding; the note sits a padding under it.
    let top = if below {
        margin + 2.0 * ch + 3.0 * pad
    } else {
        margin
    };
    let clip = |[x, y, w, h]: [f32; 4]| {
        [
            x / fw * 2.0 - 1.0,
            1.0 - (y + h) / fh * 2.0,
            w / fw * 2.0,
            h / fh * 2.0,
        ]
    };
    let quad = |rect: [f32; 4], uv: [f32; 4], colour: [f32; 4]| {
        let mut q = [0.0; QUAD_FLOATS];
        q[..4].copy_from_slice(&clip(rect));
        q[4..8].copy_from_slice(&uv);
        q[8..].copy_from_slice(&colour);
        q
    };
    [
        quad(
            [
                fw - margin - tw - 2.0 * pad,
                top,
                tw + 2.0 * pad,
                th + 2.0 * pad,
            ],
            [-1.0, 0.0, 0.0, 0.0],
            [0.0, 0.0, 0.0, 0.6],
        ),
        quad(
            [fw - margin - pad - tw, top + pad, tw, th],
            [0.0, 0.0, 1.0, 1.0],
            [1.0, 1.0, 0.9, 1.0],
        ),
    ]
}

impl Overlay {
    /// The counter's drawing for the window format `format` (with the driver's `cache`, where
    /// there is one).
    pub(crate) fn new(
        device: &wgpu::Device,
        format: wgpu::TextureFormat,
        cache: Option<&wgpu::PipelineCache>,
    ) -> Overlay {
        use wgpu::ShaderStages as S;
        crate::made_here::pipeline();
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("frame rate"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: S::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: S::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 2,
                    visibility: S::VERTEX,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Storage { read_only: true },
                        has_dynamic_offset: false,
                        min_binding_size: std::num::NonZeroU64::new(QUAD_BYTES as u64),
                    },
                    count: None,
                },
            ],
        });
        let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("frame rate"),
            source: wgpu::ShaderSource::Wgsl(SHADER.into()),
        });
        let pl = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: None,
            bind_group_layouts: &[Some(&layout)],
            immediate_size: 0,
        });
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("frame rate"),
            layout: Some(&pl),
            vertex: wgpu::VertexState {
                module: &module,
                entry_point: Some("vs"),
                compilation_options: Default::default(),
                buffers: &[],
            },
            primitive: wgpu::PrimitiveState {
                topology: wgpu::PrimitiveTopology::TriangleStrip,
                ..Default::default()
            },
            depth_stencil: None,
            multisample: Default::default(),
            fragment: Some(wgpu::FragmentState {
                module: &module,
                entry_point: Some("fs"),
                compilation_options: Default::default(),
                targets: &[Some(wgpu::ColorTargetState {
                    format,
                    blend: Some(wgpu::BlendState::ALPHA_BLENDING),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
            }),
            multiview_mask: None,
            cache,
        });
        let quads = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("frame rate"),
            size: (MAX_QUADS * QUAD_BYTES) as u64,
            usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        Overlay {
            pipeline,
            format,
            layout,
            // Nearest: the glyphs are drawn at their own size.
            sampler: device.create_sampler(&wgpu::SamplerDescriptor::default()),
            quads,
            strip: None,
            made_for: None,
            count: 0,
            drawn: 0,
            notes: None,
        }
    }

    /// Makes the notes `texts` ahead for a window whose glyphs are `glyph` pixels high
    /// ([`glyph_height`]): each text drawn into an image (`crate::loading::text_image`, the
    /// counter's font), its texture and bind group, and their quads' buffer. On a thread of the
    /// device's, with the overlay ([`Overlay::new`]); a text no image can be made of is left out.
    pub(crate) fn prepare_notes(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        glyph: u32,
        texts: &[&'static str],
    ) {
        let quads = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("note"),
            size: (2 * QUAD_BYTES) as u64,
            usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let texts = texts
            .iter()
            .filter_map(|&text| {
                let (w, h, px) = crate::loading::text_image(text, glyph, ("Consolas", 700))?;
                crate::made_here::texture();
                let view = crate::loading::texture(device, queue, (w, h, &px));
                let group = device.create_bind_group(&wgpu::BindGroupDescriptor {
                    label: Some("note"),
                    layout: &self.layout,
                    entries: &[
                        wgpu::BindGroupEntry {
                            binding: 0,
                            resource: wgpu::BindingResource::TextureView(&view),
                        },
                        wgpu::BindGroupEntry {
                            binding: 1,
                            resource: wgpu::BindingResource::Sampler(&self.sampler),
                        },
                        wgpu::BindGroupEntry {
                            binding: 2,
                            resource: quads.as_entire_binding(),
                        },
                    ],
                });
                Some((text, (w, h), group))
            })
            .collect();
        self.notes = Some(Notes {
            glyph,
            texts,
            quads,
            written: None,
        });
    }

    /// The glyph height the notes were made for (none: not made).
    pub(crate) fn notes_glyph(&self) -> Option<u32> {
        self.notes.as_ref().map(|n| n.glyph)
    }

    /// Takes `other`'s notes (made ahead with another overlay of the same format).
    pub(crate) fn take_notes(&mut self, other: Overlay) {
        self.notes = other.notes;
    }

    /// Draws the note `text` into `target`, a `width` by `height` window frame that already holds
    /// the game's frame (and the counter, when it shows: `below`, the note goes under it), after
    /// everything recorded into `encoder` so far, from the notes made ahead
    /// ([`Overlay::prepare_notes`]); its quads written again only when the text, the window's size
    /// or the counter's showing changed. False when the notes were not made for this window's
    /// glyph height (nothing drawn: the device has them made).
    pub(crate) fn draw_note(
        &mut self,
        queue: &wgpu::Queue,
        encoder: &mut wgpu::CommandEncoder,
        target: &wgpu::TextureView,
        size: (u32, u32),
        text: &'static str,
        below: bool,
    ) -> bool {
        let glyph = glyph_height(size.1);
        let Some(notes) = self.notes.as_mut().filter(|n| n.glyph == glyph) else {
            return false;
        };
        let Some((_, image, group)) = notes.texts.iter().find(|(t, _, _)| *t == text) else {
            return true;
        };
        if notes.written != Some((text, size, below)) {
            notes.written = Some((text, size, below));
            let mut bytes = [0u8; 2 * QUAD_BYTES];
            let rects = note_layout(*image, size, glyph, below);
            for (b, v) in bytes.chunks_exact_mut(4).zip(rects.iter().flatten()) {
                b.copy_from_slice(&v.to_le_bytes());
            }
            d3d9_stream::hitch::timed(d3d9_stream::hitch::Call::WriteBuffer, || {
                queue.write_buffer(&notes.quads, 0, &bytes)
            });
        }
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("note"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: target,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Load,
                    store: wgpu::StoreOp::Store,
                },
            })],
            depth_stencil_attachment: None,
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        });
        pass.set_pipeline(&self.pipeline);
        pass.set_bind_group(0, group, &[]);
        pass.draw(0..4, 0..2);
        true
    }

    /// The glyph strip at `height` pixels: its cell and bind group, made when the height changed;
    /// none when Windows' GDI fails (other systems: the port's bitmap font, always drawn).
    fn strip(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        height: u32,
    ) -> Option<(u32, u32)> {
        if let Some((h, cell, _)) = &self.strip {
            if *h == height {
                return Some(*cell);
            }
        }
        self.strip = None;
        // Consolas (and the bitmap font off Windows): every glyph the same width, so the strip's
        // cells are equal.
        let (w, h, px) = crate::loading::text_image(GLYPHS, height, ("Consolas", 700))?;
        let n = GLYPHS.chars().count() as u32;
        let view = crate::loading::texture(device, queue, (w, h, &px));
        let group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("frame rate"),
            layout: &self.layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(&view),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::Sampler(&self.sampler),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: self.quads.as_entire_binding(),
                },
            ],
        });
        // The strip is drawn whole; each cell a whole number of pixels wide.
        let cell = (w / n, h);
        self.strip = Some((height, cell, group));
        self.made_for = None;
        Some(cell)
    }

    /// Draws `readout` (with its generation) into `target`, a `width` by `height` window frame
    /// that already holds the game's frame: after everything recorded into `encoder` so far.
    /// Nothing before the first readout. The quads are made again only when the readout or the
    /// window's size changed.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn draw(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        encoder: &mut wgpu::CommandEncoder,
        target: &wgpu::TextureView,
        size: (u32, u32),
        (readout, generation): (Option<Readout>, u64),
    ) {
        let Some(readout) = readout else { return };
        let Some(cell) = self.strip(device, queue, glyph_height(size.1)) else {
            return;
        };
        if self.made_for != Some((generation, size)) {
            let mut quads = [[0.0f32; QUAD_FLOATS]; MAX_QUADS];
            let n = layout(&lines(readout), size, cell, &mut quads);
            let mut bytes = [0u8; MAX_QUADS * QUAD_BYTES];
            for (b, v) in bytes.chunks_exact_mut(4).zip(quads.iter().flatten()) {
                b.copy_from_slice(&v.to_le_bytes());
            }
            d3d9_stream::hitch::timed(d3d9_stream::hitch::Call::WriteBuffer, || {
                queue.write_buffer(&self.quads, 0, &bytes[..n * QUAD_BYTES])
            });
            self.count = n as u32;
            self.made_for = Some((generation, size));
        }
        let Some((_, _, group)) = &self.strip else {
            return;
        };
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("frame rate"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: target,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Load,
                    store: wgpu::StoreOp::Store,
                },
            })],
            depth_stencil_attachment: None,
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        });
        pass.set_pipeline(&self.pipeline);
        pass.set_bind_group(0, group, &[]);
        pass.draw(0..4, 0..self.count);
        self.drawn += 1;
    }
}

#[cfg(test)]
mod tests;
