//! Frame-local MOPP query machines.
use crate::havok::FAMILY;
use engine_core::{prelude::*, typed_call};
// Typed from 00e5cf00
pub fn intersects_obb(
    e: &mut Engine,
    tree: Ptr,
    shape: Ptr,
    transform: Ptr,
    tolerance: Ptr,
) -> bool {
    e.with_stack(768, |e, frame| {
        let machine: Ptr = Ptr::new(((frame.addr() + 508) & !15) - 80);
        let answer = engine_core::typed_call!(crate::havok::FAMILY, 0x00e6_47e0, crate::havok::mopp_compilation::hkpmoppearlyexitobbvirtualmachine_scene::the_obb_query_answers_its_result_pointer(e,crate::word_as(machine),crate::word_as(Ptr::<()>::new(machine.addr() - 1)),crate::word_as(tree),crate::word_as(shape),crate::word_as(transform),crate::word_as(tolerance)); registers machine,
                    Ptr::<()>::new(machine.addr() - 1),
                    tree,
                    shape,
                    transform,
                    tolerance)
            .ptr::<()>();
        e.mem.u8(answer.addr()) != 0
    })
}
// Typed from 00e5cf40
pub fn collect_bounds(e: &mut Engine, tree: u32, bounds: u32, hits: u32) {
    e.with_stack(768, |e,frame| {
let machine: Ptr = Ptr::new(((frame.addr()+508) & !15)-32);
typed_call!(FAMILY,0x00e6_4f00,crate::havok::mopp_queries::quantize::axes_are_quantised_relative_to_the_origin_and_the_radius_is_scaled(e,machine,tree,bounds,hits));
})
}
// Typed from 00e5cf70
pub fn collect_mesh(e: &mut Engine, tree: Ptr, bounds: Ptr, hits: u32) {
    e.with_stack(1024, |e, frame| {
        let machine: Ptr = Ptr::new(((frame.addr() + 764) & !15) - 208);
        typed_call!(
            FAMILY,
            0x00e6_5e70,
            crate::havok::lifecycle::initialize_field_34(e, machine)
        );
        typed_call!(
            FAMILY,
            0x00e6_5d90,
            crate::havok::allocator_tables::update_query_recurse(e, machine, tree, bounds, hits)
        );
        typed_call!(
            FAMILY,
            0x00e6_5ea0,
            crate::havok::methods::release(e, machine)
        );
    })
}
// Typed from 00e5cfb0
pub fn collect_property(e: &mut Engine, object: Ptr, word: u32) {
    e.with_stack(768, |e, frame| {
        let record = frame.addr() + 0x1e8;
        let tree = Ptr::new(e.mem.u32(object.addr() + 32));
        e.mem.set_u32(record + 8, word);
        e.mem.set_u32(record, 0);
        e.mem.set_u32(record + 4, 0);
        let machine: Ptr = Ptr::new(record + 8);
        typed_call!(
            FAMILY,
            0x00e6_5ee0,
            crate::havok::mopp_queries::subtree::a_property_makes_the_local_record_current(
                e,
                machine,
                Ptr::new(record),
                tree
            )
        );
    })
}
// Typed from 00e5cfe0
pub fn query_obb(e: &mut Engine, tree: Ptr, shape: Ptr, transform: Ptr, distance: f32, hits: Ptr) {
    e.with_stack(768, |e, frame| {
        let machine: Ptr = Ptr::new(((frame.addr() + 508) & !15) - 64);
        engine_core::typed_call!(crate::havok::FAMILY, 0x00dd_1bf0, crate::havok::mopp_compilation::hkpmoppobbvirtualmachine_link::hkp_mopp_obb_virtual_machine_query_obb(e,crate::word_as(machine),crate::word_as(tree),crate::word_as(shape),crate::word_as(transform),crate::word_as(x87_quiet(distance)),crate::word_as(hits)));
    })
}
// Typed from 00e5d010
pub fn query_aabb(e: &mut Engine, tree: Ptr, bounds: Ptr, hits: Ptr) {
    e.with_stack(768, |e, frame| {
        let machine: Ptr = Ptr::new(((frame.addr() + 508) & !15) - 64);
        typed_call!(
            FAMILY,
            0x00dd_1da0,
            crate::havok::mopp::obb_query_aabb(e, machine, tree, bounds, hits)
        );
    })
}
// Typed from 00e5d040
pub fn modify_aabb(e: &mut Engine, tree: Ptr, bounds: Ptr, hits: Ptr) {
    e.with_stack(768, |e, frame| {
        let machine: Ptr = Ptr::new(((frame.addr() + 508) & !15) - 80);
        engine_core::typed_call!(crate::havok::FAMILY, 0x00e6_7230, crate::havok::mopp_compilation::hkpmoppmodifyvirtualmachine_scene::hkp_mopp_modify_virtual_machine_query_aabb(e,crate::word_as(machine),crate::word_as(tree),crate::word_as(bounds),crate::word_as(hits)));
    })
}
