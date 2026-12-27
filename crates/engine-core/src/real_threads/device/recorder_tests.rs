use super::*;

thread_local! {
    /// Where the test device's `SetTransform` copies the matrix it was given.
    static SEEN: Cell<u32> = const { Cell::new(0) };
}

/// TEST DATA: a device's `SetTransform(state, matrix)` (`this` first): copies the 16 words at `matrix` to
/// [`SEEN`], and notes that it reached the device's state as the platform's functions do.
fn set_transform(e: &mut Engine, a: &[u32]) -> Ret {
    note_device_state();
    let matrix = a.last().copied().unwrap_or(0);
    let seen = SEEN.with(Cell::get);
    for i in 0..16 {
        let w = e.mem.u32(matrix + 4 * i);
        e.mem.set_u32(seen + 4 * i, w);
    }
    Ret::default()
}

/// A device whose vtable's `SetTransform` (slot 0xb0) is [`set_transform`]: (engine, device).
fn test_device() -> (Engine, u32) {
    let mut e = Engine::new();
    SEEN.with(|s| s.set(e.mem.alloc(0x40)));
    e.register(0x0040_3000, set_transform);
    let vtable = e.mem.alloc(0x200);
    e.mem.set_u32(vtable + 0xb0, 0x0040_3000);
    let device = e.mem.alloc(0x10);
    e.mem.set_u32(device, vtable);
    (e, device)
}

/// The structures a call passes by address, by slot: which word and how many bytes.
#[test]
fn a_calls_structure_is_named_by_its_slot() {
    let args = [1, 0x5000, 3];
    for (slot, want) in [
        (0x178, Some((1, 48))),
        (0x180, Some((1, 48))),
        (0x1b4, Some((1, 48))),
        (0x1bc, Some((1, 48))),
        (0x188, Some((1, 12))),
        (0x1c4, Some((1, 12))),
        (0xb0, Some((1, 64))),
        (0xdc, Some((1, 16))),
        (0xbc, Some((0, 24))),
        (0xc4, Some((0, 68))),
        (0xcc, Some((1, 104))),
        (0xe4, None),
        (0x190, None),
        (0x184, None),
    ] {
        assert_eq!(device_structure(slot, &args), want, "slot {slot:#x}");
    }
}

/// A call with a structure on the stack for locals is noted with the structure's bytes; replayed, the
/// structure comes from those bytes (the local holds other bytes by then) and the call counts as the draw's
/// own ([`in_noted_call`]); the device's state reached outside a noted call is noted as unseen, inside one it
/// is not, and not while the recorder is paused.
#[test]
fn the_recorder_notes_a_calls_structure_and_replays_it_from_its_bytes() {
    let (mut e, device) = test_device();
    let matrix: [u32; 16] = std::array::from_fn(|i| 100 + i as u32);
    device_record_begin();
    e.with_stack(0x40, |e, local| {
        for (i, w) in matrix.iter().enumerate() {
            e.mem.set_u32(local.addr() + 4 * i as u32, *w);
        }
        device_vcall(e, device, 0xb0, &[256, local.addr()]);
        for i in 0..16 {
            e.mem.set_u32(local.addr() + 4 * i, 0xdead);
        }
    });
    assert!(!device_record_unseen(), "inside the noted call");
    device_record_pause(true);
    note_device_state();
    device_record_pause(false);
    assert!(!device_record_unseen(), "paused");
    let calls = device_record_end();
    assert_eq!(calls.len(), 1);
    let call = &calls[0];
    assert_eq!(
        (call.this, call.slot, call.data_arg),
        (device, 0xb0, Some(1))
    );
    assert_eq!(call.data.len(), 64);
    let seen = SEEN.with(Cell::get);
    e.mem.set_u32(seen, 0);
    e.with_stack(0x40, |e, local| {
        for i in 0..16 {
            e.mem.set_u32(local.addr() + 4 * i, 0xbeef);
        }
        device_replay(e, call);
    });
    assert_eq!(
        std::array::from_fn::<u32, 16, _>(|i| e.mem.u32(seen + 4 * i as u32)),
        matrix,
        "the structure from the call's bytes"
    );
    assert!(!in_noted_call());
    device_record_begin();
    note_device_state();
    assert!(device_record_unseen(), "outside any noted call");
    device_record_end();
}

thread_local! {
    /// The calls the logging device got: (slot, a word: the state, or the first register's first word).
    static LOG: std::cell::RefCell<Vec<(u32, u32)>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// TEST DATA: a device's `SetRenderState(state, value)`: logs the state.
fn render_state(_: &mut Engine, a: &[u32]) -> Ret {
    note_device_state();
    LOG.with(|l| l.borrow_mut().push((0xe4, a[1])));
    Ret::default()
}

/// TEST DATA: a device's `SetVertexShaderConstantF(start, data, count)`: logs the first register's first word.
fn vertex_constants(e: &mut Engine, a: &[u32]) -> Ret {
    note_device_state();
    let word = e.mem.u32(a[2]);
    LOG.with(|l| l.borrow_mut().push((0x178, word)));
    Ret::default()
}

/// [`test_device`] with a logging `SetRenderState` (0xe4), `SetVertexShaderConstantF` (0x178) and `SetTransform`
/// (0xb0, logged with word 0).
fn logging_device() -> (Engine, u32) {
    let (mut e, device) = test_device();
    e.register(0x0040_3100, render_state);
    e.register(0x0040_3200, vertex_constants);
    e.register(0x0040_3300, |e, a| {
        LOG.with(|l| l.borrow_mut().push((0xb0, 0)));
        set_transform(e, a)
    });
    let vtable = e.mem.u32(device);
    e.mem.set_u32(vtable + 0xe4, 0x0040_3100);
    e.mem.set_u32(vtable + 0x178, 0x0040_3200);
    e.mem.set_u32(vtable + 0xb0, 0x0040_3300);
    LOG.with(|l| l.borrow_mut().clear());
    (e, device)
}

fn log() -> Vec<(u32, u32)> {
    LOG.with(|l| std::mem::take(&mut *l.borrow_mut()))
}

/// Deferred calls are not made: each answers at once and is kept in order, a constant upload with its registers
/// as they were at the call; made later, they reach the device in their order with those registers. A call that
/// cannot be deferred makes the kept ones first, then itself, and every call after it is made at once; a reach
/// of the device's state outside the calls is noted.
#[test]
fn deferred_calls_are_kept_in_order_and_made_as_they_came() {
    let (mut e, device) = logging_device();
    let registers = e.mem.alloc(0x10);
    e.mem.set_u32(registers, 11);
    device_defer_begin();
    assert!(device_deferring());
    device_vcall(&mut e, device, 0xe4, &[7, 1]);
    device_set_vertex_constants(&mut e, device, 4, registers, 1);
    e.mem.set_u32(registers, 99);
    device_defer_mark();
    device_set_render_state(&mut e, device, 8, 0);
    assert!(log().is_empty(), "none made");
    assert_eq!(device_defer_end(), Deferral::Kept);
    with_deferred(|d| {
        let calls: Vec<_> = d
            .calls()
            .map(|(c, b)| (c.slot, c.args()[0], b.to_vec()))
            .collect();
        assert_eq!(
            calls,
            [
                (0xe4, 7, vec![]),
                (
                    0x178,
                    4,
                    [11u32, 0, 0, 0]
                        .iter()
                        .flat_map(|w| w.to_le_bytes())
                        .collect()
                ),
                (0xe4, 8, vec![]),
            ]
        );
        assert_eq!(d.mark(), 2);
    });
    device_deferred_make(&mut e);
    assert_eq!(
        log(),
        [(0xe4, 7), (0x178, 11), (0xe4, 8)],
        "in order, the registers of the call"
    );
    assert!(with_deferred(Deferred::is_empty));
    // A call that cannot be deferred.
    device_defer_begin();
    device_vcall(&mut e, device, 0xe4, &[9, 1]);
    e.with_stack(0x40, |e, local| {
        device_vcall(e, device, 0xb0, &[256, local.addr()]);
    });
    device_vcall(&mut e, device, 0xe4, &[10, 1]);
    assert_eq!(log(), [(0xe4, 9), (0xb0, 0), (0xe4, 10)]);
    assert_eq!(device_defer_end(), Deferral::Made);
    // A reach of the device's state outside the calls.
    device_defer_begin();
    note_device_state();
    assert_eq!(device_defer_end(), Deferral::Missed);
    assert_eq!(RECORDING.with(Cell::get), 0, "nothing watched after");
}

/// Inside a build's watched setter or camera call, a device call of the typed draw code reaching the device's
/// state is fine; a reach outside such a call (the vtable from translated code) is noted; a hook's own pause
/// inside the watched call is not watched; nothing outside the watch.
#[test]
fn a_watched_leaf_notes_a_reach_outside_the_typed_calls() {
    let (mut e, device) = logging_device();
    device_record_begin();
    device_record_pause(true);
    device_leaf_watch(true);
    device_vcall(&mut e, device, 0xe4, &[7, 1]);
    assert!(!device_leaf_unseen(), "the typed call's reach");
    device_record_pause(true);
    note_device_state();
    device_record_pause(false);
    assert!(!device_leaf_unseen(), "a hook's pause");
    note_device_state();
    assert!(device_leaf_unseen(), "outside the typed calls");
    device_leaf_watch(false);
    device_record_pause(false);
    assert!(!device_record_unseen(), "the leaf's calls are no record's");
    let calls = device_record_end();
    assert!(calls.is_empty(), "nothing noted inside the leaf");
    device_record_begin();
    assert!(!device_leaf_unseen(), "a new build starts clean");
    note_device_state();
    assert!(!device_leaf_unseen(), "not watched");
    device_record_end();
    assert_eq!(log(), [(0xe4, 7)]);
}
