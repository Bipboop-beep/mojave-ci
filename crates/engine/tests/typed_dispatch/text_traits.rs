use super::configure::Configure;
use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::dispatch::{text_traits, DISPATCH};

const TEXT_TABLE_FIND: u32 = 0x00a1_e380;

const STRRCHR: u32 = 0x00ec_6e30;

const ATOL: u32 = 0x00ec_a6d3;

pub(crate) const TRAIT_ALPHA: i32 = 0xfa9;

fn cstring(e: &mut Engine, text: &str) -> u32 {
    let block = e.mem.alloc(text.len() as u32 + 1);
    e.mem.set_cstr(block, text.as_bytes());
    block
}
fn check(diff: Diff) -> Diff {
    diff.family_with_doubles(&DISPATCH)
        .family_with_doubles(&engine_typed::crt::CRT)
}
#[test]
fn lookup() {
    Diff::new(entry!(0x00a0_1860, text_traits::lookup(Ptr) -> i32))
        .with(check)
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            for address in [0x00fd_f05c, 0x00fd_f100] {
                e.register(address, |_, _| Ret::default());
            }
            e.register(TEXT_TABLE_FIND, |e, a| {
                if e.mem.cstr(a[1]) == b"alpha" {
                    e.mem.set_i32(a[2], TRAIT_ALPHA);
                    1u32.into_ret()
                } else {
                    0u32.into_ret()
                }
            });
            let known = cstring(e, "alpha");
            let unknown = cstring(e, "nonsense");

            args![if c.word(0) == 0 { known } else { unknown }].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn suffix() {
    Diff::new(entry!(0x00a0_1a20, text_traits::suffix(Ptr) -> i32))
        .with(check)
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, c| {
            e.register(STRRCHR, |e, a| {
                let text = e.mem.cstr(a[0]);
                text.iter()
                    .rposition(|&c| c == a[1] as u8)
                    .map_or(0, |at| a[0] + at as u32)
                    .into_ret()
            });
            e.register(ATOL, |e, a| {
                String::from_utf8_lossy(&e.mem.cstr(a[0]))
                    .parse::<i32>()
                    .unwrap_or(0)
                    .into_ret()
            });
            vec![cstring(
                e,
                match c.word(0) {
                    0 => "a_b_7",
                    1 => "name",
                    2 => "name_",
                    _ => "x_abc",
                },
            )]
        })
        .run()
        .assert_same();
}
