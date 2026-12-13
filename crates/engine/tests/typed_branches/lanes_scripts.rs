use super::*;
use engine_typed::scripts::{lanes, SCRIPTS};

#[test]
fn queries_from_005dd830() {
    Diff::new(entry!(0x005d_d830, lanes::expression_name(i32) -> u32))
        .family(&SCRIPTS)
        .with_paths(
            &[&[Arguments(&[Bits(1)]), Set32(Global(0x0119_b420), Sample(1))]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x005d_d840, lanes::modifier_name(i32) -> u32))
        .family(&SCRIPTS)
        .with_paths(
            &[&[Arguments(&[Bits(1)]), Set32(Global(0x0119_b45c), Sample(1))]],
            false,
        )
        .run()
        .assert_same();
    Diff::new(entry!(0x005d_d850, lanes::phoneme_name(i32) -> u32))
        .family(&SCRIPTS)
        .with_paths(
            &[&[Arguments(&[Bits(1)]), Set32(Global(0x0119_b4a4), Sample(1))]],
            false,
        )
        .run()
        .assert_same();
}
