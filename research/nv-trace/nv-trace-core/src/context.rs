//! Two runs compared by context.
//!
//! [`crate::diff`] compares a thread's calls of a function in one order. That fails as soon as
//! one part of the game runs at another moment in one of the runs (a timer on real time, a
//! frame more before a key is seen): every call after it stands at another place. Here the
//! main thread's calls of each function are grouped by their context, the recorded calls open
//! around each from the outermost in, and each group is compared in its own order. A call is
//! compared by its plain words, by which of its pointers are null, and by what it returned: a
//! number as the list's return kind reads it, a pointer as null or not. Pointers themselves
//! differ between two runs and are not compared.
//!
//! When both runs are driven frame by frame with the same keys, [`Options::by_frame`] also
//! asks for each call to come in the same frame.
//!
//! With the same random numbers on both sides (`set=`, `replay=`), a group that is equal call
//! for call says that this code asked for the same things and answered the same in both runs.

use crate::format::{calls, Call, Trace};
use crate::list::{Conv, FnSpec, RetKind, WordKind};
use crate::replay::context_name;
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

/// `thread`'s calls up to the end of its frame number `frames` (frames are the calls of the
/// list's `frame` function, counted from 1; the calls before the first belong to every cut):
/// all of them when the thread has no more frames.
pub fn first_frames<'a>(thread: &'a [Call], list: &[FnSpec], frames: usize) -> &'a [Call] {
    let is_frame = |c: &Call| {
        list.iter()
            .any(|s| s.addr == c.addr && s.conv == Conv::Frame)
    };
    let cut = thread
        .iter()
        .enumerate()
        .filter(|(_, c)| is_frame(c))
        .nth(frames)
        .map_or(thread.len(), |(i, _)| i);
    &thread[..cut]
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

/// A word of a call as it is compared.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Word {
    /// A plain word as the list reads it (a byte's low 8 bits, a half's low 16).
    Plain(u32),
    /// A pointer: null or not.
    Null,
    Pointer,
}

/// What a call returned, as it is compared.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Answer {
    /// Nothing, or the call never returned.
    None,
    Number(u64),
    /// A pointer: null or not.
    Null,
    Pointer,
}

/// What a call is compared by.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Value {
    pub words: Vec<Word>,
    pub answer: Answer,
    /// The frame the call was made in ([`Options::by_frame`]): the calls of the list's `frame`
    /// function entered up to it, 0 before the first.
    pub frame: Option<u32>,
}

/// The value of `call`, a call of `spec`'s function. A float result is compared as the kind
/// the function returns (an `f32` rounded to one): the real `ST0` is wider than the port's.
pub fn value(spec: &FnSpec, call: &Call) -> Value {
    let words = spec
        .words
        .iter()
        .zip(&call.words)
        .map(|(kind, &w)| match kind {
            WordKind::Ptr if w == 0 => Word::Null,
            WordKind::Ptr => Word::Pointer,
            WordKind::Byte => Word::Plain(w & 0xff),
            WordKind::Half => Word::Plain(w & 0xffff),
            WordKind::Word | WordKind::Float => Word::Plain(w),
        })
        .collect();
    let answer = call.ret.as_ref().map_or(Answer::None, |r| match spec.ret {
        RetKind::Void => Answer::None,
        RetKind::Ptr if r.eax == 0 => Answer::Null,
        RetKind::Ptr => Answer::Pointer,
        RetKind::U8 => Answer::Number(u64::from(r.eax & 0xff)),
        RetKind::U16 => Answer::Number(u64::from(r.eax & 0xffff)),
        RetKind::U32 => Answer::Number(u64::from(r.eax)),
        RetKind::I64 => Answer::Number(u64::from(r.edx) << 32 | u64::from(r.eax)),
        RetKind::F32 => r.st0.map_or(Answer::None, |bits| {
            Answer::Number(u64::from((f64::from_bits(bits) as f32).to_bits()))
        }),
        RetKind::F64 => r.st0.map_or(Answer::None, Answer::Number),
    });
    Value {
        words,
        answer,
        frame: None,
    }
}

/// What is compared.
#[derive(Clone, Copy, Debug, Default)]
pub struct Options {
    /// Only what each run did up to the end of this frame ([`first_frames`]).
    pub frames: Option<usize>,
    /// A call is equal only when it also came in the same frame.
    pub by_frame: bool,
}

/// One context of a function in both runs.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Group {
    pub context: Vec<u32>,
    pub real: usize,
    pub port: usize,
    /// The calls equal from the start of the group.
    pub equal: usize,
    /// The calls equal to the other run's call at the same place in the group, `equal` among
    /// them: more than `equal` when calls after the first that differs agree again.
    pub same: usize,
    /// The first call that differs, when both runs made it: its values.
    pub first: Option<(Value, Value)>,
}

/// One function: its groups, by context.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Function {
    pub addr: u32,
    pub groups: Vec<Group>,
}

fn grouped(
    trace: &Trace,
    list: &[FnSpec],
    options: &Options,
) -> BTreeMap<u32, BTreeMap<Vec<u32>, Vec<Value>>> {
    let listed: BTreeSet<u32> = list.iter().map(|s| s.addr).collect();
    let by_thread = calls(trace);
    let main = main_thread(trace, &by_thread);
    let main = options.frames.map_or(main, |n| first_frames(main, list, n));
    let mut out: BTreeMap<u32, BTreeMap<Vec<u32>, Vec<Value>>> = BTreeMap::new();
    let mut frame = 0;
    for call in main {
        let Some(spec) = list.iter().find(|s| s.addr == call.addr) else {
            continue;
        };
        if spec.conv == Conv::Frame {
            frame += 1;
        }
        let mut value = value(spec, call);
        value.frame = options.by_frame.then_some(frame);
        out.entry(call.addr)
            .or_default()
            .entry(context_of(main, &listed, call))
            .or_default()
            .push(value);
    }
    out
}

/// The main threads of the two runs compared by context, for each function of `list` either
/// run called.
pub fn compare(real: &Trace, port: &Trace, list: &[FnSpec], options: &Options) -> Vec<Function> {
    let (a, b) = (grouped(real, list, options), grouped(port, list, options));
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
                        same: va.iter().zip(vb).filter(|(x, y)| x == y).count(),
                        first: va.get(equal).cloned().zip(vb.get(equal).cloned()),
                    }
                })
                .collect();
            Function { addr, groups }
        })
        .collect()
}

fn value_text(v: &Value) -> String {
    let words: Vec<String> = v
        .words
        .iter()
        .map(|w| match w {
            Word::Plain(w) => format!("{w:08x}"),
            Word::Null => "null".into(),
            Word::Pointer => "ptr".into(),
        })
        .collect();
    let frame = v.frame.map_or(String::new(), |f| format!("frame {f} "));
    let answer = match v.answer {
        Answer::None => String::new(),
        Answer::Number(a) => format!(" -> {a:08x}"),
        Answer::Null => " -> null".into(),
        Answer::Pointer => " -> ptr".into(),
    };
    format!("{frame}({}){answer}", words.join(", "))
}

/// The report: a line for each function (calls in the real run, in the port, how many are
/// equal from the start of their context, and how many are equal at the same place in it),
/// then up to `limit` of its contexts that differ.
pub fn report(functions: &[Function], list: &[FnSpec], limit: usize) -> String {
    let mut out = String::from(
        "main threads by context: real calls, port calls, equal from the start of their context, equal at the same place in it\n",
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
            "{:08x} {:<44} {:>8} {:>8} {:>8} {:>8}   {} of {} contexts equal\n",
            f.addr,
            name,
            sum(|g| g.real),
            sum(|g| g.port),
            sum(|g| g.equal),
            sum(|g| g.same),
            f.groups.len() - differing.len(),
            f.groups.len()
        ));
        for g in differing.iter().take(limit) {
            out.push_str(&format!(
                "    inside {}: real {}, port {}, equal {}, at the same place {}",
                context_name(&g.context),
                g.real,
                g.port,
                g.equal,
                g.same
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
        let functions = compare(&real, &port, &list, &Options::default());
        let draw = &functions[0];
        assert_eq!(draw.addr, 0x10);
        assert_eq!(
            draw.groups
                .iter()
                .map(|g| (g.context.clone(), g.real, g.port, g.equal, g.same))
                .collect::<Vec<_>>(),
            [(vec![0x20], 2, 2, 2, 2), (vec![0x30], 1, 1, 1, 1)]
        );
        // The roll's answer is a byte: 1 against 0 (the port's high bits don't count).
        let roll = &functions[2];
        assert_eq!((roll.groups[0].real, roll.groups[0].equal), (1, 0));
        let text = report(&functions, &list, 4);
        assert!(text.contains("    inside -: real 1, port 1, equal 0, at the same place 0; call 1: real (00000046) -> 00000001 port (00000046) -> 00000000"), "{text}");
        assert!(text.contains("2 of 2 contexts equal"), "{text}");
    }

    /// A call only one run made ends its group's equal part and has no pair to show.
    #[test]
    fn a_call_one_run_never_made_is_counted() {
        let list = crate::list::parse("00000010 cdecl w u32 Draw\n").unwrap();
        let call = |seq: u32| vec![enter(0x10, seq, &[7]), leave(0x10, seq, 3)];
        let real = trace(&[call(0), call(1)].concat());
        let port = trace(&call(0));
        let g = &compare(&real, &port, &list, &Options::default())[0].groups[0];
        assert_eq!((g.real, g.port, g.equal, g.first.clone()), (2, 1, 1, None));
    }

    /// The real run made one frame more: cut to two frames, the runs are equal, and the calls
    /// before the first frame still count.
    #[test]
    fn a_frame_cut_leaves_out_the_later_frames() {
        let list =
            crate::list::parse("00000001 frame p void Frame\n00000010 cdecl w u32 Draw\n").unwrap();
        let draw = |seq: u32| vec![enter(0x10, seq, &[7]), leave(0x10, seq, 3)];
        let frame = |seq: u32| {
            [
                vec![enter(0x01, seq, &[0x1000])],
                draw(seq + 1),
                vec![leave(0x01, seq, 0)],
            ]
            .concat()
        };
        let real = trace(&[draw(0), frame(1), frame(3), frame(5)].concat());
        let port = trace(&[draw(0), frame(1), frame(3)].concat());
        // The draws outside a frame and inside one: real, port.
        let draws = |frames| {
            let options = Options {
                frames,
                by_frame: false,
            };
            let functions = compare(&real, &port, &list, &options);
            let draw = functions.iter().find(|f| f.addr == 0x10).unwrap();
            let count = |context: &[u32]| {
                let group = draw.groups.iter().find(|g| g.context == context);
                group.map_or((0, 0), |g| (g.real, g.port))
            };
            (count(&[]), count(&[0x01]))
        };
        assert_eq!(draws(None), ((1, 1), (3, 2)));
        assert_eq!(draws(Some(2)), ((1, 1), (2, 2)));
        assert_eq!(draws(Some(0)), ((1, 1), (0, 0)));
        assert_eq!(draws(Some(9)), ((1, 1), (3, 2)));
    }

    /// The port makes the same call a frame later: equal by context, not by frame.
    #[test]
    fn a_call_in_another_frame_differs_by_frame() {
        let list =
            crate::list::parse("00000001 frame p void Frame\n00000010 cdecl w u32 Draw\n").unwrap();
        let frame = |seq: u32, draws: u32| {
            let mut records = vec![enter(0x01, seq, &[0x1000])];
            for i in 0..draws {
                records.extend([enter(0x10, seq + 1 + i, &[7]), leave(0x10, seq + 1 + i, 3)]);
            }
            records.push(leave(0x01, seq, 0));
            records
        };
        let real = trace(&[frame(0, 1), frame(2, 1), frame(4, 0)].concat());
        let port = trace(&[frame(0, 1), frame(2, 0), frame(3, 1)].concat());
        let equal = |by_frame| {
            let options = Options {
                frames: None,
                by_frame,
            };
            let functions = compare(&real, &port, &list, &options);
            let text = report(&functions, &list, 4);
            (functions[1].groups[0].equal, text)
        };
        assert_eq!(equal(false).0, 2);
        let (count, text) = equal(true);
        assert_eq!(count, 1);
        assert!(
            text.contains(
                "call 2: real frame 2 (00000007) -> 00000003 port frame 3 (00000007) -> 00000003"
            ),
            "{text}"
        );
    }

    /// A pointer is compared as null or not, as a word and as a result.
    #[test]
    fn pointers_are_compared_as_null_or_not() {
        let list = crate::list::parse("00000010 cdecl pw ptr Find\n").unwrap();
        let call = |seq: u32, ptr: u32, answer: u32| {
            vec![enter(0x10, seq, &[ptr, 7]), leave(0x10, seq, answer)]
        };
        let real = trace(&[call(0, 0x1000, 0x5000), call(1, 0x1000, 0), call(2, 0, 0)].concat());
        let port = trace(
            &[
                call(0, 0x2000, 0x6000),
                call(1, 0x2000, 0x6000),
                call(2, 0, 0),
            ]
            .concat(),
        );
        let functions = compare(&real, &port, &list, &Options::default());
        let g = &functions[0].groups[0];
        assert_eq!((g.equal, g.same), (1, 2));
        let text = report(&functions, &list, 4);
        assert!(
            text.contains("call 2: real (ptr, 00000007) -> null port (ptr, 00000007) -> ptr"),
            "{text}"
        );
    }
}
