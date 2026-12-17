//! Differential tests for `NiMaterialResource` (`00eea510`, `00eea5e0`, `00eea750`).

use super::math_world::sync_doubles;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_core::typed::MAIN_THREAD;
use engine_typed::nimain::{material_resource, NIMAIN};

const EMPTY_FIXED_STRING: u32 = 0x0109_b220;
const REF_OBJECT_COUNT: u32 = 0x011f_4400;
const SIZED_DELETE: u32 = 0x00aa_1460;

#[test]
fn material_resource_get_variable_and_destructors() {
    Diff::new(entry!(
        0x00ee_a510,
        material_resource::get_variable(Ptr) -> Ptr
    ))
    .family(&NIMAIN)
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0x1000, 0x2004])])
    .setup(|_, c| vec![c.word(0)])
    .run()
    .assert_same();

    Diff::new(entry!(0x00ee_a5e0, material_resource::destruct(Ptr)))
        .family(&NIMAIN)
        .control_words(&[MAIN_THREAD])
        .inputs(&[Input::Of(&[0, 0x15, 0x1f])])
        .setup(|e, c| {
            sync_doubles(e);
            e.map(0x0109_b000, 0x1000);
            e.map(0x011f_4000, 0x1000);
            e.mem.set_u32(REF_OBJECT_COUNT, 10);
            let empty_str = e.mem.alloc(0x10) + 8;
            e.mem.set_u32(EMPTY_FIXED_STRING, empty_str);
            let this = e.mem.alloc(0x2c);
            let mask = c.word(0);
            for (i, off) in [8u32, 0xc, 0x10, 0x14, 0x18].into_iter().enumerate() {
                if (mask >> i) & 1 != 0 {
                    let s = e.mem.alloc(0x10) + 8;
                    e.mem.set_u32(s - 8, 2 + i as u32);
                    e.mem.set_u32(this + off, s);
                } else {
                    e.mem.set_u32(this + off, empty_str);
                }
            }
            vec![this]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00ee_a750,
        material_resource::scalar_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .family(&NIMAIN)
    .goes_by_address(&[SIZED_DELETE])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        sync_doubles(e);
        e.map(0x0109_b000, 0x1000);
        e.map(0x011f_4000, 0x1000);
        e.mem.set_u32(REF_OBJECT_COUNT, 10);
        e.mem.set_u32(EMPTY_FIXED_STRING, 0);
        e.register(SIZED_DELETE, |_, _| Ret::default());
        let this = e.mem.alloc(0x2c);
        vec![this, c.word(0)]
    })
    .run()
    .assert_same();
}
