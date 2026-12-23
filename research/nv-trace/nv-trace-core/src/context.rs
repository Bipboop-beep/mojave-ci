//! Two runs compared by context.
//!
//! [`crate::diff`] compares a thread's calls of a function in one order. That fails as soon as
//! one part of the game runs at another moment in one of the runs (a timer on real time, a
//! frame more before a key is seen): every call after it stands at another place. Here the
//! main thread's calls of each function are grouped by their context, the recorded calls open
//! around each from the outermost in, and each group is compared in its own order. A call is
//! compared by its plain words (pointers are left out, see [`crate::replay::plain_words`]) and
//! by what it returned, as far as the list's return kind is a number.
//!
//! With the same random numbers on both sides (`set=`, `replay=`), a group that is equal call
//! for call says that this code asked for the same things and answered the same in both runs.

use crate::format::{calls, Call, Trace};
use crate::list::{FnSpec, RetKind};
use crate::replay::{context_name, plain_words};
use std::collections::{BTreeMap, BTreeSet};

/// The calls of the main thread of `trace`: the thread with start 0; of several, the one whose
/// first record came first.
pub fn main_thread<'a>(trace: &Trace, by_thread: &'a BTreeMap<u32, Vec<Call>>) -> &'a [Call] {
    by_thread
        .iter()
        .filter(|(tid, calls)| trace.starts.get(tid).is_none_or(|&s| s == 0) && !calls.is_empty())
        .min_by_key(|(_, calls)| calls[0].seq)
        .map(|(_, calls)| calls.as_slice())
        .unwrap_or_default()
}

/// The context of `call`, one of `thread`'s: the functions of the calls open around it that
/// are in `listed`, the outermost first.
pub fn context_of(thread: &[Call], listed: &BTreeSet<u32>, call: &Call) -> Vec<u32> {
    let mut context = Vec::new();
    let mut open = call.parent;
    while let Some(i) = open {
        if listed.contains(&thread[i].addr) {
            context.push(thread[i].addr);
        }
        open = thread[i].parent;
    }
    context.reverse();
    context
}

/// What a call is compared by: its plain words and its answer, when it returned one that is a
/// number.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Value {
    pub words: Vec<u32>,
    pub answer: Option<u64>,
}

/// The value of `call`, a call of `spec`'s function. A float result is compared as the kind
/// the function returns (an `f32` rounded to one): the real `ST0` is wider than the port's.
pub fn value(spec: &FnSpec, call: &Call) -> Value {
    let answer = call.ret.as_ref().and_then(|r| match spec.ret {
        RetKind::Void | RetKind::Ptr => None,
        RetKind::U8 => Some(u64::from(r.eax & 0xff)),
        RetKind::U16 => Some(u64::from(r.eax & 0xffff)),
        RetKind::U32 => Some(u64::from(r.eax)),
        RetKind::I64 => Some(u64::from(r.edx) << 32 | u64::from(r.eax)),
        RetKind::F32 => r
            .st0
            .map(|bits| u64::from((f64::from_bits(bits) as f32).to_bits())),
        RetKind::F64 => r.st0,
    });
    Value {
        words: plain_words(spec, &call.words),
        answer,
    }
}

/// One context of a function in both runs.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Group {
    pub context: Vec<u32>,
    pub real: usize,
    pub port: usize,
    /// The calls equal from the start of the group.
    pub equal: usize,
    /// The first call that differs, when both runs made it: its values.
    pub first: Option<(Value, Value)>,
}

/// One function: its groups, by context.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Function {
    pub addr: u32,
    pub groups: Vec<Group>,
}

fn grouped(trace: &Trace, list: &[FnSpec]) -> BTreeMap<u32, BTreeMap<Vec<u32>, Vec<Value>>> {
    let listed: BTreeSet<u32> = list.iter().map(|s| s.addr).collect();
    let by_thread = calls(trace);
    let main = main_thread(trace, &by_thread);
    let mut out: BTreeMap<u32, BTreeMap<Vec<u32>, Vec<Value>>> = BTreeMap::new();
    for call in main {
        let Some(spec) = list.iter().find(|s| s.addr == call.addr) else {
            continue;
        };
        out.entry(call.addr)
            .or_default()
            .entry(context_of(main, &listed, call))
            .or_default()
            .push(value(spec, call));
    }
    out
}

/// The main threads of the two runs compared by context, for each function of `list` either
/// run called.
pub fn compare(real: &Trace, port: &Trace, list: &[FnSpec]) -> Vec<Function> {
    let (a, b) = (grouped(real, list), grouped(port, list));
    let none = BTreeMap::new();
    let addrs: BTreeSet<u32> = a.keys().chain(b.keys()).copied().collect();
    addrs
        .into_iter()
        .map(|addr| {
            let (ga, gb) = (a.get(&addr).unwrap_or(&none), b.get(&addr).unwrap_or(&none));
            let contexts: BTreeSet<&Vec<u32>> = ga.keys().chain(gb.keys()).collect();
            let groups = contexts
                .into_iter()
                .map(|context| {
                    let va = ga.get(context).map(Vec::as_slice).unwrap_or_default();
                    let vb = gb.get(context).map(Vec::as_slice).unwrap_or_default();
                    let equal = va.iter().zip(vb).take_while(|(x, y)| x == y).count();
                    Group {
                        context: context.clone(),
                        real: va.len(),
                        port: vb.len(),
                        equal,
                        first: va.get(equal).cloned().zip(vb.get(equal).cloned()),
                    }
                })
                .collect();
            Function { addr, groups }
        })
        .collect()
}

fn value_text(v: &Value) -> String {
    let words: Vec<String> = v.words.iter().map(|w| format!("{w:08x}")).collect();
    match v.answer {
        Some(a) => format!("({}) -> {a:08x}", words.join(", ")),
        None => format!("({})", words.join(", ")),
    }
}

/// The report: a line for each function (calls in the real run, in the port, and how many are
/// equal from the start of their context), then up to `limit` of its contexts that differ.
pub fn report(functions: &[Function], list: &[FnSpec], limit: usize) -> String {
    let mut out = String::from(
        "main threads by context: real calls, port calls, equal from the start of their context\n",
    );
    for f in functions {
        let name = list
            .iter()
            .find(|s| s.addr == f.addr)
            .map_or("", |s| s.name.as_str());
        let sum = |pick: fn(&Group) -> usize| f.groups.iter().map(pick).sum::<usize>();
        let differing: Vec<&Group> = f
            .groups
            .iter()
            .filter(|g| g.equal != g.real || g.equal != g.port)
            .collect();
        out.push_str(&format!(
            "{:08x} {:<44} {:>8} {:>8} {:>8}   {} of {} contexts equal\n",
            f.addr,
            name,
            sum(|g| g.real),
            sum(|g| g.port),
            sum(|g| g.equal),
            f.groups.len() - differing.len(),
            f.groups.len()
        ));
        for g in differing.iter().take(limit) {
            out.push_str(&format!(
                "    inside {}: real {}, port {}, equal {}",
                context_name(&g.context),
                g.real,
                g.port,
                g.equal
            ));
            match &g.first {
                Some((a, b)) => out.push_str(&format!(
                    "; call {}: real {} port {}\n",
                    g.equal + 1,
                    value_text(a),
                    value_text(b)
                )),
                None => out.push('\n'),
            }
        }
        if differing.len() > limit {
            out.push_str(&format!(
                "    ... and {} more contexts that differ\n",
                differing.len() - limit
            ));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::format::{encode_block, encode_header, Record, THREAD};

    fn trace(records: &[Record]) -> Trace {
        let mut bytes = encode_header("source=test\n");
        let mut b = vec![THREAD, 0, 0, 0];
        b.extend_from_slice(&[0; 8]);
        for r in records {
            r.encode(&mut b);
        }
        encode_block(1, &b, &mut bytes);
        Trace::parse(&bytes).unwrap()
    }

    fn enter(addr: u32, seq: u32, words: &[u32]) -> Record {
        Record::Enter {
            addr,
            seq,
            words: words.to_vec(),
        }
    }

    fn leave(addr: u32, seq: u32, eax: u32) -> Record {
        Record::Leave {
            addr,
            seq,
            eax,
            edx: 0,
            st0: None,
        }
    }

    /// A timer's draws come one call earlier in the real run: by context both of its draws and
    /// the roll's are still compared with their own, and the roll's other answer is found.
    #[test]
    fn groups_are_compared_in_their_own_order() {
        let list = crate::list::parse(
            "00000010 thiscall pw u32 Draw\n00000020 cdecl - void Timer\n00000030 cdecl w u8 Roll\n",
        )
        .unwrap();
        let timer = |seq: u32, answer: u32| {
            vec![
                enter(0x20, seq, &[]),
                enter(0x10, seq + 1, &[0x1000, 33]),
                leave(0x10, seq + 1, answer),
                leave(0x20, seq, 0),
            ]
        };
        let roll = |seq: u32, ptr: u32, answer: u32, hit: u32| {
            vec![
                enter(0x30, seq, &[70]),
                enter(0x10, seq + 1, &[ptr, 100]),
                leave(0x10, seq + 1, answer),
                leave(0x30, seq, hit),
            ]
        };
        let real = trace(&[timer(0, 5), timer(2, 6), roll(4, 0x1000, 40, 1)].concat());
        let port = trace(&[timer(0, 5), roll(2, 0x2000, 40, 0x100), timer(4, 6)].concat());
        let functions = compare(&real, &port, &list);
        let draw = &functions[0];
        assert_eq!(draw.addr, 0x10);
        assert_eq!(
            draw.groups
                .iter()
                .map(|g| (g.context.clone(), g.real, g.port, g.equal))
                .collect::<Vec<_>>(),
            [(vec![0x20], 2, 2, 2), (vec![0x30], 1, 1, 1)]
        );
        // The roll's answer is a byte: 1 against 0 (the port's high bits don't count).
        let roll = &functions[2];
        assert_eq!((roll.groups[0].real, roll.groups[0].equal), (1, 0));
        let text = report(&functions, &list, 4);
        assert!(text.contains("    inside -: real 1, port 1, equal 0; call 1: real (00000046) -> 00000001 port (00000046) -> 00000000"), "{text}");
        assert!(text.contains("2 of 2 contexts equal"), "{text}");
    }

    /// A call only one run made ends its group's equal part and has no pair to show.
    #[test]
    fn a_call_one_run_never_made_is_counted() {
        let list = crate::list::parse("00000010 cdecl w u32 Draw\n").unwrap();
        let call = |seq: u32| vec![enter(0x10, seq, &[7]), leave(0x10, seq, 3)];
        let real = trace(&[call(0), call(1)].concat());
        let port = trace(&call(0));
        let g = &compare(&real, &port, &list)[0].groups[0];
        assert_eq!((g.real, g.port, g.equal, g.first.clone()), (2, 1, 1, None));
    }
}
