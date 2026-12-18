use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;

const MATRIX_FROM_TRANSFORM: u32 = 0x0062_4b10;

const MATRIX_SIZE: u32 = 0x24;

const TRANSFORM_SIZE: u32 = 0x40;

const CLASS_RTTI: u32 = 0x0126_8224;

const GAME_TRANSFORM_SIZE: u32 = 0x30;

const GET_VIEWER_STRING: u32 = 0x00a7_d330;

const MATRIX_GET_VIEWER_STRING: u32 = 0x00a5_98f0;

const ROTATION_LABEL: u32 = 0x010c_604c;

const TRANSLATION_LABEL: u32 = 0x010c_6050;

fn enter_scope(e: &mut Engine) -> (u32, u32) {
    let thread = e.tls();
    let saved = e.mem.u32(thread + SCOPE_WORD);
    e.mem.set_u32(thread + SCOPE_WORD, 0x10);
    (thread, saved)
}

fn leave_scope(e: &mut Engine, scope: (u32, u32)) {
    e.mem.set_u32(scope.0 + SCOPE_WORD, scope.1);
}

fn store_text(e: &mut Engine, array: u32, text: u32) {
    let size = u32::from(e.mem.u16(array + 0xa));
    if size >= u32::from(e.mem.u16(array + 8)) {
        let grow_by = u32::from(e.mem.u16(array + 0xe));
        e.call(STRING_ARRAY_SET_SIZE, &args![array, grow_by + size]);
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

const SCOPE_WORD: u32 = 0x2b4;

const STRING_ARRAY_SET_SIZE: u32 = 0x0096_ad30;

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
    let text = e.call(GET_VIEWER_STRING, &args![name]).u32();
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
            e.call(MATRIX_FROM_TRANSFORM, &args![game, transform]);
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
