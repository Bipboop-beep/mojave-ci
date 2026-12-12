use super::FieldDiff;
use engine_core::typed::diff::Diff;
use engine_core::{entry, Ptr};
use engine_typed::interface::{records, INTERFACE};

#[test]
fn object_from_007000f0() {
    Diff::new(
        entry!(0x0070_00f0, records::get_animating_text_uc_animation_types(Ptr, u32) -> bool),
    )
    .family(&INTERFACE)
    .with_object(2, 0, 0x28, false)
    .run()
    .assert_same();
    Diff::new(
        entry!(0x0070_ecd0, records::interface_manager_i_modifier_keys_bit_0_set(Ptr) -> bool),
    )
    .family(&INTERFACE)
    .with_object(1, 0, 0x14c, false)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x0071_4d70,
        records::set_interface_manager_p_pick_ref(Ptr, u32)
    ))
    .family(&INTERFACE)
    .with_object(2, 0, 0xf0, false)
    .run()
    .assert_same();
    Diff::new(entry!(0x0071_6ae0, records::get_text_entry_active(Ptr) -> u8))
        .family(&INTERFACE)
        .with_object(1, 0, 0x21, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x007a_9280, records::get_message_menu_entry_b_is_modal(Ptr) -> u8))
        .family(&INTERFACE)
        .with_object(1, 0, 0x38, false)
        .run()
        .assert_same();
    Diff::new(entry!(0x007f_aef0, records::get_fo_rendered_menu_b_menu_rendering(Ptr) -> u8))
        .family(&INTERFACE)
        .with_object(1, 0, 0xb9, false)
        .run()
        .assert_same();
}
