use engine_core::prelude::*;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

/// The twelve model-name slots (`+4 * index`) of the gun wobble table: the models themselves.
const MODELS: u32 = 0x011e_0110;
/// The twelve model-name slots: copies of each model's name.
const NAMES: u32 = 0x011e_00e0;
/// Set to 0 while the table is built and to 1 afterwards.
const READY: u32 = 0x0118_5520;

// Typed from 008d66b0
/// `InitGunWobble` (engine map name, `gunwobble.cpp`): clears the two tables of twelve words at
/// `0x011e0110` and `0x011e00e0`, then for each index builds a file name (`00406d00` with the
/// format at `0x010876e4` for index 0, the one at `0x010876c0` and the word `0x011977a4 + 4 *
/// index` for the others), loads the model (`00456a20`, then `00447080` on the object at
/// `0x011c3b3c`) into the first table and stores a heap copy of its name (`0043b1b0`) in the
/// second. Each model gets the name `00438170` makes of the file name (`00a5b950`). The flag at
/// `0x01185520` is 0 meanwhile and 1 at the end.
///
/// The 0x104 byte name buffer the game keeps on the stack is a heap block here. The exception
/// frame and the security cookie are not translated.
pub fn fn_008d66b0(e: &mut Engine) {
    typed_call!(
        crate::crt::FAMILY,
        0x0040_3d30,
        crate::crt::mem::memset_wrapper(
            e,
            crate::word_as(MODELS),
            crate::word_as(0u32),
            crate::word_as(0xcu32)
        )
    );
    typed_call!(
        crate::crt::FAMILY,
        0x0040_3d30,
        crate::crt::mem::memset_wrapper(
            e,
            crate::word_as(NAMES),
            crate::word_as(0u32),
            crate::word_as(0xcu32)
        )
    );
    e.mem.set_u8(READY, 0);
    let buffer = e.mem.alloc(0x104);
    for index in 0..12u32 {
        if index == 0 {
            e.call(
                0x0040_6d00,
                &args![buffer, 0x104u32, 0x0108_76e4u32, 0x0101_dccc_u32],
            );
        } else {
            let extra = e.global::<u32>(0x0119_77a4 + index * 4);
            e.call(
                0x0040_6d00,
                &args![buffer, 0x104u32, 0x0108_76c0u32, 0x0101_dccc_u32, extra],
            );
        }
        if typed_call!(
            crate::game_update::FAMILY,
            0x0045_6a20,
            crate::game_update::tes_helpers::file_finder_exist(
                e,
                crate::word_as(buffer),
                crate::word_as(0u32),
                crate::word_as(6u32),
                crate::word_as(1u32)
            )
        )
        .into_ret()
        .u32()
            == 0
        {
            continue;
        }
        let loader = e.global::<u32>(0x011c_3b3c);
        let model = typed_call!(
            crate::cell_refs::FAMILY,
            0x0044_7080,
            crate::cell_refs::model_requests::model_loader_load_file(
                e,
                crate::word_as(loader),
                crate::word_as(buffer),
                crate::word_as(0u32),
                crate::word_as(1u32),
                crate::word_as(0u32),
                crate::word_as(0u32),
                crate::word_as(0u32)
            )
        )
        .addr();
        e.mem.set_u32(MODELS + index * 4, model);
        let model = e.mem.u32(MODELS + index * 4);
        let node = typed_call!(
            crate::extra_data::FAMILY,
            0x0041_3f40,
            crate::extra_data::records::plane_center(e, crate::word_as(model))
        )
        .into_ret()
        .u32();
        let text = typed_call!(
            crate::dispatch::FAMILY,
            0x0043_b1b0,
            crate::dispatch::forward::modelloader_forward(e, crate::word_as(node))
        )
        .into_ret()
        .u32();
        let length = typed_call!(
            crate::forms::FAMILY,
            0x0044_a670,
            crate::forms::debug_string::text_length(e, crate::word_as(text))
        )
        .into_ret()
        .u32();
        let size = length.wrapping_add(1);
        let copy = typed_call!(
            crate::crt::FAMILY,
            0x0040_1000,
            crate::crt::crt_a::operator_new(e, crate::word_as(size))
        )
        .into_ret()
        .u32();
        e.mem.set_u32(NAMES + index * 4, copy);
        let model = e.mem.u32(MODELS + index * 4);
        let node = typed_call!(
            crate::extra_data::FAMILY,
            0x0041_3f40,
            crate::extra_data::records::plane_center(e, crate::word_as(model))
        )
        .into_ret()
        .u32();
        let text = typed_call!(
            crate::dispatch::FAMILY,
            0x0043_b1b0,
            crate::dispatch::forward::modelloader_forward(e, crate::word_as(node))
        )
        .into_ret()
        .u32();
        typed_call!(
            crate::crt::FAMILY,
            0x0040_6d30,
            crate::crt::game_wrappers::strcpy_s(
                e,
                crate::word_as(copy),
                crate::word_as(size),
                crate::word_as(text)
            )
        );
        let name = e.mem.alloc(4);
        let made = typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_8170,
            crate::cell_refs::methods::fixed_string_construct(
                e,
                crate::word_as(name),
                crate::word_as(buffer)
            )
        )
        .addr();
        let model = e.mem.u32(MODELS + index * 4);
        typed_call!(
            crate::nimain::FAMILY,
            0x00a5_b950,
            crate::nimain::object_net::set_name(e, crate::word_as(model), crate::word_as(made))
        );
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_81b0,
            crate::cell_refs::operations::fixed_string_destruct(e, crate::word_as(name))
        );
        e.mem.free(name);
    }
    e.mem.set_u8(READY, 1);
    e.mem.free(buffer);
}

/// The identity matrix (`NiMatrix3::IDENTITY`, nine floats) the wobble functions copy.
const IDENTITY_MATRIX: u32 = 0x011a_9448;
/// The model loader object (`011c3b3c`) and its release of a model by name (`0045a5e0`,
/// `thiscall`, `(name)`); a model's node (`00413f40`) and a node's name (`0043b1b0`), both
/// `thiscall` without arguments; the heap free `00401030` (`cdecl`, `(block)`).
const MODEL_LOADER: u32 = 0x011c_3b3c;
const MODEL_RELEASE: u32 = 0x0045_a5e0;
const MODEL_NODE: u32 = 0x0041_3f40;
const NODE_NAME: u32 = 0x0043_b1b0;
const HEAP_FREE: u32 = 0x0040_1030;
/// Callees of `fn_008d6970`: `0043b230` (`thiscall` on the model, no arguments),
/// `0047c860` (`thiscall`, a float in ST0; the map names it `TESActorBaseData::GetKarma`, possibly a folded name), `0043d410`
/// (`thiscall` on a 12-byte local, `(float, 1, 0)`), `fn_00a59c60` (`thiscall` on the model,
/// `(&local)`), `006a9540` (`thiscall` on the model, answers a matrix), `NiMatrix3::Inverse`
/// (`thiscall`, `(&result)`, answers it) and `NiMatrix3::operator*` (`thiscall`,
/// `(&result, &matrix)`, answers it).
const MODEL_OBJECT_0043B230: u32 = 0x0043_b230;
const MODEL_VALUE_0047C860: u32 = 0x0047_c860;
const LOCAL_FROM_VALUE_0043D410: u32 = 0x0043_d410;
const MODEL_APPLY_00A59C60: u32 = 0x00a5_9c60;
const MODEL_MATRIX_006A9540: u32 = 0x006a_9540;
const MATRIX_INVERSE: u32 = 0x004b_45b0;
const MATRIX_MULTIPLY: u32 = 0x0043_f8d0;

/// Copies the nine words of a matrix.
fn copy_matrix(e: &mut Engine, destination: u32, source: u32) {
    for word in 0..9u32 {
        let value = e.mem.u32(source.wrapping_add(4 * word));
        e.mem.set_u32(destination.wrapping_add(4 * word), value);
    }
}

// Typed from 008d68d0
/// Unnamed in the map (`cdecl`, no arguments; the counterpart of `fn_008d66b0`): for each of
/// the twelve slots, a loaded model is released by its node's name (`0045a5e0` on the loader
/// at `011c3b3c`) and its slot cleared, and a name copy is freed (`00401030`) and its slot
/// cleared.
pub fn fn_008d68d0(e: &mut Engine) {
    for index in 0..12u32 {
        let model = e.mem.u32(MODELS + index * 4);
        if model != 0 {
            let node = typed_call!(
                crate::extra_data::FAMILY,
                0x0041_3f40,
                crate::extra_data::records::plane_center(e, crate::word_as(model))
            )
            .into_ret()
            .u32();
            let name = typed_call!(
                crate::dispatch::FAMILY,
                0x0043_b1b0,
                crate::dispatch::forward::modelloader_forward(e, crate::word_as(node))
            )
            .into_ret()
            .u32();
            let loader = e.global::<u32>(MODEL_LOADER);
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0045_a5e0,
                crate::cell_refs::tes_p2::fn_0045a5e0(
                    e,
                    crate::word_as(loader),
                    crate::word_as(name)
                )
            );
            e.mem.set_u32(MODELS + index * 4, 0);
        }
        let copy = e.mem.u32(NAMES + index * 4);
        if copy != 0 {
            typed_call!(
                crate::draw_f::FAMILY,
                0x0040_1030,
                crate::draw_f::memory::operator_delete(e, crate::word_as(copy))
            );
            e.mem.set_u32(NAMES + index * 4, 0);
        }
    }
}

// Typed from 008d6970
/// Unnamed in the map (`cdecl`, `(index, parameter, &matrix)`): without the slot's model or
/// name the identity (`011a9448`) is copied to `matrix` and 0 answered. Otherwise, for a
/// slot other than 0, `0043d410` makes a 12-byte local from the float `0047c860` answers for the
/// model's `0043b230` object (with 1 and 0) and `fn_00a59c60` applies it to the
/// model; the model's matrix (`006a9540`) is kept; `0043d410` makes another local from
/// `parameter` that is applied the same way; `matrix` gets the kept matrix's inverse times the
/// model's new matrix. Answers the slot's name copy.
pub fn fn_008d6970(e: &mut Engine, index: u32, parameter: f32, matrix: Ptr) -> u32 {
    let slot = index.wrapping_mul(4);
    let model = e.mem.u32(MODELS.wrapping_add(slot));
    if model == 0 || e.mem.u32(NAMES.wrapping_add(slot)) == 0 {
        copy_matrix(e, matrix.addr(), IDENTITY_MATRIX);
        return 0;
    }
    // The frame below EBP: product at +0x00, inverse at +0x24, the float at +0x48, its
    // local at +0x4C, the kept matrix at +0x58, the object at +0x7C, the parameter local at
    // +0x80.
    e.with_stack(0x8c, |e, frame| {
        let frame = frame.addr();
        let object = typed_call!(
            crate::dispatch::FAMILY,
            0x0043_b230,
            crate::dispatch::scene::first_controller(e, crate::word_as(model))
        )
        .addr();
        e.mem.set_u32(frame + 0x7c, object);
        if index != 0 {
            let value = typed_call!(
                crate::forms::FAMILY,
                0x0047_c860,
                crate::forms::actor_base_data::karma(e, crate::word_as(object))
            )
            .into_ret()
            .f64();
            e.mem.set_u32(frame + 0x48, x87_store32(value));
            let value = x87_quiet_bits(e.mem.u32(frame + 0x48));
            typed_call!(
                crate::game_update::FAMILY,
                0x0043_d410,
                crate::game_update::frame::update_data_new(
                    e,
                    crate::word_as(frame + 0x4c),
                    crate::word_as(value),
                    crate::word_as(1u32),
                    crate::word_as(0u32)
                )
            );
            let model = e.mem.u32(MODELS.wrapping_add(slot));
            typed_call!(
                crate::scene::FAMILY,
                0x00a5_9c60,
                crate::scene::walk::update(e, crate::word_as(model), crate::word_as(frame + 0x4c))
            );
        }
        let model = e.mem.u32(MODELS.wrapping_add(slot));
        let kept = typed_call!(
            crate::pathing::FAMILY,
            0x006a_9540,
            crate::pathing::search::at_34(e, crate::word_as(model))
        )
        .into_ret()
        .u32();
        copy_matrix(e, frame + 0x58, kept);
        typed_call!(
            crate::game_update::FAMILY,
            0x0043_d410,
            crate::game_update::frame::update_data_new(
                e,
                crate::word_as(frame + 0x80),
                crate::word_as(x87_quiet_bits(parameter.to_bits())),
                crate::word_as(1u32),
                crate::word_as(0u32)
            )
        );
        let model = e.mem.u32(MODELS.wrapping_add(slot));
        typed_call!(
            crate::scene::FAMILY,
            0x00a5_9c60,
            crate::scene::walk::update(e, crate::word_as(model), crate::word_as(frame + 0x80))
        );
        let model = e.mem.u32(MODELS.wrapping_add(slot));
        let current = typed_call!(
            crate::pathing::FAMILY,
            0x006a_9540,
            crate::pathing::search::at_34(e, crate::word_as(model))
        )
        .into_ret()
        .u32();
        let inverse = typed_call!(
            crate::scene::FAMILY,
            0x004b_45b0,
            crate::scene::maths::inverse(
                e,
                crate::word_as(frame + 0x58),
                crate::word_as(frame + 0x24)
            )
        )
        .addr();
        let product = typed_call!(
            crate::dispatch::FAMILY,
            0x0043_f8d0,
            crate::dispatch::math::multiply(
                e,
                crate::word_as(inverse),
                crate::word_as(frame),
                crate::word_as(current)
            )
        )
        .addr();
        copy_matrix(e, matrix.addr(), product);
    });
    e.mem.u32(NAMES.wrapping_add(slot))
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x008d_66b0, fn_008d66b0()),
        entry!(0x008d_68d0, fn_008d68d0()),
        entry!(0x008d_6970, fn_008d6970(u32, f32, Ptr) -> u32),
    ]
}
