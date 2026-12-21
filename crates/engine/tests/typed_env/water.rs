//! Contact state and buoyancy calculations, including overlapping buffers.
use super::*;
use env::water;

const FLOATS: &[u32] = &[
    0,
    0x8000_0000,
    1,
    0x3f80_0001,
    0xff80_0000,
    0x7f80_1234,
    0xffc0_0005,
];

fn contact_state(e: &mut Engine, bits: u32) -> Vec<u32> {
    e.map(0x011c_7000, 4096);
    for offset in (0x38..0x64).step_by(4) {
        e.mem.set_u32(0x011c_7a00 + offset, 0xaaaa_aaaa);
    }
    vec![bits]
}

#[test]
fn set_water_form() {
    Diff::new(entry!(0x0062_f310, water::set_water_form(u32)))
        .inputs(&[Input::Of(&[0, 0x1234_5678, u32::MAX])])
        .setup(|e, c| contact_state(e, c.word(0)))
        .run()
        .assert_same();
}
#[test]
fn set_contact_flag() {
    Diff::new(entry!(0x0062_f8e0, water::set_contact_flag(bool)))
        .inputs(&[Input::Of(&[0, 1, 0x100, 0x1ff])])
        .setup(|e, c| contact_state(e, c.word(0)))
        .run()
        .assert_same();
}
#[test]
fn set_contact_height() {
    Diff::new(entry!(0x0062_f8f0, water::set_contact_height(f32)))
        .inputs(&[Input::Of(FLOATS)])
        .setup(|e, c| contact_state(e, c.word(0)))
        .run()
        .assert_same();
}
#[test]
fn cell_level() {
    Diff::new(entry!(0x0063_0120, water::cell_level(Ptr, i32, i32) -> f32))
        .inputs(&[
            Input::Of(&[0, 2, 65536]),
            Input::Of(&[0, 1, 2, u32::MAX]),
            Input::Of(&[0, 1, 2, u32::MAX]),
        ])
        .setup(|e, c| {
            e.map(0x0101_5000, 4096);
            e.mem.set_u32(0x0101_5f5c, 0xff80_1111);
            let listener = e.mem.alloc(64);
            let levels = e.mem.alloc(16);
            e.mem.set_u32(listener + 0x20, levels);
            e.mem.set_u32(listener + 0x28, c.word(0));
            for (offset, word) in [
                (0, 0x8000_0000),
                (4, 1),
                (8, 0x7f80_1234),
                (12, 0x3f80_0000),
            ] {
                e.mem.set_u32(levels + offset, word);
            }
            vec![listener, c.word(1), c.word(2)]
        })
        .run()
        .assert_same();
}

fn vectors(e: &mut Engine, bits: u32, offset: u32) -> Vec<u32> {
    let a = e.mem.alloc(64);
    for (i, word) in [
        bits,
        0xbf80_0001,
        0x0000_0001,
        0x7f80_0000,
        0x4000_0000,
        0x3f80_0001,
        0x8000_0000,
        0x3f00_0000,
        0x3f80_0001,
        0x3f80_0002,
        0xbf80_0003,
        0x8000_0000,
    ]
    .into_iter()
    .enumerate()
    {
        e.mem.set_u32(a + 4 * i as u32, word);
    }
    vec![a + offset, a, a + 16]
}

trait VectorCases {
    fn arithmetic(self) -> Diff;
}
impl VectorCases for Diff {
    fn arithmetic(self) -> Diff {
        self.inputs(&[Input::Of(FLOATS), Input::Of(&[0, 4, 16, 32])])
            .setup(|e, c| vectors(e, c.word(0), c.word(1)))
    }
}

#[test]
fn multiply() {
    Diff::new(entry!(0x0063_0ce0, water::multiply(u32, u32, u32)))
        .arithmetic()
        .run()
        .assert_same();
}
#[test]
fn accumulate() {
    Diff::new(entry!(0x0063_0d30, water::accumulate(u32, u32, u32)))
        .arithmetic()
        .run()
        .assert_same();
}
#[test]
fn cross() {
    Diff::new(entry!(0x0063_0df0, water::cross(u32, u32, u32)))
        .arithmetic()
        .run()
        .assert_same();
}
#[test]
fn offset_vector() {
    Diff::new(entry!(
        0x0063_0d90,
        water::offset_vector(u32, u32, u32, u32)
    ))
    .inputs(&[Input::Of(FLOATS), Input::Of(&[0, 4, 16, 32, 48])])
    .setup(|e, c| {
        let mut args = vectors(e, c.word(0), c.word(1));
        args.push(args[1] + 32);
        args
    })
    .run()
    .assert_same();
}

const LANES: &[u32] = &[0, 1, 2, 3, 4, u32::MAX];
#[test]
fn broadcast() {
    Diff::new(entry!(0x0063_0ed0, water::broadcast(u32, u32)))
        .inputs(&[Input::Of(LANES)])
        .setup(|e, c| vec![vectors(e, 0x7f80_1111, 0)[0], c.word(0)])
        .run()
        .assert_same();
}
#[test]
fn broadcast_from() {
    Diff::new(entry!(0x0063_0fa0, water::broadcast_from(u32, u32, u32)))
        .inputs(&[Input::Of(LANES), Input::Of(&[0, 4, 16])])
        .setup(|e, c| {
            let args = vectors(e, 0x7f80_1111, c.word(1));
            vec![args[0], args[1], c.word(0)]
        })
        .run()
        .assert_same();
}
