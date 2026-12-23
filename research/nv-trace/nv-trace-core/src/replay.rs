//! One run's answers given to the other (`replay=FILE` on a list line).
//!
//! A function whose answers are random numbers or clock readings can't be compared between two
//! runs, nor can anything that depends on them. `nv-trace replay PORT.nvtrace --fn ADDR` writes
//! the port's main-thread calls of `ADDR`, one a line: the answer (`EAX`), then the call's plain
//! words (the list's `w`, `b`, `h` and `f` words; pointers are left out, since they differ
//! between the runs). The calls are grouped by their context, the recorded calls open around
//! each from the outermost in (`@ ADDR ADDR ...` starts a group, `@ -` the calls with none), and
//! keep their order within it.
//!
//! With `replay=FILE` on the function's line, the recorder in the original gives the k-th
//! main-thread call made in a context the k-th answer of that context, as long as its plain
//! words are the line's. So a part of the game that draws at another moment than in the port (a
//! timer that runs on real time, say) only shifts its own numbers, as long as a function of its
//! is in the list. At the first call of a context whose words differ, and after its last line,
//! the recorder stops for that context and says so in `rec.log`: from that call on the runs
//! differ there, which is what to look at. Both runs must record with the same list, since the
//! contexts are its functions; `nv-trace replay --list FILE` takes the contexts from a shorter
//! list than the port recorded with (when the real recorder can't hook one of its functions).
//! Only the main thread is replayed (the thread that starts at the exe's entry): which other
//! thread runs when is not repeatable in the original.
//!
//! Only the real recorder reads the token; the port's engine skips it and runs as it is built.

use crate::context::{context_of, main_thread};
use crate::format::{calls, Trace};
use crate::list::{FnSpec, WordKind};
use std::collections::{BTreeMap, BTreeSet};

/// One line: the answer and the call's plain words.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReplayCall {
    pub ret: u32,
    pub words: Vec<u32>,
}

/// The plain words of a call as the list reads them (a byte's low 8 bits, a half's low 16), in
/// order; pointers are left out.
pub fn plain_words(spec: &FnSpec, words: &[u32]) -> Vec<u32> {
    spec.words
        .iter()
        .zip(words)
        .filter_map(|(kind, &w)| match kind {
            WordKind::Ptr => None,
            WordKind::Byte => Some(w & 0xff),
            WordKind::Half => Some(w & 0xffff),
            WordKind::Word | WordKind::Float => Some(w),
        })
        .collect()
}

/// The answers of one function by context: the functions of the recorded calls open around
/// the calls, the outermost first.
pub type Replay = BTreeMap<Vec<u32>, Vec<ReplayCall>>;

/// A context as the file and `rec.log` write it: the addresses from the outermost in, `-` for
/// none.
pub fn context_name(context: &[u32]) -> String {
    if context.is_empty() {
        return "-".to_string();
    }
    let names: Vec<String> = context.iter().map(|a| format!("{a:08x}")).collect();
    names.join(" ")
}

/// The calls of `spec`'s function on the main thread of `trace` by context, in their order,
/// up to the first that did not return. A context is made of the open calls of `list`'s
/// functions ([`crate::context`]).
pub fn from_trace(trace: &Trace, list: &[FnSpec], spec: &FnSpec) -> Replay {
    let listed: BTreeSet<u32> = list.iter().map(|s| s.addr).collect();
    let by_thread = calls(trace);
    let main = main_thread(trace, &by_thread);
    let mut out = Replay::new();
    for call in main.iter().filter(|c| c.addr == spec.addr) {
        let Some(ret) = call.ret else { break };
        out.entry(context_of(main, &listed, call))
            .or_default()
            .push(ReplayCall {
                ret: ret.eax,
                words: plain_words(spec, &call.words),
            });
    }
    out
}

/// The file's text: `@ CONTEXT`, then a line per call of that context, `ANSWER WORD WORD ...`
/// in hex.
pub fn write(replay: &Replay) -> String {
    let lines: usize = replay.values().map(Vec::len).sum();
    let mut out = String::with_capacity(lines * 18);
    for (context, calls) in replay {
        out.push_str(&format!("@ {}\n", context_name(context)));
        for c in calls {
            out.push_str(&format!("{:08x}", c.ret));
            for w in &c.words {
                out.push_str(&format!(" {w:08x}"));
            }
            out.push('\n');
        }
    }
    out
}

/// Reads a file written by [`write`] (`#` starts a comment; lines before the first `@` have no
/// context); errors name the line.
pub fn parse(text: &str) -> Result<Replay, String> {
    let mut out = Replay::new();
    let mut context = Vec::new();
    for (i, line) in text.lines().enumerate() {
        let line = line.split('#').next().unwrap_or("").trim();
        if line.is_empty() {
            continue;
        }
        if let Some(names) = line.strip_prefix('@') {
            context = match names.trim() {
                "-" => Vec::new(),
                names => names
                    .split_whitespace()
                    .map(|n| u32::from_str_radix(n, 16).ok().filter(|&a| a != 0))
                    .collect::<Option<Vec<u32>>>()
                    .filter(|c| !c.is_empty())
                    .ok_or(format!("line {}: not a context", i + 1))?,
            };
            if out.contains_key(&context) {
                return Err(format!("line {}: the context is there twice", i + 1));
            }
            out.insert(context.clone(), Vec::new());
            continue;
        }
        let mut numbers = line.split_whitespace().map(|n| u32::from_str_radix(n, 16));
        let bad = |_| format!("line {}: not hex numbers", i + 1);
        let ret = numbers
            .next()
            .expect("the line is not empty")
            .map_err(bad)?;
        let words = numbers.collect::<Result<Vec<u32>, _>>().map_err(bad)?;
        out.entry(context.clone())
            .or_default()
            .push(ReplayCall { ret, words });
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::format::{encode_block, encode_header, Record, THREAD};

    fn spec(line: &str) -> FnSpec {
        crate::list::parse(line).unwrap().remove(0)
    }

    #[test]
    fn plain_words_leave_pointers_out_and_mask_narrow_words() {
        let s = spec("00000010 thiscall pwbhfp void X");
        assert_eq!(
            plain_words(
                &s,
                &[0x1000, 7, 0x1234_56ff, 0xabcd_1234, 0x3f80_0000, 0x2000]
            ),
            [7, 0xff, 0x1234, 0x3f80_0000]
        );
    }

    #[test]
    fn the_file_reads_back() {
        let draw = |ret, words: &[u32]| ReplayCall {
            ret,
            words: words.to_vec(),
        };
        let replay = Replay::from([
            (vec![], vec![draw(0x4d, &[0x64]), draw(0xdb5d_008d, &[])]),
            (vec![0x0086_e650, 0x0048_7d00], vec![draw(7, &[u32::MAX])]),
        ]);
        let text = write(&replay);
        assert_eq!(
            text,
            "@ -\n0000004d 00000064\ndb5d008d\n@ 0086e650 00487d00\n00000007 ffffffff\n"
        );
        assert_eq!(parse(&format!("# x\n{text}\n")).unwrap(), replay);
        // Lines before the first `@` have no context.
        assert_eq!(parse("12 34\n").unwrap()[&vec![]], [draw(0x12, &[0x34])]);
        assert!(parse("@").unwrap_err().starts_with("line 1"));
        assert!(parse("12 zz").unwrap_err().starts_with("line 1"));
        assert!(parse("@ zz").unwrap_err().starts_with("line 1"));
        assert!(parse("@ -\n@ -").unwrap_err().starts_with("line 2"));
    }

    /// The main thread's calls of the function by the calls open around each, in order, with
    /// their answers; another thread's calls and another function's are left out, and the list
    /// ends at a call that never returned.
    #[test]
    fn a_trace_gives_the_main_threads_calls_by_context() {
        let list = crate::list::parse(
            "00aa5230 thiscall pw u32 Draw\n0086e650 frame p void Frame\n00487d00 cdecl w void Pick\n",
        )
        .unwrap();
        let s = &list[0];
        let mut bytes = encode_header("source=port\n");
        // A thread's block: its thread record (the start address), then its records.
        let mut block = |tid: u32, start: u32, records: &[Record]| {
            let mut b = vec![THREAD, 0, 0, 0];
            b.extend_from_slice(&start.to_le_bytes());
            b.extend_from_slice(&0u32.to_le_bytes());
            for r in records {
                r.encode(&mut b);
            }
            encode_block(tid, &b, &mut bytes);
        };
        let enter = |addr, seq, words: &[u32]| Record::Enter {
            addr,
            seq,
            words: words.to_vec(),
        };
        let leave = |addr, seq, eax| Record::Leave {
            addr,
            seq,
            eax,
            edx: 0,
            st0: None,
        };
        block(
            7,
            0x0040_1000,
            &[
                enter(0x00aa_5230, 1, &[0x011c_4180, 100]),
                leave(0x00aa_5230, 1, 99),
            ],
        );
        block(
            1,
            0,
            &[
                enter(0x00aa_5230, 2, &[0x011c_4180, 100]),
                leave(0x00aa_5230, 2, 77),
                enter(0x0086_e650, 3, &[1]),
                enter(0x00aa_5230, 4, &[0x011c_4180, u32::MAX]),
                leave(0x00aa_5230, 4, 0xdb5d_008d),
                enter(0x0048_7d00, 5, &[9]),
                enter(0x00aa_5230, 6, &[0x011c_4180, 3]),
                leave(0x00aa_5230, 6, 2),
                leave(0x0048_7d00, 5, 0),
                enter(0x00aa_5230, 7, &[0x011c_4180, 4]),
                leave(0x00aa_5230, 7, 1),
                leave(0x0086_e650, 3, 0),
                enter(0x00aa_5230, 8, &[0x011c_4180, 5]),
            ],
        );
        let trace = Trace::parse(&bytes).unwrap();
        let draw = |ret, word| ReplayCall {
            ret,
            words: vec![word],
        };
        assert_eq!(
            from_trace(&trace, &list, s),
            Replay::from([
                (vec![], vec![draw(77, 100)]),
                (
                    vec![0x0086_e650],
                    vec![draw(0xdb5d_008d, u32::MAX), draw(1, 4)]
                ),
                (vec![0x0086_e650, 0x0048_7d00], vec![draw(2, 3)]),
            ])
        );
        // A function that is not in the list is no context: its calls count for the call
        // around it.
        assert_eq!(
            from_trace(&trace, &list[..2], s),
            Replay::from([
                (vec![], vec![draw(77, 100)]),
                (
                    vec![0x0086_e650],
                    vec![draw(0xdb5d_008d, u32::MAX), draw(2, 3), draw(1, 4)]
                ),
            ])
        );
    }
}
