//! What a line of the hitch log says about one frame: its length, place and stages, the work
//! counted in it and the likely cause in plain words. It is given a [`Frame`] whose numbers are
//! already taken and gives text back. It reads no game memory, clock, file, variable or running
//! counter: `hitch_log` takes the numbers and writes the line.

use crate::hitch_detection::BIG_MS;
use engine_core::hitch::{Count, WaitKind};
use engine_core::stage_time::Column;

/// One frame's measures, what the line is made from.
#[derive(Clone, Debug, Default)]
pub struct Frame {
    pub ms: f64,
    pub typical: f64,
    pub frame: u64,
    pub secs: f64,
    pub after_load: bool,
    pub menu: bool,
    pub place: String,
    /// The stages (ms): update, before the draw, the draw before the world, the world draw, after
    /// it, Present (the swap's tail), after Present (main's waits for its threads included), the
    /// game's tail after `WaitForThreads`, the host's time between the last frame and this one.
    pub stages: Option<[f64; 9]>,
    pub game: Vec<u64>,
    pub stream: Vec<u64>,
    pub longest_wait: (u64, WaitKind, u32),
    pub largest_read: (u64, String),
    /// Who held the kernel lock in main's longest wait for it of 1 ms or more
    /// (`engine_core::hitch::LockHolder`).
    pub lock_holder: Option<engine_core::hitch::LockHolder>,
    /// Who owned the game critical section in main's longest wait for one of 1 ms or more.
    pub section_holder: Option<engine_core::hitch::LockHolder>,
    /// The interface's hibernating tiles at the frame's end (`Tile::iHibernatingTileCount`,
    /// `011f32d8`).
    pub hibernating: u32,
    /// The longest completed load task main ran (ns, its vtable).
    pub longest_task: (u64, u32),
    /// The render thread's and the queue thread's longest blocking call of the frame, with its time
    /// (ns) (`engine_platform::stream_hitch::take_longest`).
    pub longest_calls: [Option<(engine_platform::stream_hitch::Call, u64)>; 2],
    /// The game's frame tail split at its marks (`engine_core::stage_time::take_tail`): printed
    /// when the tail is [`TAIL_SPLIT_MS`] or more.
    pub tail: Option<engine_core::stage_time::Tail>,
    /// The host's time between the last frame and this one split at its marks
    /// (`engine_core::stage_time::take_host_gap`): printed when that time is [`TAIL_SPLIT_MS`] or
    /// more.
    pub host_gap: Option<engine_core::stage_time::HostGap>,
    pub left_out: u64,
    /// The longest of those left out (ms).
    pub longest_left_out: f64,
}

const STAGE_NAMES: [&str; 10] = [
    "update",
    "before draw",
    "culling and set-up",
    "world draw",
    "after world",
    "present",
    "after present",
    "frame tail",
    "host between frames",
    "unmeasured",
];

/// The index of the frame tail in [`STAGE_NAMES`].
const TAIL_STAGE: usize = 7;
/// The index of the host's time between frames in [`STAGE_NAMES`].
const HOST_STAGE: usize = 8;
/// A frame tail at least this long (ms) is split into its parts in the line.
pub const TAIL_SPLIT_MS: f64 = 2.0;

/// The frame tail's parts in words (`engine_core::stage_time::Tail`, the order main runs them):
/// each part's time; for the two task queues' drains, what each ran; for the free-list sort, the
/// pool and its free list's count.
fn tail_words(t: &engine_core::stage_time::Tail) -> String {
    use engine_core::stage_time::{DrainQueue, TailMark, TAIL_PART_NAMES};
    let mut parts = Vec::new();
    for (i, p) in t.parts.iter().enumerate() {
        let Some(ns) = p else { continue };
        let extra = if i == TailMark::AiQueue as usize {
            t.drains[DrainQueue::First as usize].map(|d| {
                let sync = t.havok_sync.map_or_else(String::new, |h| {
                    format!(
                        "; tag 0x04 is the physics results applied: {} actors' Havok sync {:.1} ms, {} nodes \
                         updated {:.1} ms, the cells' update {:.1} ms",
                        h.actors,
                        ms(h.actors_ns),
                        h.nodes,
                        ms(h.nodes_ns),
                        ms(h.cells_ns)
                    )
                });
                format!(" ({}{sync})", drain_words(&d))
            })
        } else if i == TailMark::QueueDrain as usize {
            t.drains[DrainQueue::Secondary as usize].map(|d| format!(" ({})", drain_words(&d)))
        } else if i == TailMark::TickOut as usize {
            t.tick.map(|(pool, free)| match free {
                Some(n) => format!(" (pool {pool}, {} in its free list)", thousands(n.into())),
                None => format!(" (pool {pool}: none in the table)"),
            })
        } else {
            None
        };
        parts.push(format!(
            "{} {:.1}{}",
            TAIL_PART_NAMES[i],
            ms(*ns),
            extra.unwrap_or_default()
        ));
    }
    let mut out = parts.join(", ");
    // Main's own processor clock over its part of the tail: little of it means main was pushed off
    // the processor (other threads or programs), not working.
    if let Some(share) = t.main_share {
        let span: u64 = t.parts[..=TailMark::IdleEnd as usize]
            .iter()
            .flatten()
            .sum();
        out += &format!(
            "; main was on the processor for {:.1} of the {:.1} ms to OnIdle's end",
            ms(span) * f64::from(share) / 1000.0,
            ms(span)
        );
    }
    out
}

/// A window message of the game's by its id: the ones the platform layer posts
/// (`engine_platform::window`) by name.
fn message_name(id: u32) -> String {
    match id {
        0x0006 => "WM_ACTIVATE".into(),
        0x0012 => "WM_QUIT".into(),
        0x0200 => "WM_MOUSEMOVE".into(),
        _ => format!("message {id:#06x}"),
    }
}

/// The host's time between two of main's frames in words (`engine_core::stage_time::HostGap`, the
/// order its parts come): each part's time; for the last, the game's window messages main ran in it
/// and the longest of them.
fn host_gap_words(g: &engine_core::stage_time::HostGap) -> String {
    use engine_core::stage_time::{HOST_MARKS, HOST_PART_NAMES};
    let mut parts = Vec::new();
    for (i, p) in g.parts.iter().enumerate() {
        let Some(ns) = p else { continue };
        let extra = if i == HOST_MARKS && g.messages > 0 {
            let longest = g.longest_message.map_or_else(String::new, |(id, ns)| {
                format!(", the longest {} {:.1} ms", message_name(id), ms(ns))
            });
            format!(
                " ({} messages run by the game's window procedure in {:.1} ms{longest})",
                g.messages,
                ms(g.messages_ns)
            )
        } else {
            String::new()
        };
        parts.push(format!("{} {:.1}{extra}", HOST_PART_NAMES[i], ms(*ns)));
    }
    parts.join(", ")
}

/// One frame's drains of a packed task queue in words: the tasks, the three kinds (the record's
/// tag) that took longest, the time outside the tasks (the pops, and the turns the loop took on an
/// empty queue while another thread's input to it was still open: main spinning).
fn drain_words(d: &engine_core::stage_time::DrainStats) -> String {
    let mut kinds: Vec<(String, u32, u64)> = d
        .kinds
        .iter()
        .filter(|k| k.1 != 0)
        .map(|k| (format!("tag {:#04x}", k.0), k.1, k.2))
        .collect();
    if d.other.0 > 0 {
        kinds.push(("other kinds".into(), d.other.0, d.other.1));
    }
    kinds.sort_by_key(|k| std::cmp::Reverse(k.2));
    let shown: Vec<String> = kinds
        .iter()
        .take(3)
        .map(|(name, n, ns)| format!("{name} x{n} {:.1} ms", ms(*ns)))
        .collect();
    let mut s = format!("{} tasks", d.tasks);
    if !shown.is_empty() {
        s += &format!(": {}", shown.join(", "));
        if kinds.len() > 3 {
            s += &format!(" and {} more kinds", kinds.len() - 3);
        }
    }
    s += &format!(
        "; {:.1} ms outside the tasks",
        ms(d.ns.saturating_sub(d.task_ns()))
    );
    if d.waits > 0 {
        s += &format!(
            ", {} turns on an empty queue waiting for another thread's input",
            thousands(d.waits.into())
        );
    }
    s
}

/// The stages (ms) from the stage marks' take (µs per column).
pub fn stages_of(v: &[(f64, u64)]) -> [f64; 9] {
    let us = |c: Column| v.get(c as usize).map_or(0.0, |x| x.0);
    [
        us(Column::U),
        us(Column::S1),
        us(Column::RBeforeCut),
        us(Column::CutToDrawEnd),
        us(Column::PassTail) + us(Column::AfterPass),
        us(Column::S2),
        us(Column::P1) + us(Column::W),
        us(Column::GameTail),
        us(Column::HostGap),
    ]
    .map(|x| x / 1000.0)
}

/// What main waited for, in words.
fn wait_words(k: WaitKind) -> &'static str {
    match k {
        WaitKind::None => "nothing",
        WaitKind::KernelLock => "the kernel lock",
        WaitKind::DeviceLock => "the device lock",
        WaitKind::Section => "a lock another game thread held",
        WaitKind::Object => "another game thread",
        WaitKind::Sleep => "a sleep",
        WaitKind::Present => "Present",
        WaitKind::Reply => "a render-thread reply",
        WaitKind::QueueFull => "room in the render queue",
    }
}

/// The game thread that held the kernel lock, the platform function it held it for, and whether it
/// was working or pushed off the processor meanwhile, in words.
fn holder_words(h: &engine_core::hitch::LockHolder) -> String {
    let who = match (h.thread, h.start) {
        (0, _) => "the host or main".to_string(),
        // OEI's IO thread: every file read and the queued loads go through it.
        (_, 0x00aa_8430) => format!("the IO thread (game thread {})", h.thread),
        (t, 0) => format!("game thread {t}"),
        (t, s) => format!("game thread {t} (starts at {s:08x})"),
    };
    let what = match (h.call, h.call_name.as_str()) {
        // A section's owner notes only its locked platform calls: in none, it may be running game
        // code, in a sync import or a device call, or blocked.
        (0, _) if h.section != 0 => "in no locked platform call".to_string(),
        (0, _) if !h.site.is_empty() => format!("in {}", h.site),
        (0, _) => "outside a platform call".to_string(),
        (_, "") => format!("in the platform call at {:08x}", h.call),
        (_, name) => format!("in {name}"),
    };
    let ran = match h.cpu_ns {
        Some(cpu) if h.measured_ns > 0 => {
            let share = cpu as f64 / h.measured_ns as f64;
            format!(
                "; it ran {:.1} of the last {:.1} ms waited ({})",
                ms(cpu),
                ms(h.measured_ns),
                if share >= 0.5 {
                    "working under the lock"
                } else if h.section != 0 {
                    "blocked or off the processor"
                } else {
                    "mostly off the processor"
                }
            )
        }
        _ => String::new(),
    };
    let section = if h.section != 0 {
        format!("section {:08x} owned by ", h.section)
    } else {
        String::new()
    };
    let render = match h.render_wait {
        1 => "; it was waiting for a reply from the render thread",
        2 => "; it was waiting in Present for the frames in flight",
        3 => "; it was waiting for room in the render queue",
        _ => "",
    };
    let ran = format!("{ran}{render}");
    let hands = if h.handoffs > 0 {
        format!(
            "; not one hold: the lock changed hands {} times while main waited",
            h.handoffs
        )
    } else {
        String::new()
    };
    format!(
        "{section}{who} {what}, main waited {:.1} ms{ran}{hands}",
        ms(h.wait_ns)
    )
}

/// A wait under this (ns) is left out of the line: too short to matter.
const TENTH_MS: u64 = 100_000;

fn ms(ns: u64) -> f64 {
    ns as f64 / 1e6
}

/// A count with thousands separated (22,093).
fn thousands(n: u64) -> String {
    let s = n.to_string();
    let mut out = String::new();
    for (i, c) in s.chars().enumerate() {
        if i > 0 && (s.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(c);
    }
    out
}

fn bytes(n: u64) -> String {
    if n >= 1 << 20 {
        format!("{:.1} MB", n as f64 / f64::from(1u32 << 20))
    } else {
        format!("{} KB", n.div_ceil(1024))
    }
}

impl Frame {
    fn g(&self, c: Count) -> u64 {
        self.game.get(c as usize).copied().unwrap_or(0)
    }
    fn s(&self, c: engine_platform::stream_hitch::Count) -> u64 {
        self.stream.get(c as usize).copied().unwrap_or(0)
    }

    /// The stages with what they leave unmeasured (the frame less the stages: the clock's grain,
    /// and a frame whose points were not all passed, such as a load's).
    fn stages_all(&self, st: [f64; 9]) -> [f64; 10] {
        let rest = (self.ms - st.iter().sum::<f64>()).max(0.0);
        std::array::from_fn(|i| if i < 9 { st[i] } else { rest })
    }

    /// Main's wait for the render thread (ns): in Present, for replies, for room in the queue.
    fn render_wait(&self) -> u64 {
        use engine_platform::stream_hitch::Count as S;
        self.s(S::PresentWaitNs) + self.s(S::ReplyWaitNs) + self.s(S::QueueFullNs)
    }

    /// Where the render thread's time went while main waited for it, each part said when it is 1 ms
    /// or more, the largest first: what it waited for (the window's next frame: with the Fifo
    /// present mode the display's refresh; the queue thread's last frame at its present, its
    /// present call included; the queue thread within the frame; the GPU; the drawing side at a
    /// cut), what kept it busy (its own work on the game's commands, and its blocking calls by
    /// part), and the longest single call on it and on the queue thread.
    fn render_reason(&self) -> String {
        use engine_platform::stream_hitch::{Count as S, Part};
        let render = |p: Part| self.render_part(p);
        let mut waits = [
            (self.s(S::AcquireNs), "the window's next frame"),
            (self.s(S::RenderSyncNs), "the queue thread's last frame"),
            (render(Part::ThreadWait), "the queue thread"),
            (render(Part::GpuWait), "the GPU"),
            (self.s(S::SlotWaitNs), "the drawing side"),
        ];
        let mut busy = [
            (self.render_own(), "the game's commands"),
            (render(Part::Poll), "polls"),
            (render(Part::Submit), "submits"),
            (render(Part::Upload), "uploads"),
            (render(Part::Create), "resources made"),
            (render(Part::Finish), "encoders finished"),
            (self.s(S::RenderIdleNs), "idle work"),
        ];
        let said = |parts: &mut [(u64, &str)]| -> Vec<String> {
            parts.sort_by_key(|a| std::cmp::Reverse(a.0));
            parts
                .iter()
                .filter(|(ns, _)| *ns >= 1_000_000)
                .map(|(ns, w)| format!("{w} {:.0} ms", ms(*ns)))
                .collect()
        };
        let mut out = Vec::new();
        let waited = said(&mut waits);
        if !waited.is_empty() {
            out.push(format!("it waited for {}", waited.join(", ")));
        }
        let worked = said(&mut busy);
        if !worked.is_empty() {
            out.push(format!("busy with {}", worked.join(", ")));
        }
        let longest = self.longest_calls_words(1_000_000);
        if !longest.is_empty() {
            out.push(format!("the longest call: {longest}"));
        }
        if out.is_empty() {
            String::new()
        } else {
            format!(" ({})", out.join("; "))
        }
    }

    /// The render thread's blocking calls of part `p` (ns).
    fn render_part(&self, p: engine_platform::stream_hitch::Part) -> u64 {
        use engine_platform::stream_hitch::Count as S;
        self.stream
            .get(S::RenderSubmitNs as usize + p as usize)
            .copied()
            .unwrap_or(0)
    }

    /// The queue thread's blocking calls of part `p` (ns).
    fn queue_part(&self, p: engine_platform::stream_hitch::Part) -> u64 {
        use engine_platform::stream_hitch::Count as S;
        self.stream
            .get(S::QueueSubmitNs as usize + p as usize)
            .copied()
            .unwrap_or(0)
    }

    /// The render thread's own work on the game's commands (ns): its time on them less its blocking
    /// calls and its present's waits, which are counted apart.
    fn render_own(&self) -> u64 {
        use engine_platform::stream_hitch::{Count as S, PARTS};
        let calls: u64 = (0..PARTS)
            .map(|i| {
                self.stream
                    .get(S::RenderSubmitNs as usize + i)
                    .copied()
                    .unwrap_or(0)
            })
            .sum();
        self.s(S::RenderBusyNs)
            .saturating_sub(calls + self.s(S::RenderSyncNs) + self.s(S::AcquireNs))
    }

    /// The two threads' longest blocking calls of `at_least` ns or more, in words.
    fn longest_calls_words(&self, at_least: u64) -> String {
        let said: Vec<String> = self
            .longest_calls
            .iter()
            .zip(["on the render thread", "on the queue thread"])
            .filter_map(|(c, on)| {
                c.filter(|&(_, ns)| ns >= at_least)
                    .map(|(call, ns)| format!("{} {on} {:.1} ms", call.name(), ms(ns)))
            })
            .collect();
        said.join(", ")
    }

    /// The render and queue threads' frame in the work list (main waited 1 ms or more for the
    /// render thread): the render thread's time on the game's commands split into its own work and
    /// its blocking calls, its idle work and its waits for the drawing side; the queue thread's
    /// time on its jobs split the same way; the longest calls.
    fn render_frame_words(&self) -> Option<String> {
        use engine_platform::stream_hitch::{Count as S, Part, PARTS, PART_NAMES};
        if self.render_wait() < 1_000_000 {
            return None;
        }
        let parts = |of: &dyn Fn(Part) -> u64, first: Option<(u64, &str)>| -> String {
            let all = [
                Part::Submit,
                Part::Upload,
                Part::Create,
                Part::Poll,
                Part::GpuWait,
                Part::ThreadWait,
                Part::Finish,
            ];
            debug_assert_eq!(all.len(), PARTS);
            let said: Vec<String> = first
                .into_iter()
                .chain(all.iter().map(|&p| (of(p), PART_NAMES[p as usize])))
                .filter(|(ns, _)| *ns >= TENTH_MS)
                .map(|(ns, w)| format!("{w} {:.1}", ms(ns)))
                .collect();
            if said.is_empty() {
                String::new()
            } else {
                format!(" ({})", said.join(", "))
            }
        };
        let mut l = format!(
            "the render thread on the game's commands {:.1} ms{}",
            ms(self.s(S::RenderBusyNs)),
            parts(
                &|p| self.render_part(p),
                Some((self.render_own(), "its own work"))
            )
        );
        for (c, w) in [
            (S::RenderIdleNs, "idle work"),
            (S::SlotWaitNs, "waiting for the drawing side"),
        ] {
            if self.s(c) >= TENTH_MS {
                l += &format!(", {w} {:.1} ms", ms(self.s(c)));
            }
        }
        if self.s(S::QueueBusyNs) >= TENTH_MS {
            l += &format!(
                ", the queue thread on its jobs {:.1} ms{}",
                ms(self.s(S::QueueBusyNs)),
                parts(&|p| self.queue_part(p), None)
            );
        }
        let longest = self.longest_calls_words(TENTH_MS);
        if !longest.is_empty() {
            l += &format!(", the longest call {longest}");
        }
        Some(l)
    }

    /// The plain-word guess of the frame's main cause, by simple rules over its counts.
    pub fn cause(&self) -> String {
        use engine_platform::stream_hitch::Count as S;
        let mut said: Vec<(f64, String)> = Vec::new();
        let site = |s: u32| {
            if s == 0 {
                String::new()
            } else {
                format!(" (at {s:08x})")
            }
        };
        let (_, wait_kind, wait_site) = self.longest_wait;
        let object = self.g(Count::ObjectWaitNs);
        if object > 0 {
            let at = if wait_kind == WaitKind::Object {
                site(wait_site)
            } else {
                String::new()
            };
            said.push((
                ms(object),
                format!(
                    "waited {:.0} ms for another game thread (a loader or a task){at}",
                    ms(object)
                ),
            ));
        }
        let section = self.g(Count::SectionWaitNs);
        if section > 0 {
            let at = if wait_kind == WaitKind::Section {
                site(wait_site)
            } else {
                String::new()
            };
            let owner = self
                .section_holder
                .as_ref()
                .map_or_else(String::new, |h| format!(" ({})", holder_words(h)));
            said.push((
                ms(section),
                format!(
                    "waited {:.0} ms for a lock another game thread held{at}{owner}",
                    ms(section)
                ),
            ));
        }
        let locks = self.g(Count::KernelWaitNs) + self.g(Count::DeviceWaitNs);
        if locks > 0 {
            let holder = self
                .lock_holder
                .as_ref()
                .map_or_else(String::new, |h| format!(" ({})", holder_words(h)));
            said.push((
                ms(locks),
                format!(
                    "waited {:.0} ms for the platform's locks{holder}",
                    ms(locks)
                ),
            ));
        }
        // Main's timed work: a stretch that explains the frame is named.
        for (count, words) in [
            (Count::CellAttachNs, "attaching cells"),
            (Count::CellDetachNs, "detaching cells"),
            (Count::LoadFinishNs, "finishing background loads on main"),
            (Count::HavokNsMain, "in the physics update"),
            (Count::ScriptNsMain, "running scripts"),
        ] {
            let ns = self.g(count);
            if ns > 0 {
                said.push((ms(ns), format!("{:.0} ms {words}", ms(ns))));
            }
        }
        let render = self.render_wait();
        if render > 0 {
            said.push((
                ms(render),
                format!(
                    "waited {:.0} ms for the render thread{}",
                    ms(render),
                    self.render_reason()
                ),
            ));
        }
        let made = self.s(S::PipelineNs) + self.s(S::ModuleNs) + self.s(S::ShadowPipelineNs);
        if made > 0 {
            // Made on the render thread or a helper: main feels it through its wait for the render
            // thread.
            let casters = if self.s(S::ShadowPipelines) > 0 {
                format!(
                    ", {} sun-shadow caster pipelines",
                    self.s(S::ShadowPipelines)
                )
            } else {
                String::new()
            };
            said.push((
                ms(made).min(ms(render).max(ms(made) / 2.0)),
                format!(
                    "made {} pipelines{casters} and {} shader modules ({:.0} ms)",
                    self.s(S::Pipelines),
                    self.s(S::Modules),
                    ms(made)
                ),
            ));
        }
        let read = self.g(Count::ReadNsMain);
        if read > 0 {
            let largest = if self.largest_read.0 > 0 {
                format!(
                    ", the largest {} of {}",
                    bytes(self.largest_read.0),
                    self.largest_read.1
                )
            } else {
                String::new()
            };
            said.push((
                ms(read),
                format!(
                    "read {} from disk on the main thread ({:.0} ms{largest})",
                    bytes(self.g(Count::BytesReadMain)),
                    ms(read)
                ),
            ));
        }
        // Main's own sleeps (the game's frame limit, its other waits): a frame they lengthen is
        // said so.
        let slept = self.g(Count::SleepNs);
        if slept > 0 {
            said.push((
                ms(slept),
                format!(
                    "main slept {:.0} ms (a frame limit or the game's own wait)",
                    ms(slept)
                ),
            ));
        }
        let hand_back = self.g(Count::HandBackNs);
        if hand_back > 0 {
            said.push((
                ms(hand_back),
                format!(
                    "handed freed memory back with every game thread stopped ({:.0} ms)",
                    ms(hand_back)
                ),
            ));
        }
        // About 0.4 µs a guest heap block on main (measure/smooth-200/HITCHES.md H-d1: 22,093 frees
        // in 9.0 ms). The heap's own time on main when measured, else that estimate.
        let blocks = self.g(Count::FreesMain) + self.g(Count::AllocsMain);
        let heap = self.g(Count::HeapNsMain);
        if blocks >= 2_000 || ms(heap) >= 5.0 {
            let freed = self.g(Count::FreesMain);
            let words = if freed * 2 >= blocks {
                format!("freed {} memory blocks", thousands(freed))
            } else {
                format!(
                    "allocated {} memory blocks",
                    thousands(self.g(Count::AllocsMain))
                )
            };
            if heap > 0 {
                said.push((
                    ms(heap),
                    format!("{words} ({:.0} ms in the heap)", ms(heap)),
                ));
            } else {
                said.push((blocks as f64 * 0.0004, words));
            }
        }
        said.sort_by(|a, b| b.0.total_cmp(&a.0));
        let excess = self.ms - self.typical;
        let mut out: Vec<String> = Vec::new();
        if self.g(Count::Saves) > 0 {
            out.push("saved the game".into());
        }
        if self.g(Count::Loads) > 0 {
            out.push("loaded a game".into());
        }
        if self.after_load {
            out.push("first frame after a load".into());
        }
        let cells = (self.g(Count::CellsAttached), self.g(Count::CellsDetached));
        // What explains a quarter of the frame's excess or 5 ms, the biggest first (two at most).
        let strong: Vec<&(f64, String)> = said
            .iter()
            .filter(|(m, _)| *m >= excess / 4.0 || *m >= 5.0)
            .take(2)
            .collect();
        let explained: f64 = strong.iter().map(|(m, _)| m).sum();
        for (_, w) in &strong {
            out.push(w.clone());
        }
        if cells != (0, 0) {
            out.push(match cells {
                (a, 0) => format!("attached {a} cells"),
                (0, d) => format!("detached {d} cells"),
                (a, d) => format!("attached {a} and detached {d} cells"),
            });
        }
        // Less than half explained (a save says enough): the stage that took the time.
        if self.g(Count::Saves) == 0 && explained < excess / 2.0 {
            if let Some(st) = self.stages {
                let (i, m) = self
                    .stages_all(st)
                    .into_iter()
                    .enumerate()
                    .max_by(|a, b| a.1.total_cmp(&b.1))
                    .expect("ten stages");
                let none = if strong.is_empty() {
                    " with no one-off work counted"
                } else {
                    ""
                };
                // The frame tail's longest part, when it was split.
                let part = match (i, self.tail.as_ref().and_then(|t| t.longest())) {
                    (TAIL_STAGE, Some((p, ns))) => {
                        // Main mostly off the processor: the time is not the part's work.
                        let off = self
                            .tail
                            .as_ref()
                            .and_then(|t| t.main_share)
                            .filter(|s| *s < 600)
                            .map_or_else(String::new, |s| {
                                format!("; main on the processor for {}% of the tail", s / 10)
                            });
                        format!(
                            " (most in the {}, {:.1} ms{off})",
                            engine_core::stage_time::TAIL_PART_NAMES[p],
                            ms(ns)
                        )
                    }
                    // The host's time between frames: its longest part, and for the game's window
                    // messages the longest message.
                    (HOST_STAGE, _) => match self
                        .host_gap
                        .as_ref()
                        .and_then(|g| g.longest().map(|l| (g, l)))
                    {
                        Some((g, (p, ns))) => {
                            let message = (p == engine_core::stage_time::HOST_MARKS)
                                .then_some(g.longest_message)
                                .flatten()
                                .map_or_else(String::new, |(id, ns)| {
                                    format!(
                                        "; the longest message {} {:.1} ms",
                                        message_name(id),
                                        ms(ns)
                                    )
                                });
                            format!(
                                " (most in {}, {:.1} ms{message})",
                                engine_core::stage_time::HOST_PART_NAMES[p],
                                ms(ns)
                            )
                        }
                        None => String::new(),
                    },
                    _ => String::new(),
                };
                out.push(if i == 9 {
                    format!("{m:.0} ms fell outside the measured stages{none}")
                } else {
                    format!("the {} took {m:.0} ms{part}{none}", STAGE_NAMES[i])
                });
            }
        }
        if out.is_empty() {
            out.push("no one-off work counted".into());
        }
        out.join("; ")
    }

    /// The log line.
    pub fn line(&self) -> String {
        use engine_platform::stream_hitch::Count as S;
        let mut l = format!(
            "hitch: {:.1} ms{} (typical {:.1}) frame {} at {:.1} s{}{}, {}",
            self.ms,
            if self.ms >= BIG_MS { " big" } else { "" },
            self.typical,
            self.frame,
            self.secs,
            if self.menu { " in a menu" } else { "" },
            if self.after_load {
                ", first frame after a load"
            } else {
                ""
            },
            self.place
        );
        if let Some(st) = self.stages {
            let parts: Vec<String> = STAGE_NAMES
                .iter()
                .zip(self.stages_all(st))
                .map(|(n, m)| format!("{n} {m:.1}"))
                .collect();
            l += &format!("; stages ms: {}", parts.join(", "));
            if st[TAIL_STAGE] >= TAIL_SPLIT_MS {
                if let Some(t) = &self.tail {
                    l += &format!("; frame tail parts ms: {}", tail_words(t));
                }
            }
            if st[HOST_STAGE] >= TAIL_SPLIT_MS {
                if let Some(g) = &self.host_gap {
                    l += &format!("; host between frames parts ms: {}", host_gap_words(g));
                }
            }
        }
        let mut work: Vec<String> = Vec::new();
        let mut put = |n: u64, w: String| {
            if n > 0 {
                work.push(w);
            }
        };
        let g = |c| self.g(c);
        put(
            g(Count::FilesOpenedMain),
            format!("{} files opened on main", g(Count::FilesOpenedMain)),
        );
        put(
            g(Count::BytesReadMain),
            format!(
                "{} read on main in {:.1} ms",
                bytes(g(Count::BytesReadMain)),
                ms(g(Count::ReadNsMain))
            ),
        );
        put(
            self.largest_read.0,
            format!(
                "largest read {} of {}",
                bytes(self.largest_read.0),
                self.largest_read.1
            ),
        );
        put(
            g(Count::FilesOpenedOther),
            format!(
                "{} files opened by other threads",
                g(Count::FilesOpenedOther)
            ),
        );
        put(
            g(Count::BytesReadOther),
            format!("{} read by other threads", bytes(g(Count::BytesReadOther))),
        );
        put(
            g(Count::ObjectWaitNs) / TENTH_MS,
            format!(
                "main waited for other threads {:.1} ms ({}x)",
                ms(g(Count::ObjectWaitNs)),
                g(Count::ObjectWaits)
            ),
        );
        put(
            g(Count::SectionWaitNs) / TENTH_MS,
            format!(
                "for locks they held {:.1} ms ({}x)",
                ms(g(Count::SectionWaitNs)),
                g(Count::SectionWaits)
            ),
        );
        put(
            g(Count::KernelWaitNs) / TENTH_MS,
            format!(
                "for the kernel lock {:.1} ms ({}x)",
                ms(g(Count::KernelWaitNs)),
                g(Count::KernelWaits)
            ),
        );
        put(
            g(Count::DeviceWaitNs) / TENTH_MS,
            format!(
                "for the device lock {:.1} ms ({}x)",
                ms(g(Count::DeviceWaitNs)),
                g(Count::DeviceWaits)
            ),
        );
        put(
            g(Count::SleepNs) / TENTH_MS,
            format!(
                "slept {:.1} ms ({}x)",
                ms(g(Count::SleepNs)),
                g(Count::Sleeps)
            ),
        );
        let (wns, wkind, wsite) = self.longest_wait;
        put(
            wns / TENTH_MS,
            format!(
                "longest wait {:.1} ms (for {}{})",
                ms(wns),
                wait_words(wkind),
                if wsite != 0 {
                    format!(" at {wsite:08x}")
                } else {
                    String::new()
                }
            ),
        );
        put(
            self.s(S::PresentWaitNs) / TENTH_MS,
            format!("waited in Present {:.1} ms", ms(self.s(S::PresentWaitNs))),
        );
        put(
            // The present call runs on the queue thread: its time is part of the render thread's
            // wait for that thread.
            (self.s(S::AcquireNs) + self.s(S::RenderSyncNs)) / TENTH_MS,
            format!(
                "the render thread waited {:.1} ms for the window's frame, {:.1} for the queue thread (whose present call took {:.1})",
                ms(self.s(S::AcquireNs)),
                ms(self.s(S::RenderSyncNs)),
                ms(self.s(S::SwapNs))
            ),
        );
        if let Some(w) = self.render_frame_words() {
            put(1, w);
        }
        put(
            self.s(S::ReplyWaitNs) / TENTH_MS,
            format!(
                "for render-thread replies {:.1} ms ({}x)",
                ms(self.s(S::ReplyWaitNs)),
                self.s(S::ReplyWaits)
            ),
        );
        put(
            self.s(S::QueueFullNs) / TENTH_MS,
            format!(
                "for room in the render queue {:.1} ms",
                ms(self.s(S::QueueFullNs))
            ),
        );
        put(
            self.s(S::Pipelines),
            format!(
                "{} pipelines made ({:.1} ms)",
                self.s(S::Pipelines),
                ms(self.s(S::PipelineNs))
            ),
        );
        put(
            self.s(S::Modules),
            format!(
                "{} shader modules made ({:.1} ms)",
                self.s(S::Modules),
                ms(self.s(S::ModuleNs))
            ),
        );
        put(
            self.s(S::ShadowPipelines),
            format!(
                "{} sun-shadow caster pipelines made ({:.1} ms)",
                self.s(S::ShadowPipelines),
                ms(self.s(S::ShadowPipelineNs))
            ),
        );
        put(
            self.s(S::ShadowPipelinesAhead),
            format!(
                "{} sun-shadow caster pipelines made on threads of their own ({:.1} ms)",
                self.s(S::ShadowPipelinesAhead),
                ms(self.s(S::ShadowPipelineAheadNs))
            ),
        );
        put(
            g(Count::AllocsMain) + g(Count::FreesMain),
            format!(
                "main's memory blocks {} allocated, {} freed",
                thousands(g(Count::AllocsMain)),
                thousands(g(Count::FreesMain))
            ),
        );
        put(
            g(Count::HeapNsMain) / TENTH_MS,
            format!("main in the heap {:.1} ms", ms(g(Count::HeapNsMain))),
        );
        put(
            g(Count::AllocsOther) + g(Count::FreesOther),
            format!(
                "other threads' {} allocated, {} freed",
                thousands(g(Count::AllocsOther)),
                thousands(g(Count::FreesOther))
            ),
        );
        put(
            g(Count::Textures),
            format!("{} textures created", g(Count::Textures)),
        );
        put(
            g(Count::Surfaces),
            format!("{} surfaces created", g(Count::Surfaces)),
        );
        put(
            g(Count::Buffers),
            format!("{} buffers created", g(Count::Buffers)),
        );
        put(
            g(Count::Shaders),
            format!("{} shaders created", g(Count::Shaders)),
        );
        put(
            g(Count::TextureBytes),
            format!("{} uploaded to textures", bytes(g(Count::TextureBytes))),
        );
        put(
            g(Count::BufferBytes),
            format!("{} uploaded to buffers", bytes(g(Count::BufferBytes))),
        );
        put(
            g(Count::SoundBuffers),
            format!(
                "{} sound buffers made ({})",
                g(Count::SoundBuffers),
                bytes(g(Count::SoundBytes))
            ),
        );
        put(
            g(Count::SoundsOpened),
            format!("{} sounds opened for decoding", g(Count::SoundsOpened)),
        );
        put(
            g(Count::CellsAttached),
            format!("{} cells attached", g(Count::CellsAttached)),
        );
        put(
            g(Count::CellsDetached),
            format!("{} cells detached", g(Count::CellsDetached)),
        );
        put(
            g(Count::CellsUnloaded),
            format!("{} cells unloaded", g(Count::CellsUnloaded)),
        );
        put(
            g(Count::LoadFinishNs) / TENTH_MS,
            format!(
                "finished {} background loads on main in {:.1} ms (the longest {:.1} ms, type {:08x})",
                g(Count::LoadFinishTasks),
                ms(g(Count::LoadFinishNs)),
                ms(self.longest_task.0),
                self.longest_task.1
            ),
        );
        put(
            g(Count::LoaderDrainNs) / TENTH_MS,
            format!(
                "the model loader's drain {:.1} ms",
                ms(g(Count::LoaderDrainNs))
            ),
        );
        put(
            g(Count::LoaderWalkNs) / TENTH_MS,
            format!(
                "the model loader's walk {:.1} ms",
                ms(g(Count::LoaderWalkNs))
            ),
        );
        put(
            g(Count::GridUpdateNs) / TENTH_MS,
            format!("grid update {:.1} ms", ms(g(Count::GridUpdateNs))),
        );
        // A set of timed parts, in their order, as one entry when any is over a tenth of a
        // millisecond.
        let mut parts = |title: &str, parts: &[(&str, Count)]| {
            let shown: Vec<String> = parts
                .iter()
                .filter(|(_, c)| g(*c) >= TENTH_MS)
                .map(|(name, c)| format!("{name} {:.1}", ms(g(*c))))
                .collect();
            put(
                shown.len() as u64,
                format!("{title} ms: {}", shown.join(", ")),
            );
        };
        parts(
            "grid shift parts",
            &[
                ("cancel", Count::GridCancelNs),
                ("textures", Count::GridTexturesNs),
                ("shift", Count::GridShiftNs),
                ("Havok", Count::GridHavokNs),
                ("load", Count::GridLoadNs),
                ("terrain", Count::GridTerrainNs),
            ],
        );
        // The grid array's load (`TES::GridArrayLoad`) and, inside its first loop, each grid cell's
        // (`TES::LoadGridCell`): entries of their own, since both also run outside a grid shift.
        parts(
            "grid load parts",
            &[
                ("cells", Count::GridLoadCellsNs),
                ("Havok drop", Count::GridLoadHavokNs),
                ("pass", Count::GridLoadPassNs),
                ("references", Count::GridLoadRefsNs),
                ("3D update", Count::GridLoad3dNs),
            ],
        );
        parts(
            "grid cell parts",
            &[
                ("cell find", Count::GridCellFindNs),
                ("land", Count::GridLandNs),
                ("water", Count::GridWaterNs),
            ],
        );
        put(
            g(Count::GridCellsMade),
            format!("{} grid cells made", g(Count::GridCellsMade)),
        );
        put(
            g(Count::HavokBodiesAddNs) / TENTH_MS,
            format!(
                "{} queued Havok bodies added on main in {:.1} ms",
                g(Count::HavokBodiesAdded),
                ms(g(Count::HavokBodiesAddNs))
            ),
        );
        put(
            g(Count::CellAttachNs) / TENTH_MS,
            format!("cell attach {:.1} ms", ms(g(Count::CellAttachNs))),
        );
        put(
            g(Count::CellDetachNs) / TENTH_MS,
            format!("cell detach {:.1} ms", ms(g(Count::CellDetachNs))),
        );
        put(
            g(Count::CellUnloadNs) / TENTH_MS,
            format!("cell unload {:.1} ms", ms(g(Count::CellUnloadNs))),
        );
        put(
            g(Count::HandBackNs) / TENTH_MS,
            format!(
                "memory handed back at the frame's end {:.1} ms",
                ms(g(Count::HandBackNs))
            ),
        );
        put(
            g(Count::Refs3dAttached),
            format!("{} references given their 3D", g(Count::Refs3dAttached)),
        );
        put(
            g(Count::HavokNsMain) / TENTH_MS,
            format!(
                "the physics update {:.1} ms ({} steps)",
                ms(g(Count::HavokNsMain)),
                g(Count::HavokSteps)
            ),
        );
        put(
            g(Count::HavokRefLocks),
            format!(
                "{} Havok reference changes on main took the global lock (waited {:.1} ms)",
                g(Count::HavokRefLocks),
                ms(g(Count::HavokRefWaitNs))
            ),
        );
        put(
            g(Count::HavokLockAllWaitNs) / TENTH_MS,
            format!(
                "main waited {:.1} ms for the Havok world lock",
                ms(g(Count::HavokLockAllWaitNs))
            ),
        );
        put(
            g(Count::ScriptNsMain) / TENTH_MS,
            format!(
                "scripts {:.1} ms ({} runs)",
                ms(g(Count::ScriptNsMain)),
                g(Count::ScriptRuns)
            ),
        );
        put(
            g(Count::TilesMade) + g(Count::TilesDeleted),
            format!(
                "interface tiles {} made, {} destroyed, {} hibernating",
                g(Count::TilesMade),
                g(Count::TilesDeleted),
                self.hibernating
            ),
        );
        if let Some(h) = &self.section_holder {
            put(
                1,
                format!("the critical section's owner: {}", holder_words(h)),
            );
        }
        if let Some(h) = &self.lock_holder {
            put(1, format!("the kernel lock's holder: {}", holder_words(h)));
        }
        put(g(Count::Saves), "a save".to_string());
        put(g(Count::Loads), "a load".to_string());
        put(
            g(Count::ScriptCompiles),
            format!("{} scripts compiled", g(Count::ScriptCompiles)),
        );
        if !work.is_empty() {
            l += &format!("; work: {}", work.join(", "));
        }
        l += &format!("; likely cause: {}", self.cause());
        if self.left_out > 0 {
            l += &format!(
                " ({} hitches before this one not written: too many in 10 s; the longest {:.1} ms)",
                self.left_out, self.longest_left_out
            );
        }
        l
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hitch_detection::{Cap, Detector, Verdict};
    use engine_core::hitch::COUNTS;
    use Verdict::{Hitch, Normal};

    fn frame() -> Frame {
        Frame {
            ms: 64.0,
            typical: 11.9,
            frame: 15431,
            secs: 312.4,
            place: "GoodspringsWorld? WastelandNV (0x000da726) grid (-19, 1)".into(),
            stages: Some([40.1, 0.2, 3.1, 6.0, 1.2, 2.3, 11.0, 0.0, 0.0]),
            game: vec![0; COUNTS],
            stream: vec![0; engine_platform::stream_hitch::COUNTS],
            ..Frame::default()
        }
    }

    #[test]
    fn the_first_hitch_after_warmup_and_the_line_after_a_full_burst() {
        let mut detector = Detector::default();
        for _ in 0..15 {
            assert_eq!(detector.frame(5.0), Normal);
        }
        assert_eq!(detector.frame(16.0), Normal);
        assert_eq!(detector.frame(16.0), Hitch(5.0));

        let mut cap = Cap::default();
        for _ in 0..20 {
            assert_eq!(cap.admit(1.0, 10.0), Some((0, 0.0)));
        }
        assert_eq!(cap.admit(2.0, 12.5), None);
        assert_eq!(cap.admit(3.0, 10.0), None);
        let (left_out, longest_left_out) = cap.admit(4.0, 16.0).unwrap();
        assert_eq!(cap.left_out_in_all, 2);
        let f = Frame {
            ms: 16.0,
            typical: detector.typical(),
            frame: 100,
            secs: 4.0,
            menu: true,
            place: "no player yet".into(),
            stages: None,
            left_out,
            longest_left_out,
            ..frame()
        };
        assert_eq!(
            f.line(),
            "hitch: 16.0 ms big (typical 5.0) frame 100 at 4.0 s in a menu, no player yet; \
             likely cause: no one-off work counted (2 hitches before this one not written: \
             too many in 10 s; the longest 12.5 ms)"
        );
    }

    #[test]
    fn the_work_list_distinguishes_a_save_from_a_load() {
        let mut f = frame();
        f.game[Count::Saves as usize] = 1;
        assert!(f.line().contains("; work: a save; likely cause:"));
        f.game[Count::Saves as usize] = 0;
        f.game[Count::Loads as usize] = 1;
        assert!(f.line().contains("; work: a load; likely cause:"));
    }

    /// Every counter with a number of its own: a swapped label, order, unit or counter changes this
    /// line.
    #[test]
    fn a_line_with_every_counter_names_each_once_in_order() {
        use engine_platform::stream_hitch::{Call, Count as S};
        let mut f = frame();
        for (i, n) in f.game.iter_mut().enumerate() {
            *n = (i as u64 + 101) * 1_000_003;
        }
        for (i, n) in f.stream.iter_mut().enumerate() {
            *n = (i as u64 + 301) * 1_000_003;
        }
        f.stream[S::RenderBusyNs as usize] = 9_000_000_000;
        f.longest_wait = (77_000_000, WaitKind::Reply, 0x0040_1000);
        f.largest_read = (3 << 20, "Update.bsa".into());
        f.longest_task = (55_000_000, 0x0101_6a4c);
        f.longest_calls = [
            Some((Call::Poll, 12_000_000)),
            Some((Call::Submit, 11_000_000)),
        ];
        f.hibernating = 42;
        assert_eq!(
            f.line(),
            "hitch: 64.0 ms big (typical 11.9) frame 15431 at 312.4 s, GoodspringsWorld? WastelandNV \
             (0x000da726) grid (-19, 1); stages ms: update 40.1, before draw 0.2, culling and set-up 3.1, world \
             draw 6.0, after world 1.2, present 2.3, after present 11.0, frame tail 0.0, host between frames \
             0.0, unmeasured 0.1; work: 101000303 files opened on main, 98.2 MB read on main in 105.0 ms, \
             largest read 3.0 MB of Update.bsa, 102000306 files opened by other threads, 99.2 MB read by other \
             threads, main waited for other threads 113.0 ms (114000342x), for locks they held 111.0 ms \
             (112000336x), for the kernel lock 107.0 ms (108000324x), for the device lock 109.0 ms \
             (110000330x), slept 115.0 ms (116000348x), longest wait 77.0 ms (for a render-thread reply at \
             00401000), waited in Present 301.0 ms, the render thread waited 310.0 ms for the window's frame, \
             309.0 for the queue thread (whose present call took 311.0), the render thread on the game's \
             commands 9000.0 ms (its own work 6127.0, submits 319.0, uploads 320.0, resources made 321.0, polls \
             322.0, GPU waits 323.0, waits for its other threads 324.0, encoders finished 325.0), idle work \
             317.0 ms, waiting for the drawing side 318.0 ms, the queue thread on its jobs 326.0 ms (submits \
             327.0, uploads 328.0, resources made 329.0, polls 330.0, GPU waits 331.0, waits for its other \
             threads 332.0, encoders finished 333.0), the longest call a poll on the render thread 12.0 ms, a \
             submit on the queue thread 11.0 ms, for render-thread replies 302.0 ms (303000909x), for room in \
             the render queue 304.0 ms, 305000915 pipelines made (306.0 ms), 307000921 shader modules made \
             (308.0 ms), 312000936 sun-shadow caster pipelines made (313.0 ms), 314000942 sun-shadow caster \
             pipelines made on threads of their own (315.0 ms), main's memory blocks 121,000,363 allocated, \
             122,000,366 freed, main in the heap 166.0 ms, other threads' 123,000,369 allocated, 124,000,372 \
             freed, 125000375 textures created, 126000378 surfaces created, 127000381 buffers created, \
             128000384 shaders created, 123.0 MB uploaded to textures, 124.0 MB uploaded to buffers, 131000393 \
             sound buffers made (125.9 MB), 133000399 sounds opened for decoding, 134000402 cells attached, \
             135000405 cells detached, 136000408 cells unloaded, finished 142000426 background loads on main in \
             141.0 ms (the longest 55.0 ms, type 01016a4c), the model loader's drain 147.0 ms, the model \
             loader's walk 148.0 ms, grid update 146.0 ms, grid shift parts ms: cancel 149.0, textures 150.0, \
             shift 151.0, Havok 152.0, load 153.0, terrain 154.0, grid load parts ms: cells 159.0, Havok drop \
             160.0, pass 161.0, references 162.0, 3D update 163.0, grid cell parts ms: cell find 155.0, land \
             157.0, water 158.0, 156000468 grid cells made, 164000492 queued Havok bodies added on main in \
             165.0 ms, cell attach 143.0 ms, cell detach 144.0 ms, cell unload 145.0 ms, memory handed back at \
             the frame's end 137.0 ms, 169000507 references given their 3D, the physics update 170.0 ms \
             (171000513 steps), 172000516 Havok reference changes on main took the global lock (waited 173.0 \
             ms), main waited 174.0 ms for the Havok world lock, scripts 175.0 ms (176000528 runs), interface \
             tiles 167000501 made, 168000504 destroyed, 42 hibernating, a save, a load, 140000420 scripts \
             compiled; likely cause: saved the game; loaded a game; waited 907 ms for the render thread (it \
             waited for the queue thread 324 ms, the GPU 323 ms, the drawing side 318 ms, the window's next \
             frame 310 ms, the queue thread's last frame 309 ms; busy with the game's commands 6127 ms, \
             encoders finished 325 ms, polls 322 ms, resources made 321 ms, uploads 320 ms, submits 319 ms, \
             idle work 317 ms; the longest call: a poll on the render thread 12.0 ms, a submit on the queue \
             thread 11.0 ms); made 305000915 pipelines, 312000936 sun-shadow caster pipelines and 307000921 \
             shader modules (927 ms); attached 134000402 and detached 135000405 cells"
        );
    }

    /// The limits of the cause: work counts from a quarter of the frame's excess or from 5 ms, the
    /// two largest are said, and the longest stage is added while less than half of the excess is
    /// explained.
    #[test]
    fn the_cause_keeps_its_limits() {
        let cause = |ms: f64, work: &[(Count, u64)]| {
            let mut f = frame();
            f.ms = ms;
            f.typical = 10.0;
            f.stages = Some([ms, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]);
            for &(count, n) in work {
                f.game[count as usize] = n;
            }
            f.cause()
        };
        // 8 ms too long: 2 ms are a quarter.
        assert_eq!(
            cause(18.0, &[(Count::ScriptNsMain, 2_000_000)]),
            "2 ms running scripts; the update took 18 ms"
        );
        assert_eq!(
            cause(18.0, &[(Count::ScriptNsMain, 1_900_000)]),
            "the update took 18 ms with no one-off work counted"
        );
        // 40 ms too long: 5 ms are named although a quarter is 10, and 20 ms explain enough.
        assert_eq!(
            cause(50.0, &[(Count::ScriptNsMain, 5_000_000)]),
            "5 ms running scripts; the update took 50 ms"
        );
        assert_eq!(
            cause(50.0, &[(Count::ScriptNsMain, 4_900_000)]),
            "the update took 50 ms with no one-off work counted"
        );
        assert_eq!(
            cause(50.0, &[(Count::ScriptNsMain, 20_000_000)]),
            "20 ms running scripts"
        );
        assert_eq!(
            cause(50.0, &[(Count::ScriptNsMain, 19_000_000)]),
            "19 ms running scripts; the update took 50 ms"
        );
        assert_eq!(
            cause(
                50.0,
                &[
                    (Count::ScriptNsMain, 11_000_000),
                    (Count::HavokNsMain, 13_000_000),
                    (Count::CellAttachNs, 12_000_000),
                ]
            ),
            "13 ms in the physics update; 12 ms attaching cells"
        );
        // Memory blocks count from 2,000, at 0.4 us each, or from 5 ms measured in the heap.
        assert_eq!(
            cause(12.0, &[(Count::FreesMain, 2_000)]),
            "freed 2,000 memory blocks; the update took 12 ms"
        );
        assert_eq!(
            cause(12.0, &[(Count::FreesMain, 1_999)]),
            "the update took 12 ms with no one-off work counted"
        );
        assert_eq!(
            cause(
                12.0,
                &[(Count::FreesMain, 1), (Count::HeapNsMain, 5_000_000)]
            ),
            "freed 1 memory blocks (5 ms in the heap)"
        );
    }

    /// The limits in the line: 0.1 ms for a time in the work list, 2 ms for a split, 1 MB for the
    /// size's unit.
    #[test]
    fn the_line_keeps_its_limits() {
        let mut f = frame();
        f.game[Count::SleepNs as usize] = 99_999;
        assert!(!f.line().contains("slept"), "{}", f.line());
        f.game[Count::SleepNs as usize] = 100_000;
        assert!(
            f.line().contains("; work: slept 0.1 ms (0x);"),
            "{}",
            f.line()
        );
        f.tail = Some(engine_core::stage_time::Tail::default());
        f.host_gap = Some(engine_core::stage_time::HostGap::default());
        f.stages = Some([0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 2.0, 2.0]);
        let l = f.line();
        assert!(
            l.contains("; frame tail parts ms: ; host between frames parts ms: ;"),
            "{l}"
        );
        assert_eq!(bytes(1), "1 KB");
        assert_eq!(bytes((1 << 20) - 1), "1024 KB");
        assert_eq!(bytes(1 << 20), "1.0 MB");
        assert_eq!(thousands(1_000), "1,000");
    }

    /// Each stage comes from its own columns, in the order the line names them.
    #[test]
    fn every_stage_has_its_own_columns() {
        let v: Vec<(f64, u64)> = (0..engine_core::stage_time::COLUMNS)
            .map(|i| (f64::from(1u32 << (i % 20)) * 1000.0, 1))
            .collect();
        assert_eq!(
            stages_of(&v),
            [1.0, 2.0, 8.0, 16.0, 96.0, 128.0, 768.0, 8192.0, 16384.0]
        );
        assert_eq!(stages_of(&[]), [0.0; 9]);
    }

    #[test]
    fn waits_messages_and_holders_have_their_words() {
        use WaitKind::*;
        assert_eq!(
            [None, KernelLock, DeviceLock, Section, Object, Sleep, Present, Reply, QueueFull]
                .map(wait_words),
            [
                "nothing",
                "the kernel lock",
                "the device lock",
                "a lock another game thread held",
                "another game thread",
                "a sleep",
                "Present",
                "a render-thread reply",
                "room in the render queue",
            ]
        );
        assert_eq!(
            [0x0006, 0x0012, 0x0200, 0x0401].map(message_name),
            ["WM_ACTIVATE", "WM_QUIT", "WM_MOUSEMOVE", "message 0x0401"]
        );
        let holder = |cpu_ns, render_wait| {
            holder_words(&engine_core::hitch::LockHolder {
                thread: 4,
                call: 0x00fd_f080,
                wait_ns: 2_000_000,
                measured_ns: 1_000_000,
                cpu_ns: Some(cpu_ns),
                render_wait,
                ..Default::default()
            })
        };
        // Half of the time on the processor is working.
        assert_eq!(
            holder(500_000, 2),
            "game thread 4 in the platform call at 00fdf080, main waited 2.0 ms; it ran 0.5 of the last 1.0 ms \
             waited (working under the lock); it was waiting in Present for the frames in flight"
        );
        assert_eq!(
            holder(499_999, 3),
            "game thread 4 in the platform call at 00fdf080, main waited 2.0 ms; it ran 0.5 of the last 1.0 ms \
             waited (mostly off the processor); it was waiting for room in the render queue"
        );
    }

    /// The background-load and cell timers are written in the work list with the longest task's
    /// type.
    #[test]
    fn the_load_finish_and_cell_timers_are_written() {
        let mut f = frame();
        f.game[Count::LoadFinishNs as usize] = 9_400_000;
        f.game[Count::LoadFinishTasks as usize] = 3;
        f.longest_task = (8_100_000, 0x0101_6a4c);
        f.game[Count::GridUpdateNs as usize] = 50_000;
        f.game[Count::CellAttachNs as usize] = 6_200_000;
        let line = f.line();
        assert!(
            line.contains(
                "finished 3 background loads on main in 9.4 ms (the longest 8.1 ms, type 01016a4c)"
            ),
            "{line}"
        );
        assert!(line.contains("cell attach 6.2 ms"), "{line}");
        assert!(!line.contains("grid shift parts"), "none counted: {line}");
        f.game[Count::GridShiftNs as usize] = 3_800_000;
        f.game[Count::GridLoadNs as usize] = 5_100_000;
        f.game[Count::GridTerrainNs as usize] = 20_000;
        let line = f.line();
        assert!(
            line.contains("grid shift parts ms: shift 3.8, load 5.1"),
            "{line}"
        );
        assert!(!line.contains("grid cell parts"), "none counted: {line}");
        f.game[Count::GridCellFindNs as usize] = 4_200_000;
        f.game[Count::GridWaterNs as usize] = 300_000;
        f.game[Count::GridCellsMade as usize] = 2;
        let line = f.line();
        // The per-cell parts are their own entry: LoadGridCell also runs outside a grid shift.
        assert!(
            line.contains(
                "grid shift parts ms: shift 3.8, load 5.1, grid cell parts ms: cell find 4.2, water 0.3, "
            ),
            "{line}"
        );
        assert!(line.contains("2 grid cells made"), "{line}");
        // The grid array load's parts come between the shift's and the cells', in the load's order.
        assert!(!line.contains("grid load parts"), "none counted: {line}");
        f.game[Count::GridLoadCellsNs as usize] = 600_000;
        f.game[Count::GridLoadHavokNs as usize] = 1_700_000;
        f.game[Count::GridLoadPassNs as usize] = 90_000;
        f.game[Count::GridLoadRefsNs as usize] = 2_500_000;
        f.game[Count::GridLoad3dNs as usize] = 400_000;
        let line = f.line();
        assert!(
            line.contains(
                "load 5.1, grid load parts ms: cells 0.6, Havok drop 1.7, references 2.5, 3D update 0.4, \
                 grid cell parts ms: cell find 4.2"
            ),
            "{line}"
        );
        // The queued Havok bodies added on main: with their count, from a tenth of a millisecond.
        f.game[Count::HavokBodiesAdded as usize] = 100;
        f.game[Count::HavokBodiesAddNs as usize] = 90_000;
        assert!(!f.line().contains("Havok bodies"), "{}", f.line());
        f.game[Count::HavokBodiesAddNs as usize] = 1_300_000;
        let line = f.line();
        assert!(
            line.contains("2 grid cells made, 100 queued Havok bodies added on main in 1.3 ms, "),
            "{line}"
        );
        assert!(
            !line.contains("grid update"),
            "under a tenth of a ms: {line}"
        );
        assert!(!line.contains("cell detach"), "{line}");
    }

    /// The cause rules: the counted work that explains the most of the frame's excess is named,
    /// with the save, a load's first frame and cells attached always said; with nothing counted,
    /// the stage that took the time.
    #[test]
    fn the_cause_names_what_explains_the_frame() {
        let mut f = frame();
        f.game[Count::FreesMain as usize] = 22_093;
        f.game[Count::AllocsMain as usize] = 7_177;
        f.after_load = true;
        assert_eq!(
            f.cause(),
            "first frame after a load; freed 22,093 memory blocks; the update took 40 ms"
        );

        let mut f = frame();
        f.game[Count::ObjectWaitNs as usize] = 33_000_000;
        f.game[Count::ObjectWaits as usize] = 1;
        f.longest_wait = (33_000_000, WaitKind::Object, 0x00c3_dfa0);
        f.game[Count::CellsAttached as usize] = 3;
        assert_eq!(
            f.cause(),
            "waited 33 ms for another game thread (a loader or a task) (at 00c3dfa0); attached 3 cells"
        );

        let mut f = frame();
        f.game[Count::Saves as usize] = 1;
        assert_eq!(f.cause(), "saved the game");

        let mut f = frame();
        f.stream[engine_platform::stream_hitch::Count::Pipelines as usize] = 3;
        f.stream[engine_platform::stream_hitch::Count::PipelineNs as usize] = 18_000_000;
        f.stream[engine_platform::stream_hitch::Count::PresentWaitNs as usize] = 20_000_000;
        assert_eq!(
            f.cause(),
            "waited 20 ms for the render thread; made 3 pipelines and 0 shader modules (18 ms)"
        );

        // A small wait that explains little: the stage instead.
        let mut f = frame();
        f.game[Count::SectionWaitNs as usize] = 1_000_000;
        assert_eq!(
            f.cause(),
            "the update took 40 ms with no one-off work counted"
        );
        f.stages = None;
        assert_eq!(f.cause(), "no one-off work counted");
        // The time outside the stages (the host between two of main's frames) named when it is the
        // most.
        let mut f = frame();
        f.ms = 30.0;
        f.typical = 10.0;
        f.stages = Some([2.0, 0.0, 1.0, 1.0, 0.5, 0.2, 0.3, 0.0, 0.0]);
        assert_eq!(
            f.cause(),
            "25 ms fell outside the measured stages with no one-off work counted"
        );
        // The host's own time between two frames.
        f.stages = Some([2.0, 0.0, 1.0, 1.0, 0.5, 0.2, 0.3, 0.5, 24.0]);
        assert_eq!(
            f.cause(),
            "the host between frames took 24 ms with no one-off work counted"
        );
        // Split at its marks (the frame log and a report not passed): the longest part named, and
        // for the game's window messages the longest message; the parts in the line.
        let mut parts = [None; engine_core::stage_time::HOST_PARTS];
        parts[0] = Some(300_000);
        parts[3] = Some(100_000);
        parts[4] = Some(200_000);
        parts[5] = Some(10_000);
        parts[6] = Some(23_540_000);
        f.host_gap = Some(engine_core::stage_time::HostGap {
            parts,
            messages: 2,
            messages_ns: 23_500_000,
            longest_message: Some((6, 23_400_000)),
        });
        assert_eq!(
            f.cause(),
            "the host between frames took 24 ms (most in the game's window messages and its loop to OnIdle, 23.5 ms; \
             the longest message WM_ACTIVATE 23.4 ms) with no one-off work counted"
        );
        let line = f.line();
        assert!(
            line.contains(
                "; host between frames parts ms: the hitch log's line 0.3, the host's own steps and the hand-over \
                 0.1, main's thread waking 0.2, main taking the platform lock back 0.0, the game's window messages \
                 and its loop to OnIdle 23.5 (2 messages run by the game's window procedure in 23.5 ms, the longest \
                 WM_ACTIVATE 23.4 ms)"
            ),
            "{line}"
        );
        // Main's thread waking the longest: named without a message.
        parts[4] = Some(23_000_000);
        parts[6] = Some(500_000);
        f.host_gap = Some(engine_core::stage_time::HostGap {
            parts,
            messages: 0,
            messages_ns: 0,
            longest_message: None,
        });
        assert_eq!(
            f.cause(),
            "the host between frames took 24 ms (most in main's thread waking, 23.0 ms) with no one-off work counted"
        );
        assert!(
            f.line()
                .contains("the game's window messages and its loop to OnIdle 0.5"),
            "{}",
            f.line()
        );
        // Under the split's threshold: no parts in the line.
        f.stages = Some([2.0, 0.0, 1.0, 1.0, 0.5, 0.2, 0.3, 0.5, 1.9]);
        assert!(!f.line().contains("host between frames parts"));

        let mut f = frame();
        f.game[Count::ReadNsMain as usize] = 30_000_000;
        f.game[Count::BytesReadMain as usize] = 3 << 20;
        f.largest_read = (2 << 20, "Fallout - Meshes.bsa".into());
        assert_eq!(
            f.cause(),
            "read 3.0 MB from disk on the main thread (30 ms, the largest 2.0 MB of Fallout - Meshes.bsa)"
        );
    }

    /// The new names: the kernel lock's holder (who, in which call, working or pushed off the
    /// processor), the heap's measured time in place of the per-block estimate, and main's timed
    /// work (cells, the hand-over, the physics, scripts) named in the cause when it explains the
    /// frame and listed in the work.
    #[test]
    fn the_line_names_the_lock_holder_the_heap_time_and_main_s_timed_work() {
        use engine_core::hitch::LockHolder;
        let holder = LockHolder {
            section: 0,
            thread: 3,
            start: 0x00aa_8430,
            call: 0x00fd_f080,
            call_name: "ReadFile".into(),
            wait_ns: 286_000_000,
            measured_ns: 285_000_000,
            cpu_ns: Some(280_000_000),
            site: String::new(),
            handoffs: 0,
            render_wait: 0,
        };
        let mut f = frame();
        f.stages = Some([2.8, 0.1, 4.7, 5.7, 1.3, 0.3, 405.1, 3.0, 0.0]);
        f.ms = 423.1;
        f.typical = 18.1;
        f.game[Count::KernelWaitNs as usize] = 399_100_000;
        f.game[Count::KernelWaits as usize] = 4;
        f.lock_holder = Some(holder.clone());
        assert_eq!(
            f.cause(),
            "waited 399 ms for the platform's locks (the IO thread (game thread 3) in ReadFile, main waited 286.0 ms; \
             it ran 280.0 of the last 285.0 ms waited (working under the lock))"
        );
        assert!(
            f.line().contains("the kernel lock's holder: the IO thread"),
            "{}",
            f.line()
        );
        let off_cpu = LockHolder {
            thread: 5,
            start: 0x0084_0000,
            call: 0,
            call_name: String::new(),
            cpu_ns: Some(3_000_000),
            ..holder.clone()
        };
        assert_eq!(
            holder_words(&off_cpu),
            "game thread 5 (starts at 00840000) outside a platform call, main waited 286.0 ms; it ran 3.0 of the last \
             285.0 ms waited (mostly off the processor)"
        );
        let unknown = LockHolder {
            cpu_ns: None,
            thread: 0,
            ..holder
        };
        assert_eq!(
            holder_words(&unknown),
            "the host or main in ReadFile, main waited 286.0 ms"
        );

        // Taken outside a platform call by the port's own code (a `kernel_guard` site), and many
        // short holds.
        let replying = LockHolder {
            thread: 4,
            start: 0x00aa_8430,
            call: 0x00fd_f2a0,
            call_name: "D3DXCreateTextureFromFileInMemory".into(),
            wait_ns: 18_300_000,
            render_wait: 1,
            ..LockHolder::default()
        };
        assert_eq!(
            holder_words(&replying),
            "the IO thread (game thread 4) in D3DXCreateTextureFromFileInMemory, main waited 18.3 ms; it was waiting for \
             a reply from the render thread"
        );
        let guarded = LockHolder {
            site: "crates/engine-core/src/units/platform.rs:1765".into(),
            handoffs: 3,
            wait_ns: 18_300_000,
            ..LockHolder::default()
        };
        assert_eq!(
            holder_words(&guarded),
            "the host or main in crates/engine-core/src/units/platform.rs:1765, main waited 18.3 ms; not one hold: the lock \
             changed hands 3 times while main waited"
        );

        // A game critical section's owner, named in the section wait's cause.
        let mut f = frame();
        f.ms = 72.0;
        f.typical = 16.7;
        f.stages = Some([22.0, 0.0, 2.9, 44.7, 0.4, 0.3, 0.0, 0.0, 0.1]);
        f.game[Count::SectionWaitNs as usize] = 35_200_000;
        f.game[Count::SectionWaits as usize] = 48;
        f.longest_wait = (3_600_000, WaitKind::Section, 0x00b6_6520);
        f.section_holder = Some(LockHolder {
            section: 0x0120_0010,
            thread: 4,
            start: 0x00aa_8430,
            call: 0x00fd_f2a0,
            call_name: "D3DXCreateTextureFromFileInMemory".into(),
            wait_ns: 3_600_000,
            measured_ns: 3_600_000,
            cpu_ns: Some(3_400_000),
            site: String::new(),
            handoffs: 0,
            render_wait: 0,
        });
        assert_eq!(
            f.cause(),
            "waited 35 ms for a lock another game thread held (at 00b66520) (section 01200010 owned by the IO thread \
             (game thread 4) in D3DXCreateTextureFromFileInMemory, main waited 3.6 ms; it ran 3.4 of the last 3.6 ms \
             waited (working under the lock))"
        );
        assert!(
            f.line()
                .contains("the critical section's owner: section 01200010"),
            "{}",
            f.line()
        );

        // A wait for the render thread named by what its present waited on.
        let mut f = frame();
        f.ms = 35.2;
        f.typical = 16.4;
        f.stages = Some([1.6, 0.1, 3.8, 4.3, 0.4, 19.9, 2.4, 2.7, 0.1]);
        {
            use engine_platform::stream_hitch::Count as S;
            f.stream[S::PresentWaitNs as usize] = 19_700_000;
            f.stream[S::AcquireNs as usize] = 16_200_000;
            f.stream[S::RenderSyncNs as usize] = 2_100_000;
            f.stream[S::SwapNs as usize] = 300_000;
        }
        assert_eq!(
            f.cause(),
            "waited 20 ms for the render thread (it waited for the window's next frame 16 ms, the queue thread's last \
             frame 2 ms)"
        );
        assert!(
            f.line().contains(
                "the render thread waited 16.2 ms for the window's frame, 2.1 for the queue thread"
            ),
            "{}",
            f.line()
        );

        // The maintainer's 181 ms wait in Present with the render thread's own waits near nothing:
        // where its frame went (a poll held behind the queue thread's submit, in this made-up
        // split) and the longest calls by name.
        let mut f = frame();
        f.ms = 194.1;
        f.typical = 10.6;
        f.stages = Some([2.0, 0.1, 2.5, 3.2, 0.6, 180.8, 3.3, 1.6, 0.0]);
        {
            use engine_platform::stream_hitch::{Call, Count as S};
            f.stream[S::PresentWaitNs as usize] = 180_600_000;
            f.stream[S::RenderBusyNs as usize] = 182_000_000;
            f.stream[S::RenderPollNs as usize] = 150_000_000;
            f.stream[S::RenderCreateNs as usize] = 40_000;
            f.stream[S::QueueBusyNs as usize] = 152_000_000;
            f.stream[S::QueueSubmitNs as usize] = 149_800_000;
            f.stream[S::QueueUploadNs as usize] = 400_000;
            f.longest_calls = [
                Some((Call::Poll, 150_100_000)),
                Some((Call::Submit, 149_800_000)),
            ];
        }
        assert_eq!(
            f.cause(),
            "waited 181 ms for the render thread (busy with polls 150 ms, the game's commands 32 ms; the longest \
             call: a poll on the render thread 150.1 ms, a submit on the queue thread 149.8 ms)"
        );
        assert!(
            f.line().contains(
                "the render thread on the game's commands 182.0 ms (its own work 32.0, polls 150.0), the queue \
                 thread on its jobs 152.0 ms (submits 149.8, uploads 0.4), the longest call a poll on the render \
                 thread 150.1 ms, a submit on the queue thread 149.8 ms"
            ),
            "{}",
            f.line()
        );
        // Its present's waits are not its own work: counted apart, as before.
        {
            use engine_platform::stream_hitch::Count as S;
            f.stream[S::AcquireNs as usize] = 20_000_000;
            f.stream[S::RenderSyncNs as usize] = 2_000_000;
        }
        assert_eq!(f.render_own(), 9_960_000);
        assert!(
            f.cause().starts_with(
                "waited 181 ms for the render thread (it waited for the window's next frame 20 ms, the queue \
                 thread's last frame 2 ms; busy with polls 150 ms, the game's commands 10 ms;"
            ),
            "{}",
            f.cause()
        );
        // The sun shadows' caster pipelines made on the render thread: counted and named apart from
        // the game's.
        {
            use engine_platform::stream_hitch::{Call, Count as S};
            f.stream[S::ShadowPipelines as usize] = 24;
            f.stream[S::ShadowPipelineNs as usize] = 160_000_000;
            f.longest_calls[0] = Some((Call::ShadowPipeline, 31_000_000));
        }
        assert!(
            f.cause().contains(
                "made 0 pipelines, 24 sun-shadow caster pipelines and 0 shader modules (160 ms)"
            ),
            "{}",
            f.cause()
        );
        assert!(
            f.line()
                .contains("24 sun-shadow caster pipelines made (160.0 ms)"),
            "{}",
            f.line()
        );
        // Those made on threads of their own while play goes on: named apart, no part of the wait.
        {
            use engine_platform::stream_hitch::Count as S;
            f.stream[S::ShadowPipelinesAhead as usize] = 3;
            f.stream[S::ShadowPipelineAheadNs as usize] = 21_000_000;
        }
        assert!(
            f.line()
                .contains("3 sun-shadow caster pipelines made on threads of their own (21.0 ms)"),
            "{}",
            f.line()
        );
        assert!(
            f.cause()
                .contains("24 sun-shadow caster pipelines and 0 shader modules (160 ms)"),
            "{}",
            f.cause()
        );
        assert!(
            f.line().contains(
                "the longest call a sun-shadow caster pipeline made on the render thread 31.0 ms"
            ),
            "{}",
            f.line()
        );
        // Main hardly waited for the render thread: its frame is not written out.
        let mut f = frame();
        {
            use engine_platform::stream_hitch::Count as S;
            f.stream[S::PresentWaitNs as usize] = 900_000;
            f.stream[S::RenderBusyNs as usize] = 8_000_000;
            f.stream[S::QueueBusyNs as usize] = 3_000_000;
        }
        assert!(f.render_frame_words().is_none());
        assert!(!f.line().contains("on the game's commands"), "{}", f.line());

        // The pause menu's open: the heap's measured time instead of the estimate, and the tiles
        // made.
        let mut f = frame();
        f.stages = Some([1.8, 0.1, 2.2, 3.2, 0.5, 0.2, 1.8, 104.3, 0.0]);
        f.ms = 114.0;
        f.typical = 13.8;
        f.game[Count::AllocsMain as usize] = 80_640;
        f.game[Count::FreesMain as usize] = 15_963;
        f.game[Count::HeapNsMain as usize] = 61_000_000;
        f.game[Count::TilesMade as usize] = 2_100;
        assert_eq!(
            f.cause(),
            "allocated 80,640 memory blocks (61 ms in the heap)"
        );
        let l = f.line();
        assert!(l.contains("main in the heap 61.0 ms"), "{l}");
        assert!(
            l.contains("interface tiles 2100 made, 0 destroyed, 0 hibernating"),
            "{l}"
        );

        // Cells attached on a running route: their time, the hand-over and the references given
        // their 3D.
        let mut f = frame();
        f.ms = 21.0;
        f.typical = 10.0;
        f.stages = Some([12.6, 0.1, 3.2, 2.8, 0.8, 0.3, 1.0, 0.2, 0.0]);
        f.game[Count::CellsAttached as usize] = 9;
        f.game[Count::CellAttachNs as usize] = 6_400_000;
        f.game[Count::LoadFinishNs as usize] = 3_100_000;
        f.game[Count::Refs3dAttached as usize] = 140;
        f.game[Count::HavokNsMain as usize] = 1_200_000;
        f.game[Count::HavokSteps as usize] = 2;
        f.game[Count::ScriptNsMain as usize] = 900_000;
        f.game[Count::ScriptRuns as usize] = 310;
        assert_eq!(
            f.cause(),
            "6 ms attaching cells; 3 ms finishing background loads on main; attached 9 cells"
        );
        let l = f.line();
        for part in [
            "cell attach 6.4 ms",
            "140 references given their 3D",
            "background loads on main in 3.1 ms",
            "the physics update 1.2 ms (2 steps)",
            "scripts 0.9 ms (310 runs)",
        ] {
            assert!(l.contains(part), "{part}: {l}");
        }
    }

    /// Main's reference changes that took Havok's global lock are named with their wait, and its
    /// wait for the lock taken whole (the world's lock); with none of them neither part is there.
    #[test]
    fn main_s_havok_lock_waits_are_named() {
        let mut f = frame();
        f.ms = 18.0;
        f.typical = 5.4;
        f.game[Count::HavokRefLocks as usize] = 412;
        f.game[Count::HavokRefWaitNs as usize] = 7_000_000;
        f.game[Count::HavokLockAllWaitNs as usize] = 1_300_000;
        let l = f.line();
        for part in [
            "412 Havok reference changes on main took the global lock (waited 7.0 ms)",
            "main waited 1.3 ms for the Havok world lock",
        ] {
            assert!(l.contains(part), "{part}: {l}");
        }
        let mut f = frame();
        f.ms = 18.0;
        f.typical = 5.4;
        let l = f.line();
        assert!(!l.contains("Havok reference changes"), "{l}");
        assert!(!l.contains("Havok world lock"), "{l}");
    }

    /// The line: the frame against the typical one, big from 16 ms, the place, the stages, only the
    /// counts that are not zero, the cause, and the lines the cap left out.
    #[test]
    fn the_line_says_the_frame_the_place_the_stages_the_work_and_the_cause() {
        let mut f = frame();
        f.game[Count::FreesMain as usize] = 22_093;
        f.game[Count::Textures as usize] = 4;
        f.left_out = 3;
        let l = f.line();
        assert!(
            l.starts_with(
                "hitch: 64.0 ms big (typical 11.9) frame 15431 at 312.4 s, GoodspringsWorld"
            ),
            "{l}"
        );
        assert!(l.contains("; stages ms: update 40.1, before draw 0.2, culling and set-up 3.1, world draw 6.0, after world 1.2, present 2.3, after present 11.0"), "{l}");
        assert!(
            l.contains(
                "; work: main's memory blocks 0 allocated, 22,093 freed, 4 textures created;"
            ),
            "{l}"
        );
        assert!(!l.contains("pipelines"), "zero counts are left out: {l}");
        assert!(
            l.contains(
                "; likely cause: freed 22,093 memory blocks; the update took 40 ms (3 hitches before this one not written"
            ),
            "{l}"
        );
        let mut f = frame();
        f.ms = 9.0;
        f.typical = 3.4;
        f.menu = true;
        f.stages = None;
        let l = f.line();
        assert!(
            l.starts_with("hitch: 9.0 ms (typical 3.4) frame 15431 at 312.4 s in a menu, "),
            "{l}"
        );
        assert!(!l.contains("stages"), "{l}");
    }

    /// A long frame tail is split into its parts in the order main runs them, with what the two
    /// task queues' drains ran (the three kinds that took longest, the time outside the tasks, the
    /// turns spent waiting for another thread's input) and the free-list sort's pool; the cause
    /// names the longest part. A short tail is not split.
    #[test]
    fn a_long_frame_tail_is_split_into_its_parts() {
        use engine_core::stage_time::{DrainStats, Tail};
        let mut f = frame();
        f.ms = 14.0;
        f.typical = 5.7;
        f.stages = Some([1.0, 0.0, 0.8, 2.5, 0.3, 0.1, 0.8, 8.1, 0.0]);
        let first = Some(DrainStats {
            ns: 100_000,
            tasks: 2,
            kinds: [
                (0x14, 2, 60_000),
                (0, 0, 0),
                (0, 0, 0),
                (0, 0, 0),
                (0, 0, 0),
                (0, 0, 0),
            ],
            ..DrainStats::default()
        });
        let secondary = Some(DrainStats {
            ns: 7_590_000,
            tasks: 12,
            waits: 1_500,
            kinds: [
                (0x07, 3, 300_000),
                (0x22, 2, 200_000),
                (0x14, 4, 100_000),
                (0x0e, 1, 7_000_000),
                (0, 0, 0),
                (0, 0, 0),
            ],
            other: (2, 50_000),
        });
        f.tail = Some(Tail {
            parts: [
                Some(100_000),
                Some(60_000),
                Some(20_000),
                Some(30_000),
                Some(10_000),
                Some(90_000),
                Some(0),
                Some(0),
                Some(20_000),
                Some(10_000),
                Some(7_600_000),
                Some(10_000),
                Some(100_000),
                Some(10_000),
                Some(40_000),
                Some(0),
                Some(10_000),
            ],
            drains: [first, secondary],
            tick: Some((37, Some(1_203))),
            havok_sync: Some(engine_core::stage_time::HavokSync {
                actors_ns: 20_000,
                actors: 3,
                nodes_ns: 40_000,
                nodes: 40,
                cells_ns: 10_000,
                runs: 1,
            }),
            main_share: Some(250),
        });
        let l = f.line();
        assert!(
            l.contains(
                "; frame tail parts ms: AI tasks: projectiles and explosions 0.1, AI tasks: animation scene graphs \
                 (bones) 0.1, AI tasks: detection lists 0.0, AI tasks: actors' process and ragdolls 0.0, AI tasks: \
                 Pip-Boy and child attaches 0.0, AI tasks: first task queue 0.1 (2 tasks: tag 0x14 x2 0.1 ms; 0.0 \
                 ms outside the tasks; tag 0x04 is the physics results applied: 3 actors' Havok sync 0.0 ms, 40 \
                 nodes updated 0.0 ms, the cells' update 0.0 ms), AI tasks: queued node updates 0.0, AI tasks: the \
                 rest 0.0, delayed script actions 0.0, task queue end input 0.0, task queue drain 7.6 (12 tasks: tag \
                 0x0e x1 7.0 ms, tag 0x07 x3 0.3 ms, tag 0x22 x2 0.2 ms and 2 more kinds; 0.0 ms outside the tasks, \
                 1,500 turns on an empty queue waiting for another thread's input), task queue begin input 0.0, \
                 queued menu open, support menus and prints 0.1, other steps 0.0, free-list sort 0.0 (pool 37, 1,203 \
                 in its free list), the end of OnIdle 0.0, the game's loop to the host 0.0; main was on the \
                 processor for 2.0 of the 8.1 ms to OnIdle's end;"
            ),
            "{l}"
        );
        assert!(
            l.contains(
                "likely cause: the frame tail took 8 ms (most in the task queue drain, 7.6 ms; main on the \
                 processor for 25% of the tail) with no one-off work counted"
            ),
            "{l}"
        );
        // A part not passed (one processor: no task queue) is left out; a pool not in the table is
        // said so.
        let t = f.tail.as_mut().unwrap();
        t.parts[9..12].fill(None);
        t.drains[1] = None;
        t.tick = Some((5, None));
        let l = f.line();
        assert!(
            l.contains("delayed script actions 0.0, queued menu open"),
            "{l}"
        );
        assert!(
            l.contains("free-list sort 0.0 (pool 5: none in the table)"),
            "{l}"
        );
        // A short tail is not split.
        f.stages = Some([1.0, 0.0, 0.8, 2.5, 0.3, 0.1, 0.8, 1.9, 0.0]);
        assert!(!f.line().contains("frame tail parts"));
    }

    /// A section's owner in no locked platform call is said so (it may be running game code, in a
    /// sync import or a device call, which it does not note), and a low share of processor time as
    /// blocked or off the processor.
    #[test]
    fn a_section_owner_in_no_locked_call_is_said_so() {
        let h = engine_core::hitch::LockHolder {
            section: 0x0120_0010,
            thread: 4,
            start: 0,
            call: 0,
            call_name: String::new(),
            wait_ns: 5_000_000,
            measured_ns: 5_000_000,
            cpu_ns: Some(500_000),
            site: String::new(),
            handoffs: 0,
            render_wait: 0,
        };
        assert_eq!(
            holder_words(&h),
            "section 01200010 owned by game thread 4 in no locked platform call, main waited 5.0 ms; it ran 0.5 of \
             the last 5.0 ms waited (blocked or off the processor)"
        );
    }

    #[test]
    fn stages_come_from_the_stage_columns() {
        let mut v = vec![(0.0, 0u64); engine_core::stage_time::COLUMNS];
        v[Column::U as usize] = (4000.0, 1);
        v[Column::PassTail as usize] = (500.0, 1);
        v[Column::AfterPass as usize] = (250.0, 1);
        v[Column::P1 as usize] = (1000.0, 1);
        v[Column::W as usize] = (2000.0, 1);
        v[Column::GameTail as usize] = (1500.0, 1);
        v[Column::HostGap as usize] = (250.0, 1);
        assert_eq!(
            stages_of(&v),
            [4.0, 0.0, 0.0, 0.0, 0.75, 0.0, 3.0, 1.5, 0.25]
        );
        assert_eq!(thousands(1_234_567), "1,234,567");
        assert_eq!(thousands(999), "999");
        assert_eq!(bytes(1536), "2 KB");
    }
}
