//! Direct device calls, recording, replay and deferral during world drawing.

use super::*;

// ---------------------------------------------------------------------------------------------
// The world draw's device calls made directly (`NV_DRAW_DIRECT`, step 2 of the native draw path).
//
// The typed draw code calls the Direct3D 9 device about 16,500 times a frame in a crowded street. Each
// call went by address (`Engine::vcall`: the vtable read, the call cache, the call stack, the time
// slice), then through [`device_call`] (a park check, the late-registration check, the device lock
// taken and given back). While the world draw's two halves run with the switch on ([`direct_begin`]),
// [`device_vcall`] reads the vtable slot and calls the device function found by its slot
// ([`Locked::device`]) at once, and the device lock is taken at the first such call and kept until
// the halves end. It is given back whenever the thread leaves guest code to wait ([`release_direct`],
// from `World::leave_guest`: a contended lock, an event, a sleep), so a thread that waits on main
// never waits for the device lock main holds, and when another thread waits for it the hold is given
// up for the rest of the half (each call then locks as before). The functions called, their arguments and their order are the same as by
// address: the command stream and the model see the same calls.
// ---------------------------------------------------------------------------------------------

thread_local! {
    /// This thread's direct calls: 0 off, 1 on, 2 on and holding the device lock for them, 3 on with the
    /// hold given up for the rest of the half (another thread waited for the device lock).
    static DIRECT: Cell<u8> = const { Cell::new(0) };
    /// The world the held device lock is of (with 2).
    static DIRECT_WORLD: Cell<Option<&'static World>> = const { Cell::new(None) };
    /// The calls this thread made directly (tests).
    static DIRECT_CALLS: Cell<u64> = const { Cell::new(0) };
}

/// `NV_DRAW_DIRECT`: on unless `0`.
fn direct_wanted() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    DIRECT_FORCED.load(Ordering::Relaxed)
        || *ON.get_or_init(|| std::env::var("NV_DRAW_DIRECT").map_or(true, |v| v != "0"))
}

static DIRECT_FORCED: AtomicBool = AtomicBool::new(false);

/// Tests: direct calls on for every run from now on, whatever `NV_DRAW_DIRECT` says.
#[doc(hidden)]
pub fn force_direct_for_tests() {
    DIRECT_FORCED.store(true, Ordering::Relaxed);
}

/// How many device calls this thread has made directly (tests).
#[doc(hidden)]
pub fn direct_calls() -> u64 {
    DIRECT_CALLS.with(Cell::get)
}

/// Whether this thread has direct calls on and holds the device lock for them (tests).
#[doc(hidden)]
pub fn direct_holds() -> bool {
    DIRECT.with(Cell::get) == 2
}

/// Whether this thread has direct calls on, the device lock held for them or not yet (tests: a
/// native section's pass turns them on, `native_draw::pass`).
#[doc(hidden)]
pub fn direct_on_here() -> bool {
    DIRECT.with(Cell::get) != 0
}

/// The world draw's halves begin on `e`'s thread: direct calls on with the switch (stepped threads too, where
/// a call goes by its address with the time slice counted as by the vtable, so a stepped run is unchanged).
/// Answers whether they were turned on here (then [`direct_end`] after the halves).
pub fn direct_begin(_e: &Engine) -> bool {
    if !direct_wanted() || DIRECT.with(Cell::get) != 0 {
        return false;
    }
    DIRECT.with(|d| d.set(1));
    native_look_again();
    true
}

/// The halves ended: the held device lock given back (only when this thread still holds it), direct
/// calls off.
pub fn direct_end() {
    if DIRECT.with(Cell::get) == 2 {
        if let Some(w) = DIRECT_WORLD.with(Cell::get) {
            if w.device.held_here() {
                w.device.unlock();
            }
        }
    }
    DIRECT.with(|d| d.set(0));
    DIRECT_WORLD.with(|d| d.set(None));
    native_look_again();
}

/// One world-draw half's direct calls ([`direct_begin`]), ended ([`direct_end`]) when dropped, also
/// when the half panics: the drawing code's guard (`draw_thread`'s halves, main's and the drawing
/// helper's alike).
pub struct DirectHalf(bool);

impl DirectHalf {
    pub fn begin(e: &Engine) -> DirectHalf {
        DirectHalf(direct_begin(e))
    }
}

impl Drop for DirectHalf {
    fn drop(&mut self) {
        if self.0 {
            direct_end();
        }
    }
}

/// The direct calls' hold given back (this thread is about to wait, or gives the kernel lock up
/// for pure work): only when it is the only hold of the device lock on this thread. Every device
/// call takes the lock again on top of the hold ([`device_call_lock`]), so depth 1 means no device
/// function is running here.
pub(super) fn release_direct(w: &World) {
    if DIRECT.with(Cell::get) == 2
        && w.device.held_here()
        && w.device.depth.load(Ordering::Relaxed) == 1
    {
        w.device.unlock();
        DIRECT.with(|d| d.set(1));
        native_look_again();
    }
}

/// The device lock for one device call ([`device_call`], [`device_vcall_direct`]), given back when
/// the guard drops: with direct calls on, the half's hold taken or given up first ([`direct_hold`]);
/// then the call's own hold, re-entrant on top of the half's (a depth count when the half holds
/// it), so a nested call never finds depth 1 inside a device function.
#[inline]
pub(super) fn device_call_lock(e: &Engine, world: &'static World) -> DeviceGuard {
    if DIRECT.with(Cell::get) != 0 {
        direct_hold(e, world);
    }
    if !world.device.held_here() {
        park_here(e);
    }
    world.device.lock(world);
    DeviceGuard(world, std::marker::PhantomData)
}

/// The half's hold of the device lock: taken at its first device call (1 -> 2); given up for the
/// rest of the half (2 -> 3) when another thread waits for the device lock between two calls, so
/// from then on every call locks and unlocks as without direct calls and the waiter gets the
/// lock as it did before them. The next half's [`direct_begin`] starts again at 1.
fn direct_hold(e: &Engine, world: &'static World) {
    match DIRECT.with(Cell::get) {
        1 if !world.device.held_here() => {
            park_here(e);
            world.device.lock(world);
            DIRECT.with(|d| d.set(2));
            DIRECT_WORLD.with(|d| d.set(Some(world)));
            native_look_again();
        }
        2 if world.device.held_here()
            && world.device.depth.load(Ordering::Relaxed) == 1
            && world.device.waiters.load(Ordering::SeqCst) > 0 =>
        {
            world.device.unlock();
            DIRECT.with(|d| d.set(3));
            native_look_again();
        }
        _ => {}
    }
}

/// `this->vtable[slot / 4](args)` for the typed draw code's calls into the Direct3D 9 device: with
/// direct calls on and the slot one of the layer's device functions, that function called at once
/// under the held device lock; otherwise [`Engine::vcall`] (a hooked slot, a diagnostic, no real
/// threads, the switch off).
#[inline]
pub fn device_vcall(e: &mut Engine, this: u32, slot: u32, args: &[u32]) -> Ret {
    if crate::native_draw::ever() {
        if let Some((addr, r)) = native_ready(e, this, slot) {
            if let Some(ret) = native_vcall(e, this, slot, args, addr, r) {
                return ret;
            }
        }
    }
    device_vcall_usual(e, this, slot, args)
}

/// [`device_vcall`] the usual way (no native section's taking).
#[inline]
fn device_vcall_usual(e: &mut Engine, this: u32, slot: u32, args: &[u32]) -> Ret {
    let note = note_device_call(e, this, slot, args);
    if note == Note::Deferred {
        return crate::abi::RetVal::into_ret(0u32);
    }
    let _call = NotedCall::enter(note);
    if DIRECT.with(Cell::get) == 0 || e.diagnosing_direct() {
        return e.vcall(this, slot, args);
    }
    device_vcall_direct(e, this, slot, args)
}

#[inline(never)]
fn device_vcall_direct(e: &mut Engine, this: u32, slot: u32, args: &[u32]) -> Ret {
    let addr = e.mem.u32(e.mem.u32(this).wrapping_add(slot));
    let mut words = [0u32; 16];
    if args.len() >= words.len() || device_slot(addr).is_none() {
        return e.vcall(this, slot, args);
    }
    words[0] = this;
    words[1..=args.len()].copy_from_slice(args);
    DIRECT_CALLS.with(|c| c.set(c.get() + 1));
    // Stepped threads: by its address (the slot read here), the time slice counted as for any call.
    let Some(r) = e.real.as_ref() else {
        return e.call(addr, &words[..=args.len()]);
    };
    let world = r.world;
    let _held = device_call_lock(e, world);
    if world.late_count.load(Ordering::Acquire) != e.real.as_ref().map_or(0, |r| r.late_seen) {
        sync_registered(e);
    }
    // Not one of the device lock's functions (registered otherwise): by address.
    let Some(f) = e.real.as_ref().and_then(|r| r.locked.device(addr)) else {
        drop(_held);
        return e.vcall(this, slot, args);
    };
    if e.counting_calls() {
        crate::call_count::count_direct(e, addr);
    }
    e.call_stack.push(addr);
    let ret = f(e, &words[..=args.len()]);
    e.call_stack.pop();
    ret
}

// ---------------------------------------------------------------------------------------------
// A native section's calls taken at the device entry (`measure\dx9-removal` DESIGN.md F, PR 1.1:
// "routing of the set and draw slots to the context at the device entry"; PR 1.2: the typed draw
// code's values written straight into the recording context).
//
// Inside a section (`crate::native_draw`) whose half holds the device lock (direct calls holding,
// 2), a call of one of the slots the section takes goes from the typed draw code's device
// functions ([`device_typed`], [`device_words`], [`device_vcall`]) straight into the section: the
// layer's direct write for its kind (`native_draw::Direct`) with the call's values as they are,
// or, when that write declines (a load due, a refusal, an object let go of for good), the layer's
// function for the slot ([`native_entry_run`]). Everything the usual way does before that
// function comes to nothing in that state, so it is skipped: the recorder's note (nothing
// watched), the hold's checks (held, nobody waiting, so nothing given up), the lock taken again,
// the late registrations (none since this thread's last look), the words and the function looked
// up by the slot (the same function, its vtable word still the layer's). Anything else (stepped
// threads, a waiter, a diagnostic, a slot replaced by a mod or registered over) goes the usual way,
// so the layer's function, its answer and its effects are those of the usual way.
//
// The conditions that hold for a whole half are looked at once ([`READY`], at the first call after
// any of them changed: a section opened or ended, the half's hold taken, given up or given back,
// the recorder's watch, a registration seen, a test switch), not at every call. Each call tests
// what another thread can change at any time (a waiter, a registration, a diagnostic of the
// engine's) and the slot's vtable word (two memory reads), as before.
// ---------------------------------------------------------------------------------------------

/// [`Ready::state`]: look at the conditions at the next call; not ready (until one changes); ready.
const LOOK: u8 = 0;
const NOT_READY: u8 = 1;
const IS_READY: u8 = 2;

/// This thread's device entry ([`READY`]): what the conditions that hold for a whole half were
/// found to be at the last look.
#[derive(Clone, Copy)]
struct Ready {
    state: u8,
    /// The world's registration count at the look (this thread had taken them all then).
    late: usize,
    /// Where the layer put its device functions ([`DeviceWriter::code`]).
    code: u32,
    /// The slots a section takes (`native_draw::Hooks::own`; a bit for each slot word from 0xb0)
    /// whose registered function was the layer's own at the look.
    own: u128,
    world: Option<&'static World>,
    hooks: Option<&'static crate::native_draw::Hooks>,
    /// The layer's direct writes when on (`native_draw::direct_on`): `native_draw::Hooks::direct`,
    /// or its checked form when `native_draw::check_on` (`native_draw::Hooks::check`).
    direct: Option<&'static crate::native_draw::Direct>,
    /// The typed draw code's writer when on ([`device_writer`]): [`device_typed`] takes a
    /// section's calls only then, as before.
    writer: Option<&'static DeviceWriter>,
}

impl Ready {
    const LOOK: Ready = Ready {
        state: LOOK,
        late: 0,
        code: 0,
        own: 0,
        world: None,
        hooks: None,
        direct: None,
        writer: None,
    };
}

thread_local! {
    /// This thread's device entry, looked at once a half ([`native_look`]).
    static READY: Cell<Ready> = const { Cell::new(Ready::LOOK) };
}

/// Something the device entry's look sums up changed on this thread: looked at again at the next
/// device call.
#[inline]
pub(crate) fn native_look_again() {
    READY.with(|r| r.set(Ready::LOOK));
}

/// The device entry's test of a call of device slot `slot` on `this`: this thread's look (made
/// again first when something changed) found the half ready and the function registered at the
/// slot the layer's own; nobody waits for the device lock; nothing was registered since the look;
/// no per-call diagnostic; the slot's vtable word still the layer's. The slot's address and the
/// look; `None` otherwise (the usual way).
#[inline(always)]
fn native_ready(e: &Engine, this: u32, slot: u32) -> Option<(u32, Ready)> {
    let mut r = READY.with(Cell::get);
    if r.state != IS_READY {
        if r.state == NOT_READY {
            return None;
        }
        r = native_look(e);
        if r.state != IS_READY {
            return None;
        }
    }
    let world = r.world?;
    if r.own & crate::native_draw::slot_bit(slot) == 0
        || world.device.waiters.load(Ordering::SeqCst) != 0
        || e.diagnosing_direct()
        || e.counting_calls()
    {
        return None;
    }
    if world.late_count.load(Ordering::Acquire) != r.late {
        // A registration since the look: the usual way takes it, the next call looks again.
        native_look_again();
        return None;
    }
    // The per-call guard the look stands for (what the usual way's device entry checked at every
    // call before the look): a change that did not look again is caught here in debug builds.
    #[cfg(debug_assertions)]
    native_ready_guard(e, slot, &r, world);
    let addr = e.mem.u32(e.mem.u32(this).wrapping_add(slot));
    (addr == r.code.wrapping_add(slot)).then_some((addr, r))
}

/// Debug builds: the per-call guard the look stands for, at every call [`native_ready`] lets
/// through: the half holds the device lock (direct calls 2), nothing watched, in a section, the
/// device entry's taking on, the look's world the engine's, this thread's registrations those of
/// the look (the same count seen), and the function registered at the slot the layer's own.
#[cfg(debug_assertions)]
fn native_ready_guard(e: &Engine, slot: u32, r: &Ready, world: &'static World) {
    let held = world.device.held_here();
    let direct = DIRECT.with(Cell::get);
    let recording = RECORDING.with(Cell::get);
    let section = crate::native_draw::in_section();
    let entry = crate::native_draw::entry_on();
    let same_world = e
        .real
        .as_ref()
        .is_some_and(|c| std::ptr::eq(c.world, world));
    let late_seen = e.real.as_ref().map(|c| c.late_seen);
    let own = r.hooks.and_then(|h| (h.own)(slot)).is_some_and(|(f, _)| {
        e.real.as_ref().is_some_and(|c| {
            c.locked
                .device(r.code.wrapping_add(slot))
                .is_some_and(|g| crate::abi::same_fn(g, f))
        })
    });
    assert!(
        held && direct == 2
            && recording == 0
            && section
            && entry
            && same_world
            && late_seen == Some(r.late)
            && own,
        "the device entry's look is stale: device lock held here {held}, direct calls {direct}, \
         recorder {recording}, in a section {section}, taking on {entry}, the same world \
         {same_world}, registrations seen {late_seen:?} (at the look {}), the layer's own function \
         at slot {slot:#x} {own}",
        r.late
    );
}

/// The device entry's look ([`READY`]): inside a section, the device entry's taking on, the half
/// holding the device lock, nothing watched, and every registration taken; then which slots a
/// section takes still have the layer's own function registered. Stored for the calls after.
#[cold]
#[inline(never)]
fn native_look(e: &Engine) -> Ready {
    let ready = native_looked(e).unwrap_or(Ready {
        state: NOT_READY,
        ..Ready::LOOK
    });
    READY.with(|c| c.set(ready));
    ready
}

fn native_looked(e: &Engine) -> Option<Ready> {
    if !crate::native_draw::in_section()
        || !crate::native_draw::entry_on()
        || DIRECT.with(Cell::get) != 2
        || RECORDING.with(Cell::get) != 0
    {
        return None;
    }
    let code = DEVICE_WRITER.get()?.code;
    let hooks = crate::native_draw::hooks()?;
    let r = e.real.as_ref()?;
    let world = r.world;
    if !world.device.held_here() || world.late_count.load(Ordering::Acquire) != r.late_seen {
        return None;
    }
    let mut own = 0u128;
    for b in 0..128u32 {
        let slot = 0xb0 + 4 * b;
        let Some((f, _)) = (hooks.own)(slot) else {
            continue;
        };
        if r.locked
            .device(code.wrapping_add(slot))
            .is_some_and(|g| crate::abi::same_fn(g, f))
        {
            own |= 1 << b;
        }
    }
    Some(Ready {
        state: IS_READY,
        late: r.late_seen,
        code,
        own,
        world: Some(world),
        hooks: Some(hooks),
        direct: crate::native_draw::direct_on().then(|| {
            if crate::native_draw::check_on() {
                &hooks.check
            } else {
                &hooks.direct
            }
        }),
        writer: device_writer(),
    })
}

/// The call [`native_ready`] allowed, made by `call`: the device lock one level deeper and the
/// slot's address on the call stack meanwhile, as the usual way keeps them.
#[inline(always)]
fn native_entry_run(e: &mut Engine, addr: u32, call: impl FnOnce(&mut Engine) -> u32) -> Ret {
    let world = e.real.as_ref().expect("checked by native_ready").world;
    // Held here: one level deeper, nothing else.
    world.device.lock(world);
    let _held = DeviceGuard(world, std::marker::PhantomData);
    DIRECT_CALLS.with(|c| c.set(c.get() + 1));
    NATIVE_ENTRY_CALLS.with(|c| c.set(c.get() + 1));
    e.call_stack.push(addr);
    let ret = call(e);
    e.call_stack.pop();
    crate::abi::RetVal::into_ret(ret)
}

/// `D3D_OK`, a direct write's answer.
#[inline(always)]
fn native_ok() -> Ret {
    crate::abi::RetVal::into_ret(0u32)
}

/// [`device_vcall`] of a call [`native_ready`] allowed: written straight in when the slot is one
/// the direct writes take ([`crate::native_draw::DIRECT_SLOTS`]), else (or when the write
/// declines) made through the layer's `native_draw::Hooks::entry`; `None` (nothing done) when the
/// words are not the slot's.
#[inline(never)]
fn native_vcall(
    e: &mut Engine,
    this: u32,
    slot: u32,
    args: &[u32],
    addr: u32,
    r: Ready,
) -> Option<Ret> {
    let h = r.hooks?;
    let (_, words) = (h.own)(slot)?;
    if args.len() != words {
        return None;
    }
    if let Some(d) = r.direct {
        if crate::native_draw::DIRECT_SLOTS & crate::native_draw::slot_bit(slot) != 0
            && crate::native_draw::direct_words(d, e, this, slot, args)
        {
            return Some(native_ok());
        }
    }
    Some(native_entry_run(e, addr, |e| {
        (h.entry)(e, this, slot, args)
    }))
}

thread_local! {
    /// The device calls this thread made through the layer's function at the device entry
    /// ([`native_entry_run`]; the direct writes the layer counts in its section).
    static NATIVE_ENTRY_CALLS: Cell<u64> = const { Cell::new(0) };
}

/// How many device calls this thread made through the layer's function at the device entry inside
/// a native section (the log; tests). The direct writes are counted by the layer.
#[doc(hidden)]
pub fn native_entry_calls() -> u64 {
    NATIVE_ENTRY_CALLS.with(Cell::get)
}

/// [`device_vcall`] of `slot` with `args`, written straight into a native section through
/// `direct` when [`native_ready`] allows it ([`native_vcall`]'s steps with the kind's direct
/// write named by the caller); the usual way otherwise. For the typed draw code's calls of slots
/// the writer ([`DeviceWriter`]) does not have.
#[inline(always)]
fn device_words(
    e: &mut Engine,
    this: u32,
    slot: u32,
    args: &[u32],
    direct: impl FnOnce(&mut Engine, &'static crate::native_draw::Direct) -> bool,
) -> Ret {
    if crate::native_draw::ever() {
        if let Some((addr, r)) = native_ready(e, this, slot) {
            if let Some(h) = r.hooks {
                debug_assert_eq!((h.own)(slot).map(|o| o.1), Some(args.len()));
                if r.direct.is_some_and(|d| direct(e, d)) {
                    return native_ok();
                }
                return native_entry_run(e, addr, |e| (h.entry)(e, this, slot, args));
            }
        }
    }
    device_vcall_usual(e, this, slot, args)
}

/// The platform layer's Direct3D 9 device functions the world draw calls most, as plain Rust
/// functions: the typed draw code's writer (`NV_DRAW_WRITER`, on by default; `=0` sends every call
/// through [`device_vcall`]). Each entry is the function registered at the device slot (the words
/// form, as the vtable reaches it) and the same function taking its arguments as they are.
/// [`device_set_render_state`] and its kin call the second where [`device_vcall`] would have run
/// the first: the same function, the same order, the same locks; only the slot's look-ups and the
/// packing of the arguments into words go.
#[allow(clippy::type_complexity)]
pub struct DeviceWriter {
    /// Where the layer put its device functions: slot byte offset `s`'s at `code + s` (the device's
    /// vtable holds these words while nothing replaced them).
    pub code: u32,
    pub render_state: (AbiFn, fn(&mut Engine, u32, u32, u32) -> u32),
    pub stage_state: (AbiFn, fn(&mut Engine, u32, u32, u32, u32) -> u32),
    pub sampler_state: (AbiFn, fn(&mut Engine, u32, u32, u32, u32) -> u32),
    pub texture: (AbiFn, fn(&mut Engine, u32, u32, u32) -> u32),
    pub stream_source: (AbiFn, fn(&mut Engine, u32, u32, u32, u32, u32) -> u32),
    pub draw_primitive: (AbiFn, fn(&mut Engine, u32, u32, u32, u32) -> u32),
    pub draw_indexed_primitive: (
        AbiFn,
        fn(&mut Engine, u32, u32, u32, u32, u32, u32, u32) -> u32,
    ),
    pub vertex_constants: (AbiFn, fn(&mut Engine, u32, u32, u32, u32) -> u32),
    pub pixel_constants: (AbiFn, fn(&mut Engine, u32, u32, u32, u32) -> u32),
}

static DEVICE_WRITER: std::sync::OnceLock<&'static DeviceWriter> = std::sync::OnceLock::new();

/// `NV_DRAW_WRITER`: 0 not read yet, 1 on, 2 off.
static DEVICE_WRITER_ON: std::sync::atomic::AtomicU8 = std::sync::atomic::AtomicU8::new(0);

/// The platform layer gives the typed draw code its device functions ([`DeviceWriter`]); the first
/// call wins (the layer is the same for the whole program).
pub fn install_device_writer(writer: &'static DeviceWriter) {
    let _ = DEVICE_WRITER.set(writer);
}

/// The writer when installed and on (`NV_DRAW_WRITER` is not `0`).
#[inline(always)]
fn device_writer() -> Option<&'static DeviceWriter> {
    let w = DEVICE_WRITER.get()?;
    match DEVICE_WRITER_ON.load(Ordering::Relaxed) {
        1 => Some(w),
        2 => None,
        _ => {
            let on = std::env::var("NV_DRAW_WRITER").map_or(true, |v| v != "0");
            DEVICE_WRITER_ON.store(if on { 1 } else { 2 }, Ordering::Relaxed);
            on.then_some(w)
        }
    }
}

/// [`device_vcall`] of `slot` with `args`, the writer's function `pick` names called as `typed`
/// when that call would run it: direct calls on, no diagnostic, the device's vtable word for `slot`
/// still the layer's own (read at every call: a mod that replaced the slot, or anything that
/// patched the vtable, gets the call by its word as before), and the function registered there the
/// layer's (a wrap of ours registered over it gets the call by address as before). Anything else
/// takes [`device_vcall`]'s path. Cost of the tests: two memory reads and a compare for the slot,
/// one pointer compare for the registration. Inside a native section the call is written straight
/// into it through `direct` when [`native_ready`] allows it, or made through `typed` when that
/// write declines ([`native_entry_run`]).
#[inline(always)]
fn device_typed(
    e: &mut Engine,
    this: u32,
    slot: u32,
    args: &[u32],
    pick: fn(&'static DeviceWriter) -> AbiFn,
    typed: impl FnOnce(&mut Engine, &'static DeviceWriter) -> u32,
    direct: impl FnOnce(&mut Engine, &'static crate::native_draw::Direct) -> bool,
) -> Ret {
    if crate::native_draw::ever() {
        if let Some((addr, r)) = native_ready(e, this, slot) {
            if let (Some(w), Some(h)) = (r.writer, r.hooks) {
                // The function the look found registered at the slot is the writer's.
                debug_assert!((h.own)(slot).is_some_and(|o| crate::abi::same_fn(o.0, pick(w))));
                if r.direct.is_some_and(|d| direct(e, d)) {
                    return native_ok();
                }
                return native_entry_run(e, addr, |e| typed(e, w));
            }
        }
    }
    let note = note_device_call(e, this, slot, args);
    if note == Note::Deferred {
        return crate::abi::RetVal::into_ret(0u32);
    }
    let _call = NotedCall::enter(note);
    if DIRECT.with(Cell::get) == 0 || e.diagnosing_direct() {
        return e.vcall(this, slot, args);
    }
    let Some(w) = device_writer() else {
        return device_vcall_direct(e, this, slot, args);
    };
    let addr = e.mem.u32(e.mem.u32(this).wrapping_add(slot));
    if addr != w.code.wrapping_add(slot) || args.len() >= 16 {
        return device_vcall_direct(e, this, slot, args);
    }
    let expect = pick(w);
    let mut words = [0u32; 16];
    words[0] = this;
    words[1..=args.len()].copy_from_slice(args);
    let words = &words[..=args.len()];
    // From here [`device_vcall_direct`]'s steps, with `typed` where it would call `expect`.
    DIRECT_CALLS.with(|c| c.set(c.get() + 1));
    let Some(r) = e.real.as_ref() else {
        return e.call_typed(addr, expect, words, |e| typed(e, w));
    };
    let world = r.world;
    let _held = device_call_lock(e, world);
    if world.late_count.load(Ordering::Acquire) != e.real.as_ref().map_or(0, |r| r.late_seen) {
        sync_registered(e);
    }
    let Some(f) = e.real.as_ref().and_then(|r| r.locked.device(addr)) else {
        drop(_held);
        return e.vcall(this, slot, args);
    };
    if e.counting_calls() {
        crate::call_count::count_direct(e, addr);
    }
    e.call_stack.push(addr);
    let ret = if crate::abi::same_fn(f, expect) {
        crate::abi::RetVal::into_ret(typed(e, w))
    } else {
        f(e, words)
    };
    e.call_stack.pop();
    ret
}

/// `SetRenderState(state, value)` on `device` through the writer ([`device_typed`]).
#[inline]
pub fn device_set_render_state(e: &mut Engine, device: u32, state: u32, value: u32) -> Ret {
    device_typed(
        e,
        device,
        0xe4,
        &[state, value],
        |w| w.render_state.0,
        |e, w| (w.render_state.1)(e, device, state, value),
        |e, d| (d.render_state)(e, device, state, value),
    )
}

/// `SetTextureStageState(stage, kind, value)` on `device` through the writer ([`device_typed`]).
#[inline]
pub fn device_set_stage_state(
    e: &mut Engine,
    device: u32,
    stage: u32,
    kind: u32,
    value: u32,
) -> Ret {
    device_typed(
        e,
        device,
        0x10c,
        &[stage, kind, value],
        |w| w.stage_state.0,
        |e, w| (w.stage_state.1)(e, device, stage, kind, value),
        |e, d| (d.stage_state)(e, device, stage, kind, value),
    )
}

/// `SetSamplerState(sampler, kind, value)` on `device` through the writer ([`device_typed`]).
#[inline]
pub fn device_set_sampler_state(
    e: &mut Engine,
    device: u32,
    sampler: u32,
    kind: u32,
    value: u32,
) -> Ret {
    device_typed(
        e,
        device,
        0x114,
        &[sampler, kind, value],
        |w| w.sampler_state.0,
        |e, w| (w.sampler_state.1)(e, device, sampler, kind, value),
        |e, d| (d.sampler_state)(e, device, sampler, kind, value),
    )
}

/// `SetTexture(sampler, texture)` on `device` through the writer ([`device_typed`]).
#[inline]
pub fn device_set_texture(e: &mut Engine, device: u32, sampler: u32, texture: u32) -> Ret {
    device_typed(
        e,
        device,
        0x104,
        &[sampler, texture],
        |w| w.texture.0,
        |e, w| (w.texture.1)(e, device, sampler, texture),
        |e, d| (d.texture)(e, device, sampler, texture),
    )
}

/// `SetStreamSource(stream, buffer, offset, stride)` on `device` through the writer
/// ([`device_typed`]).
#[inline]
pub fn device_set_stream_source(
    e: &mut Engine,
    device: u32,
    stream: u32,
    buffer: u32,
    offset: u32,
    stride: u32,
) -> Ret {
    device_typed(
        e,
        device,
        0x190,
        &[stream, buffer, offset, stride],
        |w| w.stream_source.0,
        |e, w| (w.stream_source.1)(e, device, stream, buffer, offset, stride),
        |e, d| (d.stream_source)(e, device, stream, buffer, offset, stride),
    )
}

/// `DrawPrimitive(kind, start, count)` on `device` through the writer ([`device_typed`]).
#[inline]
pub fn device_draw_primitive(
    e: &mut Engine,
    device: u32,
    kind: u32,
    start: u32,
    count: u32,
) -> Ret {
    device_typed(
        e,
        device,
        0x144,
        &[kind, start, count],
        |w| w.draw_primitive.0,
        |e, w| (w.draw_primitive.1)(e, device, kind, start, count),
        |e, d| (d.draw)(e, device, kind, start, count),
    )
}

/// `DrawIndexedPrimitive(kind, base vertex, min index, vertices, start index, count)` on `device`
/// through the writer ([`device_typed`]).
#[inline]
#[allow(clippy::too_many_arguments)]
pub fn device_draw_indexed_primitive(
    e: &mut Engine,
    device: u32,
    kind: u32,
    base_vertex: u32,
    min_index: u32,
    vertices: u32,
    start_index: u32,
    count: u32,
) -> Ret {
    device_typed(
        e,
        device,
        0x148,
        &[kind, base_vertex, min_index, vertices, start_index, count],
        |w| w.draw_indexed_primitive.0,
        |e, w| {
            (w.draw_indexed_primitive.1)(
                e,
                device,
                kind,
                base_vertex,
                min_index,
                vertices,
                start_index,
                count,
            )
        },
        |e, d| {
            (d.draw_indexed)(
                e,
                device,
                kind,
                base_vertex,
                min_index,
                vertices,
                start_index,
                count,
            )
        },
    )
}

/// `SetVertexShaderConstantF(start, data, count)` on `device` through the writer
/// ([`device_typed`]): the registers are read at `data`, the address the caller hands over.
#[inline]
pub fn device_set_vertex_constants(
    e: &mut Engine,
    device: u32,
    start: u32,
    data: u32,
    count: u32,
) -> Ret {
    device_typed(
        e,
        device,
        0x178,
        &[start, data, count],
        |w| w.vertex_constants.0,
        |e, w| (w.vertex_constants.1)(e, device, start, data, count),
        |e, d| (d.constants)(e, device, 0, start, data, count),
    )
}

/// The constant set of device slot `slot` (`start, data, count`) on `device`: the float sets
/// (0x178 vertex, 0x1b4 pixel) through the writer, the integer and boolean ones written straight
/// into a native section ([`device_words`]), any other slot by [`device_vcall`].
#[inline]
pub fn device_set_constants(
    e: &mut Engine,
    device: u32,
    slot: u32,
    start: u32,
    data: u32,
    count: u32,
) -> Ret {
    match slot {
        0x178 => device_set_vertex_constants(e, device, start, data, count),
        0x1b4 => device_set_pixel_constants(e, device, start, data, count),
        0x180 | 0x188 | 0x1bc | 0x1c4 => {
            let kind = crate::native_draw::constant_kind(slot).expect("a constant set's slot");
            device_words(e, device, slot, &[start, data, count], |e, d| {
                (d.constants)(e, device, kind, start, data, count)
            })
        }
        _ => device_vcall(e, device, slot, &[start, data, count]),
    }
}

/// `SetPixelShaderConstantF(start, data, count)` on `device` through the writer
/// ([`device_typed`]): the registers are read at `data`, the address the caller hands over.
#[inline]
pub fn device_set_pixel_constants(
    e: &mut Engine,
    device: u32,
    start: u32,
    data: u32,
    count: u32,
) -> Ret {
    device_typed(
        e,
        device,
        0x1b4,
        &[start, data, count],
        |w| w.pixel_constants.0,
        |e, w| (w.pixel_constants.1)(e, device, start, data, count),
        |e, d| (d.constants)(e, device, 3, start, data, count),
    )
}

/// A one-word binding of device slot `slot` on `device`: `SetVertexDeclaration` (0x15c), `SetFVF`
/// (0x164), `SetVertexShader` (0x170), `SetIndices` (0x1a0) or `SetPixelShader` (0x1ac) of
/// `object`, written straight into a native section ([`device_words`]); any other slot by
/// [`device_vcall`]. Outside a section exactly [`device_vcall`].
#[inline]
pub fn device_set_binding(e: &mut Engine, device: u32, slot: u32, object: u32) -> Ret {
    match slot {
        0x15c | 0x164 | 0x170 | 0x1a0 | 0x1ac => {
            device_words(e, device, slot, &[object], |e, d| {
                (d.binding)(e, device, slot, object)
            })
        }
        _ => device_vcall(e, device, slot, &[object]),
    }
}

/// `SetTransform(state, matrix)` on `device` (the matrix read at `matrix`), written straight into
/// a native section ([`device_words`]). Outside a section exactly [`device_vcall`].
#[inline]
pub fn device_set_transform(e: &mut Engine, device: u32, state: u32, matrix: u32) -> Ret {
    device_words(e, device, 0xb0, &[state, matrix], |e, d| {
        (d.transform)(e, device, state, matrix)
    })
}

/// A device call the typed draw code made while this thread's recorder was on
/// ([`device_record_begin`]): the device, the slot (byte offset), the words, and for a call that
/// passes a structure by address (constants, a matrix, a plane, a viewport) from the caller's stack
/// for locals the bytes there as they were at the call and which word held the address (one
/// elsewhere is read again at replay). [`device_replay`] makes it again.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DeviceCall {
    pub this: u32,
    pub slot: u32,
    pub args: Vec<u32>,
    pub data: Vec<u8>,
    pub data_arg: Option<usize>,
}

thread_local! {
    /// The calls recorded on this thread while its recorder is on.
    static RECORDED: std::cell::RefCell<Option<Vec<DeviceCall>>> =
        const { std::cell::RefCell::new(None) };
    /// What this thread's device calls and the platform's reaches of the device's state are watched for: the one
    /// test each makes, 0 when nothing is ([`NOTE`], [`WATCH`], [`DEFER`]; set by [`rewatch`] alone).
    static RECORDING: Cell<u32> = const { Cell::new(0) };
    /// Whether the recorder is on ([`device_record_begin`] to [`device_record_end`]), and the pauses in force.
    static RECORD_ON: Cell<bool> = const { Cell::new(false) };
    static RECORD_PAUSES: Cell<u32> = const { Cell::new(0) };
    /// The recorder's pauses when a build's setter or camera call began to be watched ([`device_leaf_watch`]).
    static LEAF_WATCH: Cell<Option<u32>> = const { Cell::new(None) };
    /// How deep this thread is in device calls the recorder noted.
    static IN_CALL: Cell<u32> = const { Cell::new(0) };
    /// How deep this thread is in the typed draw code's device calls made while [`WATCH`] is on.
    static IN_TYPED: Cell<u32> = const { Cell::new(0) };
    /// Whether the device's state was reached outside a noted call while the recorder was on (a call it cannot
    /// make again: [`note_device_state`]).
    static UNSEEN: Cell<bool> = const { Cell::new(false) };
    /// Whether, inside a watched setter or camera call of a build, the device's state was reached outside the typed
    /// draw code's device calls ([`device_leaf_unseen`]).
    static LEAF_UNSEEN: Cell<bool> = const { Cell::new(false) };
}

/// [`RECORDING`]'s bits: the recorder notes the calls (on, not paused); a build's setter or camera call is watched
/// ([`device_leaf_watch`]); the calls are deferred ([`device_defer_begin`]).
const NOTE: u32 = 1;
const WATCH: u32 = 2;
const DEFER: u32 = 4;

/// [`RECORDING`] from the states it sums up.
fn rewatch() {
    let on = RECORD_ON.with(Cell::get);
    let pauses = RECORD_PAUSES.with(Cell::get);
    let mut word = 0;
    if on && pauses == 0 {
        word |= NOTE;
    }
    if on && LEAF_WATCH.with(Cell::get) == Some(pauses) {
        word |= WATCH;
    }
    if DEFER_ON.with(Cell::get) {
        word |= DEFER;
    }
    RECORDING.with(|r| r.set(word));
    native_look_again();
}

/// Starts this thread's device call recorder (the kept draw records' build, the typed draw code):
/// every call through [`device_vcall`] and the writer's functions is noted until
/// [`device_record_end`]. Starting it again drops what it held.
pub fn device_record_begin() {
    IN_CALL.with(|c| c.set(0));
    IN_TYPED.with(|c| c.set(0));
    UNSEEN.with(|u| u.set(false));
    LEAF_UNSEEN.with(|u| u.set(false));
    RECORDED.with(|r| *r.borrow_mut() = Some(Vec::new()));
    RECORD_PAUSES.with(|p| p.set(0));
    LEAF_WATCH.with(|w| w.set(None));
    RECORD_ON.with(|o| o.set(true));
    rewatch();
}

/// Ends this thread's recorder: the calls noted, in order.
pub fn device_record_end() -> Vec<DeviceCall> {
    RECORD_ON.with(|o| o.set(false));
    RECORD_PAUSES.with(|p| p.set(0));
    LEAF_WATCH.with(|w| w.set(None));
    rewatch();
    RECORDED.with(|r| r.borrow_mut().take()).unwrap_or_default()
}

/// Pauses (`true`) or resumes (`false`) this thread's recorder; pauses nest. Nothing without it.
pub fn device_record_pause(pause: bool) {
    if !RECORD_ON.with(Cell::get) {
        return;
    }
    RECORD_PAUSES.with(|p| {
        p.set(if pause {
            p.get() + 1
        } else {
            p.get().saturating_sub(1)
        });
    });
    rewatch();
}

/// A build's setter or camera call (the kept draw records' kept calls, which the recorder does not note) begins
/// (`true`) or ends: while it runs, at the recorder's pauses of its start (a hook pausing again inside it is not
/// watched), the device's state reached outside the typed draw code's device calls (a call by the vtable from
/// translated code) is noted for [`device_leaf_unseen`]. Nothing without the recorder.
pub fn device_leaf_watch(on: bool) {
    if !RECORD_ON.with(Cell::get) {
        return;
    }
    let pauses = RECORD_PAUSES.with(Cell::get);
    LEAF_WATCH.with(|w| w.set(on.then_some(pauses)));
    rewatch();
}

/// Whether, since [`device_record_begin`], a watched setter or camera call ([`device_leaf_watch`]) reached the
/// device's state outside the typed draw code's device calls: a replay could not defer that reach
/// ([`device_defer_begin`]).
pub fn device_leaf_unseen() -> bool {
    LEAF_UNSEEN.with(Cell::get)
}

/// The word of a device call that is the address of a structure, and the structure's bytes:
/// `Set{Vertex,Pixel}ShaderConstant{F,I,B}` (16, 16 and 4 bytes a register), `SetTransform` (a
/// matrix), `SetClipPlane` (a plane), `SetViewport`, `SetMaterial`, `SetLight`.
pub fn device_structure(slot: u32, args: &[u32]) -> Option<(usize, u32)> {
    let count = |i: usize| args.get(i).copied().unwrap_or(0);
    match slot {
        0x178 | 0x180 | 0x1b4 | 0x1bc => Some((1, count(2).saturating_mul(16))),
        0x188 | 0x1c4 => Some((1, count(2).saturating_mul(4))),
        0xb0 => Some((1, 64)),
        0xdc => Some((1, 16)),
        0xbc => Some((0, 24)),
        0xc4 => Some((0, 68)),
        0xcc => Some((1, 104)),
        _ => None,
    }
}

/// What became of a device call at its start ([`note_device_call`]).
#[derive(Clone, Copy, PartialEq, Eq)]
enum Note {
    /// Nothing watched: made as ever.
    Plain,
    /// Noted by the recorder: made, one of the draw's own calls.
    Noted,
    /// Made inside a watched setter or camera call of a build ([`WATCH`]).
    Typed,
    /// Deferred ([`device_defer_begin`]): not made now.
    Deferred,
}

/// Notes a device call when this thread's recorder is on, or defers it (one thread-local test when nothing is
/// watched); answers what became of it.
#[inline(always)]
fn note_device_call(e: &mut Engine, this: u32, slot: u32, args: &[u32]) -> Note {
    let watched = RECORDING.with(Cell::get);
    if watched != 0 {
        return note_device_call_slow(e, this, slot, args, watched);
    }
    Note::Plain
}

/// A device call running ([`IN_CALL`], or [`IN_TYPED`], one deeper while it does).
struct NotedCall(Note);

impl NotedCall {
    #[inline(always)]
    fn enter(note: Note) -> NotedCall {
        match note {
            Note::Noted => IN_CALL.with(|c| c.set(c.get() + 1)),
            Note::Typed => IN_TYPED.with(|c| c.set(c.get() + 1)),
            Note::Plain | Note::Deferred => {}
        }
        NotedCall(note)
    }
}

impl Drop for NotedCall {
    #[inline(always)]
    fn drop(&mut self) {
        match self.0 {
            Note::Noted => IN_CALL.with(|c| c.set(c.get().saturating_sub(1))),
            Note::Typed => IN_TYPED.with(|c| c.set(c.get().saturating_sub(1))),
            Note::Plain | Note::Deferred => {}
        }
    }
}

/// Whether this thread is inside a device call the recorder noted ([`device_record_begin`]) or a
/// record's replay makes again ([`device_replay`]): the draw's own calls, whose commands
/// [`crate::draw_items`] may hold. One thread-local read.
#[inline(always)]
pub fn in_noted_call() -> bool {
    IN_CALL.with(Cell::get) != 0
}

/// Tests: `f` as inside a noted device call ([`in_noted_call`]).
#[doc(hidden)]
pub fn as_noted_call_for_tests<R>(f: impl FnOnce() -> R) -> R {
    let _call = NotedCall::enter(Note::Noted);
    f()
}

/// The platform layer reached the device's state (every device function and the resources' do): with the recorder
/// on and outside a call it noted, that is a call it could not make again (a device call by the vtable from
/// translated code, a buffer's `Lock`), noted for [`device_record_unseen`]. One thread-local test otherwise.
#[inline(always)]
pub fn note_device_state() {
    let watched = RECORDING.with(Cell::get);
    if watched != 0 {
        note_device_state_slow(watched);
    }
}

/// [`note_device_state`] while something is watched: a reach outside a noted call while the recorder notes; one
/// outside the typed draw code's device calls inside a watched setter or camera call ([`device_leaf_unseen`]); any
/// reach while calls are deferred (it went to the device before the calls deferred so far: [`Deferral::Missed`]).
#[cold]
#[inline(never)]
fn note_device_state_slow(watched: u32) {
    let in_call = IN_CALL.with(Cell::get) != 0;
    if watched & NOTE != 0 && !in_call {
        UNSEEN.with(|u| u.set(true));
    }
    if watched & WATCH != 0 && !in_call && IN_TYPED.with(Cell::get) == 0 {
        LEAF_UNSEEN.with(|u| u.set(true));
    }
    if watched & DEFER != 0 {
        DEFER_HOW.with(|h| h.set(Deferral::Missed));
    }
}

/// Whether, since [`device_record_begin`], the device's state was reached outside the calls the recorder noted
/// ([`note_device_state`]): what it recorded is then not all the device got.
pub fn device_record_unseen() -> bool {
    UNSEEN.with(Cell::get)
}

#[cold]
#[inline(never)]
fn note_device_call_slow(
    e: &mut Engine,
    this: u32,
    slot: u32,
    args: &[u32],
    mut watched: u32,
) -> Note {
    if watched & DEFER != 0 {
        let own = IN_CALL.with(Cell::get) != 0;
        if defer(e, this, slot, args, own, None) {
            return Note::Deferred;
        }
        // Not deferrable: what was deferred was made just now, and this call is made after it.
        watched = RECORDING.with(Cell::get);
    }
    if watched & NOTE != 0 {
        note_call(e, this, slot, args);
        return Note::Noted;
    }
    if watched & WATCH != 0 {
        return Note::Typed;
    }
    Note::Plain
}

/// The recorder's note of a device call ([`note_device_call`]).
fn note_call(e: &Engine, this: u32, slot: u32, args: &[u32]) {
    // A structure on the caller's stack for locals is gone by replay time: its bytes are kept. One elsewhere (the
    // shader statics, an object) is read again where it is at replay, as the call would read it then.
    let (data_arg, data) = match device_structure(slot, args) {
        Some((i, len))
            if args.get(i).is_some_and(|&p| p != 0 && e.in_locals(p)) && len <= 0x4000 =>
        {
            let mut bytes = vec![0u8; len as usize];
            if e.mem.try_read(args[i], &mut bytes).is_err() {
                bytes.clear();
            }
            (Some(i), bytes)
        }
        _ => (None, Vec::new()),
    };
    let call = DeviceCall {
        this,
        slot,
        args: args.to_vec(),
        data,
        data_arg,
    };
    RECORDED.with(|r| {
        if let Some(v) = r.borrow_mut().as_mut() {
            // Its place among the writes the store log notes meanwhile, when one is on.
            e.mem.store_log_mark(DEVICE_CALL_MARK, v.len() as u32);
            v.push(call);
        }
    });
}

/// The store log mark ([`crate::mem::Mem::store_log_mark`]) a recorded device call leaves, its index in
/// the recorder's list as the mark's bytes.
pub const DEVICE_CALL_MARK: u32 = 0;

/// Makes a recorded device call again ([`DeviceCall`]): a structure it passed by address from a
/// local copy of its bytes; through the writer's function for the slots it has, else
/// [`device_vcall`]. Its answer.
pub fn device_replay(e: &mut Engine, call: &DeviceCall) -> Ret {
    // Deferred ([`device_defer_begin`]) with its kept bytes, no copy to the stack first.
    if RECORDING.with(Cell::get) & DEFER != 0 {
        let kept = call
            .data_arg
            .filter(|_| !call.data.is_empty())
            .map(|_| call.data.as_slice());
        if defer(e, call.this, call.slot, &call.args, true, kept) {
            return crate::abi::RetVal::into_ret(0u32);
        }
    }
    // The draw's own call again: its commands are the draw's, as at the build ([`in_noted_call`]).
    let _call = NotedCall::enter(Note::Noted);
    match call.data_arg {
        // The words copied to a stack array (no allocation a call), the structure's address in its word.
        Some(i) if !call.data.is_empty() && call.args.len() <= 16 => {
            e.with_stack(call.data.len() as u32, |e, local| {
                e.mem.write(local.addr(), &call.data);
                let mut words = [0u32; 16];
                let args = &mut words[..call.args.len()];
                args.copy_from_slice(&call.args);
                args[i] = local.addr();
                device_call_by_slot(e, call.this, call.slot, args)
            })
        }
        Some(i) if !call.data.is_empty() => e.with_stack(call.data.len() as u32, |e, local| {
            e.mem.write(local.addr(), &call.data);
            let mut args = call.args.clone();
            args[i] = local.addr();
            device_call_by_slot(e, call.this, call.slot, &args)
        }),
        _ => device_call_by_slot(e, call.this, call.slot, &call.args),
    }
}

/// A device call by its slot: the writer's function where it has one, else [`device_vcall`].
fn device_call_by_slot(e: &mut Engine, this: u32, slot: u32, a: &[u32]) -> Ret {
    let w = |i: usize| a.get(i).copied().unwrap_or(0);
    match (slot, a.len()) {
        (0xe4, 2) => device_set_render_state(e, this, w(0), w(1)),
        (0x10c, 3) => device_set_stage_state(e, this, w(0), w(1), w(2)),
        (0x114, 3) => device_set_sampler_state(e, this, w(0), w(1), w(2)),
        (0x104, 2) => device_set_texture(e, this, w(0), w(1)),
        (0x190, 4) => device_set_stream_source(e, this, w(0), w(1), w(2), w(3)),
        (0x144, 3) => device_draw_primitive(e, this, w(0), w(1), w(2)),
        (0x148, 6) => device_draw_indexed_primitive(e, this, w(0), w(1), w(2), w(3), w(4), w(5)),
        (0x178 | 0x1b4, 3) => device_set_constants(e, this, slot, w(0), w(1), w(2)),
        _ => device_vcall(e, this, slot, a),
    }
}

// Deferred device calls (the kept draw records' patched items, `crate::draw_items::patched`).
//
// While a record's patched replay runs ([`device_defer_begin`] to [`device_defer_end`]), the typed draw code's device
// calls are not made: each is kept, in order, with the bytes of the structure it passes (registers, a plane), and
// answers `D3D_OK` at once. At the record's draw the platform layer either takes them all at once (one update of its
// model and one patched item) or the caller makes them, in their order, as they would have been made
// ([`device_deferred_make`]). A call that cannot be deferred (not a state set, a constant upload or a draw: one whose
// answer or effect the caller could read) makes the calls kept so far, then itself, and ends the deferral
// ([`Deferral::Made`]); a reach of the device's state outside the calls (a call by the vtable from translated code)
// is noted ([`Deferral::Missed`]).
// ---------------------------------------------------------------------------------------------

/// One deferred device call ([`Deferred`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DeferredCall {
    pub this: u32,
    /// The vtable slot (byte offset).
    pub slot: u32,
    args: [u32; 6],
    len: u8,
    /// Its structure's bytes in [`Deferred`]'s: from, length.
    data: (u32, u32),
    /// One of the draw's own calls (a record's device call made again), not a setter's or a camera set-up's.
    pub own: bool,
}

impl DeferredCall {
    /// Its words as the device function takes them (a structure's word the caller's address).
    pub fn args(&self) -> &[u32] {
        &self.args[..usize::from(self.len)]
    }
}

/// The device calls deferred on this thread ([`device_defer_begin`]), in order, and the bytes of their structures.
#[derive(Default)]
pub struct Deferred {
    calls: Vec<DeferredCall>,
    bytes: Vec<u8>,
    mark: usize,
}

impl Deferred {
    /// Each call with its structure's bytes (registers, a plane; empty for none).
    pub fn calls(&self) -> impl Iterator<Item = (&DeferredCall, &[u8])> + Clone + '_ {
        self.calls.iter().map(|c| {
            let from = c.data.0 as usize;
            (c, &self.bytes[from..from + c.data.1 as usize])
        })
    }

    pub fn len(&self) -> usize {
        self.calls.len()
    }

    pub fn is_empty(&self) -> bool {
        self.calls.is_empty()
    }

    /// How many calls came before [`device_defer_mark`] (all when it was not called).
    pub fn mark(&self) -> usize {
        self.mark
    }
}

/// How a deferral ended ([`device_defer_end`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Deferral {
    /// Every call kept: the platform layer may take them; else [`device_deferred_make`].
    Kept,
    /// A call that cannot be deferred came: the calls kept before it were made then, and every call after it.
    Made,
    /// The device's state was reached outside the calls while some were kept: that reach came before them.
    Missed,
}

thread_local! {
    /// True between [`device_defer_begin`] and [`device_defer_end`] while no call ended the deferral.
    static DEFER_ON: Cell<bool> = const { Cell::new(false) };
    static DEFER_HOW: Cell<Deferral> = const { Cell::new(Deferral::Kept) };
    static DEFERRED: std::cell::RefCell<Deferred> = const {
        std::cell::RefCell::new(Deferred {
            calls: Vec::new(),
            bytes: Vec::new(),
            mark: 0,
        })
    };
}

/// Whether a call (slot, words) can be deferred: the state sets a draw's set-up makes (render, stage and sampler
/// states, a texture, the declaration or FVF, shaders, a stream source, the indices, a clip plane), the constant
/// uploads, and the draws; nothing the caller reads an answer or a result of.
fn deferrable(slot: u32, args: &[u32]) -> bool {
    matches!(
        (slot, args.len()),
        (0xe4, 2)
            | (0x10c, 3)
            | (0x114, 3)
            | (0x104, 2)
            | (0x15c, 1)
            | (0x164, 1)
            | (0x170, 1)
            | (0x1ac, 1)
            | (0x190, 4)
            | (0x1a0, 1)
            | (0x144, 3)
            | (0x148, 6)
            | (0x178 | 0x180 | 0x188 | 0x1b4 | 0x1bc | 0x1c4, 3)
            | (0xdc, 2)
    )
}

/// The most structure bytes one deferred call keeps (as the recorder).
const DEFER_MOST_BYTES: u32 = 0x4000;

/// This thread's device calls deferred from here ([`Deferred`]) until [`device_defer_end`]; the list starts empty.
pub fn device_defer_begin() {
    DEFERRED.with(|d| {
        let mut d = d.borrow_mut();
        d.calls.clear();
        d.bytes.clear();
        d.mark = 0;
    });
    DEFER_HOW.with(|h| h.set(Deferral::Kept));
    DEFER_ON.with(|o| o.set(true));
    rewatch();
}

/// The calls deferred so far came before the mark ([`Deferred::mark`]).
pub fn device_defer_mark() {
    DEFERRED.with(|d| {
        let mut d = d.borrow_mut();
        d.mark = d.calls.len();
    });
}

/// The deferral ends: how ([`Deferral`]). The calls kept stay for [`with_deferred`] and [`device_deferred_make`].
pub fn device_defer_end() -> Deferral {
    DEFER_ON.with(|o| o.set(false));
    rewatch();
    DEFER_HOW.with(Cell::get)
}

/// Whether this thread defers its device calls now.
pub fn device_deferring() -> bool {
    DEFER_ON.with(Cell::get)
}

/// `f` with this thread's deferred calls.
pub fn with_deferred<R>(f: impl FnOnce(&Deferred) -> R) -> R {
    DEFERRED.with(|d| f(&d.borrow()))
}

/// Keeps a device call while deferring ([`note_device_call`], [`device_replay`]: `kept` the structure's bytes the
/// record kept, else they are read where the call passes them, as the call would read them now). False when it
/// cannot be deferred: then the calls kept so far have just been made and the deferral has ended
/// ([`Deferral::Made`]), so the caller makes this one after them.
fn defer(
    e: &mut Engine,
    this: u32,
    slot: u32,
    args: &[u32],
    own: bool,
    kept: Option<&[u8]>,
) -> bool {
    let ok = deferrable(slot, args)
        && DEFERRED.with(|d| {
            let mut d = d.borrow_mut();
            let d = &mut *d;
            let from = d.bytes.len();
            if let Some((i, len)) = device_structure(slot, args) {
                match kept {
                    Some(bytes) if bytes.len() == len as usize => d.bytes.extend_from_slice(bytes),
                    Some(_) => return false,
                    None => {
                        let at = args[i];
                        if at == 0 || len > DEFER_MOST_BYTES {
                            return false;
                        }
                        d.bytes.resize(from + len as usize, 0);
                        if e.mem.try_read(at, &mut d.bytes[from..]).is_err() {
                            d.bytes.truncate(from);
                            return false;
                        }
                    }
                }
            }
            let mut words = [0u32; 6];
            words[..args.len()].copy_from_slice(args);
            d.calls.push(DeferredCall {
                this,
                slot,
                args: words,
                len: args.len() as u8,
                data: (from as u32, (d.bytes.len() - from) as u32),
                own,
            });
            true
        });
    if !ok {
        DEFER_ON.with(|o| o.set(false));
        DEFER_HOW.with(|h| {
            if h.get() == Deferral::Kept {
                h.set(Deferral::Made);
            }
        });
        rewatch();
        device_deferred_make(e);
    }
    ok
}

/// Makes this thread's deferred calls, in their order, as they would have been made (a structure from a copy of its
/// bytes on the stack, the draw's own calls as a record's calls again: [`in_noted_call`]); the list is emptied. Only
/// with the deferral ended.
pub fn device_deferred_make(e: &mut Engine) {
    let mut d = DEFERRED.with(|d| std::mem::take(&mut *d.borrow_mut()));
    for (c, bytes) in d.calls() {
        let _call = NotedCall::enter(if c.own { Note::Noted } else { Note::Plain });
        match device_structure(c.slot, c.args()) {
            Some((i, _)) => e.with_stack(bytes.len().max(4) as u32, |e, local| {
                e.mem.write(local.addr(), bytes);
                let mut words = c.args;
                words[i] = local.addr();
                device_call_by_slot(e, c.this, c.slot, &words[..usize::from(c.len)]);
            }),
            None => {
                device_call_by_slot(e, c.this, c.slot, c.args());
            }
        }
    }
    // The buffers back, emptied, for the next deferral (no allocation a replay).
    d.calls.clear();
    d.bytes.clear();
    d.mark = 0;
    DEFERRED.with(|slot| {
        let mut slot = slot.borrow_mut();
        if slot.calls.is_empty() {
            *slot = d;
        }
    });
}

/// The world draw's hold of the device lock with real threads (`NV_DRAW_DIRECT`): what a wait, a
/// waiting thread, the half's end, a panic and a nested call do to it. Each device call here is
/// [`device_call_lock`], the locking every direct device call goes through. Every wait is bounded:
/// a thread that does not get the lock in time fails the test, never hangs it.
#[cfg(test)]
mod direct_tests;

/// The kept draw records' device recorder ([`device_record_begin`]; review of #1108).
#[cfg(test)]
mod recorder_tests;
