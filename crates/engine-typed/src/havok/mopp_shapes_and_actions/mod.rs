//! Havok MOPP and multi-sphere shapes, motor and spring actions in FalloutNV.exe 1.4.0.525.
use self::mopp_container_link::child_container;
use engine_core::prelude::*;
pub mod bhkmoppbvtreeshape_dispatch;
pub mod bhkmoppbvtreeshape_object;
pub mod bhkmoppbvtreeshape_shape_actions;
pub mod bhkmotoraction_object;
pub mod bhkmotoraction_service;
pub mod bhkmotoraction_shape_actions;
pub mod bhkmotoraction_state;
pub mod bhkmousespringaction_service;
pub mod bhkmousespringaction_shape_actions;
pub mod bhkmousespringaction_state;
pub mod bhkmultisphereshape_dispatch;
pub mod bhkmultisphereshape_link;
pub mod bhkmultisphereshape_service;
pub mod bhkmultisphereshape_shape_actions;
pub mod bhkmultisphereshape_state;
pub mod bhkmultithreadedsystem_service;
pub mod mopp_container_link;
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(
            0x00c8_6e80,
            bhkmousespringaction_shape_actions::bhk_mouse_spring_action_load_binary(Ptr, u32)
        ),
        entry!(
            0x00c8_6f10,
            bhkmousespringaction_state::bhk_mouse_spring_action_save_binary(Ptr, u32)
        ),
        entry!(0x00c8_7100,bhkmousespringaction_service::bhk_mouse_spring_action_create_cinfo(Ptr, Ptr) -> u32),
        entry!(
            0x00c8_73d0,
            bhkmousespringaction_service::bhk_mouse_spring_action_get_viewer_strings(Ptr, u32)
        ),
        entry!(
            0x00cb_7a90,
            bhkmultisphereshape_link::bhk_multi_sphere_shape_copy_members(Ptr, u32, u32)
        ),
        entry!(
            0x00cb_7b20,
            bhkmultisphereshape_shape_actions::bhk_multi_sphere_shape_load_binary(Ptr, u32)
        ),
        entry!(
            0x00cb_7c60,
            bhkmultisphereshape_dispatch::bhk_multi_sphere_shape_copy_cinfo(Ptr, u32)
        ),
        entry!(
            0x00cb_7d80,
            bhkmultisphereshape_state::bhk_multi_sphere_shape_get_viewer_strings(Ptr, u32)
        ),
        entry!(
            0x00cb_8010,
            bhkmultisphereshape_link::bhk_multi_sphere_shape_save_binary(Ptr, u32)
        ),
        entry!(0x00cb_8150,bhkmultisphereshape_service::bhk_multi_sphere_shape_is_equal(Ptr, u32) -> u8),
        entry!(
            0x00cb_f540,
            bhkmultithreadedsystem_service::bhk_multithreaded_system_init_mt_system(
                Ptr<BhkMultithreadedSystem>,
                Ptr,
                u32,
            )
        ),
        entry!(
            0x00cc_3440,
            bhkmotoraction_shape_actions::bhk_motor_action_load_binary(Ptr, u32)
        ),
        entry!(
            0x00cc_34a0,
            bhkmotoraction_state::bhk_motor_action_save_binary(Ptr, u32)
        ),
        entry!(0x00cc_3630,bhkmotoraction_service::bhk_motor_action_create_cinfo(Ptr, Ptr) -> u32),
        entry!(
            0x00cc_3840,
            bhkmotoraction_object::bhk_motor_action_get_viewer_strings(Ptr, u32)
        ),
        (0x00cc_9d70, child_container as AbiFn),
        entry!(0x00cc_9f60,bhkmoppbvtreeshape_shape_actions::load_cinfo_reads_a_new_cinfo_and_swaps_a_foreign_word(Ptr, u32) -> u32),
        entry!(
            0x00cc_a130,
            bhkmoppbvtreeshape_shape_actions::bhk_mopp_bv_tree_shape_save_binary(Ptr, u32)
        ),
        entry!(
            0x00cc_a360,
            bhkmoppbvtreeshape_dispatch::builds_the_code_and_runs_init_with_a_stack_cinfo(Ptr, u32)
        ),
        entry!(
            0x00cc_a570,
            bhkmoppbvtreeshape_object::bhk_mopp_bv_tree_shape_get_viewer_strings(Ptr, u32)
        ),
        entry!(
            0x00cc_a6f0,
            bhkmoppbvtreeshape_object::bhk_mopp_bv_tree_shape_init(Ptr, u32)
        ),
    ]
}

crate::image! {
    pub struct BhkMultithreadedSystem / BhkMultithreadedSystemImage: 0x1c {
        0x0 reserved_0: [u8; 4],
        0x04 iNumThreadsValue: u32,
        0x8 reserved_8: [u8; 4],
        0x0c uiMTResourceOwner: u32,
        0x10 pCurrentMTWorld: Ptr = u32,
        0x14 pJobQueue: Ptr = u32,
        0x18 pJobThreadPool: Ptr = u32,
    }
}
