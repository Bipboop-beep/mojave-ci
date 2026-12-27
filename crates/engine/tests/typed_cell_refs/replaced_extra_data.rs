//! A function of the extra data family that a mod replaces is reached from each place the original
//! calls it: stand-ins over the callees answer what the real functions would not, and each caller
//! has to make the original's calls to them, with its words and in its order.

use super::reached::Reached;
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
