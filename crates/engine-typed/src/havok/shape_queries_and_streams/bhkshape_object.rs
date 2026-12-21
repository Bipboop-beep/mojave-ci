use crate::havok::blend_controller::enter_scope;
use crate::havok::blend_controller::leave_scope;
use engine_core::prelude::*;
const CLASS_RTTI: u32 = 0x0126_8100;

const GET_VIEWER_STRING_FORMATTED: u32 = 0x00a7_d4d0;

const MATERIAL_FORMAT: u32 = 0x010c_59cc;

const MATERIAL_MASK: u32 = 0x1f;

pub(in crate::havok) fn store_text(e: &mut Engine, array: u32, text: u32) {
    let size = u32::from(e.mem.u16(array + 0xa));
    if size >= u32::from(e.mem.u16(array + 8)) {
        let grow_by = u32::from(e.mem.u16(array + 0xe));
        engine_core::typed_call!(
            crate::ai::FAMILY,
            0x0096_ad30,
            crate::ai::run_0096ad00::fn_0096ad30(
                e,
                crate::word_as(array),
                crate::word_as(grow_by + size)
            )
        );
    }
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), text);
        engine_core::typed_call!(
            crate::process::FAMILY,
            0x0096_ae90,
            crate::process::array::set_element(
                e,
                crate::word_as(array),
                crate::word_as(size),
                crate::word_as(slot)
            )
        );
    });
}

const STRING_ARRAY_SET_SIZE: u32 = 0x0096_ad30;

// Typed from 00c851c0
pub fn bhk_shape_get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    let scope = enter_scope(e);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00c8_78c0,
        crate::havok::world_shapes::bhk_serializable_get_viewer_strings(
            e,
            crate::word_as(this),
            crate::word_as(strings)
        )
    );
    let name = e.mem.u32(CLASS_RTTI);
    let text = engine_core::typed_call!(crate::nimain::FAMILY, 0x00a7_d330, crate::nimain::viewer_strings::class_name(e, crate::word_as(name)); registers name).u32();
    store_text(e, strings.addr(), text);
    let material = e.mem.u32(this.addr() + 0x10) & MATERIAL_MASK;
    let text = e
        .call(
            GET_VIEWER_STRING_FORMATTED,
            &args![MATERIAL_FORMAT, material],
        )
        .u32();
    store_text(e, strings.addr(), text);
    leave_scope(e, scope);
}
