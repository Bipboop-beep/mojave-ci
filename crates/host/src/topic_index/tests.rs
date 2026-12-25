//! Tests for `topic_index`.

//! The index against the original's walk (the translation of `0061a310`), on topics, entries
//! and infos laid out in guest memory as the exe's. Infos are linked by the translation of
//! `InsertInfo` and topics listed and sorted by the translations of the sorted insert and the
//! sort (by name). The primitives they call are doubles with the exe's layout and meaning: an
//! info array (elements at +4, capacity at +8, count at +0xc; insert, set and grow, remove; an
//! info's index a 16-bit word), the simple list's node operations, the allocation and the
//! name compare. The searches, the entry lookup and making, the insert, the sort and both
//! walks are the real code.

use super::*;
use std::cell::Cell;

/// The allocations `InsertInfo` and the entry making call (the arrays' own primitives,
/// `0061c120`, `0061bc10`, `0061bd20`, `00864240`, `00864280` and `0061bdc0`, are the
/// translations), the link array's constructor and the helpers that keep an info's index.
const ALLOC: u32 = 0x0040_1000;
const MALLOC: u32 = 0x00aa_1070;
const FREE: u32 = 0x00aa_10f0;
const LINK_ARRAY: u32 = 0x006b_3f40;
/// `NiTLargeArray::SetAt` (`0061bd20`): the word at an index, no shift.
const SET_AT: u32 = 0x0061_bd20;
const REINDEX: u32 = 0x0061_9fe0;
const INFO_INDEX: u32 = 0x0061_9a70;
const INFO_SET_INDEX: u32 = 0x0061_f340;
const PRINT: u32 = 0x005b_5e40;
/// The simple list's node operations (`ECX` = node; the address of an item) and the name
/// compare (`strcmp`'s sign).
const NODE_INSERT: u32 = 0x005a_e3d0;
const NODE_APPEND: u32 = 0x0090_5820;
const NODE_REMOVE: u32 = 0x0063_f7b0;
const NODE_REMOVE_AFTER: u32 = 0x0090_5330;
const LIST_CONSTRUCT: u32 = 0x0096_a2d0;
const LIST_DESTROY: u32 = 0x0046_ffb0;
const COMPARE_NAMES: u32 = 0x0040_4dc0;
/// Where the doubles keep an info's 16-bit index, the topics' vtable, its name slot's
/// function and where a topic keeps its name.
const INDEX_AT: u32 = 0x20;
const TOPIC_VTABLE: u32 = 0x0150_0000;
const TOPIC_NAME_FN: u32 = 0x0150_1000;
const NAME_AT: u32 = 0x48;

fn ret(eax: u32) -> Ret {
    Ret {
        eax,
        ..Ret::default()
    }
}

fn elements(e: &Engine, array: u32) -> Vec<u32> {
    let data = e.mem.u32(array + 4);
    (0..e.mem.u32(array + 0xc))
        .map(|i| e.mem.u32(data + 4 * i))
        .collect()
}

/// Puts `values` into the array as its elements (`NiTLargeArray`: storage +4, capacity +8,
/// used size +0xc, non-zero count +0x10), as an array the exe made would hold them.
fn set_elements(e: &mut Engine, array: u32, values: &[u32]) {
    let n = u32::try_from(values.len()).unwrap();
    let present = values.iter().filter(|&&v| v != 0).count();
    e.mem.set_u32(array + 0x10, u32::try_from(present).unwrap());
    if n > e.mem.u32(array + 8) {
        let data = e.mem.alloc(4 * (n + 8));
        e.mem.set_u32(array + 4, data);
        e.mem.set_u32(array + 8, n + 8);
    }
    let data = e.mem.u32(array + 4);
    for (at, v) in (data..).step_by(4).zip(values) {
        e.mem.set_u32(at, *v);
    }
    e.mem.set_u32(array + 0xc, n);
}

fn c_string(e: &mut Engine, text: &str) -> u32 {
    let p = e.mem.alloc(u32::try_from(text.len()).unwrap() + 1);
    for (at, b) in (p..).zip(text.bytes().chain([0])) {
        e.mem.set_u8(at, b);
    }
    p
}

fn read_c_string(e: &Engine, mut p: u32) -> Vec<u8> {
    let mut out = Vec::new();
    while e.mem.u8(p) != 0 {
        out.push(e.mem.u8(p));
        p += 1;
    }
    out
}

/// A test's engine, boxed so that its guest memory's address (the index's [`key`]) holds; its
/// index goes when it is made (what an earlier engine left at that address) and when dropped.
struct Run(Box<Engine>);

impl std::ops::Deref for Run {
    type Target = Engine;
    fn deref(&self) -> &Engine {
        &self.0
    }
}

impl std::ops::DerefMut for Run {
    fn deref_mut(&mut self) -> &mut Engine {
        &mut self.0
    }
}

impl Drop for Run {
    fn drop(&mut self) {
        indexes().remove(&key(&self.0));
    }
}

fn engine(check: bool) -> Run {
    engine_with(Some(check))
}

/// The engine with the doubles and an empty data handler; the fix installed when `check` is
/// given (with or without the check).
fn engine_with(check: Option<bool>) -> Run {
    let mut e = Run(Box::new(Engine::new()));
    indexes().remove(&key(&e));
    e.register(ALLOC, |e, a| ret(e.mem.alloc(a[0])));
    e.register(MALLOC, |e, a| ret(e.mem.alloc(a[0].max(4))));
    for nop in [FREE, LINK_ARRAY, PRINT, LIST_DESTROY] {
        e.register(nop, |_, _| Ret::default());
    }
    e.register(LIST_CONSTRUCT, |e, a| {
        e.mem.set_u32(a[0], 0);
        e.mem.set_u32(a[0] + 4, 0);
        ret(a[0])
    });
    e.register(NODE_INSERT, |e, a| {
        let item = e.mem.u32(a[1]);
        if e.mem.u32(a[0]) != 0 || e.mem.u32(a[0] + 4) != 0 {
            let moved = e.mem.alloc(8);
            e.mem.set_u32(moved, e.mem.u32(a[0]));
            e.mem.set_u32(moved + 4, e.mem.u32(a[0] + 4));
            e.mem.set_u32(a[0] + 4, moved);
        }
        e.mem.set_u32(a[0], item);
        Ret::default()
    });
    e.register(NODE_APPEND, |e, a| {
        let item = e.mem.u32(a[1]);
        let mut node = a[0];
        while e.mem.u32(node + 4) != 0 {
            node = e.mem.u32(node + 4);
        }
        if e.mem.u32(node) == 0 {
            e.mem.set_u32(node, item);
        } else {
            let fresh = e.mem.alloc(8);
            e.mem.set_u32(fresh, item);
            e.mem.set_u32(node + 4, fresh);
        }
        Ret::default()
    });
    e.register(NODE_REMOVE, |e, a| {
        let next = e.mem.u32(a[0] + 4);
        if next == 0 {
            e.mem.set_u32(a[0], 0);
        } else {
            e.mem.set_u32(a[0], e.mem.u32(next));
            e.mem.set_u32(a[0] + 4, e.mem.u32(next + 4));
        }
        Ret::default()
    });
    e.register(NODE_REMOVE_AFTER, |e, a| {
        let item = e.mem.u32(a[1]);
        let mut previous = a[0];
        let mut node = e.mem.u32(previous + 4);
        while node != 0 {
            if e.mem.u32(node) == item {
                e.mem.set_u32(previous + 4, e.mem.u32(node + 4));
                break;
            }
            previous = node;
            node = e.mem.u32(node + 4);
        }
        Ret::default()
    });
    e.register(COMPARE_NAMES, |e, a| {
        let order = read_c_string(e, a[0]).cmp(&read_c_string(e, a[1]));
        ret(order as i32 as u32)
    });
    e.map(TOPIC_VTABLE, 0x2000);
    e.mem.set_u32(TOPIC_VTABLE + 0x130, TOPIC_NAME_FN);
    e.register(TOPIC_NAME_FN, |e, a| ret(e.mem.u32(a[0] + NAME_AT)));
    e.register(REINDEX, |e, a| {
        for (i, info) in elements(e, a[0]).into_iter().enumerate() {
            if info != 0 {
                e.mem
                    .set_u16(info + INDEX_AT, u16::try_from(i).unwrap_or(u16::MAX));
            }
        }
        Ret::default()
    });
    e.register(INFO_INDEX, |e, a| {
        ret(u32::from(e.mem.u16(a[0] + INDEX_AT)))
    });
    e.register(INFO_SET_INDEX, |e, a| {
        e.mem.set_u16(a[0] + INDEX_AT, a[1] as u16);
        Ret::default()
    });
    let handler = e.mem.alloc(0x110);
    e.map(DATA_HANDLER, 4);
    e.mem.set_u32(DATA_HANDLER, handler);
    if let Some(check) = check {
        install_with(&mut e, check);
    }
    e
}

fn head(e: &Engine) -> u32 {
    e.mem.u32(DATA_HANDLER) + TOPIC_LIST
}

/// The topics of the handler's list, in order, up to its end.
fn topics_in_list(e: &Engine) -> Vec<u32> {
    let mut out = Vec::new();
    let mut node = head(e);
    while node != 0 && e.mem.u32(node) != 0 {
        out.push(e.mem.u32(node));
        node = e.mem.u32(node + 4);
    }
    out
}

/// A topic named `name`, not listed.
fn new_topic(e: &mut Engine, name: &str) -> u32 {
    let topic = e.mem.alloc(0x50);
    e.mem.set_u32(topic, TOPIC_VTABLE);
    let name = c_string(e, name);
    e.mem.set_u32(topic + NAME_AT, name);
    topic
}

/// A topic listed as a topic record's load lists it (`00461780`: the sorted insert into
/// `listTopics`, by priority); here by name, the priorities being equal.
fn listed_topic(e: &mut Engine, name: &str) -> u32 {
    let topic = new_topic(e, name);
    insert(e, topic);
    topic
}

fn insert(e: &mut Engine, topic: u32) {
    let list = head(e);
    e.call(SORTED_INSERT, &args![topic, list, 0u32]);
}

/// Renames a topic and sorts `listTopics` (a null list).
fn rename_and_sort(e: &mut Engine, topic: u32, name: &str) {
    let name = c_string(e, name);
    e.mem.set_u32(topic + NAME_AT, name);
    e.call(SORT, &args![0u32, 0u32]);
}

fn new_info(e: &mut Engine, id: u32) -> u32 {
    let info = e.mem.alloc(0x54);
    e.mem.set_u32(info + FORM_ID, id);
    e.mem.set_u16(info + INDEX_AT, 0xffff);
    info
}

fn link(e: &mut Engine, topic: u32, quest: u32, info: u32, previous: u32) {
    e.call(INSERT_INFO, &args![topic, quest, info, previous]);
}

/// Every per-quest entry's info array of a topic.
fn arrays(e: &Engine, topic: u32) -> Vec<u32> {
    let mut out = Vec::new();
    let mut node = topic + 0x2c;
    while node != 0 && e.mem.u32(node) != 0 {
        out.push(e.mem.u32(node) + 4);
        node = e.mem.u32(node + 4);
    }
    out
}

/// The info array of the topic's entry for `quest`, when it has one.
fn entry_array(e: &Engine, topic: u32, quest: u32) -> Option<u32> {
    let mut node = topic + 0x2c;
    while node != 0 && e.mem.u32(node) != 0 {
        let entry = e.mem.u32(node);
        if e.mem.u32(entry) == quest {
            return Some(entry + 4);
        }
        node = e.mem.u32(node + 4);
    }
    None
}

/// Takes the info out of every array of the topic as the exe takes an info out: its slot set
/// to zero (`0061bd20`, no shift); the array's next insert compacts it.
fn unlink(e: &mut Engine, topic: u32, info: u32) {
    let zero = e.mem.alloc(4);
    e.mem.set_u32(zero, 0);
    for array in arrays(e, topic) {
        for (at, x) in elements(e, array).into_iter().enumerate() {
            if x == info {
                e.call(SET_AT, &args![array, u32::try_from(at).unwrap(), zero]);
            }
        }
    }
}

fn walk(e: &mut Engine, info: u32) -> u32 {
    tes_topic_get_owner_topic(e, Ptr::new(info)).addr()
}

fn search(e: &mut Engine, info: u32) -> u32 {
    e.call(OWNER_TOPIC, &args![info]).u32()
}

fn copies(e: &Engine) -> u64 {
    indexes().get(&key(e)).map_or(0, |index| index.copies)
}

fn assert_all(e: &mut Engine, infos: &[u32], step: &str) -> usize {
    let mut held = 0;
    for &info in infos {
        let walked = walk(e, info);
        assert_eq!(search(e, info), walked, "{step}: info {info:08x}");
        held += usize::from(walked != 0);
    }
    held
}

/// The cases by name: the walk's tie-breaks, a mod's changes, deletions, the list's order and
/// topics out of it.
#[test]
fn the_index_answers_as_the_walk() {
    let mut e = engine(false);
    let base = listed_topic(&mut e, "GREETING");
    let dlc = listed_topic(&mut e, "NVDLC01Topic");
    let other = listed_topic(&mut e, "Rumors");
    // The base game's infos, two quests; a DLC's infos (load-order index 01) in its own
    // topic and in the base topic.
    let a = new_info(&mut e, 0x0000_1000);
    let b = new_info(&mut e, 0x0000_1001);
    let c = new_info(&mut e, 0x0000_1002);
    link(&mut e, base, 0x0000_0100, a, 0);
    link(&mut e, base, 0x0000_0100, b, 0x0000_1000);
    link(&mut e, base, 0x0000_0200, c, 0);
    let d = new_info(&mut e, 0x0100_2000);
    let f = new_info(&mut e, 0x0100_2001);
    link(&mut e, dlc, 0x0100_0300, d, 0);
    link(&mut e, base, 0x0100_0300, f, u32::MAX);
    let all = [a, b, c, d, f];
    assert_eq!(assert_all(&mut e, &all, "linked"), 5);
    assert_eq!(search(&mut e, d), dlc);

    // The same info in two topics: the first in the list's order, whichever was linked first.
    link(&mut e, other, 0x0000_0100, a, 0);
    let first = |e: &Engine, x: u32, y: u32| {
        let list = topics_in_list(e);
        let at = |t| list.iter().position(|&l| l == t).unwrap();
        if at(x) < at(y) {
            x
        } else {
            y
        }
    };
    assert_eq!(search(&mut e, a), first(&e, base, other));
    // Renamed and sorted: the order changes, and so does the answer.
    // By the compare (`0061a450`: a lower first letter, or else a greater name) the three
    // inserts list Rumors, NVDLC01Topic, GREETING; renamed N and NZ, the sort lists GREETING's
    // topic first and Rumors' last.
    assert_eq!(topics_in_list(&e), [other, dlc, base]);
    assert_eq!(search(&mut e, a), other);
    let name = c_string(&mut e, "NZ");
    e.mem.set_u32(other + NAME_AT, name);
    rename_and_sort(&mut e, base, "N");
    assert_eq!(topics_in_list(&e), [base, dlc, other]);
    assert_eq!(search(&mut e, a), base);
    assert_all(&mut e, &all, "sorted");

    // A twin: another info with the same id earlier in a topic hides this one there.
    let twin = new_info(&mut e, 0x0100_2000);
    link(&mut e, dlc, 0x0100_0300, twin, 0);
    assert_eq!(walk(&mut e, d), 0);
    assert_all(&mut e, &[d, twin], "twin");

    // A mod's override moves an info to a mod's new topic: taken out, linked again; then
    // the topic listed.
    unlink(&mut e, base, c);
    let new = new_topic(&mut e, "ModTopic");
    link(&mut e, new, 0x0200_0400, c, 0);
    assert_eq!(search(&mut e, c), 0, "not listed yet");
    insert(&mut e, new);
    assert_eq!(search(&mut e, c), new);
    // A deleted info: out of every array.
    unlink(&mut e, base, b);
    assert_eq!(search(&mut e, b), 0);
    // An id changed under the index.
    e.mem.set_u32(f + FORM_ID, 0x0000_1000);
    assert_all(&mut e, &[a, b, c, d, f, twin], "end");
    // Never linked: none, without a walk.
    let lone = new_info(&mut e, 0x0300_0001);
    assert_eq!(search(&mut e, lone), 0);
}

/// A seeded series of loads, overrides, deletions, new topics (listed or not), sorts and id
/// clashes; after each step the index answers as the walk for every info. The list is copied
/// far fewer times than it is searched.
#[test]
fn a_long_series_of_changes_keeps_index_and_walk_the_same() {
    let mut e = engine(false);
    let seed = Cell::new(0x2545_f491u32);
    let next = |n: usize| -> usize {
        let mut x = seed.get();
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        seed.set(x);
        x as usize % n
    };
    let name = |n: usize| format!("T{:03}", n % 1000);
    let mut topics: Vec<u32> = (0..6)
        .map(|_| listed_topic(&mut e, &name(next(1000))))
        .collect();
    let quests = [0x0000_0100u32, 0x0000_0200, 0x0100_0300, 0x0200_0400];
    let mut infos: Vec<u32> = Vec::new();
    let (mut held_ever, mut searches) = (0, 0u64);
    for step in 0..600 {
        match next(11) {
            // A plugin's new info, or an override linking an existing one again (after the
            // previous info by id, at the start, or at the end).
            0..=3 => {
                let info = if infos.is_empty() || next(3) == 0 {
                    let plugin = u32::try_from(next(4)).unwrap() << 24;
                    let id = plugin | u32::try_from(next(40)).unwrap();
                    let info = new_info(&mut e, id);
                    infos.push(info);
                    info
                } else {
                    infos[next(infos.len())]
                };
                let topic = topics[next(topics.len())];
                let quest = quests[next(quests.len())];
                let previous = match next(3) {
                    0 => 0,
                    1 => u32::MAX,
                    _ => {
                        // Only where the exe goes on: an info with no index yet (one with an
                        // index is first taken out at it, of whatever array this is), and an
                        // id whose last match in the topic is in this quest's array (else its
                        // position is -1, `SetAtGrow(-1)`, a write below the array; not found
                        // at all, the message, which reads the last loaded topic).
                        let other = infos[next(infos.len())];
                        let id = e.mem.u32(other + FORM_ID);
                        let found = e.call(FIND_INFO, &args![topic, id, 1u32]).u32();
                        let in_entry = entry_array(&e, topic, quest)
                            .is_some_and(|array| elements(&e, array).contains(&found));
                        if found != 0 && in_entry && e.mem.u16(info + INDEX_AT) == 0xffff {
                            id
                        } else {
                            0
                        }
                    }
                };
                link(&mut e, topic, quest, info, previous);
            }
            // ClearData of an override, or a deletion: out of a topic.
            4 | 5 if !infos.is_empty() => {
                let info = infos[next(infos.len())];
                let topic = topics[next(topics.len())];
                unlink(&mut e, topic, info);
            }
            // A mod's topic, listed (anywhere its name puts it) or not yet.
            6 if topics.len() < 16 => {
                let topic = if next(4) == 0 {
                    new_topic(&mut e, &name(next(1000)))
                } else {
                    listed_topic(&mut e, &name(next(1000)))
                };
                topics.push(topic);
            }
            // A topic listed (again: the insert may list it twice).
            7 => {
                let topic = topics[next(topics.len())];
                insert(&mut e, topic);
            }
            // A rename and the sort.
            8 => {
                let topic = topics[next(topics.len())];
                rename_and_sort(&mut e, topic, &name(next(1000)));
            }
            // A form id that clashes with another's.
            9 if infos.len() > 1 => {
                let info = infos[next(infos.len())];
                let other = infos[next(infos.len())];
                let id = e.mem.u32(other + FORM_ID);
                e.mem.set_u32(info + FORM_ID, id);
            }
            _ => {}
        }
        if step % 6 == 0 {
            held_ever = held_ever.max(assert_all(&mut e, &infos, &format!("step {step}")));
            searches += infos.len() as u64;
        }
    }
    assert_all(&mut e, &infos, "last");
    assert!(
        infos.len() > 40 && held_ever > 10,
        "{} {held_ever}",
        infos.len()
    );
    assert!(
        copies(&e) * 4 < searches,
        "{} copies, {searches} searches",
        copies(&e)
    );
}

/// A writer of the list the index doesn't know about: the head guard sees a changed head.
#[test]
fn a_changed_head_makes_the_copy_again() {
    let mut e = engine(false);
    let a = listed_topic(&mut e, "A");
    let b = listed_topic(&mut e, "B");
    let info = new_info(&mut e, 0x10);
    link(&mut e, a, 0x100, info, 0);
    link(&mut e, b, 0x100, info, 0);
    let first = topics_in_list(&e)[0];
    assert_eq!(search(&mut e, info), first);
    // Swap the two nodes' items behind the index's back.
    let node = head(&e);
    let second_node = e.mem.u32(node + 4);
    let second = e.mem.u32(second_node);
    e.mem.set_u32(node, second);
    e.mem.set_u32(second_node, first);
    assert_eq!(search(&mut e, info), second);
    assert_eq!(walk(&mut e, info), second);
}

/// A listed topic inserted again is listed a second time when the insert point comes before
/// it (the insert stops at the topic itself only on the way there): its first place moves
/// before a topic the copy put ahead of it, with the head node unchanged. By the compare
/// (`0061a450`: a lower first letter, or else a greater name), "A2" then "Q" then "A1" list
/// as A1, Q, A2, and A2 inserted again goes before Q.
#[test]
fn a_topic_listed_again_earlier_makes_the_copy_again() {
    let mut e = engine(false);
    let b = listed_topic(&mut e, "A2");
    let c = listed_topic(&mut e, "Q");
    let a = listed_topic(&mut e, "A1");
    assert_eq!(topics_in_list(&e), [a, c, b]);
    let info = new_info(&mut e, 0x10);
    link(&mut e, c, 0x100, info, 0);
    link(&mut e, b, 0x100, info, 0);
    assert_eq!(search(&mut e, info), c);
    insert(&mut e, b);
    assert_eq!(topics_in_list(&e), [a, b, c, b]);
    assert_eq!(walk(&mut e, info), b);
    assert_eq!(search(&mut e, info), b);
}

/// The check stops at an info put into a topic's array other than through `InsertInfo`, which
/// the index can't see.
#[test]
fn the_check_stops_at_a_difference() {
    for check in [false, true] {
        let mut e = engine(check);
        let topic = listed_topic(&mut e, "T");
        let seen = new_info(&mut e, 0x10);
        link(&mut e, topic, 0x100, seen, 0);
        let hidden = new_info(&mut e, 0x11);
        let array = arrays(&e, topic)[0];
        let mut v = elements(&e, array);
        v.push(hidden);
        set_elements(&mut e, array, &v);
        assert_eq!(search(&mut e, seen), topic);
        let caught =
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| search(&mut e, hidden)));
        if check {
            assert!(caught.is_err());
        } else {
            assert_eq!(caught.unwrap(), 0, "the index alone misses it");
            assert_eq!(walk(&mut e, hidden), topic);
        }
    }
}

/// The preset decides, through the fixes' own install: vanilla registers nothing, so the
/// search is the walk, which finds an info put into an array other than through
/// `InsertInfo`; with `NV_TOPIC_INDEX=1` the index answers, and it doesn't see that info.
#[test]
fn the_preset_switch_decides_who_answers() {
    use crate::fixes::Choice;
    let only_this =
        Choice::from_parts(None, |name| (name == FIX.env).then(|| "1".to_string())).unwrap();
    for (choice, indexed) in [(Choice::vanilla(), false), (only_this, true)] {
        assert_eq!(choice.is_on(&FIX), indexed);
        let mut e = engine_with(None);
        crate::fixes::install(&mut e, &choice);
        let topic = listed_topic(&mut e, "T");
        let seen = new_info(&mut e, 0x10);
        link(&mut e, topic, 0x100, seen, 0);
        let hidden = new_info(&mut e, 0x11);
        let array = arrays(&e, topic)[0];
        let mut v = elements(&e, array);
        v.push(hidden);
        set_elements(&mut e, array, &v);
        assert_eq!(search(&mut e, seen), topic);
        assert_eq!(search(&mut e, hidden), if indexed { 0 } else { topic });
        assert_eq!(walk(&mut e, hidden), topic);
    }
}
