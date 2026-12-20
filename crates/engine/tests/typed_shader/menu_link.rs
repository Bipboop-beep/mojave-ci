use super::configure::Configure;
use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::Diff;
use engine_typed::shader::{menu_link, SHADER};

const NI_OBJECT_NET_POST_LINK_OBJECT: u32 = 0x00a5_c6a0;

const BS_SHADER_MANAGER_GET_TEXTURE: u32 = 0x00b5_5840;
fn check(diff: Diff) -> Diff {
    diff.control_words(super::ROUNDING_BY_THREAD)
        .family_with_doubles(&SHADER)
        .family_with_doubles(&engine_typed::nimain::NIMAIN)
}
#[test]
fn post_link() {
    Diff::new(entry!(0x00bb_79e0, menu_link::post_link(Ptr, u32)))
        .with(check)
        .setup(|e, _| {
            e.register(NI_OBJECT_NET_POST_LINK_OBJECT, |_, _| Ret::default());
            e.register(BS_SHADER_MANAGER_GET_TEXTURE, |_, _| Ret::default());
            let this = e.mem.alloc(0xb0);
            args![this, 0x7000u32].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00bb_79e0, menu_link::post_link(Ptr, u32)))
        .with(check)
        .setup(|e, _| {
            e.register(NI_OBJECT_NET_POST_LINK_OBJECT, |_, _| Ret::default());
            e.register(BS_SHADER_MANAGER_GET_TEXTURE, |_, _| Ret::default());
            let this = e.mem.alloc(0xb0);
            e.mem.set_u32(this + 0x94, 0x8000);
            args![this, 0x7000u32].to_vec()
        })
        .run()
        .assert_same();
}
