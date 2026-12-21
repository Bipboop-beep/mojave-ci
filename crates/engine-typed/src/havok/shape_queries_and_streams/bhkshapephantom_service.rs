use crate::havok::blend_controller::enter_scope;
use crate::havok::blend_controller::leave_scope;
use crate::havok::shape_queries_and_streams::bhkshape_object::store_text;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;


const MATRIX_SIZE: u32 = 0x24;

const TRANSFORM_SIZE: u32 = 0x40;

const CLASS_RTTI: u32 = 0x0126_8224;

const GAME_TRANSFORM_SIZE: u32 = 0x30;

const MATRIX_GET_VIEWER_STRING: u32 = 0x00a5_98f0;

const ROTATION_LABEL: u32 = 0x010c_604c;

const TRANSLATION_LABEL: u32 = 0x010c_6050;

// Typed from 00c9ed30
pub fn bhk_shape_phantom_get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    let scope = enter_scope(e);
    typed_call!(
        FAMILY,
        0x00c9_f480,
        crate::havok::shapes_objects_and_actions::bhkphantom_object::bhk_phantom_get_viewer_strings(
            e,
            this.cast(),
            strings.addr()
        )
    );
    let name = e.mem.u32(CLASS_RTTI);
    let text = engine_core::typed_call!(crate::nimain::FAMILY, 0x00a7_d330, crate::nimain::viewer_strings::class_name(e, crate::word_as(name)); registers name).u32();
    store_text(e, strings.addr(), text);
    e.with_stack(TRANSFORM_SIZE, |e, transform| {
        e.with_stack(GAME_TRANSFORM_SIZE, |e, game| {
            typed_call!(
                FAMILY,
                0x00c9_ec00,
                crate::havok::shape_queries_and_streams::bhkshapephantom_dispatch::copies_the_transform_between_two_locks(
                    e, this, transform
                )
            );
            engine_core::typed_call!(crate::havok::FAMILY, 0x0062_4b10, crate::havok::unplaced_a_006::hk_to_ni_rotation_copy(e, crate::word_as(game), crate::word_as(transform)); registers game, transform);
            engine_core::typed_call!(crate::cell_refs::FAMILY, 0x0045_8620, crate::cell_refs::tes_p2::fn_00458620(e,crate::word_as(game.addr() + MATRIX_SIZE),crate::word_as(transform.addr() + 0x30)));
            let text = e
                .call(MATRIX_GET_VIEWER_STRING, &args![game, ROTATION_LABEL])
                .u32();
            store_text(e, strings.addr(), text);
            let text = engine_core::typed_call!(crate::nimain::FAMILY, 0x00a5_9af0, crate::nimain::point3::get_viewer_string(e,crate::word_as(game.addr() + MATRIX_SIZE),crate::word_as(TRANSLATION_LABEL)); registers game.addr() + MATRIX_SIZE, TRANSLATION_LABEL)
                .u32();
            store_text(e, strings.addr(), text);
        });
    });
    leave_scope(e, scope);
}
