//! The dialogue topic index (`NV_TOPIC_INDEX`), a fix of the `fixes` preset ([`crate::fixes`],
//! docs/FIXES.md): **the same answers as FalloutNV.exe, found another way**; in the `vanilla`
//! preset nothing here runs.
//!
//! **What the original does.** `TESTopic::GetOwnerTopic` (`0061a310`) answers which topic holds a
//! topic info by walking the data handler's topic list (`listTopics`, `011c3f2c` +0x108) and, in
//! each topic, every per-quest entry and every info in it (`00619e10`, first to last), until a
//! topic whose first info with this info's form id is this very info. Loading a plugin that
//! changes an existing info clears it first (`TESTopicInfo::ClearData`, which asks for the owner
//! to take the info out of it), so a dialogue mod's load time grows with the infos it touches
//! times the topics and infos in the game (YUP and the add-ons: 5,837 searches). JIP LN
//! replaces the walk with a word it adds to every info, set where the load links the info into a
//! topic; that answers the last topic the info was linked into, which is not always the walk's
//! answer.
//!
//! **What this does**, with the walk's answer every time:
//! - **Which topics can hold the info.** The one place an info enters a topic's info arrays is
//!   `TESTopic::InsertInfo` (`00619820`; its only caller is `TESTopicInfo::Load`; the arrays'
//!   other writers are a temporary array of `0061a7d0`, entry making, resizing, sorting within an
//!   array and removals: Ghidra cross references, 2026-11-07). It runs here as its translation and
//!   then notes (info, topic). Nothing is ever taken out of the notes, so they hold every topic
//!   that holds the info; removals, deletions, overrides that move an info and blocks the heap
//!   reuses only leave extra topics, never missing ones.
//! - **Which of them hold it first by its id.** Each noted topic is asked `00619e10` (first to
//!   last) for this info's id, as the walk asks every topic; the ones that answer this very info
//!   are the walk's possible answers (a topic outside the notes can't answer it). None: 0.
//! - **Which of those the walk meets first.** The answer is the first of them in `listTopics`,
//!   ending at a null node or one with no item, as the walk ends. That order comes from a copy of
//!   the list (each topic's first place in it), made by walking the list once and kept while it
//!   stays right. Only three functions write `listTopics` (the translations name the field in
//!   these and read it elsewhere): the sorted insert `0061a380` (`00461780`, as each topic record
//!   loads), the sort `0061a5a0` (a null list meaning this one; the load's end sorts only the
//!   player's list) and the data handler's `ClearData` (`0045dfe0`, which empties it). The
//!   insert only adds a node, before a node (whose item moves into the new one after it) or at
//!   the end: every topic already in the list stays in it in the same order. So the copy stays
//!   right for every topic it holds; it is made again after the sort or `ClearData` (both
//!   registered here), after an insert of a topic it already holds (which can list that topic
//!   again, before its first place), when the list's head node no longer holds what it held
//!   (another writer), or when a possible answer isn't in it and a topic was inserted since it
//!   was made. A topic not in a fresh copy is not in the list.
//!
//! So the walk's tie-break (an info in several topics, a twin id earlier in a topic, the list's
//! order and end) is kept: a search reads one or two topics' infos and a table, not the list.
//!
//! Registering over `0061a310`, a member of the typed family `topic_search`, turns that family's
//! direct calls off for the run (a family something is registered over goes by address, so what
//! was registered runs; `engine_core::typed`): the walk's members are then called by address, and
//! the index itself calls only `00619e10`, once per noted topic of a search.
//!
//! `NV_TOPIC_INDEX_CHECK=1` with `NV_TOPIC_INDEX=1` (alone it is a test variable that makes the
//! run vanilla) runs the original's walk (the translation) beside every search and
//! stops the game at the first difference, naming the info and both answers; a line every
//! 1,000 searches says how many agreed and how often the list was copied. With or without it,
//! one line at the first sort after searches (the load's end) counts what the searches did: how
//! many topics held the info, the copies made and dropped by reason, and the time spent (YUP and
//! the add-ons, 2026-11-07: 5,837 searches, each one topic, 3 copies, 54 ms in all).

use crate::fixes::Fix;
use engine::prelude::*;
use engine::units::fallout_shared::tesdatahandler::tes_data_handler_clear_data;
use engine::units::fallout_shared::testopic::{
    fn_0061a380, fn_0061a5a0, tes_topic_get_owner_topic, tes_topic_insert_info,
};
use std::collections::HashMap;
use std::sync::Mutex;
use std::time::Instant;

/// `TESTopic::GetOwnerTopic` and `TESTopic::InsertInfo` (Xbox PDB).
pub const OWNER_TOPIC: u32 = 0x0061_a310;
pub const INSERT_INFO: u32 = 0x0061_9820;
/// The sorted insert into a topic list (cdecl: topic, list, by priority) and the list's sort
/// (cdecl: by priority, list; a null list is `listTopics`).
pub const SORTED_INSERT: u32 = 0x0061_a380;
pub const SORT: u32 = 0x0061_a5a0;
/// `TESDataHandler::ClearData` (Xbox PDB).
pub const HANDLER_CLEAR: u32 = 0x0045_dfe0;

/// The row in [`crate::fixes::FIXES`].
pub const FIX: Fix = Fix {
    name: "dialogue topic index",
    env: "NV_TOPIC_INDEX",
    addresses: &[HANDLER_CLEAR, INSERT_INFO, OWNER_TOPIC, SORTED_INSERT, SORT],
    summary: "the topic that holds a dialogue info is looked up, not walked for: the same answers",
    install,
};

/// The switch that runs the original's walk beside every search and stops on a difference. A
/// test variable ([`crate::fixes`]): set alone it makes the run vanilla, where nothing here runs,
/// so it goes with `NV_TOPIC_INDEX=1` (or `NV_PRESET=fixes`).
pub const CHECK_ENV: &str = "NV_TOPIC_INDEX_CHECK";

/// `00619e10` (`ECX` = topic; id, a byte): the first info with that id in the topic, 0 for none.
const FIND_INFO: u32 = 0x0061_9e10;
/// The word holding the data handler, whose topic list's first node is at +0x108.
const DATA_HANDLER: u32 = 0x011c_3f2c;
const TOPIC_LIST: u32 = 0x108;
/// A form's id.
const FORM_ID: u32 = 0xc;

/// A copy of `listTopics`' order.
struct Order {
    /// The data handler it was made from and its list's head node's two words then.
    handler: u32,
    head: [u32; 2],
    /// Each topic's first place in the list.
    place: HashMap<u32, u32>,
    /// No topic inserted since it was made: a topic it doesn't hold is not in the list.
    fresh: bool,
}

#[derive(Default)]
struct Index {
    /// Per info, every topic `InsertInfo` linked it into, oldest first.
    topics: HashMap<u32, Vec<u32>>,
    /// The list's order, while it is right.
    order: Option<Order>,
    /// Searches the check compared, and copies of the list made.
    checked: u64,
    copies: u64,
    /// What the searches did, logged once, at the first sort after searches (the load's end).
    stats: Stats,
    reported: bool,
}

/// Counters of the searches and the order's copies, by reason, with the time spent.
#[derive(Default, Debug)]
struct Stats {
    searches: u64,
    /// No topic noted for the info; no noted topic holding it; one holding it; more.
    unlinked: u64,
    none_holding: u64,
    one_holding: u64,
    several_holding: u64,
    /// Answers that were a topic (not 0).
    answered: u64,
    /// Copies made: none kept, another handler, a changed head node, a holder missing after an
    /// insert.
    copy_none: u64,
    copy_handler: u64,
    copy_head: u64,
    copy_missing: u64,
    /// Copies dropped: the sort of `listTopics`, `ClearData`, an insert of a topic the copy holds.
    drop_sort: u64,
    drop_clear: u64,
    drop_insert_held: u64,
    /// Sorted inserts into `listTopics`.
    inserts: u64,
    /// Nanoseconds in searches and in making copies.
    search_ns: u64,
    copy_ns: u64,
}

/// The run's index, by its guest memory ([`key`]), behind one lock for every thread.
fn indexes() -> std::sync::MutexGuard<'static, HashMap<usize, Index>> {
    static INDEXES: std::sync::OnceLock<Mutex<HashMap<usize, Index>>> = std::sync::OnceLock::new();
    INDEXES
        .get_or_init(|| Mutex::new(HashMap::new()))
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

/// The run's kernel table's address (`Engine::kernel`): what every game thread of a run shares.
/// With real threads (ADR-0015) each thread has an engine context and a view of the guest memory
/// of its own (`Mem::view`), so neither the engine's address nor its `Mem`'s is the run's: keyed
/// by those, a search on another thread than the inserts found no index and answered 0, and the
/// game stopped building a voice file's path for a response without its topic (2026-11-08,
/// measure/real-threads). The kernel table is one per run, shared by every context; a test's
/// engine has its own and removes its entry when made and when dropped, so a later engine whose
/// table lands at the same address starts clean.
fn key(e: &Engine) -> usize {
    e.kernel.id()
}

/// Whether `list` is `listTopics` (the data handler's +0x108), or a null list, which the sort
/// takes as `listTopics`.
fn is_list_topics(e: &Engine, list: u32) -> bool {
    list == 0 || list == e.mem.u32(DATA_HANDLER).wrapping_add(TOPIC_LIST)
}

/// Registers the link, the list's three writers and the search (checked against the walk when
/// [`CHECK_ENV`] is 1).
pub fn install(e: &mut Engine) {
    let check = std::env::var(CHECK_ENV).is_ok_and(|v| v.trim() == "1");
    install_with(e, check);
}

/// [`install`] with the check given.
pub fn install_with(e: &mut Engine, check: bool) {
    e.register(INSERT_INFO, insert_info_entry);
    e.register(SORTED_INSERT, sorted_insert_entry);
    e.register(SORT, sort_entry);
    e.register(HANDLER_CLEAR, handler_clear_entry);
    if check {
        e.register(OWNER_TOPIC, checked_owner_topic_entry);
    } else {
        e.register(OWNER_TOPIC, owner_topic_entry);
    }
}

/// `TESTopic::InsertInfo` as translated, then the (info, topic) pair noted. The translation
/// returns false, linking nothing, for a zero quest or a null info.
fn insert_info_entry(e: &mut Engine, a: &[u32]) -> Ret {
    let (topic, quest, info, previous) = (a[0], a[1], a[2], a[3]);
    let linked = tes_topic_insert_info(e, Ptr::new(topic), quest, Ptr::new(info), previous);
    if linked {
        let mut indexes = indexes();
        let topics = indexes
            .entry(key(e))
            .or_default()
            .topics
            .entry(info)
            .or_default();
        if !topics.contains(&topic) {
            topics.push(topic);
        }
    }
    Ret {
        eax: u32::from(linked),
        ..Ret::default()
    }
}

/// The sorted insert as translated. Into `listTopics` (a null list inserts nothing; other
/// lists, such as the player's topics, don't matter here): the copy of the order stays right for
/// what it holds, but a topic it doesn't hold may now be in the list. A topic it already holds may
/// now be listed a second time before its first place (the insert stops at the topic itself only
/// when it meets it before the insertion point): then the copy is made again.
fn sorted_insert_entry(e: &mut Engine, a: &[u32]) -> Ret {
    let (topic, list) = (a[0], a[1]);
    let listed = list != 0 && is_list_topics(e, list);
    fn_0061a380(e, topic, list, a[2] as u8);
    if !listed {
        return Ret::default();
    }
    if let Some(index) = indexes().get_mut(&key(e)) {
        index.stats.inserts += 1;
        if let Some(order) = index.order.as_mut() {
            if order.place.contains_key(&topic) {
                index.order = None;
                index.stats.drop_insert_held += 1;
            } else {
                order.fresh = false;
            }
        }
    }
    Ret::default()
}

/// The sort as translated. Of `listTopics`: the order is made again at the next search. Any sort
/// after searches, the first time: the line that says what the load's searches did (the load's
/// last steps sort the player's list, not `listTopics`).
fn sort_entry(e: &mut Engine, a: &[u32]) -> Ret {
    let listed = is_list_topics(e, a[1]);
    fn_0061a5a0(e, a[0] as u8, a[1]);
    let mut indexes = indexes();
    let engines = indexes.len();
    if let Some(index) = indexes.get_mut(&key(e)) {
        if listed && index.order.take().is_some() {
            index.stats.drop_sort += 1;
        }
        if !index.reported && index.stats.searches > 0 {
            index.reported = true;
            let epoch_ms = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map_or(0, |d| d.as_millis());
            eprintln!(
                "topic index after the load (epoch_ms {epoch_ms}, {engines} engine(s), {} infos \
                 noted): {:?}",
                index.topics.len(),
                index.stats
            );
        }
    }
    Ret::default()
}

/// `TESDataHandler::ClearData` as translated: every topic and info is gone, so the notes and
/// the copy of the order go too.
fn handler_clear_entry(e: &mut Engine, a: &[u32]) -> Ret {
    let cleared = tes_data_handler_clear_data(e, Ptr::new(a[0]));
    if let Some(index) = indexes().get_mut(&key(e)) {
        index.topics.clear();
        if index.order.take().is_some() {
            index.stats.drop_clear += 1;
        }
    }
    Ret {
        eax: u32::from(cleared),
        ..Ret::default()
    }
}

fn owner_topic_entry(e: &mut Engine, a: &[u32]) -> Ret {
    Ret {
        eax: indexed_owner(e, a[0]),
        ..Ret::default()
    }
}

/// [`owner_topic_entry`] with the original's walk (the translation) run beside it: a difference
/// stops the game.
fn checked_owner_topic_entry(e: &mut Engine, a: &[u32]) -> Ret {
    let info = a[0];
    let found = indexed_owner(e, info);
    let walked = tes_topic_get_owner_topic(e, Ptr::new(info)).addr();
    if walked != found {
        let id = e.mem.u32(info.wrapping_add(FORM_ID));
        panic!(
            "topic index: the info {info:08x} (form {id:08x}) is in topic {walked:08x} by the \
             original's walk, {found:08x} by the index"
        );
    }
    let mut indexes = indexes();
    let index = indexes.entry(key(e)).or_default();
    index.checked += 1;
    if index.checked % 1000 == 0 {
        eprintln!(
            "topic index check: {} searches, index = walk in all; the list copied {} times",
            index.checked, index.copies
        );
    }
    Ret {
        eax: found,
        ..Ret::default()
    }
}

/// The walk's answer from the topics the info was linked into (module documentation), counted.
fn indexed_owner(e: &mut Engine, info: u32) -> u32 {
    let start = Instant::now();
    let (found, outcome) = search_index(e, info);
    let mut indexes = indexes();
    let stats = &mut indexes.entry(key(e)).or_default().stats;
    stats.searches += 1;
    stats.answered += u64::from(found != 0);
    match outcome {
        Outcome::Unlinked => stats.unlinked += 1,
        Outcome::NoneHolding => stats.none_holding += 1,
        Outcome::Holding(1) => stats.one_holding += 1,
        Outcome::Holding(_) => stats.several_holding += 1,
    }
    stats.search_ns += u64::try_from(start.elapsed().as_nanos()).unwrap_or(u64::MAX);
    found
}

enum Outcome {
    Unlinked,
    NoneHolding,
    Holding(usize),
}

fn search_index(e: &mut Engine, info: u32) -> (u32, Outcome) {
    let candidates = match indexes().get(&key(e)).and_then(|i| i.topics.get(&info)) {
        Some(topics) => topics.clone(),
        None => return (0, Outcome::Unlinked),
    };
    let id = e.mem.u32(info.wrapping_add(FORM_ID));
    let holding: Vec<u32> = candidates
        .into_iter()
        .filter(|&topic| e.call(FIND_INFO, &args![topic, id, 0u32]).u32() == info)
        .collect();
    if holding.is_empty() {
        return (0, Outcome::NoneHolding);
    }
    let handler = e.mem.u32(DATA_HANDLER);
    let head_node = handler.wrapping_add(TOPIC_LIST);
    let head = [e.mem.u32(head_node), e.mem.u32(head_node.wrapping_add(4))];
    let mut indexes = indexes();
    let index = indexes.entry(key(e)).or_default();
    let stale = match index.order.as_ref() {
        None => Some(Stale::None),
        Some(order) if order.handler != handler => Some(Stale::Handler),
        Some(order) if order.head != head => Some(Stale::Head),
        Some(order) if !order.fresh && !holding.iter().all(|t| order.place.contains_key(t)) => {
            Some(Stale::Missing)
        }
        Some(_) => None,
    };
    if let Some(stale) = stale {
        let start = Instant::now();
        index.order = Some(copy_order(e, handler, head));
        index.copies += 1;
        let stats = &mut index.stats;
        match stale {
            Stale::None => stats.copy_none += 1,
            Stale::Handler => stats.copy_handler += 1,
            Stale::Head => stats.copy_head += 1,
            Stale::Missing => stats.copy_missing += 1,
        }
        stats.copy_ns += u64::try_from(start.elapsed().as_nanos()).unwrap_or(u64::MAX);
    }
    let place = &index.order.as_ref().expect("made above").place;
    let found = holding
        .iter()
        .filter_map(|topic| place.get(topic).map(|at| (*at, *topic)))
        .min()
        .map_or(0, |(_, topic)| topic);
    (found, Outcome::Holding(holding.len()))
}

/// Why a copy of the order was made.
enum Stale {
    None,
    Handler,
    Head,
    Missing,
}

/// `listTopics`' order as the walk meets it: from the head node, ending at a null node or one
/// with no item.
fn copy_order(e: &Engine, handler: u32, head: [u32; 2]) -> Order {
    let mut place = HashMap::new();
    let mut node = handler.wrapping_add(TOPIC_LIST);
    let mut at = 0u32;
    while node != 0 {
        let topic = e.mem.u32(node);
        if topic == 0 {
            break;
        }
        place.entry(topic).or_insert(at);
        at += 1;
        node = e.mem.u32(node.wrapping_add(4));
    }
    Order {
        handler,
        head,
        place,
        fresh: true,
    }
}

#[cfg(test)]
mod tests;
