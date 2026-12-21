use engine_core::prelude::*;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

/// The model path of an object for a reference (`0050fd90`,
/// thiscall(reference)).
const OBJECT_MODEL_PATH: u32 = 0x0050_fd90;
/// `00444ed0` (thiscall on the reference, bool).
const REFERENCE_TEST_444ED0: u32 = 0x0044_4ed0;
/// The reference's base form (`007af430`, the engine map's
/// `BGSSaveFormBuffer::GetForm` on folded code); also a list node's next
/// node in the list functions below.
const GET_7AF430: u32 = 0x007a_f430;
/// The form type (`00401170`, thiscall).
const FORM_TYPE: u32 = 0x0040_1170;
/// The form type for which the model is not loaded but faded in (0x1E).
const FADE_FORM_TYPE: u32 = 0x1e;
/// `NiPointer` construction from a raw pointer (`00633c90`,
/// thiscall(raw)), its pointer (`00559450`) and destructor (`0040c110`).
const NI_POINTER_CONSTRUCT: u32 = 0x0063_3c90;
const NI_POINTER_DESTRUCT: u32 = 0x0040_c110;
/// The model loader singleton (a pointer global).
const MODEL_LOADER: u32 = 0x011c_3b3c;
/// `ModelLoader::FindModel` (engine map; thiscall(path, `NiPointer` out)).
const MODEL_LOADER_FIND_MODEL: u32 = 0x0044_72a0;
/// `ModelLoader::LoadFile` (engine map; thiscall(path, LOD multiplier, 1, 0,
/// 0, 0)).
const MODEL_LOADER_LOAD_FILE: u32 = 0x0044_7080;
/// `0092c870` (thiscall on the found model).
const MODEL_CALL_92C870: u32 = 0x0092_c870;
/// `0043b230` (thiscall on the found model): the node it gives.
const MODEL_NODE_43B230: u32 = 0x0043_b230;
/// The counter `0050fe50` increments for each scaled model it finds.
const SCALED_MODEL_COUNT: u32 = 0x011c_90ac;
/// The allocator `00aa13e0` (cdecl(size)) and `BSFadeNode::BSFadeNode`
/// (engine map) on its 0xE4-byte block.
const ALLOCATE_AA13E0: u32 = 0x00aa_13e0;
const BS_FADE_NODE_CONSTRUCT: u32 = 0x00b4_e150;
const BS_FADE_NODE_SIZE: u32 = 0xe4;
/// `TES::GetLODMult` (engine map; cdecl(object)).
const TES_GET_LOD_MULT: u32 = 0x0045_c6b0;
/// `TESObjectREFR::GetScale` (engine map; ST0).
const REFERENCE_GET_SCALE: u32 = 0x0056_7400;
/// `1.0` (`double`).
const ONE: u32 = 0x0101_2070;
/// `TESObject::GetScaledModelFileName` (engine map; thiscall(reference,
/// buffer)).
const GET_SCALED_MODEL_FILE_NAME: u32 = 0x0050_fdf0;
/// The scaled file name buffer on the stack.
const FILE_NAME_SIZE: u32 = 0x108;

/// List node calls (thiscall on a node): the previous node (`00441110`, the
/// engine map's `PathingLocation::GetWorldspace` on folded code), the next
/// node (`007af430`), setting the previous (`0050f9a0`) and the next
/// (`0050f9c0`) node, and setting the node's list (`00984f60`).
const NODE_PREVIOUS: u32 = 0x0044_1110;
const NODE_NEXT: u32 = GET_7AF430;
const NODE_SET_PREVIOUS: u32 = 0x0050_f9a0;
const NODE_SET_NEXT: u32 = 0x0050_f9c0;
const NODE_SET_LIST: u32 = 0x0098_4f60;
/// The list compared against in `005101e0` (`00726070` on the object at
/// `011c3f2c`).
const LIST_HOLDER: u32 = 0x011c_3f2c;

// Typed from 0050fe50
/// The object's 3D for a reference (thiscall(reference)): with the model
/// path (`0050fd90`), for a reference that `00444ed0` accepts and whose base
/// form is not of type 0x1E, the model is looked up (`FindModel`, its
/// `0092c870` when found) and a new `BSFadeNode` is the result (null when
/// the 0xE4-byte allocation fails). Otherwise, with the LOD multiplier, a
/// reference whose scale is not 1.0 (NaN included) looks up the scaled
/// model (`GetScaledModelFileName` into a stack buffer): when found, its
/// `0092c870` runs, its node (`0043b230`) is the result and the counter at
/// `011c90ac` grows. Without a result, `ModelLoader::LoadFile(path, LOD
/// multiplier, 1, 0, 0, 0)`.
pub fn fn_0050fe50(e: &mut Engine, this: Ptr, reference: Ptr) -> u32 {
    // The seam at `0x0050FE8B` (JIP LN NVSE's GetModelPath), in place of the model path call: an
    // answer is the reference's own path.
    let answer = if e.hook_users(engine_core::extend::Hook::GetModelPath) != 0 {
        e.site(0x0050_fe8b, &[this.addr(), reference.addr()])
    } else {
        None
    };
    let path = match answer {
        Some(p) => p,
        None => typed_call!(
            crate::forms::FAMILY,
            0x0050_fd90,
            crate::forms::object::model_path(e, crate::word_as(this), crate::word_as(reference))
        )
        .into_ret()
        .u32(),
    };
    let mut result = 0u32;
    if !reference.is_null()
        && typed_call!(
            crate::cell_refs::FAMILY,
            0x0044_4ed0,
            crate::cell_refs::methods::modelloader_query_reference_process_slot(
                e,
                crate::word_as(reference)
            )
        )
        .into_ret()
        .bool()
    {
        let form = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, reference));
        if typed_call!(
            crate::dispatch::FAMILY,
            0x0040_1170,
            crate::dispatch::form_words::byte_at_4(e, crate::word_as(form))
        )
        .into_ret()
        .u32()
            != FADE_FORM_TYPE
        {
            return e.with_stack(4, |e, model| {
                typed_call!(
                    crate::animation::FAMILY,
                    0x0063_3c90,
                    crate::animation::queued::pointer_init(
                        e,
                        crate::word_as(model),
                        crate::word_as(0u32)
                    )
                );
                let loader = e.global::<u32>(MODEL_LOADER);
                typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0044_72a0,
                    crate::cell_refs::model_requests::model_loader_find_model(
                        e,
                        crate::word_as(loader),
                        crate::word_as(path),
                        crate::word_as(model)
                    )
                );
                if typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, model)) != 0 {
                    let found = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, model));
                    typed_call!(
                        crate::cell_refs::FAMILY,
                        0x0092_c870,
                        crate::cell_refs::queue::add_ref(e, crate::word_as(found))
                    );
                }
                let block = typed_call!(
                    crate::crt::FAMILY,
                    0x00aa_13e0,
                    crate::crt::ni_file::allocate(e, crate::word_as(BS_FADE_NODE_SIZE))
                )
                .into_ret()
                .u32();
                let node = if block == 0 {
                    0
                } else {
                    typed_call!(
                        crate::culling::FAMILY,
                        0x00b4_e150,
                        crate::culling::fade::construct(e, crate::word_as(block))
                    )
                    .addr()
                };
                typed_call!(
                    crate::magic::FAMILY,
                    0x0040_c110,
                    crate::magic::operations::invoke_2(e, crate::word_as(model))
                );
                node
            });
        }
    }
    let lod = typed_call!(
        crate::cell_refs::FAMILY,
        0x0045_c6b0,
        crate::cell_refs::tes_p2::fn_0045c6b0(e, crate::word_as(this))
    )
    .into_ret()
    .u32();
    if !reference.is_null() {
        let scale = typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_7400,
            crate::cell_refs::refr_ownership::scale(e, crate::word_as(reference))
        )
        .into_ret()
        .f64();
        let one: f64 = e.global(ONE);
        // `FCOMP; TEST AH,0x44; JNP`: only an (ordered) equal skips.
        if scale != one {
            e.with_stack(FILE_NAME_SIZE, |e, name| {
                typed_call!(
                    crate::forms::FAMILY,
                    0x0050_fdf0,
                    crate::forms::object::scaled_model_file_name(
                        e,
                        crate::word_as(this),
                        crate::word_as(reference),
                        crate::word_as(name)
                    )
                );
                e.with_stack(4, |e, model| {
                    typed_call!(
                        crate::animation::FAMILY,
                        0x0063_3c90,
                        crate::animation::queued::pointer_init(
                            e,
                            crate::word_as(model),
                            crate::word_as(0u32)
                        )
                    );
                    let loader = e.global::<u32>(MODEL_LOADER);
                    typed_call!(
                        crate::cell_refs::FAMILY,
                        0x0044_72a0,
                        crate::cell_refs::model_requests::model_loader_find_model(
                            e,
                            crate::word_as(loader),
                            crate::word_as(name),
                            crate::word_as(model)
                        )
                    );
                    if typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, model)) != 0 {
                        let found =
                            typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, model));
                        typed_call!(
                            crate::cell_refs::FAMILY,
                            0x0092_c870,
                            crate::cell_refs::queue::add_ref(e, crate::word_as(found))
                        );
                        let found =
                            typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, model));
                        result = typed_call!(
                            crate::dispatch::FAMILY,
                            0x0043_b230,
                            crate::dispatch::scene::first_controller(e, crate::word_as(found))
                        )
                        .addr();
                        let count = e.global::<u32>(SCALED_MODEL_COUNT).wrapping_add(1);
                        e.set_global(SCALED_MODEL_COUNT, count);
                    }
                    typed_call!(
                        crate::magic::FAMILY,
                        0x0040_c110,
                        crate::magic::operations::invoke_2(e, crate::word_as(model))
                    );
                });
            });
        }
    }
    if result == 0 {
        let loader = e.global::<u32>(MODEL_LOADER);
        result = typed_call!(
            crate::cell_refs::FAMILY,
            0x0044_7080,
            crate::cell_refs::model_requests::model_loader_load_file(
                e,
                crate::word_as(loader),
                crate::word_as(path),
                crate::word_as(lod),
                crate::word_as(1u32),
                crate::word_as(0u32),
                crate::word_as(0u32),
                crate::word_as(0u32)
            )
        )
        .addr();
    }
    result
}

// Typed from 00510130
/// Unlinks `node` from the list (count `+0`, head `+4`, tail `+8`): the head
/// moves to its next node and the tail to its previous one when it is
/// either, its neighbours are linked to each other, its list is cleared
/// (`00984f60(0)`) and the count drops.
pub fn fn_00510130(e: &mut Engine, this: Ptr, node: u32) {
    let base = this.addr();
    if node == e.mem.u32(base + 4) {
        let head = e.mem.u32(base + 4);
        let next = e.call(NODE_NEXT, &args![head]).u32();
        e.mem.set_u32(base + 4, next);
    }
    if node == e.mem.u32(base + 8) {
        let tail = e.mem.u32(base + 8);
        let previous = typed_call!(
            crate::pathing::FAMILY,
            0x0044_1110,
            crate::pathing::location::world_space(e, crate::word_as(tail))
        )
        .into_ret()
        .u32();
        e.mem.set_u32(base + 8, previous);
    }
    let previous = typed_call!(
        crate::pathing::FAMILY,
        0x0044_1110,
        crate::pathing::location::world_space(e, crate::word_as(node))
    )
    .into_ret()
    .u32();
    if previous != 0 {
        let next = e.call(NODE_NEXT, &args![node]).u32();
        typed_call!(
            crate::forms::FAMILY,
            0x0050_f9c0,
            crate::forms::object::set_word_20(e, crate::word_as(previous), crate::word_as(next))
        );
    }
    let next = e.call(NODE_NEXT, &args![node]).u32();
    if next != 0 {
        let previous = typed_call!(
            crate::pathing::FAMILY,
            0x0044_1110,
            crate::pathing::location::world_space(e, crate::word_as(node))
        )
        .into_ret()
        .u32();
        typed_call!(
            crate::forms::FAMILY,
            0x0050_f9a0,
            crate::forms::object::set_previous(e, crate::word_as(next), crate::word_as(previous))
        );
    }
    typed_call!(
        crate::ai::FAMILY,
        0x0098_4f60,
        crate::ai::fields::write_u32_at_18(e, crate::word_as(node), crate::word_as(0u32))
    );
    let count = e.mem.u32(base).wrapping_sub(1);
    e.mem.set_u32(base, count);
}

// Typed from 005101e0
/// Links `node` into the list after `previous` (null: at the front) and
/// returns it. When this list is the one `00726070` gives for the object at
/// `011c3f2c`, `00401170` runs on the node first (its result unused). The
/// node's previous is `previous`; its next is `previous`'s next (null without
/// `previous`), which then points back at it, and `previous` points at it;
/// it becomes the head when it has no previous and the tail when it has no
/// next; the count grows and the node's list is set (`00984f60(this)`).
pub fn fn_005101e0(e: &mut Engine, this: Ptr, previous: u32, node: u32) -> u32 {
    let holder = e.global::<u32>(LIST_HOLDER);
    let list = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, holder));
    if this.addr() == list {
        typed_call!(
            crate::dispatch::FAMILY,
            0x0040_1170,
            crate::dispatch::form_words::byte_at_4(e, crate::word_as(node))
        );
    }
    typed_call!(
        crate::forms::FAMILY,
        0x0050_f9a0,
        crate::forms::object::set_previous(e, crate::word_as(node), crate::word_as(previous))
    );
    if previous != 0 {
        let next = e.call(NODE_NEXT, &args![previous]).u32();
        typed_call!(
            crate::forms::FAMILY,
            0x0050_f9c0,
            crate::forms::object::set_word_20(e, crate::word_as(node), crate::word_as(next))
        );
        if e.call(NODE_NEXT, &args![previous]).u32() != 0 {
            let next = e.call(NODE_NEXT, &args![previous]).u32();
            typed_call!(
                crate::forms::FAMILY,
                0x0050_f9a0,
                crate::forms::object::set_previous(e, crate::word_as(next), crate::word_as(node))
            );
        }
        typed_call!(
            crate::forms::FAMILY,
            0x0050_f9c0,
            crate::forms::object::set_word_20(e, crate::word_as(previous), crate::word_as(node))
        );
    } else {
        typed_call!(
            crate::forms::FAMILY,
            0x0050_f9c0,
            crate::forms::object::set_word_20(e, crate::word_as(node), crate::word_as(0u32))
        );
    }
    let base = this.addr();
    if typed_call!(
        crate::forms::FAMILY,
        0x0051_0360,
        crate::forms::run_0050fe50::fn_00510360(e, crate::word_as(this), crate::word_as(node))
    )
    .into_ret()
    .u32()
        == 0
    {
        e.mem.set_u32(base + 8, node);
    }
    if typed_call!(
        crate::dispatch::FAMILY,
        0x0051_0380,
        crate::dispatch::forward::forward_node_previous(
            e,
            crate::word_as(this),
            crate::word_as(node)
        )
    )
    .into_ret()
    .u32()
        == 0
    {
        e.mem.set_u32(base + 4, node);
    }
    let count = e.mem.u32(base).wrapping_add(1);
    e.mem.set_u32(base, count);
    typed_call!(
        crate::ai::FAMILY,
        0x0098_4f60,
        crate::ai::fields::write_u32_at_18(e, crate::word_as(node), crate::word_as(this))
    );
    node
}

// Typed from 005102e0
/// Deletes every node from the tail back (each one's virtual `+0x10` with
/// 1, after reading its previous node), then clears the count, head and
/// tail.
pub fn fn_005102e0(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    while e.mem.u32(base + 8) != 0 {
        let tail = e.mem.u32(base + 8);
        let previous = typed_call!(
            crate::pathing::FAMILY,
            0x0044_1110,
            crate::pathing::location::world_space(e, crate::word_as(tail))
        )
        .into_ret()
        .u32();
        let node = e.mem.u32(base + 8);
        if node != 0 {
            e.vcall(node, 0x10, &args![1u32]);
        }
        e.mem.set_u32(base + 8, previous);
    }
    e.mem.set_u32(base, 0);
    e.mem.set_u32(base + 4, 0);
    e.mem.set_u32(base + 8, 0);
}

// Typed from 00510360
/// The next node of `node` (`007af430`); `this` is not read.
pub fn fn_00510360(e: &mut Engine, _this: Ptr, node: u32) -> u32 {
    e.call(NODE_NEXT, &args![node]).u32()
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0050_fe50, fn_0050fe50(Ptr, Ptr) -> u32),
        entry!(0x0051_0130, fn_00510130(Ptr, u32)),
        entry!(0x0051_01e0, fn_005101e0(Ptr, u32, u32) -> u32),
        entry!(0x0051_02e0, fn_005102e0(Ptr)),
        entry!(0x0051_0360, fn_00510360(Ptr, u32) -> u32),
    ]
}
