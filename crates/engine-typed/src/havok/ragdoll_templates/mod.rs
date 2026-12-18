//! Havok ragdoll templates in FalloutNV.exe 1.4.0.525.
use engine_core::prelude::*;
pub mod bhkragdolltemplate_dispatch;
pub mod bhkragdolltemplate_link;
pub mod bhkragdolltemplate_object;
pub mod bhkragdolltemplate_service;
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(
            0x00cb_9930,
            bhkragdolltemplate_object::moves_items_forwards_or_backwards_one_by_one(
                Ptr, u32, u32, u32
            )
        ),
        entry!(0x00cb_9c70,bhkragdolltemplate_object::bhk_ragdoll_template_register_streamables(Ptr, Ptr) -> u8),
        entry!(
            0x00cb_9d80,
            bhkragdolltemplate_object::bhk_ragdoll_template_data_save_binary(Ptr, Ptr)
        ),
        entry!(
            0x00cb_9ee0,
            bhkragdolltemplate_object::bhk_ragdoll_template_link_object(Ptr, Ptr)
        ),
        entry!(
            0x00cb_9f60,
            bhkragdolltemplate_object::bhk_ragdoll_template_save_binary(Ptr, Ptr)
        ),
        entry!(
            0x00cb_9fd0,
            bhkragdolltemplate_dispatch::frees_the_buffer_of_a_cinfo_array(Ptr)
        ),
        entry!(
            0x00cb_a000,
            bhkragdolltemplate_dispatch::frees_the_buffer_of_a_type_array(Ptr)
        ),
        entry!(
            0x00cb_a0d0,
            bhkragdolltemplate_dispatch::releases_the_non_null_pointers(Ptr, u32, u32)
        ),
        entry!(0x00cb_a110,bhkragdolltemplate_dispatch::constructs_a_template_data(Ptr) -> Ptr),
        entry!(
            0x00cb_a1d0,
            bhkragdolltemplate_dispatch::destroys_a_template_data(Ptr)
        ),
        entry!(
            0x00cb_a340,
            bhkragdolltemplate_object::bhk_ragdoll_template_data_load_binary(Ptr, Ptr)
        ),
        entry!(
            0x00cb_a6f0,
            bhkragdolltemplate_link::rebuilds_the_body_and_the_constraints_from_the_template(
                Ptr, Ptr, f32
            )
        ),
        entry!(
            0x00cb_adb0,
            bhkragdolltemplate_service::releases_the_items_and_frees_the_buffer(Ptr)
        ),
        entry!(0x00cb_aec0,bhkragdolltemplate_service::bhk_template_array_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(
            0x00cb_af90,
            bhkragdolltemplate_service::destroys_a_template(Ptr)
        ),
        entry!(
            0x00cb_b050,
            bhkragdolltemplate_link::bhk_ragdoll_template_load_binary(Ptr, Ptr)
        ),
    ]
}
