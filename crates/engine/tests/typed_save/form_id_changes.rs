//! A form id changed while a save is read: the map of changed ids, and the warning when the old id
//! was in it already.
use super::answers::*;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::save::{form_id_changes, SAVE};

#[test]
fn changed_form_id_added() {
    Diff::new(entry!(
        0x0084_aa30,
        form_id_changes::bgssaveloadgame_add_changed_form_id(Ptr<_>, u32, u32)
    ))
    .family_with_doubles(&SAVE)
    .goes_by_address(&[0x0085_3130])
    .inputs(&[
        Input::Of(&[0, 1, 0x100]),
        Input::Of(&[0x0100_1234, 0xff00_0801]),
        Input::Of(&[0, 0x0200_1234]),
        Input::Flag,
    ])
    .setup(|e, case| {
        let this = block(e, 0x24c, &[]);
        e.mem.set_u32(this + 0x18, 0x0301_0018);
        writes(e, 0x0085_3130, 2, &[0x0300_4321], case.word(0));
        stand_ins(e, &[0x0084_4700], 0);
        // The warning may let another map in: the object is asked for it again.
        let swaps = case.word(3) != 0;
        e.register_double(0x0084_5cc0, move |e, _| {
            if swaps {
                e.mem.set_u32(this + 0x18, 0x0301_0099);
            }
            ret(0)
        });
        vec![this, case.word(1), case.word(2)]
    })
    .run()
    .assert_same();
}
