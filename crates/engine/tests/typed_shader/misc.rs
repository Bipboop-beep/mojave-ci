//! The shader layer's small unnamed helpers (`engine_typed::shader::misc`) against the translations:
//! the borrowed byte and the word at +0xc, and the `SaveBinary` jump.

use super::Common;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::shader;

#[test]
fn misc_field_setters() {
    // The byte at +2: any word's low byte.
    Diff::new(entry!(
        0x00ba_3750,
        shader::misc::set_borrowed_byte(Ptr<_>, u32)
    ))
    .common()
    .inputs(&[Input::Of(&[0, 1, 0x1234_5601, 0xffff_ffff])])
    .setup(|e, case| {
        let this = e.mem.alloc(0x10);
        e.mem.write(this, &[0xcc; 0x10]);
        vec![this, case.word(0)]
    })
    .run()
    .assert_same();
    // The word at +0xc.
    Diff::new(entry!(
        0x00ba_3760,
        shader::misc::set_word_at_c(Ptr<_>, u32)
    ))
    .common()
    .inputs(&[Input::Of(&[0, 0x1234_5678, 0xffff_ffff])])
    .setup(|e, case| {
        let this = e.mem.alloc(0x10);
        e.mem.write(this, &[0xcc; 0x10]);
        vec![this, case.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn misc_save_binary_jump_forwards() {
    Diff::new(entry!(
        0x00bb_7160,
        shader::misc::shader_property_save_binary(Ptr<_>, u32)
    ))
    .common()
    .goes_by_address(&[0x00a8_15c0])
    .setup(|e, _| super::base_property::stream(e, 0))
    .run()
    .assert_same();
}
