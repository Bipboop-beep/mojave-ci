use crate::havok::actions::enter_scope;
use crate::havok::ragdoll_motion::push_viewer_string;
use engine_core::prelude::*;
const ADDRESS_FORMAT: u32 = 0x010c_54b0;

const ADDRESS_NAME: u32 = 0x010c_5bf4;

const NI_GET_VIEWER_STRING_INT: u32 = 0x00a7_d4d0;

const NI_GET_VIEWER_STRING_TEXT: u32 = 0x00a7_d5e0;

const REFERENCE_COUNT_NAME: u32 = 0x010c_5be8;

const REF_OBJECT_RTTI: u32 = 0x0126_8160;

// Typed from 00c87de0
pub fn bhk_ref_object_get_viewer_strings(e: &mut Engine, this: Ptr, strings: u32) {
    let (word, saved) = enter_scope(e);
    engine_core::typed_call!(crate::nimain::FAMILY, 0x00a5_d6e0, crate::nimain::object::get_viewer_strings(e, crate::word_as(this), crate::word_as(strings)); words this, strings);
    let rtti = e.global::<u32>(REF_OBJECT_RTTI);
    let text = engine_core::typed_call!(crate::nimain::FAMILY, 0x00a7_d330, crate::nimain::viewer_strings::class_name(e, crate::word_as(rtti)); registers rtti).u32();
    push_viewer_string(e, strings, text);
    let object = e.mem.u32(this.addr() + 8);
    e.with_stack(0x20, |e, buffer| {
        engine_core::typed_call!(crate::crt::FAMILY, 0x0040_6d00, crate::crt::game_wrappers::sprintf_s(e,&args![buffer, 0x20u32, ADDRESS_FORMAT, object]); words buffer, 0x20u32, ADDRESS_FORMAT, object);
        let text = e
            .call(NI_GET_VIEWER_STRING_TEXT, &args![ADDRESS_NAME, buffer])
            .u32();
        push_viewer_string(e, strings, text);
    });
    let object = e.mem.u32(this.addr() + 8);
    if object != 0 {
        let count = i32::from(e.mem.i16(object + 6));
        let text = e
            .call(
                NI_GET_VIEWER_STRING_INT,
                &args![REFERENCE_COUNT_NAME, count],
            )
            .u32();
        push_viewer_string(e, strings, text);
    }
    e.mem.set_u32(word, saved);
}
