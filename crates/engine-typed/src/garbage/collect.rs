//! `GarbageCollector`'s six `Add` overloads (`00867f90`, `00868330`, `00868490`, `00868560`,
//! `00868660`, `00868790`), its update each frame (`00868850`), `ClearAll` (`00868d70`) and the two
//! moves of a whole array into its twin (`00869510`, `00869560`).

use super::collector::GarbageCollectorGuard;
use engine_core::prelude::*;
use engine_core::{args, entry, typed_call, AbiFn};

/// Set while [`garbage_collector_clear_all`] runs.
const CLEARING_ALL: u32 = 0x011d_e958;
/// Pointer to the `ModelLoader` (the `this` of `ModelLoader::CancelReference`,
/// `00445570`, in [`garbage_collector_add`]).
const MODEL_LOADER: u32 = 0x011c_3b3c;
/// A pointer to an object whose flag word at +0x244 bit 1 `0042ce10` tests
/// (what that object is, is not known).
const FLAGGED_OBJECT: u32 = 0x011d_df38;
/// Offset of the thread flag in the TLS block.
const TLS_THREAD_FLAG: u32 = 0x298;

// The garbage arrays (`NiTObjectArray` / `BSSimpleArray`), see the module doc.
const OBJECT_GARBAGE_FLAG_SET: u32 = 0x011d_e874;
const OBJECT_GARBAGE_FLAG_CLEAR: u32 = 0x011d_e8bc;
const ACTOR_3D_GARBAGE_FLAG_SET: u32 = 0x011d_e888;
const ACTOR_3D_GARBAGE_FLAG_CLEAR: u32 = 0x011d_e848;
const BIPED_GARBAGE_FLAG_SET: u32 = 0x011d_e910;
const BIPED_GARBAGE_FLAG_CLEAR: u32 = 0x011d_e838;
/// `AnimGarbageA` (Xbox PDB): the only animation array.
const ANIM_GARBAGE: u32 = 0x011d_e808;
const EFFECT_GARBAGE_FLAG_SET: u32 = 0x011d_e828;
const EFFECT_GARBAGE_FLAG_CLEAR: u32 = 0x011d_e858;
const NAVMESH_GARBAGE_FLAG_SET: u32 = 0x011d_e924;
const NAVMESH_GARBAGE_FLAG_CLEAR: u32 = 0x011d_e898;

// Kind bits of [`ACTIVE_KINDS`].
const KIND_OBJECT: u32 = 1;
const KIND_ACTOR_3D: u32 = 2;
const KIND_BIPED: u32 = 4;
const KIND_ANIM: u32 = 8;
const KIND_EFFECT: u32 = 0x10;
const KIND_NAVMESH: u32 = 0x20;

// Scope names handed to the lock (`GarbageCollector::Add(...)` strings).
const NAME_ADD_OBJECT: u32 = 0x0108_267c;
const NAME_ADD_ANIM: u32 = 0x0108_26cc;
const NAME_ADD_EFFECT: u32 = 0x0108_26f0;
const NAME_ADD_BIPED: u32 = 0x0108_2714;
const NAME_ADD_ACTOR_3D: u32 = 0x0108_2738;
const NAME_ADD_NAVMESH: u32 = 0x0108_275c;
const NAME_UPDATE: u32 = 0x0108_2780;
const NAME_CLEAR_ALL: u32 = 0x0108_27c4;

// Array primitives (other units, called by address).

// `NiPointer` operations (other units).

/// Address of the thread flag byte in the current thread's TLS block.
fn thread_flag_address(e: &mut Engine) -> u32 {
    e.tls() + TLS_THREAD_FLAG
}

fn thread_flag(e: &mut Engine) -> bool {
    let address = thread_flag_address(e);
    e.mem.u8(address) != 0
}

/// Whether an `Add` overload may destroy its object on the spot: the thread
/// flag is clear, or it is set and the object at [`FLAGGED_OBJECT`] exists
/// and `0042ce10` accepts it.
fn may_destroy_in_place(e: &mut Engine) -> bool {
    if !thread_flag(e) {
        return true;
    }
    let owner: u32 = e.global(FLAGGED_OBJECT);
    owner != 0
        && typed_call!(
            crate::extra_data::FAMILY,
            0x0042_ce10,
            crate::extra_data::classes::flag_2_of_244(e, crate::word_as(owner))
        )
        .into_ret()
        .bool()
}

fn array_size(e: &mut Engine, array: u32) -> u32 {
    typed_call!(
        crate::dispatch::FAMILY,
        0x0065_8930,
        crate::dispatch::scene::array_size(e, crate::word_as(array))
    )
    .into_ret()
    .u32()
}

fn simple_array_size(e: &mut Engine, array: u32) -> u32 {
    typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, array))
}

/// The pointer stored in element `index` of an array of raw pointers.
fn array_pointer_at(e: &mut Engine, array: u32, index: u32) -> u32 {
    let slot = typed_call!(
        leaf::FAMILY,
        0x0087_7a30,
        leaf::array_element(e, array, index)
    );
    e.mem.u32(slot)
}

/// One of the arrays' appends: the array and the address of the pointer to append.
type Append = fn(&mut Engine, u32, u32);

/// Appends to an `NiTArray` of raw pointers (`008693c0`).
fn append_pointer(e: &mut Engine, array: u32, slot: u32) {
    typed_call!(
        crate::dispatch::FAMILY,
        0x0086_93c0,
        crate::dispatch::misc_018::fn_008693c0(e, crate::word_as(array), crate::word_as(slot))
    );
}

/// Appends to an `NiTArray` of `NiPointer<BSTempEffect>` (`008693f0`).
fn append_effect(e: &mut Engine, array: u32, slot: u32) {
    typed_call!(
        crate::dispatch::FAMILY,
        0x0086_93f0,
        crate::dispatch::misc_018::fn_008693f0(e, crate::word_as(array), crate::word_as(slot))
    );
}

/// Appends to an `NiTArray` of `NiPointer<NiAVObject>` (`004afc50`).
fn append_3d(e: &mut Engine, array: u32, slot: u32) {
    typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_fc50,
        crate::cell_refs::methods::bipedanim_invoke_step(
            e,
            crate::word_as(array),
            crate::word_as(slot)
        )
    );
}

/// Appends to a `BSSimpleArray` of navmeshes (`007cb2e0`).
fn append_navmesh(e: &mut Engine, array: u32, slot: u32) {
    typed_call!(
        crate::ai::FAMILY,
        0x007c_b2e0,
        crate::ai::components::hitdata_update_array_reserve_slot(
            e,
            crate::word_as(array),
            crate::word_as(slot)
        )
    );
}

/// Appends `value` to an array of raw pointers with `add` (the arrays take
/// the address of a pointer variable).
fn add_pointer(e: &mut Engine, array: u32, add: Append, value: u32) {
    let variable = e.mem.alloc(4);
    e.mem.set_u32(variable, value);
    add(e, array, variable);
    e.mem.free(variable);
}

/// Wraps `object` in a temporary `NiPointer`, appends it to `array` with
/// `add`, and destroys the temporary.
fn add_ni_pointer(e: &mut Engine, array: u32, add: Append, object: u32) {
    let pointer = e.mem.alloc(4);
    typed_call!(
        crate::animation::FAMILY,
        0x0063_3c90,
        crate::animation::queued::pointer_init(e, crate::word_as(pointer), crate::word_as(object))
    );
    add(e, array, pointer);
    typed_call!(
        crate::dispatch::FAMILY,
        0x0045_cec0,
        crate::dispatch::refs::release_held(e, crate::word_as(pointer))
    );
    e.mem.free(pointer);
}

fn loader(e: &Engine) -> u32 {
    e.global(MODEL_LOADER)
}

// Typed from 00867f90
/// `GarbageCollector::Add` for a reference: out of the world, then destroyed now or queued. One
/// its own id no longer finds is only destroyed.
pub fn garbage_collector_add(e: &mut Engine, object: Ptr) {
    let guard = e.new_object::<GarbageCollectorGuard>();
    typed_call!(
        crate::garbage::FAMILY,
        0x0086_81c0,
        crate::garbage::collector::fn_008681c0(
            e,
            crate::word_as(guard),
            crate::word_as(KIND_OBJECT),
            crate::word_as(NAME_ADD_OBJECT)
        )
    )
    .into_ret()
    .ptr::<GarbageCollectorGuard>();

    let form = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, object));
    let found = typed_call!(
        crate::forms::FAMILY,
        0x0048_39c0,
        crate::forms::tesform::form_by_id(e, crate::word_as(form))
    )
    .into_ret()
    .ptr::<()>();
    if found != object {
        if !object.is_null() {
            e.vcall(object.addr(), 0x10, &args![1u32]);
        }
    } else {
        let this = object.addr();
        e.vcall(this, 0xc4, &args![1u32]);
        typed_call!(
            crate::refr_3d::FAMILY,
            0x0056_fcb0,
            crate::refr_3d::detach::fn_0056fcb0(e, crate::word_as(this))
        );
        if e.vcall(this, 0x100, &args![]).bool() {
            e.vcall(this, 0x434, &args![0u32]);
        }
        if e.vcall(this, 0x224, &args![]).bool() {
            typed_call!(
                crate::extra_data::FAMILY,
                0x0042_0ba0,
                crate::extra_data::rooms::portal_set_second_room(
                    e,
                    crate::word_as(this),
                    crate::word_as(0u32)
                )
            );
            typed_call!(
                crate::scripts::FAMILY,
                0x005d_e0a0,
                crate::scripts::methods::tesscriptfunctions_clear_offset_2(
                    e,
                    crate::word_as(this),
                    crate::word_as(0x400u32),
                    crate::word_as(0u32)
                )
            );
        }
        let model_loader = loader(e);
        // ModelLoader::CancelReference (Xbox PDB)
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0044_5570,
            crate::cell_refs::reference_queries::model_loader_cancel_reference(
                e,
                crate::word_as(model_loader),
                crate::word_as(this)
            )
        );
        // The seam at this call (`0x008680A4`, ADR-0016): the script extender forgets what it
        // kept for the reference (its form extra data).
        e.site(0x0086_80a4, &[this]);
        // TESForm::RemoveFromDataStructures (Xbox PDB)
        typed_call!(
            crate::forms::FAMILY,
            0x0048_3c70,
            crate::forms::tesform::remove_from_data_structures(e, crate::word_as(this))
        );
        // BGSSaveFormBuffer::GetForm (Xbox PDB)
        let owner = typed_call!(leaf::FAMILY, 0x007a_f430, leaf::word_at_20(e, this));
        if typed_call!(
            crate::cell_refs::FAMILY,
            0x0054_9580,
            crate::cell_refs::fields::tesobjectcell_test_bit_6_at_8(e, crate::word_as(owner))
        )
        .into_ret()
        .bool()
        {
            // TESObjectREFR::GetWorldSpace (Xbox PDB)
            let world_space = typed_call!(
                crate::cell_refs::FAMILY,
                0x0057_5d70,
                crate::cell_refs::reference_streams::tes_object_refr_get_world_space(
                    e,
                    crate::word_as(this)
                )
            )
            .into_ret()
            .u32();
            if world_space != 0 {
                // TESWorldSpace::GetTerrainManager (Xbox PDB)
                let terrain = typed_call!(
                    crate::game_update::FAMILY,
                    0x0058_6170,
                    crate::game_update::cell_frame::world_terrain_manager(
                        e,
                        crate::word_as(world_space)
                    )
                )
                .into_ret()
                .u32();
                if terrain != 0 {
                    let terrain = typed_call!(
                        crate::game_update::FAMILY,
                        0x0058_6170,
                        crate::game_update::cell_frame::world_terrain_manager(
                            e,
                            crate::word_as(world_space)
                        )
                    )
                    .into_ret()
                    .u32();
                    // BGSTerrainManager::ReleaseTree (Xbox PDB)
                    typed_call!(
                        crate::distant_terrain::FAMILY,
                        0x006f_cf30,
                        crate::distant_terrain::terrain_manager::release_tree(
                            e,
                            crate::word_as(terrain),
                            crate::word_as(this)
                        )
                    );
                }
            }
        }
        e.vcall(this, 0x228, &args![0u32]);

        if may_destroy_in_place(e) {
            let model_loader = loader(e);
            if typed_call!(
                crate::garbage::FAMILY,
                0x0086_8250,
                crate::garbage::collector::fn_00868250(e, crate::word_as(model_loader))
            )
            .into_ret()
            .bool()
            {
                if !object.is_null() {
                    e.vcall(this, 0x10, &args![1u32]);
                }
                let model_loader = loader(e);
                typed_call!(
                    crate::cell_refs::FAMILY,
                    0x004a_af10,
                    crate::cell_refs::lifecycle::model_loader_invoke_2(
                        e,
                        crate::word_as(model_loader)
                    )
                );
            } else {
                add_pointer(e, OBJECT_GARBAGE_FLAG_CLEAR, append_pointer, this);
            }
        } else {
            add_pointer(e, OBJECT_GARBAGE_FLAG_SET, append_pointer, this);
        }
    }

    typed_call!(
        crate::garbage::FAMILY,
        0x0086_8210,
        crate::garbage::collector::fn_00868210(e, crate::word_as(guard))
    );
    e.mem.free(guard.addr());
}

// Typed from 00868330
/// `GarbageCollector::Add` for an animation: stopped, then destroyed now or queued.
pub fn garbage_collector_add_ov2(e: &mut Engine, animation: Ptr) {
    let guard = e.new_object::<GarbageCollectorGuard>();
    typed_call!(
        crate::garbage::FAMILY,
        0x0086_81c0,
        crate::garbage::collector::fn_008681c0(
            e,
            crate::word_as(guard),
            crate::word_as(KIND_ANIM),
            crate::word_as(NAME_ADD_ANIM)
        )
    )
    .into_ret()
    .ptr::<GarbageCollectorGuard>();

    let animation_address = animation.addr();
    // Animation::ShutdownAllAnimIdles (Xbox PDB)
    typed_call!(
        crate::animation::FAMILY,
        0x0048_ff50,
        crate::animation::anim_object::shutdown_all_anim_idles(
            e,
            crate::word_as(animation_address)
        )
    );
    let manager = typed_call!(
        crate::animation::FAMILY,
        0x0049_6940,
        crate::animation::helpers::manager_of(e, crate::word_as(animation_address))
    )
    .into_ret()
    .u32();
    if manager != 0 {
        let manager = typed_call!(
            crate::animation::FAMILY,
            0x0049_6940,
            crate::animation::helpers::manager_of(e, crate::word_as(animation_address))
        )
        .into_ret()
        .u32();
        // NiControllerManager::DeactivateAll (Xbox PDB)
        typed_call!(
            crate::animation::FAMILY,
            0x0048_fef0,
            crate::animation::anim_object::deactivate_all(
                e,
                crate::word_as(manager),
                crate::word_as(0.0f32)
            )
        );
    }
    let node = typed_call!(
        crate::scene::FAMILY,
        0x0055_85e0,
        crate::scene::frame::held_at_8(e, crate::word_as(animation_address))
    )
    .into_ret()
    .u32();
    if node != 0 {
        for controller_type in [0x011f_36bc_u32, 0x011f_36e4] {
            // NiObjectNET::GetController (Xbox PDB)
            let controller = typed_call!(
                crate::scene::FAMILY,
                0x00a5_c570,
                crate::scene::passes::get_controller(
                    e,
                    crate::word_as(node),
                    crate::word_as(controller_type)
                )
            )
            .addr();
            if controller != 0 {
                // NiObjectNET::RemoveController (Xbox PDB)
                typed_call!(
                    crate::nimain::FAMILY,
                    0x00a5_c480,
                    crate::nimain::object_net::remove_controller(
                        e,
                        crate::word_as(node),
                        crate::word_as(controller)
                    )
                );
            }
        }
    }
    let model_loader = loader(e);
    // ModelLoader::CancelReplacementKFList (Xbox PDB)
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0044_5430,
        crate::cell_refs::reference_queries::model_loader_cancel_replacement_kf_list(
            e,
            crate::word_as(model_loader),
            crate::word_as(animation_address)
        )
    );

    if may_destroy_in_place(e) {
        if !animation.is_null() {
            typed_call!(
                crate::extra_data::FAMILY,
                0x0041_8d20,
                crate::extra_data::access::anim_delete(
                    e,
                    crate::word_as(animation_address),
                    crate::word_as(1u32)
                )
            );
        }
    } else {
        add_pointer(e, ANIM_GARBAGE, append_pointer, animation_address);
    }

    typed_call!(
        crate::garbage::FAMILY,
        0x0086_8210,
        crate::garbage::collector::fn_00868210(e, crate::word_as(guard))
    );
    e.mem.free(guard.addr());
}

// Typed from 00868490
/// `GarbageCollector::Add` for a temporary effect: queued.
pub fn garbage_collector_add_ov3(e: &mut Engine, effect: Ptr) {
    let guard = e.new_object::<GarbageCollectorGuard>();
    typed_call!(
        crate::garbage::FAMILY,
        0x0086_81c0,
        crate::garbage::collector::fn_008681c0(
            e,
            crate::word_as(guard),
            crate::word_as(KIND_EFFECT),
            crate::word_as(NAME_ADD_EFFECT)
        )
    )
    .into_ret()
    .ptr::<GarbageCollectorGuard>();

    let array = if thread_flag(e) {
        EFFECT_GARBAGE_FLAG_SET
    } else {
        EFFECT_GARBAGE_FLAG_CLEAR
    };
    add_ni_pointer(e, array, append_effect, effect.addr());

    typed_call!(
        crate::garbage::FAMILY,
        0x0086_8210,
        crate::garbage::collector::fn_00868210(e, crate::word_as(guard))
    );
    e.mem.free(guard.addr());
}

// Typed from 00868560
/// `GarbageCollector::Add` for a biped's parts: destroyed now if the model loader's lock is free,
/// else queued.
pub fn garbage_collector_add_ov4(e: &mut Engine, biped: Ptr) {
    let guard = e.new_object::<GarbageCollectorGuard>();
    typed_call!(
        crate::garbage::FAMILY,
        0x0086_81c0,
        crate::garbage::collector::fn_008681c0(
            e,
            crate::word_as(guard),
            crate::word_as(KIND_BIPED),
            crate::word_as(NAME_ADD_BIPED)
        )
    )
    .into_ret()
    .ptr::<GarbageCollectorGuard>();

    if may_destroy_in_place(e) {
        let model_loader = loader(e);
        if typed_call!(
            crate::garbage::FAMILY,
            0x0086_8250,
            crate::garbage::collector::fn_00868250(e, crate::word_as(model_loader))
        )
        .into_ret()
        .bool()
        {
            if !biped.is_null() {
                typed_call!(
                    crate::garbage::FAMILY,
                    0x0041_8e00,
                    crate::garbage::collector::fn_00418e00(
                        e,
                        crate::word_as(biped),
                        crate::word_as(1u32)
                    )
                );
            }
            let model_loader = loader(e);
            typed_call!(
                crate::cell_refs::FAMILY,
                0x004a_af10,
                crate::cell_refs::lifecycle::model_loader_invoke_2(e, crate::word_as(model_loader))
            );
        } else {
            add_pointer(e, BIPED_GARBAGE_FLAG_CLEAR, append_pointer, biped.addr());
        }
    } else {
        add_pointer(e, BIPED_GARBAGE_FLAG_SET, append_pointer, biped.addr());
    }

    typed_call!(
        crate::garbage::FAMILY,
        0x0086_8210,
        crate::garbage::collector::fn_00868210(e, crate::word_as(guard))
    );
    e.mem.free(guard.addr());
}

// Typed from 00868660
/// `GarbageCollector::Add` for a 3D object: marked and queued.
pub fn garbage_collector_add_ov5(e: &mut Engine, object: Ptr) {
    let guard = e.new_object::<GarbageCollectorGuard>();
    typed_call!(
        crate::garbage::FAMILY,
        0x0086_81c0,
        crate::garbage::collector::fn_008681c0(
            e,
            crate::word_as(guard),
            crate::word_as(KIND_ACTOR_3D),
            crate::word_as(NAME_ADD_ACTOR_3D)
        )
    )
    .into_ret()
    .ptr::<GarbageCollectorGuard>();

    if !object.is_null() {
        typed_call!(
            crate::garbage::FAMILY,
            0x0086_8740,
            crate::garbage::collector::fn_00868740(e, crate::word_as(object))
        );
    }
    let array = if thread_flag(e) {
        ACTOR_3D_GARBAGE_FLAG_SET
    } else {
        ACTOR_3D_GARBAGE_FLAG_CLEAR
    };
    add_ni_pointer(e, array, append_3d, object.addr());

    typed_call!(
        crate::garbage::FAMILY,
        0x0086_8210,
        crate::garbage::collector::fn_00868210(e, crate::word_as(guard))
    );
    e.mem.free(guard.addr());
}

// Typed from 00868790
/// `GarbageCollector::Add` for a navmesh: another reference taken, then queued.
pub fn garbage_collector_add_ov6(e: &mut Engine, navmesh_pointer: Ptr) {
    let guard = e.new_object::<GarbageCollectorGuard>();
    typed_call!(
        crate::garbage::FAMILY,
        0x0086_81c0,
        crate::garbage::collector::fn_008681c0(
            e,
            crate::word_as(guard),
            crate::word_as(KIND_NAVMESH),
            crate::word_as(NAME_ADD_NAVMESH)
        )
    )
    .into_ret()
    .ptr::<GarbageCollectorGuard>();

    let target = typed_call!(
        leaf::FAMILY,
        0x0055_9450,
        leaf::word_at_0(e, navmesh_pointer)
    );
    typed_call!(
        crate::dispatch::FAMILY,
        0x0040_f6e0,
        crate::dispatch::refs::add_reference(e, crate::word_as(target + 0x1c))
    );
    let array = if thread_flag(e) {
        NAVMESH_GARBAGE_FLAG_SET
    } else {
        NAVMESH_GARBAGE_FLAG_CLEAR
    };
    let navmesh = typed_call!(
        crate::cell_refs::FAMILY,
        0x0045_8b50,
        crate::cell_refs::tes_p2::fn_00458b50(e, crate::word_as(navmesh_pointer))
    )
    .into_ret()
    .u32();
    add_pointer(e, array, append_navmesh, navmesh);

    typed_call!(
        crate::garbage::FAMILY,
        0x0086_8210,
        crate::garbage::collector::fn_00868210(e, crate::word_as(guard))
    );
    e.mem.free(guard.addr());
}

// Typed from 00868850
/// `GarbageCollector::Update`: one kind of garbage a frame, a limited number of it, twice as many
/// when the frame is slow.
pub fn garbage_collector_update(e: &mut Engine) {
    typed_call!(
        crate::garbage::FAMILY,
        0x0086_7f50,
        crate::garbage::collector::fn_00867f50(e, crate::word_as(NAME_UPDATE))
    );
    let mut multiplier: u32 = 1;
    let singleton = typed_call!(
        crate::cell_refs::FAMILY,
        0x0044_6ef0,
        crate::cell_refs::fields::modelloader_return_constant_2(e)
    )
    .into_ret()
    .u32();
    if typed_call!(
        crate::main_unit::FAMILY,
        0x0087_8360,
        crate::main_unit::misc_018::fn_00878360(e, crate::word_as(singleton))
    )
    .into_ret()
    .bool()
    {
        multiplier = 2;
    }

    if array_size(e, ANIM_GARBAGE) != 0 {
        if typed_call!(
            crate::garbage::FAMILY,
            0x0086_8250,
            crate::garbage::collector::fn_00868250(e, crate::word_as(loader(e)))
        )
        .into_ret()
        .bool()
        {
            let mut remaining = array_size(e, ANIM_GARBAGE);
            let mut budget = multiplier * 10;
            while remaining != 0 && budget != 0 {
                remaining -= 1;
                budget -= 1;
                let animation = array_pointer_at(e, ANIM_GARBAGE, remaining);
                typed_call!(
                    crate::ai::FAMILY,
                    0x009e_98d0,
                    crate::ai::components::detailedactorpathhandler_get_m_us_size(
                        e,
                        crate::word_as(ANIM_GARBAGE),
                        crate::word_as(remaining)
                    )
                );
                if animation != 0 {
                    typed_call!(
                        crate::extra_data::FAMILY,
                        0x0041_8d20,
                        crate::extra_data::access::anim_delete(
                            e,
                            crate::word_as(animation),
                            crate::word_as(1u32)
                        )
                    );
                }
            }
            let model_loader = loader(e);
            typed_call!(
                crate::cell_refs::FAMILY,
                0x004a_af10,
                crate::cell_refs::lifecycle::model_loader_invoke_2(e, crate::word_as(model_loader))
            );
        }
    } else if array_size(e, BIPED_GARBAGE_FLAG_SET) != 0 {
        if typed_call!(
            crate::garbage::FAMILY,
            0x0086_8250,
            crate::garbage::collector::fn_00868250(e, crate::word_as(loader(e)))
        )
        .into_ret()
        .bool()
        {
            let mut remaining = array_size(e, BIPED_GARBAGE_FLAG_SET);
            let mut budget = multiplier * 10;
            while remaining != 0 && budget != 0 {
                remaining -= 1;
                budget -= 1;
                let biped = array_pointer_at(e, BIPED_GARBAGE_FLAG_SET, remaining);
                typed_call!(
                    crate::ai::FAMILY,
                    0x009e_98d0,
                    crate::ai::components::detailedactorpathhandler_get_m_us_size(
                        e,
                        crate::word_as(BIPED_GARBAGE_FLAG_SET),
                        crate::word_as(remaining)
                    )
                );
                if biped != 0 {
                    typed_call!(
                        crate::garbage::FAMILY,
                        0x0041_8e00,
                        crate::garbage::collector::fn_00418e00(
                            e,
                            crate::word_as(biped),
                            crate::word_as(1u32)
                        )
                    );
                }
            }
            let model_loader = loader(e);
            typed_call!(
                crate::cell_refs::FAMILY,
                0x004a_af10,
                crate::cell_refs::lifecycle::model_loader_invoke_2(e, crate::word_as(model_loader))
            );
        }
    } else if array_size(e, BIPED_GARBAGE_FLAG_CLEAR) != 0 {
        typed_call!(
            crate::garbage::FAMILY,
            0x0086_94c0,
            crate::garbage::collector::fn_008694c0(
                e,
                crate::word_as(BIPED_GARBAGE_FLAG_CLEAR),
                crate::word_as(BIPED_GARBAGE_FLAG_SET)
            )
        );
        typed_call!(
            crate::scripts::FAMILY,
            0x005e_03d0,
            crate::scripts::reputation_commands::clear_pointer_array(
                e,
                crate::word_as(BIPED_GARBAGE_FLAG_CLEAR)
            )
        );
    } else if array_size(e, ACTOR_3D_GARBAGE_FLAG_SET) != 0 {
        let mut remaining = array_size(e, ACTOR_3D_GARBAGE_FLAG_SET);
        let mut budget = multiplier * 10;
        let released = e.mem.alloc(4);
        while remaining != 0 && budget != 0 {
            remaining -= 1;
            budget -= 1;
            typed_call!(
                crate::garbage::FAMILY,
                0x0086_9260,
                crate::garbage::collector::ni_t_array_ni_pointer_ni_av_object_remove_at(
                    e,
                    crate::word_as(ACTOR_3D_GARBAGE_FLAG_SET),
                    crate::word_as(released),
                    crate::word_as(remaining)
                )
            );
            if typed_call!(
                crate::forms::FAMILY,
                0x0052_aa80,
                crate::forms::fallout_shared::word_differs(
                    e,
                    crate::word_as(released),
                    crate::word_as(0u32)
                )
            )
            .into_ret()
            .bool()
            {
                let object = e.mem.u32(released);
                typed_call!(
                    crate::garbage::FAMILY,
                    0x0086_8ce0,
                    crate::garbage::collector::fn_00868ce0(e, crate::word_as(object))
                );
            }
            typed_call!(
                crate::dispatch::FAMILY,
                0x0045_cec0,
                crate::dispatch::refs::release_held(e, crate::word_as(released))
            );
        }
        e.mem.free(released);
    } else if array_size(e, ACTOR_3D_GARBAGE_FLAG_CLEAR) != 0 {
        typed_call!(
            crate::garbage::FAMILY,
            0x0086_9420,
            crate::garbage::collector::fn_00869420(
                e,
                crate::word_as(ACTOR_3D_GARBAGE_FLAG_CLEAR),
                crate::word_as(ACTOR_3D_GARBAGE_FLAG_SET)
            )
        );
        typed_call!(
            crate::garbage::FAMILY,
            0x004d_ffa0,
            crate::garbage::collector::ni_t_array_ni_pointer_bs_temp_effect_remove_all(
                e,
                crate::word_as(ACTOR_3D_GARBAGE_FLAG_CLEAR)
            )
        );
    } else if array_size(e, OBJECT_GARBAGE_FLAG_SET) != 0 {
        if typed_call!(
            crate::garbage::FAMILY,
            0x0086_8250,
            crate::garbage::collector::fn_00868250(e, crate::word_as(loader(e)))
        )
        .into_ret()
        .bool()
        {
            let mut remaining = array_size(e, OBJECT_GARBAGE_FLAG_SET);
            let mut budget = multiplier * 0x14;
            let mut references_left: i32 = 1;
            while remaining != 0 && budget != 0 && references_left != 0 {
                remaining -= 1;
                budget -= 1;
                // The destructor removes the reference from the array again
                // (`garbage_collector_remove`), so element 0 is a new one
                // every time.
                let reference = array_pointer_at(e, OBJECT_GARBAGE_FLAG_SET, 0);
                if e.vcall(reference, 0x100, &args![]).bool()
                    || typed_call!(
                        crate::cell_refs::FAMILY,
                        0x0056_4d80,
                        crate::cell_refs::refr_lifecycle::targeted(e, crate::word_as(reference))
                    )
                    .into_ret()
                    .bool()
                {
                    references_left -= 1;
                }
                if reference != 0 {
                    e.vcall(reference, 0x10, &args![1u32]);
                }
            }
            let model_loader = loader(e);
            typed_call!(
                crate::cell_refs::FAMILY,
                0x004a_af10,
                crate::cell_refs::lifecycle::model_loader_invoke_2(e, crate::word_as(model_loader))
            );
        }
    } else if array_size(e, OBJECT_GARBAGE_FLAG_CLEAR) != 0 {
        typed_call!(
            crate::garbage::FAMILY,
            0x0086_94c0,
            crate::garbage::collector::fn_008694c0(
                e,
                crate::word_as(OBJECT_GARBAGE_FLAG_CLEAR),
                crate::word_as(OBJECT_GARBAGE_FLAG_SET)
            )
        );
        typed_call!(
            crate::scripts::FAMILY,
            0x005e_03d0,
            crate::scripts::reputation_commands::clear_pointer_array(
                e,
                crate::word_as(OBJECT_GARBAGE_FLAG_CLEAR)
            )
        );
    } else if simple_array_size(e, NAVMESH_GARBAGE_FLAG_SET) != 0 {
        let mut remaining = simple_array_size(e, NAVMESH_GARBAGE_FLAG_SET);
        let mut budget = multiplier * 5;
        while remaining != 0 && budget != 0 {
            remaining -= 1;
            budget -= 1;
            let navmesh = array_pointer_at(e, NAVMESH_GARBAGE_FLAG_SET, 0);
            typed_call!(
                crate::dispatch::FAMILY,
                0x0040_1970,
                crate::dispatch::refs::release(e, crate::word_as(navmesh + 0x1c))
            );
            typed_call!(
                crate::ai::FAMILY,
                0x006b_f8f0,
                crate::ai::methods::bs_simple_array_item_change_remove(
                    e,
                    crate::word_as(NAVMESH_GARBAGE_FLAG_SET),
                    crate::word_as(0u32),
                    crate::word_as(1u32)
                )
            );
        }
    } else if simple_array_size(e, NAVMESH_GARBAGE_FLAG_CLEAR) != 0 {
        typed_call!(
            crate::garbage::FAMILY,
            0x0086_9510,
            crate::garbage::collect::fn_00869510(
                e,
                crate::word_as(NAVMESH_GARBAGE_FLAG_CLEAR),
                crate::word_as(NAVMESH_GARBAGE_FLAG_SET)
            )
        );
        typed_call!(
            crate::dispatch::FAMILY,
            0x0084_54f0,
            crate::dispatch::refs::array_clear(
                e,
                crate::word_as(NAVMESH_GARBAGE_FLAG_CLEAR),
                crate::word_as(1u32)
            )
        );
    }

    typed_call!(
        crate::garbage::FAMILY,
        0x0086_7f80,
        crate::garbage::collector::fn_00867f80(e)
    );
}

// Typed from 00868d70
/// `GarbageCollector::ClearAll`: destroys all that is queued. With `try_lock` it gives up when the
/// lock is taken.
pub fn garbage_collector_clear_all(e: &mut Engine, try_lock: u8) {
    if e.global::<u8>(CLEARING_ALL) != 0 {
        return;
    }
    let mut locked = true;
    if try_lock != 0 {
        locked = typed_call!(
            crate::garbage::FAMILY,
            0x0086_7f70,
            crate::garbage::collector::fn_00867f70(e)
        )
        .into_ret()
        .bool();
    } else {
        typed_call!(
            crate::garbage::FAMILY,
            0x0086_7f50,
            crate::garbage::collector::fn_00867f50(e, crate::word_as(NAME_CLEAR_ALL))
        );
    }
    if !locked {
        return;
    }
    e.set_global(CLEARING_ALL, 1u8);
    let flag_address = thread_flag_address(e);
    let saved_flag = e.mem.u8(flag_address);
    e.mem.set_u8(flag_address, 0);

    if !typed_call!(
        crate::garbage::FAMILY,
        0x0086_9180,
        crate::garbage::collector::fn_00869180(e, crate::word_as(KIND_EFFECT))
    )
    .into_ret()
    .bool()
        && typed_call!(
            crate::interface::FAMILY,
            0x0078_d1f0,
            crate::interface::operations::loadingmenu_test_redraw_lock(e)
        )
        .into_ret()
        .bool()
    {
        typed_call!(
            crate::garbage::FAMILY,
            0x004d_ffa0,
            crate::garbage::collector::ni_t_array_ni_pointer_bs_temp_effect_remove_all(
                e,
                crate::word_as(EFFECT_GARBAGE_FLAG_SET)
            )
        );
        typed_call!(
            crate::game_update::FAMILY,
            0x0045_2530,
            crate::game_update::tes_cells::unlock_cleanup(e)
        );
    }

    if !typed_call!(
        crate::garbage::FAMILY,
        0x0086_9180,
        crate::garbage::collector::fn_00869180(e, crate::word_as(KIND_ANIM))
    )
    .into_ret()
    .bool()
        && typed_call!(
            crate::garbage::FAMILY,
            0x0086_8250,
            crate::garbage::collector::fn_00868250(e, crate::word_as(loader(e)))
        )
        .into_ret()
        .bool()
    {
        let count = array_size(e, ANIM_GARBAGE);
        for index in 0..count {
            let animation = array_pointer_at(e, ANIM_GARBAGE, index);
            if animation != 0 {
                typed_call!(
                    crate::extra_data::FAMILY,
                    0x0041_8d20,
                    crate::extra_data::access::anim_delete(
                        e,
                        crate::word_as(animation),
                        crate::word_as(1u32)
                    )
                );
            }
        }
        typed_call!(
            crate::scripts::FAMILY,
            0x005e_03d0,
            crate::scripts::reputation_commands::clear_pointer_array(
                e,
                crate::word_as(ANIM_GARBAGE)
            )
        );
        let model_loader = loader(e);
        typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_af10,
            crate::cell_refs::lifecycle::model_loader_invoke_2(e, crate::word_as(model_loader))
        );
    }

    if !typed_call!(
        crate::garbage::FAMILY,
        0x0086_9180,
        crate::garbage::collector::fn_00869180(e, crate::word_as(KIND_BIPED))
    )
    .into_ret()
    .bool()
        && typed_call!(
            crate::garbage::FAMILY,
            0x0086_8250,
            crate::garbage::collector::fn_00868250(e, crate::word_as(loader(e)))
        )
        .into_ret()
        .bool()
    {
        let count = array_size(e, BIPED_GARBAGE_FLAG_SET);
        for index in 0..count {
            let biped = array_pointer_at(e, BIPED_GARBAGE_FLAG_SET, index);
            if biped != 0 {
                typed_call!(
                    crate::garbage::FAMILY,
                    0x0041_8e00,
                    crate::garbage::collector::fn_00418e00(
                        e,
                        crate::word_as(biped),
                        crate::word_as(1u32)
                    )
                );
            }
        }
        typed_call!(
            crate::scripts::FAMILY,
            0x005e_03d0,
            crate::scripts::reputation_commands::clear_pointer_array(
                e,
                crate::word_as(BIPED_GARBAGE_FLAG_SET)
            )
        );
        let model_loader = loader(e);
        typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_af10,
            crate::cell_refs::lifecycle::model_loader_invoke_2(e, crate::word_as(model_loader))
        );
    }

    if !typed_call!(
        crate::garbage::FAMILY,
        0x0086_9180,
        crate::garbage::collector::fn_00869180(e, crate::word_as(KIND_ACTOR_3D))
    )
    .into_ret()
    .bool()
    {
        let mut index = 0;
        while index < array_size(e, ACTOR_3D_GARBAGE_FLAG_SET) {
            let slot = typed_call!(
                leaf::FAMILY,
                0x0087_7a30,
                leaf::array_element(e, ACTOR_3D_GARBAGE_FLAG_SET, index)
            );
            if typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, slot)) != 0 {
                let object = array_pointer_at(e, ACTOR_3D_GARBAGE_FLAG_SET, index);
                typed_call!(
                    crate::garbage::FAMILY,
                    0x0086_8ce0,
                    crate::garbage::collector::fn_00868ce0(e, crate::word_as(object))
                );
            }
            index += 1;
        }
        typed_call!(
            crate::garbage::FAMILY,
            0x004d_ffa0,
            crate::garbage::collector::ni_t_array_ni_pointer_bs_temp_effect_remove_all(
                e,
                crate::word_as(ACTOR_3D_GARBAGE_FLAG_SET)
            )
        );
    }

    if !typed_call!(
        crate::garbage::FAMILY,
        0x0086_9180,
        crate::garbage::collector::fn_00869180(e, crate::word_as(KIND_OBJECT))
    )
    .into_ret()
    .bool()
        && typed_call!(
            crate::garbage::FAMILY,
            0x0086_8250,
            crate::garbage::collector::fn_00868250(e, crate::word_as(loader(e)))
        )
        .into_ret()
        .bool()
    {
        // Each destructor removes its reference from the array again.
        while array_size(e, OBJECT_GARBAGE_FLAG_SET) != 0 {
            let reference = array_pointer_at(e, OBJECT_GARBAGE_FLAG_SET, 0);
            if reference != 0 {
                e.vcall(reference, 0x10, &args![1u32]);
            }
        }
        typed_call!(
            crate::scripts::FAMILY,
            0x005e_03d0,
            crate::scripts::reputation_commands::clear_pointer_array(
                e,
                crate::word_as(OBJECT_GARBAGE_FLAG_SET)
            )
        );
        let model_loader = loader(e);
        typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_af10,
            crate::cell_refs::lifecycle::model_loader_invoke_2(e, crate::word_as(model_loader))
        );
    }

    if !typed_call!(
        crate::garbage::FAMILY,
        0x0086_9180,
        crate::garbage::collector::fn_00869180(e, crate::word_as(KIND_NAVMESH))
    )
    .into_ret()
    .bool()
    {
        let mut index = 0;
        while index < simple_array_size(e, NAVMESH_GARBAGE_FLAG_SET) {
            let navmesh = array_pointer_at(e, NAVMESH_GARBAGE_FLAG_SET, index);
            typed_call!(
                crate::dispatch::FAMILY,
                0x0040_1970,
                crate::dispatch::refs::release(e, crate::word_as(navmesh + 0x1c))
            );
            index += 1;
        }
        typed_call!(
            crate::dispatch::FAMILY,
            0x0084_54f0,
            crate::dispatch::refs::array_clear(
                e,
                crate::word_as(NAVMESH_GARBAGE_FLAG_SET),
                crate::word_as(1u32)
            )
        );
    }

    e.mem.set_u8(flag_address, saved_flag);
    if e.mem.u8(flag_address) != 0 {
        typed_call!(
            crate::garbage::FAMILY,
            0x0086_94c0,
            crate::garbage::collector::fn_008694c0(
                e,
                crate::word_as(OBJECT_GARBAGE_FLAG_CLEAR),
                crate::word_as(OBJECT_GARBAGE_FLAG_SET)
            )
        );
        typed_call!(
            crate::scripts::FAMILY,
            0x005e_03d0,
            crate::scripts::reputation_commands::clear_pointer_array(
                e,
                crate::word_as(OBJECT_GARBAGE_FLAG_CLEAR)
            )
        );
        typed_call!(
            crate::garbage::FAMILY,
            0x0086_9420,
            crate::garbage::collector::fn_00869420(
                e,
                crate::word_as(ACTOR_3D_GARBAGE_FLAG_CLEAR),
                crate::word_as(ACTOR_3D_GARBAGE_FLAG_SET)
            )
        );
        typed_call!(
            crate::garbage::FAMILY,
            0x004d_ffa0,
            crate::garbage::collector::ni_t_array_ni_pointer_bs_temp_effect_remove_all(
                e,
                crate::word_as(ACTOR_3D_GARBAGE_FLAG_CLEAR)
            )
        );
        typed_call!(
            crate::garbage::FAMILY,
            0x0086_94c0,
            crate::garbage::collector::fn_008694c0(
                e,
                crate::word_as(BIPED_GARBAGE_FLAG_CLEAR),
                crate::word_as(BIPED_GARBAGE_FLAG_SET)
            )
        );
        typed_call!(
            crate::scripts::FAMILY,
            0x005e_03d0,
            crate::scripts::reputation_commands::clear_pointer_array(
                e,
                crate::word_as(BIPED_GARBAGE_FLAG_CLEAR)
            )
        );
        typed_call!(
            crate::garbage::FAMILY,
            0x0086_9560,
            crate::garbage::collect::fn_00869560(
                e,
                crate::word_as(EFFECT_GARBAGE_FLAG_CLEAR),
                crate::word_as(EFFECT_GARBAGE_FLAG_SET)
            )
        );
        typed_call!(
            crate::garbage::FAMILY,
            0x004d_ffa0,
            crate::garbage::collector::ni_t_array_ni_pointer_bs_temp_effect_remove_all(
                e,
                crate::word_as(EFFECT_GARBAGE_FLAG_CLEAR)
            )
        );
        typed_call!(
            crate::garbage::FAMILY,
            0x0086_9510,
            crate::garbage::collect::fn_00869510(
                e,
                crate::word_as(NAVMESH_GARBAGE_FLAG_CLEAR),
                crate::word_as(NAVMESH_GARBAGE_FLAG_SET)
            )
        );
        typed_call!(
            crate::dispatch::FAMILY,
            0x0084_54f0,
            crate::dispatch::refs::array_clear(
                e,
                crate::word_as(NAVMESH_GARBAGE_FLAG_CLEAR),
                crate::word_as(1u32)
            )
        );
    }
    e.set_global(CLEARING_ALL, 0u8);
    typed_call!(
        crate::garbage::FAMILY,
        0x0086_7f80,
        crate::garbage::collector::fn_00867f80(e)
    );
}

// Typed from 00869510
/// Moves on the navmesh pointers of `source` that are not null to `destination`.
pub fn fn_00869510(e: &mut Engine, source: u32, destination: u32) {
    let mut index = 0;
    while index < simple_array_size(e, source) {
        let slot = typed_call!(
            crate::pathing::FAMILY,
            0x006a_7ad0,
            crate::pathing::search::element(e, crate::word_as(source), crate::word_as(index))
        )
        .into_ret()
        .u32();
        let value = e.mem.u32(slot);
        if value != 0 {
            add_pointer(e, destination, append_navmesh, value);
        }
        index += 1;
    }
}

// Typed from 00869560
/// Moves on the effects of `source` that are not null to `destination`, each through a pointer of
/// its own.
pub fn fn_00869560(e: &mut Engine, source: u32, destination: u32) {
    let mut index = 0;
    while index < array_size(e, source) {
        let slot = typed_call!(
            leaf::FAMILY,
            0x0087_7a30,
            leaf::array_element(e, source, index)
        );
        let copy = e.mem.alloc(4);
        typed_call!(
            crate::scene::FAMILY,
            0x0055_9a40,
            crate::scene::helpers::pointer_copy(e, crate::word_as(copy), crate::word_as(slot))
        );
        if typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, copy)) != 0 {
            typed_call!(
                crate::dispatch::FAMILY,
                0x0086_93f0,
                crate::dispatch::misc_018::fn_008693f0(
                    e,
                    crate::word_as(destination),
                    crate::word_as(copy)
                )
            );
        }
        typed_call!(
            crate::dispatch::FAMILY,
            0x0045_cec0,
            crate::dispatch::refs::release_held(e, crate::word_as(copy))
        );
        e.mem.free(copy);
        index += 1;
    }
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0086_7f90, garbage_collector_add(Ptr)),
        entry!(0x0086_8330, garbage_collector_add_ov2(Ptr)),
        entry!(0x0086_8490, garbage_collector_add_ov3(Ptr)),
        entry!(0x0086_8560, garbage_collector_add_ov4(Ptr)),
        entry!(0x0086_8660, garbage_collector_add_ov5(Ptr)),
        entry!(0x0086_8790, garbage_collector_add_ov6(Ptr)),
        entry!(0x0086_8850, garbage_collector_update()),
        entry!(0x0086_8d70, garbage_collector_clear_all(u8)),
        entry!(0x0086_9510, fn_00869510(u32, u32)),
        entry!(0x0086_9560, fn_00869560(u32, u32)),
    ]
}
