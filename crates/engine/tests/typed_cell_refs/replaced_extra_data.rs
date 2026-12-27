//! A function of the extra data family that a mod replaces is reached from each place the original
//! calls it: stand-ins over the callees answer what the real functions would not, and each caller
//! has to make the original's calls to them, with its words and in its order.

use super::reached::{Call, Reached};
use super::*;

/// A `bool` answer with other bits set in the rest of EAX, which the callers ignore.
fn low(answer: u32) -> Ret {
    ret(0x5a5a_0000 | answer)
}

trait ReplacedCase {
    fn replaced_case(self) -> Diff;
}

impl ReplacedCase for Diff {
    /// The extra data family's comparison with stand-ins allowed over its members.
    fn replaced_case(self) -> Diff {
        self.extra_list_case()
            .family_with_doubles(&EXTRA_DATA)
            .ignore_calls(XD_IN_PLACE)
    }
}

/// A list of one extra data of each of `kinds`, and those.
fn list_of(e: &mut Engine, kinds: &[u32]) -> (u32, Vec<u32>) {
    let vt = e.mem.u32(XD_VT);
    let list = e.mem.alloc(0x20);
    e.mem.set_u32(list, 0x0101_43e8);
    let mut link = list + 4;
    let mut all = Vec::new();
    for (&kind, i) in kinds.iter().zip(0..) {
        let extra = extra_data(e, vt, kind, i);
        e.mem.set_u32(link, extra);
        link = extra + 8;
        all.push(extra);
        let at = list + 8 + (kind >> 3);
        let flags = e.mem.u8(at) | 1 << (kind & 7);
        e.mem.set_u8(at, flags);
    }
    (list, all)
}

const ADD_EXTRA_COPY: u32 = 0x0041_03d0;

/// The first copy with an ordinary type turns its source into type 0x30, which the container's
/// copy reads after the call and then leaves in the source: the walk comes by it again.
#[test]
fn container_copy_reaches_a_replaced_extra_copy() {
    let reached = Reached::default();
    let seen = reached.clone();
    let report = Diff::new(entry!(
        0x0041_21e0,
        extra_data::copy::copy_list_for_container(u32, u32, bool)
    ))
    .replaced_case()
    .compare_calls(&[KIND, NEXT])
    .inputs(&[Input::Flag])
    .setup(move |e, case| {
        let w = xd_world(e, 1);
        let (source, extra) = list_of(e, &[0x0d, 0x16, 0x43, 0x21]);
        let mut copied = vec![extra[0], extra[1], extra[3]];
        if case.word(0) == 0 {
            copied.push(extra[1]);
        }
        let calls = copied.iter().map(|&x| (ADD_EXTRA_COPY, vec![w.list, x]));
        seen.expect(e, calls.collect());
        seen.stand_in(e, ADD_EXTRA_COPY, move |e, a| {
            if a[1] == extra[1] {
                e.mem.set_u8(a[1] + 4, 0x30);
            }
            ret(0)
        });
        vec![w.list, source, case.word(0)]
    })
    .run();
    reached.check();
    report.assert_same();
}

/// Without `moved` a script is not copied but made anew.
#[test]
fn reference_copy_reaches_a_replaced_extra_copy() {
    let reached = Reached::default();
    let seen = reached.clone();
    let report = Diff::new(entry!(
        0x0041_2490,
        extra_data::copy::copy_list_for_reference(u32, u32, bool)
    ))
    .replaced_case()
    .compare_calls(&[KIND, NEXT])
    .inputs(&[Input::Flag])
    .setup(move |e, case| {
        let w = xd_world(e, 1);
        let first = if case.word(0) == 0 { 0x43 } else { 0x0d };
        let (source, extra) = list_of(e, &[first, 0x16, 0x43, 0x8d]);
        let mut copied = vec![extra[1], extra[3]];
        if case.word(0) != 0 {
            copied.insert(0, extra[0]);
        }
        let calls = copied.iter().map(|&x| (ADD_EXTRA_COPY, vec![w.list, x]));
        seen.expect(e, calls.collect());
        seen.stand_in(e, ADD_EXTRA_COPY, |_, _| ret(0));
        vec![w.list, source, case.word(0)]
    })
    .run();
    reached.check();
    report.assert_same();
}

/// Each call of the thread flag's test changes the global it is handed and answers another way
/// than the last: three entries of types 1 and 2, three receivers.
#[test]
fn cell_data_removal_reaches_a_replaced_thread_flag() {
    const THREAD_FLAG: u32 = 0x0041_21b0;
    const LOADER: u32 = 0x011d_df38;
    let reached = Reached::default();
    let seen = reached.clone();
    let report = Diff::new(entry!(
        0x0041_20b0,
        extra_data::copy::remove_non_persistent_cell_data(u32)
    ))
    .replaced_case()
    .compare_calls(&[KIND, NEXT, LINK])
    .inputs(&[Input::Flag])
    .setup(move |e, case| {
        xd_world(e, 1);
        let (list, _) = list_of(e, &[1, 0x21, 2, 4, 1]);
        e.mem.set_u32(LOADER, 0x0aaa_0000);
        let calls = [0x0aaa_0000, 0x0aaa_0001, 0x0aaa_0002];
        seen.expect(e, calls.map(|w| (THREAD_FLAG, vec![w])).to_vec());
        let first = case.word(0);
        seen.stand_in(e, THREAD_FLAG, move |e, a| {
            e.mem.set_u32(LOADER, a[0] + 1);
            low((a[0] + first) & 1)
        });
        vec![list]
    })
    .run();
    reached.check();
    report.assert_same();
}

/// The allocation under `operator new`, and the memory manager it is handed.
const ALLOCATE: u32 = 0x00aa_3e40;
const MEMORY_MANAGER: u32 = 0x011f_6238;
const ADD_EXTRA: u32 = 0x0040_ff60;

/// What a setter's case has: the caller's list, its extra data of the setter's type (0 for none),
/// the block the allocation answers (0 when it fails) and the object the replaced constructor
/// answers in its place.
struct Place {
    list: u32,
    extra: u32,
    block: u32,
    made: u32,
}

/// A setter with replaced callees: an entry of `kind` there or not, the allocation failing or not.
/// `constructor` and, for the types whose byte a function sets, `byte` stand in; `expected` gives
/// the calls and `words` the setter's own after the list.
fn setter(
    diff: Diff,
    kind: u32,
    constructor: u32,
    byte: Option<u32>,
    words: &'static [u32],
    expected: fn(&Place) -> Vec<Call>,
) {
    let reached = Reached::default();
    let seen = reached.clone();
    let report = diff
        .replaced_case()
        // None there, none and no memory, one there.
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(move |e, case| {
            xd_world(e, 1);
            let kinds = [0x43, kind];
            let there = case.word(0) == 2;
            let (list, extra) = list_of(e, &kinds[..1 + usize::from(there)]);
            let vt = e.mem.u32(XD_VT);
            let place = Place {
                list,
                extra: if there { extra[1] } else { 0 },
                block: if case.word(0) == 1 { 0 } else { junk(e, 0x18) },
                made: extra_data(e, vt, kind, 7),
            };
            seen.expect(e, expected(&place));
            let (block, made) = (place.block, place.made);
            seen.stand_in(e, ALLOCATE, move |_, _| ret(block));
            seen.stand_in(e, constructor, move |_, _| ret(made));
            seen.stand_in(e, ADD_EXTRA, |_, _| ret(0));
            if let Some(byte) = byte {
                // The real functions store in the extra data; this one leaves it alone.
                seen.stand_in(e, byte, |_, _| ret(0));
            }
            let mut all = vec![list];
            all.extend_from_slice(words);
            all
        })
        .run();
    reached.check();
    report.assert_same();
}

/// The calls that make an extra data of `size` bytes and add it: the constructor given `words`
/// after the block, then `store` on the object, then the list's. Without memory the list is given
/// null, as `store` is.
fn made_and_added(
    p: &Place,
    size: u32,
    constructor: u32,
    words: &[u32],
    store: Option<Call>,
) -> Vec<Call> {
    let mut calls = vec![(ALLOCATE, vec![MEMORY_MANAGER, size])];
    let made = if p.block == 0 {
        0
    } else {
        let mut given = vec![p.block];
        given.extend_from_slice(words);
        calls.push((constructor, given));
        p.made
    };
    if let Some((addr, words)) = store {
        let mut given = vec![made];
        given.extend(words);
        calls.push((addr, given));
    }
    calls.push((ADD_EXTRA, vec![p.list, made]));
    calls
}

#[test]
fn set_ammo_reaches_a_replaced_constructor() {
    const AMMO_NEW: u32 = 0x0042_ec30;
    setter(
        Diff::new(entry!(
            0x0042_eb60,
            extra_data::more_setters::set_ammo(u32, u32, u32)
        )),
        0x6e,
        AMMO_NEW,
        None,
        &[0x1234, 0xffff_fff9],
        |p| match p.extra {
            0 => made_and_added(p, 0x14, AMMO_NEW, &[0x1234, 0xffff_fff9], None),
            _ => vec![],
        },
    );
}

#[test]
fn set_combat_style_reaches_a_replaced_constructor() {
    const COMBAT_STYLE_NEW: u32 = 0x0042_eb10;
    setter(
        Diff::new(entry!(
            0x0042_ea50,
            extra_data::more_setters::set_combat_style(u32, u32)
        )),
        0x69,
        COMBAT_STYLE_NEW,
        None,
        &[0x1234],
        |p| match p.extra {
            0 => made_and_added(p, 0x10, COMBAT_STYLE_NEW, &[0x1234], None),
            _ => vec![],
        },
    );
}

#[test]
fn set_model_swap_reaches_a_replaced_constructor() {
    const MODEL_SWAP_NEW: u32 = 0x0042_e210;
    setter(
        Diff::new(entry!(
            0x0042_e150,
            extra_data::more_setters::set_model_swap(u32, u32, u32)
        )),
        0x5b,
        MODEL_SWAP_NEW,
        None,
        &[0x1234, 0x5678],
        |p| match p.extra {
            0 => made_and_added(p, 0x14, MODEL_SWAP_NEW, &[0x1234, 0x5678], None),
            _ => vec![],
        },
    );
}

const SET_BYTE: u32 = 0x0042_e680;

/// The byte's word has other bits set in the rest, which the original clears.
#[test]
fn set_is_modding_reaches_its_replaced_callees() {
    const IS_MODDING_NEW: u32 = 0x0042_e650;
    setter(
        Diff::new(entry!(
            0x0042_e5a0,
            extra_data::more_setters::set_is_modding(u32, u8)
        )),
        0x8e,
        IS_MODDING_NEW,
        Some(SET_BYTE),
        &[0x5a5a_5a83],
        |p| match p.extra {
            0 => made_and_added(p, 0x10, IS_MODDING_NEW, &[0x83], None),
            extra => vec![(SET_BYTE, vec![extra, 0x83])],
        },
    );
}

#[test]
fn set_weapon_mod_flags_reaches_the_replaced_store() {
    const SLOTS_NEW: u32 = 0x0042_cc40;
    setter(
        Diff::new(entry!(
            0x0042_e4a0,
            extra_data::more_setters::set_weapon_mod_flags(u32, u8)
        )),
        0x8d,
        SLOTS_NEW,
        Some(SET_BYTE),
        &[0x5a5a_5a83],
        |p| match p.extra {
            0 => made_and_added(p, 0x10, SLOTS_NEW, &[], Some((SET_BYTE, vec![0x83]))),
            extra => vec![(SET_BYTE, vec![extra, 0x83])],
        },
    );
}

/// A slot of zero with no extra data there gives the store null and makes nothing.
#[test]
fn set_weapon_mod_slot_reaches_its_replaced_callees() {
    const FLAGS_NEW: u32 = 0x0042_e450;
    const OR_BYTE: u32 = 0x0042_e480;
    let diff = || {
        Diff::new(entry!(
            0x0042_e380,
            extra_data::more_setters::set_weapon_mod_slot(u32, u8)
        ))
    };
    setter(
        diff(),
        0x8d,
        FLAGS_NEW,
        Some(OR_BYTE),
        &[0x5a5a_5a83],
        |p| match p.extra {
            0 => made_and_added(p, 0x10, FLAGS_NEW, &[0x83], Some((OR_BYTE, vec![0x83]))),
            extra => vec![(OR_BYTE, vec![extra, 0x83])],
        },
    );
    setter(
        diff(),
        0x8d,
        FLAGS_NEW,
        Some(OR_BYTE),
        &[0x5a5a_5a00],
        |p| vec![(OR_BYTE, vec![p.extra, 0])],
    );
}

fn marker_buffer(e: &mut Engine) -> (u32, u32, u32) {
    let [_, _, buffer] = xs_world(e, 1, true);
    let (list, extras) = list_of(e, &[0x2c]);
    let data = e.mem.alloc(0x10);
    e.mem.set_u32(extras[0] + 0xc, data);
    e.mem.set_u8(data + 0xc, 0x37);
    e.mem.set_u32(XS_KIND_TABLE + 4 * 0x2c, 1);
    e.mem.set_u32(buffer + 0x17, 1);
    (list, buffer, data)
}

#[test]
fn buffered_load_reaches_marker_setter() {
    const SET: u32 = 0x0042_e680;
    let reached = Reached::default();
    let seen = reached.clone();
    let report = Diff::new(entry!(
        0x0042_8150,
        extra_data::buffered::load_game_buffered(u32, u32)
    ))
    .family_with_doubles(&engine_typed::forms::FORMS)
    .replaced_case()
    .family(&engine_typed::pathing::PATHING)
    .ignore_calls(XF_IN_PLACE)
    .ignore_calls(XS_IN_PLACE)
    .compare_calls(&[SET])
    .inputs(&[Input::Flag])
    .setup(move |e, case| {
        let (list, buffer, data) = marker_buffer(e);
        let flags = 0xfe + case.word(0);
        e.register(0x0086_4a60, |_, _| ret(1));
        let mut bytes = [0x2c, flags as u8].into_iter();
        e.register_double(0x0086_4980, move |e, a| {
            assert_eq!(a[2], 1);
            e.mem.set_u8(a[1], bytes.next().unwrap());
            Ret::default()
        });
        seen.expect(e, vec![(SET, vec![data, flags])]);
        seen.stand_in(e, SET, |e, a| {
            e.mem.set_u8(a[0] + 0xc, !(a[1] as u8));
            Ret::default()
        });
        vec![list, buffer]
    })
    .run();
    reached.check();
    report.assert_same();
}

#[test]
fn buffered_save_reaches_marker_getter() {
    const GET: u32 = 0x0042_4940;
    let reached = Reached::default();
    let seen = reached.clone();
    let report = Diff::new(entry!(
        0x0042_6a30,
        extra_data::buffered::save_game_buffered(u32, u32)
    ))
    .replaced_case()
    .family(&engine_typed::pathing::PATHING)
    .ignore_calls(XF_IN_PLACE)
    .ignore_calls(XS_IN_PLACE)
    .compare_calls(&[GET])
    .inputs(&[Input::Flag])
    .setup(move |e, case| {
        let (list, buffer, data) = marker_buffer(e);
        let flags = 0xfe + case.word(0);
        seen.expect(e, vec![(GET, vec![data])]);
        seen.stand_in(e, GET, move |_, _| low(flags));
        vec![list, buffer]
    })
    .run();
    reached.check();
    report.assert_same();
}

const KIND: u32 = 0x004f_1540;
const NEXT: u32 = 0x0044_ddc0;
const LINK: u32 = 0x0040_3550;

fn replaced_walk(diff: Diff) -> Diff {
    diff.family_with_doubles(&CELL_REFS)
        .family_with_doubles(&EXTRA_DATA)
        .family(&engine_typed::crt::CRT)
        .ignore_calls(XD_IN_PLACE)
        .family_with_doubles(&engine_typed::dispatch::DISPATCH)
        .family_with_doubles(&leaf::LEAVES)
        .compare_calls(&[KIND, NEXT, LINK])
        .inputs(&[Input::Flag])
}

/// The real first entry would be skipped. Its replacement asks for a copy, then
/// reports 0x30 after the copy so the source keeps the entry. Skip its successor.
#[test]
fn container_copy_reaches_both_kind_reads_and_next() {
    let reached = Reached::default();
    let seen = reached.clone();
    let report = replaced_walk(Diff::new(entry!(
        0x0041_21e0,
        extra_data::copy::copy_list_for_container(u32, u32, bool)
    )))
    .setup(move |e, case| {
        let w = xd_world(e, 1);
        let (source, items) = list_of(e, &[0x43, 0x43]);
        let x = items[0];
        seen.expect(
            e,
            vec![
                (KIND, vec![x]),
                (ADD_EXTRA_COPY, vec![w.list, x]),
                (KIND, vec![x]),
                (NEXT, vec![x]),
            ],
        );
        let mut kinds = [0x16, 0x30].into_iter();
        seen.stand_in(e, KIND, move |_, _| low(kinds.next().unwrap()));
        seen.stand_in(e, ADD_EXTRA_COPY, |_, _| ret(0));
        seen.stand_in(e, NEXT, |_, _| ret(0));
        vec![w.list, source, case.word(0)]
    })
    .run();
    reached.check();
    report.assert_same();
}

fn check_copy_walk(diff: Diff, reference: bool) {
    let reached = Reached::default();
    let seen = reached.clone();
    let report = replaced_walk(diff)
        .setup(move |e, case| {
            let w = xd_world(e, 1);
            let (source, items) = list_of(e, &[0x43, 0x43]);
            let x = items[0];
            seen.expect(
                e,
                vec![
                    (KIND, vec![x]),
                    (ADD_EXTRA_COPY, vec![w.list, x]),
                    (NEXT, vec![x]),
                ],
            );
            let kind = 0x21 + case.word(0);
            seen.stand_in(e, KIND, move |_, _| low(kind));
            seen.stand_in(e, ADD_EXTRA_COPY, |_, _| ret(0));
            seen.stand_in(e, NEXT, |_, _| ret(0));
            let mut args = vec![w.list, source];
            if reference {
                args.push(0);
            }
            args
        })
        .run();
    reached.check();
    report.assert_same();
}

#[test]
fn duplicate_reaches_kind_and_next() {
    check_copy_walk(
        Diff::new(entry!(
            0x0041_2380,
            extra_data::copy::duplicate_for_container(u32, u32)
        )),
        false,
    );
}

#[test]
fn reference_copy_reaches_kind_and_next() {
    check_copy_walk(
        Diff::new(entry!(
            0x0041_2490,
            extra_data::copy::copy_list_for_reference(u32, u32, bool)
        )),
        true,
    );
}

#[test]
fn removal_reaches_next_kind_and_link() {
    let reached = Reached::default();
    let seen = reached.clone();
    let report = replaced_walk(Diff::new(entry!(
        0x0041_20b0,
        extra_data::copy::remove_non_persistent_cell_data(u32)
    )))
    .setup(move |e, case| {
        xd_world(e, 1);
        let (list, items) = list_of(e, &[0x43, 4, 4]);
        let (first, last) = (items[0], items[2]);
        seen.expect(
            e,
            vec![
                (NEXT, vec![first]),
                (KIND, vec![first]),
                (NEXT, vec![last]),
                (KIND, vec![last]),
                (LINK, vec![first, 0]),
            ],
        );
        seen.stand_in(e, NEXT, move |_, a| {
            ret(if a[0] == first { last } else { 0 })
        });
        seen.stand_in(e, KIND, move |_, a| {
            low(if a[0] == first { 4 } else { 0x43 })
        });
        let sentinel = 0xdead_0000 + case.word(0);
        seen.stand_in(e, LINK, move |e, a| {
            e.mem.set_u32(a[0] + 8, sentinel);
            Ret::default()
        });
        vec![list]
    })
    .run();
    reached.check();
    report.assert_same();
}
