//! Havok debug display ops in FalloutNV.exe 1.4.0.525.
use engine_core::prelude::*;
pub mod hkdebugdisplay_callback;
pub mod hkdebugdisplay_link;
pub mod hkdebugdisplay_object;
pub mod hkdebugdisplay_record;
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
entry!(0x00c9_8820,hkdebugdisplay_object::the_offset_line_draws_from_the_start_to_the_sum_without_the_lock(Ptr<HkDebugDisplay>, u32, u32, u32, u32, u32)),
entry!(0x00c9_8880,hkdebugdisplay_callback::arrow(Ptr<HkDebugDisplay>, u32, u32, u32, u32, u32)),
entry!(0x00c9_8b60,hkdebugdisplay_record::the_axes_cross_runs_a_line_through_the_centre_along_each_axis(Ptr<HkDebugDisplay>, u32, f32, u32, u32, u32)),
entry!(0x00c9_8c80,hkdebugdisplay_link::the_box_draws_its_twelve_edges(Ptr<HkDebugDisplay>, u32, u32, u32, u32)),
entry!(0x00c9_8e60,hkdebugdisplay_callback::plane(Ptr<HkDebugDisplay>, u32, u32, f32, u32, u32, u32)),
entry!(0x00c9_9210,hkdebugdisplay_callback::lit_triangle(u32, u32, u32, u32)),
entry!(0x00c9_9590,hkdebugdisplay_record::removing_the_last_handler_just_lowers_the_count(Ptr<HkDebugDisplay>, u32)),
entry!(0x00c9_9610,hkdebugdisplay_callback::rotated_line(Ptr<HkDebugDisplay>, u32, u32, u32, u32, u32, u32)),
entry!(0x00c9_9720,hkdebugdisplay_callback::axis_arrows(Ptr<HkDebugDisplay>, u32, f32, u32, u32)),
entry!(0x00c9_98b0,hkdebugdisplay_callback::two_bones(Ptr<HkDebugDisplay>, u16, u32, u32, u32, u32, u32, u32, f32, bool)),
entry!(0x00c9_9d40,hkdebugdisplay_callback::compose(Ptr<HkDebugDisplay>, i32, u32, u32, u32, u32, u32, u32, f32, u32)),
]
}

crate::image! {
    pub struct HkDebugDisplay / HkDebugDisplayImage: 0x18 {
        0x0 reserved_0: [u8; 8],
        0x08 handlers: Ptr = u32,
        0x0c handlerCount: i32,
        0x10 handlerCapacity: u32,
        0x14 lock: Ptr = u32,
    }
}
