use super::configure::Configure;
use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::Diff;
use engine_typed::shader::{effect_base, SHADER};

use effect_base::ImageSpaceEffect;
use engine_core::types::NiTArray;
const ARRAY_SET_AT: u32 = 0x00ba_3aa0;

const MEMORY_DEALLOCATE: u32 = 0x00aa_4060;

const RELEASE_BLOCK: u32 = 0x00aa_10f0;
fn check(diff: Diff) -> Diff {
    diff.control_words(super::ROUNDING_BY_THREAD)
        .family_with_doubles(&SHADER)
        .family_with_doubles(&engine_typed::dispatch::DISPATCH)
        .family_with_doubles(&engine_typed::scene::SCENE)
}
#[test]
fn destroy() {
    Diff::new(entry!(
        0x00ba_3d30,
        effect_base::destroy(Ptr<ImageSpaceEffect>)
    ))
    .with(check)
    .setup(|e, _| {
        e.register(MEMORY_DEALLOCATE, |_, _| Ret::default());
        e.register(ARRAY_SET_AT, |e, a| {
            assert_eq!(e.mem.u32(a[2]), 0);
            Ret::default()
        });
        e.register(RELEASE_BLOCK, |_, _| Ret::default());
        let this = e.mem.alloc(0x58);
        let inputs = e.mem.alloc(12);
        e.mem.set_u32(inputs, 0x111);
        e.mem.set_u32(inputs + 8, 0x333);
        e.mem.set_u32(this + 0x3c, inputs);
        e.mem.set_u16(this + 0x42, 3);
        for (member, block) in [
            (0x08u32, 0xa08u32),
            (0x18, 0xa18),
            (0x28, 0xa28),
            (0x48, 0xa48),
        ] {
            e.mem.set_u32(this + member + 4, block);
        }
        [this].to_vec()
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00ba_3d30,
        effect_base::destroy(Ptr<ImageSpaceEffect>)
    ))
    .with(check)
    .setup(|e, _| {
        e.register(MEMORY_DEALLOCATE, |_, _| Ret::default());
        e.register(ARRAY_SET_AT, |e, a| {
            assert_eq!(e.mem.u32(a[2]), 0);
            Ret::default()
        });
        e.register(RELEASE_BLOCK, |_, _| Ret::default());
        let this = e.mem.alloc(0x58);
        let inputs = e.mem.alloc(12);
        e.mem.set_u32(inputs, 0x111);
        e.mem.set_u32(inputs + 8, 0x333);
        e.mem.set_u32(this + 0x3c, inputs);
        e.mem.set_u16(this + 0x42, 3);
        for (member, block) in [
            (0x08u32, 0xa08u32),
            (0x18, 0xa18),
            (0x28, 0xa28),
            (0x48, 0xa48),
        ] {
            e.mem.set_u32(this + member + 4, block);
        }
        let this = e.mem.alloc(0x58);
        [this].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn delete_array() {
    Diff::new(entry!(
        0x00ba_3ce0,
        effect_base::delete_array(Ptr<NiTArray>, u32) -> Ptr<NiTArray>
    ))
    .with(check)
    .setup(|e, _| {
        e.register(RELEASE_BLOCK, |_, _| Ret::default());
        e.register(MEMORY_DEALLOCATE, |_, _| Ret::default());
        let array = e.mem.alloc(0x10);
        e.mem.set_u32(array + 4, 0x5150);
        args![array, 0u32].to_vec()
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00ba_3ce0,
        effect_base::delete_array(Ptr<NiTArray>, u32) -> Ptr<NiTArray>
    ))
    .with(check)
    .setup(|e, _| {
        e.register(RELEASE_BLOCK, |_, _| Ret::default());
        e.register(MEMORY_DEALLOCATE, |_, _| Ret::default());
        let array = e.mem.alloc(0x10);
        e.mem.set_u32(array + 4, 0x5150);
        args![array, 1u32].to_vec()
    })
    .run()
    .assert_same();
}
