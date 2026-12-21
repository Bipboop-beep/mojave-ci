use super::*;
use env::vector;

const LANES: &[u32] = &[
    0,
    0x8000_0000,
    1,
    0x4040_0000,
    0x7f7f_ffff,
    0x7f80_0000,
    0x7f80_1234,
    0xffc0_4321,
];
fn input_vector(e: &mut Engine, x: u32, y: u32) -> u32 {
    let base = e.mem.alloc(32);
    e.mem.set_u32(base, x);
    e.mem.set_u32(base + 4, y);
    e.mem.set_u32(base + 8, x ^ 0x8000_0000);
    e.mem.set_f32(base + 12, -7.0);
    base
}
fn constants(e: &mut Engine) {
    e.map(0x0101_1000, 4096);
    e.map(0x0101_6000, 8192);
    e.mem.set_f32(0x0101_6248, 0.5);
    e.mem.set_f32(0x0101_7718, 3.0);
}
#[test]
fn dot() {
    Diff::new(entry!(0x0062_b0a0,vector::dot(Ptr,Ptr,Ptr)->Ptr))
        .family(&engine_typed::dispatch::DISPATCH)
        .inputs(&[
            Input::Of(LANES),
            Input::Of(LANES),
            Input::Of(&[0, 4, 16]),
            Input::Flag,
        ])
        .setup(|e, c| {
            let a = input_vector(e, c.word(0), 0x3f80_0000);
            let b = input_vector(e, c.word(1), 0xc000_0000);
            let out = if c.word(3) == 0 { a } else { b };
            vec![a, out + c.word(2), b]
        })
        .run()
        .assert_same();
}
#[test]
fn inverse_length() {
    Diff::new(entry!(0x0062_af00,vector::inverse_length(Ptr,Ptr)->Ptr))
        .family(&env::ENV)
        .family(&engine_typed::dispatch::DISPATCH)
        .family(&engine_core::typed::leaf::LEAVES)
        .inputs(&[Input::Of(LANES), Input::Of(LANES), Input::Of(&[0, 4, 16])])
        .setup(|e, c| {
            constants(e);
            let a = input_vector(e, c.word(0), c.word(1));
            vec![a, a + c.word(2)]
        })
        .run()
        .assert_same();
}
#[test]
fn normalize() {
    Diff::new(entry!(0x0062_aea0, vector::normalize(Ptr)))
        .family(&env::ENV)
        .family(&engine_typed::dispatch::DISPATCH)
        .family(&engine_core::typed::leaf::LEAVES)
        .family(&engine_typed::cell_refs::CELL_REFS)
        .inputs(&[Input::Of(LANES), Input::Of(LANES)])
        .setup(|e, c| {
            constants(e);
            vec![input_vector(e, c.word(0), c.word(1))]
        })
        .run()
        .assert_same();
}
