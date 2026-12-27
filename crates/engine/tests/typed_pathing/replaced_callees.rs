//! A function of the family that a mod replaces is reached from each place the original calls it:
//! stand-ins over the callees answer what the real functions would not, and each caller has to make
//! the original's calls to them, with its words and in its order.

use super::reached::{Reached, LOCAL};
use super::*;

/// A `bool` or `u16` answer with other bits set in the rest of EAX, which the callers ignore.
fn low(answer: u32) -> Ret {
    ret(0x5a5a_0000 | answer)
}

const BUILD_IN_SPACE: u32 = 0x006c_e8b0;

/// Four spaces and three doors: the first door and the last space are reached by the calls around
/// the loop, the two spaces between by its one call.
#[test]
fn teleport_door_path_reaches_a_replaced_build_in_space() {
    const DOOR_SEARCH: u32 = 0x006f_34e0;
    const LINKED_POSITION: u32 = 0x0056_8fa0;
    let reached = Reached::default();
    let seen = reached.clone();
    let report = Diff::new(entry!(
        0x006c_9b20,
        builder_build::build_teleport_door_path(Ptr<_>) -> bool
    ))
    .common()
    .plain(0x006c_9b20)
    .translation_calls_plainly(&tds_plain(0x006f_3460))
    .inputs(&[Input::Of(&[4, 1, 2, 3])]) // the first call that answers false
    .setup(move |e, case| {
        let (this, _, _) = pb26_builder(e, &[0, 0], 0, 1);
        pb26_search(e, 1);
        pb_teleport_search(e, 1);
        let spaces = e.mem.alloc(4 * 0xc);
        let links = e.mem.alloc(3 * 0x10);
        let doors = [0, 1, 2].map(|i| {
            let door = e.mem.alloc(0x20);
            point_at(e, door + 0x10, [ONE, TWO, i]);
            e.mem.set_u32(links + 0x10 * i, door);
            point_at(e, links + 0x10 * i + 4, [HALF, i, TEN]);
            door
        });
        e.register_double(DOOR_SEARCH, move |e, a| {
            for (array, data, size) in [(a[3], spaces, 4), (a[3] + 0x10, links, 3)] {
                e.mem.set_u32(array + 4, data);
                e.mem.set_u32(array + 8, size);
                e.mem.set_u32(array + 0xc, size);
            }
            ret(1)
        });
        e.register(LINKED_POSITION, |_, a| ret(a[0] + 0x10));
        let all = [doors[0], doors[1], doors[2], 0]
            .into_iter()
            .zip(0..)
            .map(|(door, i)| {
                let words = vec![this, LOCAL, LOCAL, spaces + 0xc * i, door];
                (BUILD_IN_SPACE, words)
            });
        let fails = case.word(0);
        seen.expect(e, all.take(fails as usize + 1).collect());
        let mut call = 0;
        seen.stand_in(e, BUILD_IN_SPACE, move |_, _| {
            call += 1;
            low(u32::from(call != fails + 1))
        });
        vec![this]
    })
    .run();
    reached.check();
    report.assert_same();
}
