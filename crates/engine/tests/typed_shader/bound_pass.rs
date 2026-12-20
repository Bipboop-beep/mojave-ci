use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::Diff;
use engine_typed::shader::{bound_pass, SHADER};

const ENTRY_UPDATE_B63540: u32 = 0x00b6_3540;

fn object(e: &mut Engine, entries: [(u8, f32, u32); 3]) -> u32 {
    let this = e.mem.alloc(0x90);
    for (index, (active, value, count)) in entries.into_iter().enumerate() {
        let entry = this + 0x4c + 0x14 * index as u32;
        e.mem.set_u8(entry, active);
        e.mem.set_f32(entry + 4, value);
        e.mem.set_u32(entry + 8, count);
    }
    this
}
fn check(entry: (u32, AbiFn)) -> Diff {
    Diff::new(entry)
        .control_words(super::ROUNDING_BY_THREAD)
        .family_with_doubles(&SHADER)
}
#[test]
fn update() {
    check(entry!(0x00b6_4d60, bound_pass::update(Ptr)))
        .setup(|e, _| {
            e.register(ENTRY_UPDATE_B63540, |e, a| {
                e.mem.set_u8(a[0] + 0x4c + 0x14 * a[1], 0);
                Ret::default()
            });
            let this = object(e, [(0, 0.5, 12), (1, 0.75, 20), (0, -1.0, 0)]);
            args![this].to_vec()
        })
        .run()
        .assert_same();
    check(entry!(0x00b6_4d60, bound_pass::update(Ptr)))
        .setup(|e, _| {
            e.register(ENTRY_UPDATE_B63540, |e, a| {
                e.mem.set_u8(a[0] + 0x4c + 0x14 * a[1], 0);
                Ret::default()
            });
            let this = object(e, [(0, 0.5, 12), (1, 0.75, 20), (0, -1.0, 0)]);
            let this = object(e, [(0, 0.5, 3), (0, 0.0, 0), (0, f32::NAN, 0)]);
            args![this].to_vec()
        })
        .run()
        .assert_same();
    check(entry!(0x00b6_4d60, bound_pass::update(Ptr)))
        .setup(|e, _| {
            e.register(ENTRY_UPDATE_B63540, |_, _| Ret::default());
            let this = object(e, [(1, 0.5, 12), (0, 0.0, 0), (0, 0.0, 0)]);
            e.mem.set_u32(this + 0x58, 4);
            e.mem.set_u32(this + 0x3c, 0x99);
            args![this].to_vec()
        })
        .run()
        .assert_same();
}
