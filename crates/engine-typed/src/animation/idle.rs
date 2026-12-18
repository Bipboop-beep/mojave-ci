//! The `AnimIdle` object itself: its constructor (which loads the idle form's KF model, either
//! through the model loader's idle path or directly) and its destructor, the loader callback that
//! attaches the model's add-ons to the actor and starts the idle on the actor, and the state
//! moves between loaded, playing and done. The add-on attach, the palette add and the anim
//! action are the scene, dispatch and game code's (called by address); the special idle checks
//! and frees are this family's.

use super::helpers::{
    anim_action, delete_when_asked, manager_of, pointer_get, ref_object_construct, ref_object_drop,
    with_scope_guard, AnimIdle,
};
use super::FAMILY;
use crate::{ai, crt};
use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::{args, typed_call, Engine};

/// The idle's vtable and the `NiRefObject` count its constructor and destructor keep, the
/// pointer helpers of the KF model and the vector of add-on objects, and the two-byte strings.
const VTABLE_ANIM_IDLE: u32 = 0x0101_dcd8;
/// `NiPointer`'s constructor from a pointer (`00633c90`, this family's) and set (`0066b0d0`,
/// the scene family's).
/// `BSFixedString`'s constructor, destructor and format (`004037b0`, `004037d0`, `00406f60`),
/// the `"Meshes\\%s"` format and the folder name.
const STRING_FORMAT: u32 = 0x0040_6f60;
const STRING_LOCAL_SIZE: u32 = 8;
const PATH_FORMAT: u32 = 0x0101_dcc4;
const MESHES_FOLDER: u32 = 0x0101_dccc;
/// `BSFixedString::Get` (`00559450`, a leaf: the string's pointer).
/// The vector constructor and destructor of `spAddOnObj` (`ec782f`, `ec5fce`), its element
/// default (`006694e0`) and element release (`NiPointer::~NiPointer`, `0045cec0`).
const VECTOR_CONSTRUCT: u32 = 0x00ec_782f;
const NI_POINTER_DEFAULT_CONSTRUCT: u32 = 0x0066_94e0;
const NI_POINTER_RELEASE: u32 = 0x0045_cec0;
/// The data handler (`011c3f2c`) and `TESIdleForm::GetAnimObject(index)` (`0046fd50`).
const DATA_HANDLER: u32 = 0x011c_3f2c;
/// `LoadAndAttachAddOn(anim object, its +0x18 node, -1, actor, 0)` (`004aeed0`).
const LOAD_AND_ATTACH_ADD_ON: u32 = 0x004a_eed0;
/// The pipboy query (`0047c850`) of `011de45c`, the anim action set (`008a73e0`) and the
/// process of an actor (`008d8520`, a leaf).
const PIPBOY_QUERY_OBJECT: u32 = 0x011d_e45c;
/// The idle's size, what its deleting destructor frees.
const IDLE_SIZE: u32 = 0x38;
// The special idle checks on the animation (`00498290`, `00498170`, `00498910`, `00498670`,
// all this family's). The idle's state getter is `008041a0`.

// Typed from 004965d0
/// `AnimIdle::AnimIdle` (Xbox PDB): builds an idle for `idle_form` playing in `section` with
/// play type `play_type` for `actor`'s `animation`: empty members, the idle form's two
/// animation objects, the model path, the KF load (`load_kf` set: `ModelLoader::LoadKF`; clear:
/// `00445200`, which takes the idle and the actor), attaching each animation object to the
/// actor's 3D and the manager's palette, a model reference when `load_kf` is clear, and the
/// state (+8): 1 with a KF, 0 without. The compiler's exception frame is not translated.
/// Returns `this`.
// The game's constructor takes this and six words; `e` makes eight.
#[allow(clippy::too_many_arguments)]
pub fn anim_idle_constructor(
    e: &mut Engine,
    this: Ptr<AnimIdle>,
    idle_form: Ptr,
    section: u32,
    play_type: u32,
    actor: Ptr,
    load_kf: u8,
    animation: Ptr,
) -> Ptr<AnimIdle> {
    let a = this.addr();
    ref_object_construct(e, this.cast());
    e.mem.set_u32(a, VTABLE_ANIM_IDLE);
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0044_afe0,
        crate::cell_refs::operations::modelloader_construct_14(
            e,
            crate::word_as(a + AnimIdle::spKFModel.off),
            engine_core::Ptr::new(0)
        )
    );
    typed_call!(
        FAMILY,
        0x0063_3c90,
        super::queued::pointer_init(e, Ptr::new(a + AnimIdle::pSeq.off), Ptr::NULL)
    );
    e.call(
        VECTOR_CONSTRUCT,
        &args![
            a + AnimIdle::spAddOnObj.off,
            4u32,
            2u32,
            NI_POINTER_DEFAULT_CONSTRUCT,
            NI_POINTER_RELEASE
        ],
    );
    typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(e, Ptr::new(a + AnimIdle::pSeq.off), Ptr::new(0))
    );
    e.set(this, AnimIdle::eSection, section);
    e.set(this, AnimIdle::eType, play_type);
    e.set(this, AnimIdle::pIdleForm, idle_form);
    for i in 0..2u32 {
        let handler = e.global::<u32>(DATA_HANDLER);
        let object = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0046_fd50,
            crate::forms::record_values::tesdatahandler_query_anim_objects(
                e,
                crate::word_as(handler),
                crate::word_as(idle_form),
                crate::word_as(i)
            )
        ))
        .u32();
        e.mem.set_u32(a + AnimIdle::pAnimObj.off + 4 * i, object);
        typed_call!(
            crate::scene::FAMILY,
            0x0066_b0d0,
            crate::scene::helpers::pointer_assign(
                e,
                Ptr::new(a + AnimIdle::spAddOnObj.off + 4 * i),
                Ptr::new(0)
            )
        );
    }
    e.set(this, AnimIdle::pAnimation, animation);
    e.set(this, AnimIdle::pActor, actor);
    e.with_stack(STRING_LOCAL_SIZE, |e, path| {
        typed_call!(
            crate::magic::FAMILY,
            0x0040_37b0,
            crate::magic::lifecycle::calendar_get_date_string(e, crate::word_as(path))
        );
        let name = e
            .vcall(
                idle_form.addr() + 0x18,
                super::helpers::SLOT_MODEL_NAME,
                &args![],
            )
            .u32();
        e.call(
            STRING_FORMAT,
            &args![path, PATH_FORMAT, MESHES_FOLDER, name],
        );
        let loader = e.global::<u32>(0x011c_3b3c);
        let text = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, path.addr()));
        if load_kf == 0 {
            let kf = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0044_5200,
                crate::cell_refs::model_requests::queue_idle_animation(
                    e,
                    crate::word_as(loader),
                    crate::word_as(text),
                    crate::word_as(a),
                    crate::word_as(0u32),
                    crate::word_as(actor)
                )
            ))
            .u32();
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0044_b070,
                crate::cell_refs::operations::modelloader_initialize(
                    e,
                    crate::word_as(a + AnimIdle::spKFModel.off),
                    crate::word_as(kf)
                )
            );
        } else {
            let kf = typed_call!(
                crate::cell_refs::FAMILY,
                0x0044_71c0,
                crate::cell_refs::model_requests::model_loader_load_kf(e, Ptr::new(loader), text)
            )
            .addr();
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0044_b070,
                crate::cell_refs::operations::modelloader_initialize(
                    e,
                    crate::word_as(a + AnimIdle::spKFModel.off),
                    crate::word_as(kf)
                )
            );
        }
        if pointer_get(e, a + AnimIdle::spKFModel.off) != 0 {
            anim_idle_attach_add_ons(e, this, actor);
            if load_kf == 0 {
                let kf = pointer_get(e, a + AnimIdle::spKFModel.off);
                typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0043_be10,
                    crate::cell_refs::methods::modelloader_call_member_interlocked_increment(
                        e,
                        crate::word_as(kf)
                    )
                );
            }
            e.set(this, AnimIdle::eFlags, 1u32);
        } else {
            e.set(this, AnimIdle::eFlags, 0u32);
        }
        typed_call!(
            crate::magic::FAMILY,
            0x0040_37d0,
            crate::magic::lifecycle::destruct(e, crate::word_as(path))
        );
    });
    this
}

/// For each of the idle's two animation objects (`pAnimObj`) that exists, when `actor` is set:
/// attaches it to the actor's 3D (`LoadAndAttachAddOn`), keeps the result in `spAddOnObj`, adds
/// it to the palette of the actor animation's controller manager and sets the byte at +0x14e of
/// the actor. The common loop of the constructor and [`anim_idle_loaded`].
fn anim_idle_attach_add_ons(e: &mut Engine, this: Ptr<AnimIdle>, actor: Ptr) {
    let a = this.addr();
    for i in 0..2u32 {
        let object = e.mem.u32(a + AnimIdle::pAnimObj.off + 4 * i);
        if object != 0 && !actor.is_null() {
            let node = object + 0x18;
            let add_on = e
                .call(
                    LOAD_AND_ATTACH_ADD_ON,
                    &args![object, node, 0xffff_ffffu32, actor, 0u32],
                )
                .u32();
            typed_call!(
                crate::scene::FAMILY,
                0x0066_b0d0,
                crate::scene::helpers::pointer_assign(
                    e,
                    Ptr::new(a + AnimIdle::spAddOnObj.off + 4 * i),
                    Ptr::new(add_on)
                )
            );
            let animation = e
                .vcall(actor.addr(), super::helpers::SLOT_ACTOR_ANIMATION, &args![])
                .u32();
            let manager = typed_call!(FAMILY, 0x0049_6940, manager_of(e, Ptr::new(animation)));
            let palette = typed_call!(
                crate::cell_refs::FAMILY,
                0x0053_7bd0,
                crate::cell_refs::tesland::fn_00537bd0(e, crate::word_as(manager))
            );
            let held = pointer_get(e, a + AnimIdle::spAddOnObj.off + 4 * i);
            {
                let arg0 = held;
                let arg1 = palette;
                engine_core::typed_call!(crate::nimain::FAMILY, 0x00a6_e870, crate::nimain::default_av_object_palette::recurse_and_add_objects(e, crate::word_as(arg0), crate::word_as(arg1)); registers arg0, arg1)
            };
            typed_call!(
                FAMILY,
                0x0049_6960,
                super::helpers::actor_add_on_flag(e, actor, 1)
            );
        }
    }
}

// Typed from 004969b0
/// The `AnimIdle` destructor body: sets the vtable, runs [`idle_detach`] (which detaches
/// everything), destroys the members (`spAddOnObj`, `pSeq`, `spKFModel`) and the `NiRefObject`
/// base. The compiler's exception frame is not translated.
pub fn anim_idle_destruct(e: &mut Engine, this: Ptr<AnimIdle>) {
    let a = this.addr();
    e.mem.set_u32(a, VTABLE_ANIM_IDLE);
    typed_call!(FAMILY, 0x0049_6a50, idle_detach(e, this));
    typed_call!(
        crate::crt::FAMILY,
        0x00ec_5fce,
        crt::runtime::eh_vector_destructor_iterator(
            e,
            Ptr::new(a + AnimIdle::spAddOnObj.off),
            4u32,
            2i32,
            0x0045_cec0,
        )
    );
    typed_call!(
        crate::dispatch::FAMILY,
        0x0045_cec0,
        crate::dispatch::refs::release_held(e, Ptr::new(a + AnimIdle::pSeq.off))
    );
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0044_b030,
        crate::cell_refs::operations::modelloader_destruct_8(
            e,
            crate::word_as(a + AnimIdle::spKFModel.off)
        )
    );
    ref_object_drop(e, this.cast());
}

// Typed from 00496980
/// `AnimIdle::_scalar_deleting_destructor_` (Xbox PDB): [`anim_idle_destruct`], then
/// `NiMemObject::operator delete(this, 0x38)` when bit 0 of `flags` is set. Returns `this`.
pub fn anim_idle_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr<AnimIdle>,
    flags: u32,
) -> Ptr<AnimIdle> {
    typed_call!(FAMILY, 0x0049_69b0, anim_idle_destruct(e, this));
    delete_when_asked(e, this.cast(), flags, IDLE_SIZE);
    this
}

// Typed from 004968e0
/// The scalar-deleting entry point of `NiRefObject` (Xbox symbols) as emitted for this
/// unit's 8-byte allocations: the uncount-and-teardown body runs first, and then
/// `NiMemObject::operator delete(this, 8)` fires when `flags` has its lowest bit set. The
/// object pointer comes back.
pub fn ref_object_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    ref_object_drop(e, this);
    delete_when_asked(e, this, flags, 8);
    this
}

// Typed from 00496a50
/// Detaches an idle from its actor (`cdecl(idle)`; the map has no name for it): each add-on
/// object goes to the task queue or the shadow scene for removal, out of the manager's palette,
/// is told to the actor's animation, detached from its parent and unloaded, then dropped. The
/// model loader drops the idle while its state is 0, and the actor's anim action is cleared when
/// it holds the idle's sequence. Finally forgets the actor; a null idle does nothing.
pub fn idle_detach(e: &mut Engine, idle: Ptr<AnimIdle>) {
    if idle.is_null() {
        return;
    }
    let a = idle.addr();
    for i in 0..2u32 {
        let slot = a + AnimIdle::spAddOnObj.off + 4 * i;
        if pointer_get(e, slot) == 0 {
            continue;
        }
        let actor = e.get(idle, AnimIdle::pActor);
        if !actor.is_null() {
            if typed_call!(
                crate::ai::FAMILY,
                0x008c_7aa0,
                crate::ai::actor_update::thread_is_special(e)
            ) {
                let add_on = pointer_get(e, slot);
                let queue = typed_call!(
                    crate::ai::FAMILY,
                    0x0045_37b0,
                    crate::ai::actor_update::current_object(e)
                );
                typed_call!(
                    crate::task_queue::FAMILY,
                    0x0087_ad00,
                    crate::task_queue::interface::fn_0087ad00(
                        e,
                        crate::word_as(queue),
                        crate::word_as(add_on),
                        0u32
                    )
                );
            } else {
                let add_on = pointer_get(e, slot);
                let scene = typed_call!(
                    crate::multibound::FAMILY,
                    0x0045_0b80,
                    crate::multibound::getters::shadow_scene_node(e, 0u32)
                );
                typed_call!(
                    crate::scene_node::FAMILY,
                    0x00b5_b1c0,
                    crate::scene_node::lists::remove_object(e, Ptr::new(scene), add_on)
                );
            }
            let animation = e
                .vcall(actor.addr(), super::helpers::SLOT_ACTOR_ANIMATION, &args![])
                .u32();
            let manager = typed_call!(FAMILY, 0x0049_6940, manager_of(e, Ptr::new(animation)));
            let palette = typed_call!(
                crate::cell_refs::FAMILY,
                0x0053_7bd0,
                crate::cell_refs::tesland::fn_00537bd0(e, crate::word_as(manager))
            );
            let add_on = pointer_get(e, slot);
            {
                let arg0 = add_on;
                let arg1 = palette;
                engine_core::typed_call!(crate::nimain::FAMILY, 0x00a6_e8e0, crate::nimain::default_av_object_palette::recurse_and_remove_objects(e, crate::word_as(arg0), crate::word_as(arg1)); registers arg0, arg1)
            };
            let animation = e
                .vcall(actor.addr(), super::helpers::SLOT_ACTOR_ANIMATION, &args![])
                .u32();
            if animation != 0 {
                let add_on = pointer_get(e, slot);
                typed_call!(
                    FAMILY,
                    0x0049_bd90,
                    super::helpers::add_on_removed(e, Ptr::new(animation), Ptr::new(add_on))
                );
            }
        }
        if typed_call!(
            crate::ai::FAMILY,
            0x008c_7aa0,
            crate::ai::actor_update::thread_is_special(e)
        ) {
            let add_on = pointer_get(e, slot);
            let queue = typed_call!(
                crate::ai::FAMILY,
                0x0045_37b0,
                crate::ai::actor_update::current_object(e)
            );
            typed_call!(
                crate::task_queue::FAMILY,
                0x0087_ac60,
                crate::task_queue::interface::fn_0087ac60(
                    e,
                    crate::word_as(queue),
                    crate::word_as(add_on)
                )
            );
        } else {
            let add_on = pointer_get(e, slot);
            let parent = typed_call!(
                crate::ai::FAMILY,
                0x0096_11e0,
                crate::ai::actor_frame::word_at_18(e, Ptr::new(add_on))
            );
            let add_on = pointer_get(e, slot);
            // NiNode::DetachChild-style virtual slot of the parent.
            e.vcall(parent, super::helpers::SLOT_DETACH_CHILD, &args![add_on]);
        }
        let object = e.mem.u32(a + AnimIdle::pAnimObj.off + 4 * i);
        let name = e
            .vcall(object + 0x18, super::helpers::SLOT_MODEL_NAME, &args![])
            .u32();
        let loader = e.global::<u32>(0x011c_3b3c);
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0045_a5e0,
            crate::cell_refs::tes_p2::fn_0045a5e0(e, crate::word_as(loader), crate::word_as(name))
        );
        typed_call!(
            crate::scene::FAMILY,
            0x0066_b0d0,
            crate::scene::helpers::pointer_assign(e, Ptr::new(slot), Ptr::new(0))
        );
        if pointer_get(e, a + AnimIdle::pSeq.off) != 0 {
            let sequence = pointer_get(e, a + AnimIdle::pSeq.off);
            typed_call!(
                crate::animation::FAMILY,
                0x004e_ecb0,
                crate::animation::anim_group_sequence::rebind_by_tags(e, crate::word_as(sequence))
            );
        }
    }
    if e.get(idle, AnimIdle::eFlags) == 0 {
        let loader = e.global::<u32>(0x011c_3b3c);
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0044_54d0,
            crate::cell_refs::reference_queries::modelloader_invoke_p_queued_anim_idle_map(
                e,
                crate::word_as(loader),
                crate::word_as(idle)
            )
        );
    }
    let object = e.global::<u32>(PIPBOY_QUERY_OBJECT);
    let actor = e.get(idle, AnimIdle::pActor);
    if !typed_call!(
        crate::draw::FAMILY,
        0x0047_c850,
        crate::draw::shapes::answers_false(e, object)
    ) && !actor.is_null()
        && anim_action(e, actor.addr()) == 0xd
    {
        let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, actor));
        let held = e
            .vcall(process, super::helpers::SLOT_PROCESS_HELD_OBJECT, &args![])
            .u32();
        let sequence = pointer_get(e, a + AnimIdle::pSeq.off);
        if held == sequence {
            typed_call!(
                crate::ai::FAMILY,
                0x008a_73e0,
                crate::ai::actor_packages::set_anim_action(
                    e,
                    crate::word_as(actor),
                    crate::word_as(0xffff_ffffu32),
                    0u32
                )
            );
        }
    }
    e.set(idle, AnimIdle::pActor, Ptr::NULL);
}

// Typed from 00496cd0
/// `AnimIdle::Loaded` (Xbox PDB): the model loader hands the idle its KF (`kf_model`, null when
/// loading failed). Stores it in `spKFModel`; without one the state (+8) becomes 0. With one,
/// the add-on objects attach ([`anim_idle_attach_add_ons`]), a model reference is added and the
/// state becomes 1. Then, for an idle of an actor: play type 2 or 3 needs the idle's animation
/// (`pAnimation`, else the actor's) — none and the idle deletes itself; `00498290` saying no
/// idle is active frees the animation's special idle (`SpecialIdleFree(1, 0)`); type 3 tells
/// the actor to play the sequence (anim action 0xd); play type 0 has the animation replace the
/// idle (`00498170`) or deletes the idle without one. The compiler's exception frame is not
/// translated.
pub fn anim_idle_loaded(e: &mut Engine, this: Ptr<AnimIdle>, kf_model: Ptr) {
    with_scope_guard(e, 0x1101, |e| {
        let a = this.addr();
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0044_b070,
            crate::cell_refs::operations::modelloader_initialize(
                e,
                crate::word_as(a + AnimIdle::spKFModel.off),
                crate::word_as(kf_model)
            )
        );
        if kf_model.is_null() {
            e.set(this, AnimIdle::eFlags, 0u32);
            return;
        }
        let actor = e.get(this, AnimIdle::pActor);
        anim_idle_attach_add_ons(e, this, actor);
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_be10,
            crate::cell_refs::methods::modelloader_call_member_interlocked_increment(
                e,
                crate::word_as(kf_model)
            )
        );
        e.set(this, AnimIdle::eFlags, 1u32);
        let play_type = e.get(this, AnimIdle::eType);
        if !actor.is_null() && (play_type == 2 || play_type == 3) {
            let mut animation = e.get(this, AnimIdle::pAnimation).addr();
            if animation == 0 {
                animation = e
                    .vcall(actor.addr(), super::helpers::SLOT_ACTOR_ANIMATION, &args![])
                    .u32();
            }
            if animation == 0 {
                e.vcall(a, 0, &args![1u32]);
                return;
            }
            if typed_call!(
                FAMILY,
                0x0049_8290,
                super::special::idle_start(e, Ptr::new(animation))
            ) {
                if play_type == 3 {
                    let sequence = pointer_get(e, a + AnimIdle::pSeq.off);
                    typed_call!(
                        crate::ai::FAMILY,
                        0x008a_73e0,
                        crate::ai::actor_packages::set_anim_action(
                            e,
                            crate::word_as(actor),
                            crate::word_as(0xdu32),
                            crate::word_as(sequence)
                        )
                    );
                }
            } else {
                typed_call!(
                    FAMILY,
                    0x0049_8910,
                    super::special::special_idle_free(e, Ptr::new(animation), 1u8, 0u8)
                );
            }
        } else if !actor.is_null() && play_type == 0 {
            let mut animation = e.get(this, AnimIdle::pAnimation).addr();
            if animation == 0 {
                animation = e
                    .vcall(actor.addr(), super::helpers::SLOT_ACTOR_ANIMATION, &args![])
                    .u32();
            }
            if animation == 0 {
                e.vcall(a, 0, &args![1u32]);
                return;
            }
            typed_call!(
                FAMILY,
                0x0049_8170,
                super::special::special_idle_replace_ov2(e, Ptr::new(animation))
            );
        }
    });
}

// Typed from 00496fe0
/// Moves an idle from state 1 (loaded) to state 2 (playing): 0 in any other state; otherwise
/// `sequence` goes into `pSeq`, the state is set and, for play type 3, the actor is told to
/// play the sequence (anim action 0xd). Returns 1.
pub fn idle_begin(e: &mut Engine, this: Ptr<AnimIdle>, sequence: Ptr) -> u8 {
    if e.get(this, AnimIdle::eFlags) != 1 {
        return 0;
    }
    typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(
            e,
            Ptr::new(this.addr() + AnimIdle::pSeq.off),
            Ptr::new(sequence.addr())
        )
    );
    e.set(this, AnimIdle::eFlags, 2u32);
    if e.get(this, AnimIdle::eType) == 3 {
        let held = pointer_get(e, this.addr() + AnimIdle::pSeq.off);
        let actor = e.get(this, AnimIdle::pActor);
        typed_call!(
            crate::ai::FAMILY,
            0x008a_73e0,
            crate::ai::actor_packages::set_anim_action(
                e,
                crate::word_as(actor),
                crate::word_as(0xdu32),
                crate::word_as(held)
            )
        );
    }
    1
}

// Typed from 00497040
/// Moves an idle from state 2 (playing) to state 3 (done) once its sequence has no state any
/// more (the word `008041a0` gives is 0): clears the actor's anim action when it is 0xd and, for
/// play type 2 or 3 with an `animation`, frees the animation's special idle
/// (`SpecialIdleFree(1, 0)`). The map has no name for it.
pub fn idle_done(e: &mut Engine, this: Ptr<AnimIdle>, animation: Ptr) {
    let a = this.addr();
    if e.get(this, AnimIdle::eFlags) != 2 {
        return;
    }
    if pointer_get(e, a + AnimIdle::pSeq.off) != 0 {
        // The exe reads the slot once more before the state's (`00497069`).
        pointer_get(e, a + AnimIdle::pSeq.off);
        let sequence = pointer_get(e, a + AnimIdle::pSeq.off);
        if typed_call!(
            crate::ai::FAMILY,
            0x0080_41a0,
            ai::actor_frame::generic_location(e, Ptr::new(sequence))
        ) != 0
        {
            return;
        }
    }
    e.set(this, AnimIdle::eFlags, 3u32);
    let actor = e.get(this, AnimIdle::pActor);
    if !actor.is_null() && anim_action(e, actor.addr()) == 0xd {
        typed_call!(
            crate::ai::FAMILY,
            0x008a_73e0,
            crate::ai::actor_packages::set_anim_action(
                e,
                crate::word_as(actor),
                crate::word_as(0xffff_ffffu32),
                0u32
            )
        );
    }
    let play_type = e.get(this, AnimIdle::eType);
    if (play_type == 2 || play_type == 3) && !animation.is_null() {
        typed_call!(
            FAMILY,
            0x0049_8910,
            super::special::special_idle_free(e, animation.cast(), 1u8, 0u8)
        );
    }
}

// Typed from 004970e0
/// Sets `pSeq` (+0x18) of an idle to `sequence`; the map has no name for it.
pub fn idle_set_sequence(e: &mut Engine, this: Ptr<AnimIdle>, sequence: Ptr) {
    typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(
            e,
            Ptr::new(this.addr() + AnimIdle::pSeq.off),
            Ptr::new(sequence.addr())
        )
    );
}
