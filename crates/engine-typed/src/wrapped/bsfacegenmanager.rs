use engine_core::prelude::*;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

/// Runs `body` with an `NiPointer` the exe keeps on its stack: constructed null
/// (`00633c90` with 0) before and destroyed (`0045cec0`) after.
fn with_pointer<R>(e: &mut Engine, body: impl FnOnce(&mut Engine, u32) -> R) -> R {
    e.with_stack(4, |e, slot| {
        let slot = slot.addr();
        typed_call!(
            crate::animation::FAMILY,
            0x0063_3c90,
            crate::animation::queued::pointer_init(e, crate::word_as(slot), crate::word_as(0u32))
        );
        let result = body(e, slot);
        typed_call!(
            crate::dispatch::FAMILY,
            0x0045_cec0,
            crate::dispatch::refs::release_held(e, crate::word_as(slot))
        );
        result
    })
}

/// The object an `NiPointer` at `slot` holds (`00559450`).
pub(crate) fn pointer_get(e: &mut Engine, slot: u32) -> u32 {
    typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, slot))
}
const SOURCE_FILE_NAME: u32 = 0x0106_5720;

/// Runs `body` inside the memory-context scope (`00404eb0` with `context`, 1, the source file
/// name and `line` on a stack word; `00404ee0` after).
fn in_scope<R>(e: &mut Engine, context: u32, line: u32, body: impl FnOnce(&mut Engine) -> R) -> R {
    e.with_stack(4, |e, scope| {
        typed_call!(
            crate::scene::FAMILY,
            0x0040_4eb0,
            crate::scene::helpers::scope_enter(
                e,
                crate::word_as(scope),
                crate::word_as(context),
                crate::word_as(1u32),
                crate::word_as(SOURCE_FILE_NAME),
                crate::word_as(line)
            )
        );
        let result = body(e);
        typed_call!(
            crate::scene::FAMILY,
            0x0040_4ee0,
            crate::scene::helpers::scope_leave(e, crate::word_as(scope))
        );
        result
    })
}

/// The manager's model map (+0x1194).
fn model_map(e: &mut Engine) -> u32 {
    let manager = typed_call!(
        crate::facegen::FAMILY,
        0x0065_1b30,
        crate::facegen::manager::get_instance(e)
    )
    .into_ret()
    .u32();
    e.mem.u32(manager.wrapping_add(0x1194))
}

// Typed from 00651b50
/// Finds the face model stored under one of two keys, or makes and stores it when `make` is set.
#[allow(clippy::too_many_arguments)]
pub fn fn_00651b50(
    e: &mut Engine,
    first_key: u32,
    a2: u32,
    a3: u32,
    second_key: u32,
    make: u8,
    a6: u32,
    a7: u8,
) -> u32 {
    in_scope(e, 0x37, 0x3e5, |e| {
        with_pointer(e, |e, model| {
            if first_key == 0 && second_key == 0 {
                return 0;
            }
            let manager = typed_call!(
                crate::facegen::FAMILY,
                0x0065_1b30,
                crate::facegen::manager::get_instance(e)
            )
            .into_ret()
            .u32();
            if e.mem.u32(manager.wrapping_add(0x1194)) == 0 {
                let block = typed_call!(
                    crate::crt::FAMILY,
                    0x0040_1000,
                    crate::crt::crt_a::operator_new(e, crate::word_as(0x24u32))
                )
                .into_ret()
                .u32();
                let map = if block != 0 {
                    typed_call!(
                        crate::facegen::FAMILY,
                        0x0064_fd80,
                        crate::facegen::manager::model_map_construct(e, crate::word_as(block))
                    )
                    .addr()
                } else {
                    0
                };
                let manager = typed_call!(
                    crate::facegen::FAMILY,
                    0x0065_1b30,
                    crate::facegen::manager::get_instance(e)
                )
                .into_ret()
                .u32();
                e.mem.set_u32(manager.wrapping_add(0x1194), map);
                for (index, source) in [(0u32, 0x011d_59f4u32), (1, 0x011d_5afc)] {
                    let value = typed_call!(
                        crate::cell_refs::FAMILY,
                        0x0045_03f0,
                        crate::cell_refs::methods::tes_query_setting_value_address_int(
                            e,
                            crate::word_as(source)
                        )
                    )
                    .into_ret()
                    .u32();
                    let map = model_map(e);
                    typed_call!(
                        crate::facegen::FAMILY,
                        0x0065_08e0,
                        crate::facegen::manager::set_limit(
                            e,
                            crate::word_as(map),
                            crate::word_as(index),
                            crate::word_as(value)
                        )
                    );
                }
            }
            if first_key != 0 {
                let map = model_map(e);
                if typed_call!(
                    crate::facegen::FAMILY,
                    0x0065_0200,
                    crate::facegen::manager::find_model(
                        e,
                        crate::word_as(map),
                        crate::word_as(first_key),
                        crate::word_as(model)
                    )
                )
                .into_ret()
                .bool()
                {
                    name_second(e, model, second_key);
                    return pointer_get(e, model);
                }
            } else if second_key != 0 {
                let map = model_map(e);
                if typed_call!(
                    crate::facegen::FAMILY,
                    0x0065_0200,
                    crate::facegen::manager::find_model(
                        e,
                        crate::word_as(map),
                        crate::word_as(second_key),
                        crate::word_as(model)
                    )
                )
                .into_ret()
                .bool()
                {
                    return pointer_get(e, model);
                }
            }
            if make != 0 {
                let block = typed_call!(
                    crate::crt::FAMILY,
                    0x00aa_13e0,
                    crate::crt::ni_file::allocate(e, crate::word_as(0x10u32))
                )
                .into_ret()
                .u32();
                let made = if block != 0 {
                    typed_call!(
                        crate::facegen::FAMILY,
                        0x0065_9ae0,
                        crate::facegen::model::model_new(e, crate::word_as(block))
                    )
                    .addr()
                } else {
                    0
                };
                typed_call!(
                    crate::scene::FAMILY,
                    0x0066_b0d0,
                    crate::scene::helpers::pointer_assign(
                        e,
                        crate::word_as(model),
                        crate::word_as(made)
                    )
                );
                let object = pointer_get(e, model);
                let built = typed_call!(
                    crate::facegen::FAMILY,
                    0x0065_9c70,
                    crate::facegen::model::load(
                        e,
                        crate::word_as(object),
                        crate::word_as(first_key),
                        crate::word_as(a2),
                        crate::word_as(a3),
                        crate::word_as(second_key),
                        crate::word_as(a6),
                        crate::word_as(u32::from(a7))
                    )
                )
                .into_ret()
                .bool();
                if built {
                    let key = if first_key != 0 {
                        first_key
                    } else {
                        second_key
                    };
                    let object = pointer_get(e, model);
                    let map = model_map(e);
                    typed_call!(
                        crate::facegen::FAMILY,
                        0x0064_ffd0,
                        crate::facegen::manager::set_model(
                            e,
                            crate::word_as(map),
                            crate::word_as(key),
                            crate::word_as(object)
                        )
                    );
                } else {
                    typed_call!(
                        crate::scene::FAMILY,
                        0x0066_b0d0,
                        crate::scene::helpers::pointer_assign(
                            e,
                            crate::word_as(model),
                            crate::word_as(0u32)
                        )
                    );
                }
            }
            pointer_get(e, model)
        })
    })
}

/// A found model without a second name gets `0065a760` with `second_key` (when there is one).
fn name_second(e: &mut Engine, model: u32, second_key: u32) {
    if second_key != 0 {
        let object = pointer_get(e, model);
        if typed_call!(
            crate::facegen::FAMILY,
            0x0065_0600,
            crate::facegen::unplaced_a_009::holder_at_c_get(e, crate::word_as(object))
        )
        .into_ret()
        .u32()
            == 0
        {
            let object = pointer_get(e, model);
            typed_call!(
                crate::facegen::FAMILY,
                0x0065_a760,
                crate::facegen::model::load_texture_data(
                    e,
                    crate::word_as(object),
                    crate::word_as(second_key)
                )
            );
        }
    }
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![entry!(0x0065_1b50, fn_00651b50(u32, u32, u32, u32, u8, u32, u8) -> u32)]
}
