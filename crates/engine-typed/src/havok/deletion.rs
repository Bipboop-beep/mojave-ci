//! Havok deleting destructors and the jumps from secondary base classes.

use super::{
    agents, contacts, hkdataobjectdict_e, hkdataobjectdict_j, hkdataobjectdict_k, viewers, FAMILY,
};
use engine_core::{args, entry, typed_call, AbiFn, Engine, Ptr};

const DELETE_STORAGE: u8 = 1;
const ALLOCATION_SIZE: u32 = 4;
const ROUTER_HEAP: u32 = 0x10;
const BLOCK_FREE: u32 = 8;

pub(super) fn release_storage(e: &mut Engine, object: Ptr, flags: u8) -> Ptr {
    if flags & DELETE_STORAGE != 0 {
        let router = typed_call!(FAMILY, 0x00c8_5750, agents::memory_router(e));
        let size = u32::from(e.mem.u16(object.addr() + ALLOCATION_SIZE));
        let heap = e.mem.u32(router + ROUTER_HEAP);
        e.vcall(heap, BLOCK_FREE, &args![object, size]);
    }
    object
}

fn destroy(e: &mut Engine, object: Ptr, flags: u8, destructor: u32) -> Ptr {
    e.call(destructor, &args![object]);
    release_storage(e, object, flags)
}

fn from_secondary_base(e: &mut Engine, base: Ptr, flags: u32, offset: u32, target: u32) -> u32 {
    let object = base.addr().wrapping_sub(offset);
    e.call(target, &args![object, flags]).u32()
}

// Typed from 00c68bc0
pub fn bhk_world_cinfo_delete(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x0055_3540)
}

// Typed from 00c7e970
pub fn bhkragdollcontroller_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    typed_call!(
        crate::havok::FAMILY,
        0x00c7_dc40,
        crate::havok::entity_simulation::hka_skeleton_destruct(e, this)
    );
    release_storage(e, this, flags)
}

// Typed from 00c99fb0
pub fn hkdebugdisplay_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    typed_call!(
        crate::havok::FAMILY,
        0x00c9_9f10,
        crate::havok::methods::hk_debug_display_destructor(e, crate::word_as(this))
    );
    release_storage(e, this, flags)
}

// Typed from 00c9d160
pub fn hkpentity_deleting_destructor_1(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    typed_call!(
        crate::havok::FAMILY,
        0x00d1_dff0,
        crate::havok::methods::hkp_keyframed_rigid_motion_destruct(e, crate::word_as(this))
    );
    release_storage(e, this, flags)
}

// Typed from 00c9d460
pub fn hkpentity_deleting_destructor_2(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00c9_d3b0)
}

// Typed from 00c9d490
pub fn hkpentity_deleting_destructor_3(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    typed_call!(
        crate::havok::FAMILY,
        0x00c9_cf60,
        crate::havok::entity_simulation::hkp_entity_destruct(e, this)
    );
    release_storage(e, this, flags)
}

// Typed from 00c9e1b0
pub fn deleting_destructor_1(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    typed_call!(
        crate::havok::FAMILY,
        0x00c9_db80,
        crate::havok::fields::hkpboxshape_write_global_u32(e, crate::word_as(this))
    );
    release_storage(e, this, flags)
}

// Typed from 00c9eb00
pub fn hkpshapephantom_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00d0_8130)
}

// Typed from 00ca40f0
pub fn hkpackednitristripsshape_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00ca_3b90)
}

// Typed from 00ca9b10
pub fn bhkmalleableconstraint_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    typed_call!(
        FAMILY,
        0x00cd_f7a0,
        super::lifecycle::hkpmalleableconstraintdata_destruct(e, this)
    );
    release_storage(e, this, flags)
}

// Typed from 00cb17b0
pub fn deleting_destructor_2(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    typed_call!(
        crate::havok::FAMILY,
        0x00cc_00e0,
        crate::havok::methods::hk_ostream_destruct(e, crate::word_as(this))
    );
    release_storage(e, this, flags)
}

// Typed from 00cb9220
pub fn hkplimitedhingeconstraintdata_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u8,
) -> Ptr {
    typed_call!(
        crate::havok::FAMILY,
        0x00cb_8b40,
        crate::havok::methods::hk_referenced_object_destruct(e, crate::word_as(this))
    );
    release_storage(e, this, flags)
}

// Typed from 00cbc520
pub fn hkpcharacterstatemanager_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00cb_c4a0)
}

// Typed from 00cc07f0
pub fn hkostream_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00cc_0780)
}

// Typed from 00cc0dd0
pub fn hkphavoksnapshot_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00cc_0ae0)
}

// Typed from 00cc9d80
pub fn bhkmoppbvtreeshape_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    typed_call!(
        crate::dispatch::FAMILY,
        0x00d5_4960,
        crate::dispatch::methods::hk_scaled_mopp_bv_tree_shape_destruct(e, crate::word_as(this))
    );
    release_storage(e, this, flags)
}

// Typed from 00cd1e40
pub fn hkvisualdebugger_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00cd_1970)
}

// Typed from 00cd2900
pub fn deleting_destructor_3(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00cd_2690)
}

// Typed from 00ce29b0
pub fn hkaragdollinstance_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00ce_2600)
}

// Typed from 00ce4ab0
pub fn hkaskeletonmapper_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    typed_call!(
        FAMILY,
        0x00ce_29e0,
        super::lifecycle::hkaskeletonmapper_destruct(e, this)
    );
    release_storage(e, this, flags)
}

// Typed from 00cf2f60
pub fn hkpaabbphantom_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00cf_2bf0)
}

// Typed from 00cf4160
pub fn hkpconstraintinstance_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00cf_40b0)
}

// Typed from 00cf5890
pub fn deleting_destructor_4(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00cf_5750)
}

// Typed from 00cfa7a0
pub fn deleting_destructor_5(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    typed_call!(
        crate::havok::FAMILY,
        0x00cf_86d0,
        crate::havok::fields::install_vtable_3(e, crate::word_as(this))
    );
    release_storage(e, this, flags)
}

// Typed from 00cfcc30
pub fn deleting_destructor_6(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    typed_call!(
        crate::havok::FAMILY,
        0x00cf_c590,
        crate::havok::fields::install_vtable_4(e, crate::word_as(this))
    );
    release_storage(e, this, flags)
}

// Typed from 00cfdae0
pub fn hkpsimpleconstraintcontactmgr_deleting_destructor_1(
    e: &mut Engine,
    this: Ptr,
    flags: u8,
) -> Ptr {
    typed_call!(
        crate::havok::FAMILY,
        0x00cf_da50,
        crate::havok::methods::hkp_simple_contact_constraint_data_destructor(
            e,
            crate::word_as(this)
        )
    );
    release_storage(e, this, flags)
}

// Typed from 00cfdb10
pub fn hkpsimpleconstraintcontactmgr_deleting_destructor_2(
    e: &mut Engine,
    this: Ptr,
    flags: u8,
) -> Ptr {
    destroy(e, this, flags, 0x00cf_d720)
}

// Typed from 00d04320
pub fn hkpmultithreadedsimulation_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    typed_call!(
        crate::havok::FAMILY,
        0x00d0_2da0,
        crate::havok::entity_simulation::hkp_multi_threaded_simulation_destruct(e, this)
    );
    release_storage(e, this, flags)
}

// Typed from 00d06c00
pub fn hkpphysicssystem_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00d0_6640)
}

// Typed from 00d07070
pub fn deleting_destructor_7(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    typed_call!(
        FAMILY,
        0x00d0_6f70,
        super::lifecycle::hk_base_object_destruct(e, this)
    );
    release_storage(e, this, flags)
}

// Typed from 00d078e0
pub fn hkpsimulationisland_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00d0_7720)
}

// Typed from 00d0a240
pub fn deleting_destructor_8(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00d0_8e80)
}

// Typed from 00d0adc0
pub fn deleting_destructor_9(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    typed_call!(
        crate::havok::FAMILY,
        0x00d0_a4f0,
        crate::havok::methods::hk_kd_tree_destruct(e, crate::word_as(this))
    );
    release_storage(e, this, flags)
}

// Typed from 00d0bbf0
pub fn deleting_destructor_10(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    typed_call!(
        crate::havok::FAMILY,
        0x00d0_bb20,
        crate::havok::entity_simulation::destruct(e, this)
    );
    release_storage(e, this, flags)
}

// Typed from 00d1f9c0
pub fn hkpsimpleshapephantom_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00d1_f780)
}

// Typed from 00d262e0
pub fn hkpsampledheightfieldshape_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    typed_call!(
        crate::havok::FAMILY,
        0x00d2_4660,
        crate::havok::fields::install_vtable_5(e, crate::word_as(this))
    );
    release_storage(e, this, flags)
}

// Typed from 00d26880
pub fn deleting_destructor_11(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00d2_6760)
}

// Typed from 00d27570
pub fn hkbufferedstreamwriter_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00d2_7520)
}

// Typed from 00d2b710
pub fn hkdefaulterror_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    typed_call!(
        crate::havok::FAMILY,
        0x00d2_b6b0,
        crate::havok::methods::hk_default_error_destruct(e, crate::word_as(this))
    );
    release_storage(e, this, flags)
}

// Typed from 00d2bca0
pub fn hkbufferedstreamreader_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00d2_bc70)
}

// Typed from 00d2be00
pub fn hkstdiostreamreader_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    typed_call!(
        crate::havok::FAMILY,
        0x00d2_bda0,
        crate::havok::methods::hk_base_object_destruct(e, crate::word_as(this))
    );
    release_storage(e, this, flags)
}

// Typed from 00d2bfd0
pub fn hkstdiostreamwriter_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00d2_bfb0)
}

// Typed from 00d2d3b0
pub fn hkcpujobthreadpool_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00d2_cf00)
}

// Typed from 00d2f430
pub fn hkpmoppagent_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    typed_call!(
        crate::havok::FAMILY,
        0x00d2_f380,
        crate::havok::methods::hkpmoppagent_destruct(e, crate::word_as(this))
    );
    release_storage(e, this, flags)
}

// Typed from 00d46cc0
pub fn hkarraystreamwriter_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00d4_6c30)
}

// Typed from 00d48370
pub fn hkpphysicsdataclass_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00d4_c250)
}

// Typed from 00d49630
pub fn hkpstoragesampledheightfieldshapeclass_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u8,
) -> Ptr {
    typed_call!(
        crate::havok::FAMILY,
        0x00d4_96d0,
        crate::havok::methods::hkpstoragesampledheightfieldshape_destruct(e, crate::word_as(this))
    );
    release_storage(e, this, flags)
}

// Typed from 00d4ad20
pub fn hkpstorageextendedmeshshape_deleting_destructor_1(
    e: &mut Engine,
    this: Ptr,
    flags: u8,
) -> Ptr {
    destroy(e, this, flags, 0x00d4_ac70)
}

// Typed from 00d4aec0
pub fn hkpstorageextendedmeshshape_deleting_destructor_2(
    e: &mut Engine,
    this: Ptr,
    flags: u8,
) -> Ptr {
    engine_core::typed_call!(crate::havok::FAMILY,0x00d4_9cb0,crate::havok::springs_and_storage::hkpstorageextendedmeshshape_dispatch::the_shape_destructor_releases_the_pointers_and_subparts_and_frees_the_arrays(e,this));
    release_storage(e, this, flags)
}

// Typed from 00d4b120
pub fn hkpstorageextendedmeshshape_deleting_destructor_3(
    e: &mut Engine,
    this: Ptr,
    flags: u8,
) -> Ptr {
    engine_core::typed_call!(crate::havok::FAMILY,0x00d4_af60,crate::havok::springs_and_storage::hkpstorageextendedmeshshape_dispatch::the_triangle_storage_destructor_frees_the_arrays_and_destroys_the_names(e,this));
    release_storage(e, this, flags)
}

// Typed from 00d4bd30
pub fn hkpstoragemeshshape_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00d4_bc00)
}

// Typed from 00d4be00
pub fn deleting_destructor_12(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00d4_b400)
}

// Typed from 00d4c8e0
pub fn hkpphysicsdata_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    typed_call!(
        crate::havok::FAMILY,
        0x00dc_ecc0,
        crate::havok::data_containers::hkp_physics_system_with_contacts_destruct(
            e,
            crate::word_as(this)
        )
    );
    release_storage(e, this, flags)
}

// Typed from 00d4d950
pub fn deleting_destructor_13(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    typed_call!(
        crate::havok::FAMILY,
        0x00d2_b2b0,
        crate::havok::methods::hkp_unary_action_destructor(e, crate::word_as(this))
    );
    release_storage(e, this, flags)
}

// Typed from 00d4de00
pub fn hkpspringaction_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    typed_call!(
        crate::havok::FAMILY,
        0x00cf_4de0,
        crate::havok::methods::hkp_binary_action_destruct(e, crate::word_as(this))
    );
    release_storage(e, this, flags)
}

// Typed from 00d4ffd0
pub fn hkpprismaticconstraintdata_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    typed_call!(
        crate::havok::FAMILY,
        0x00d4_f8d0,
        crate::havok::methods::destroy_prismatic_constraint_data(e, crate::word_as(this))
    );
    release_storage(e, this, flags)
}

// Typed from 00d516f0
pub fn hkpgenericconstraintdata_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00d5_0c50)
}

// Typed from 00d54150
pub fn hkpballsocketchaindata_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    typed_call!(
        crate::havok::FAMILY,
        0x00d5_3e30,
        crate::havok::methods::hkpballsocketchaindata_destruct(e, crate::word_as(this))
    );
    release_storage(e, this, flags)
}

// Typed from 00d54930
pub fn hkpmoppbvtreeshape_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    typed_call!(
        crate::havok::FAMILY,
        0x00d5_43e0,
        crate::havok::methods::hkpmoppbvtreeshape_destruct(e, crate::word_as(this))
    );
    release_storage(e, this, flags)
}

// Typed from 00d57120
pub fn deleting_destructor_14(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00d5_6e00)
}

// Typed from 00d58ce0
pub fn hkdisplaysphere_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    typed_call!(
        crate::havok::FAMILY,
        0x00da_2560,
        crate::havok::methods::hk_display_geometry_destructor(e, crate::word_as(this))
    );
    release_storage(e, this, flags)
}

// Typed from 00d5e850
pub fn deleting_destructor_15(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00d5_e7c0)
}

// Typed from 00d61260
pub fn deleting_destructor_16(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00d6_10e0)
}

// Typed from 00d62ec0
pub fn hkpweldingviewer_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00d6_2720)
}

// Typed from 00d63250
pub fn deleting_destructor_17(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    typed_call!(
        FAMILY,
        0x00d6_2fe0,
        super::lifecycle::hkp_world_viewer_base_destruct(e, this)
    );
    release_storage(e, this, flags)
}

// Typed from 00d63450
pub fn deleting_destructor_18(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    typed_call!(
        FAMILY,
        0x00d6_3340,
        super::lifecycle::hkpworldmemoryviewer_destruct(e, this)
    );
    release_storage(e, this, flags)
}

// Typed from 00d63e10
pub fn deleting_destructor_19(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00d6_3cb0)
}

// Typed from 00d649c0
pub fn deleting_destructor_20(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00d6_48c0)
}

// Typed from 00d65220
pub fn hkpsimulationislandviewer_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    engine_core::typed_call!(crate::havok::FAMILY,0x00d6_4ae0,crate::havok::island_solver::hkpsimulationislandviewer_dispatch::destructor_detaches_listeners_and_frees_the_box_arrays(e,this));
    release_storage(e, this, flags)
}

// Typed from 00d66220
pub fn deleting_destructor_21(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    typed_call!(
        crate::havok::FAMILY,
        0x00d6_6080,
        crate::havok::data_containers::hkp_world_viewer_base_destruct_2(e, crate::word_as(this))
    );
    release_storage(e, this, flags)
}

// Typed from 00d66b60
pub fn deleting_destructor_22(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00d6_6490)
}

// Typed from 00d66f00
pub fn deleting_destructor_23(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00d6_6cd0)
}

// Typed from 00d67930
pub fn deleting_destructor_24(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00d6_7250)
}

// Typed from 00d68230
pub fn deleting_destructor_25(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00d6_7fa0)
}

// Typed from 00d68740
pub fn deleting_destructor_26(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    engine_core::typed_call!(crate::havok::FAMILY,0x00d6_8350,crate::havok::springs_and_storage::hkptoicontactpointviewer_scene::the_destructor_removes_each_item_and_runs_the_base_destructor(e,this));
    release_storage(e, this, flags)
}

// Typed from 00d68910
pub fn deleting_destructor_27(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00de_2a40)
}

// Typed from 00d691d0
pub fn deleting_destructor_28(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    typed_call!(
        crate::havok::FAMILY,
        0x00d6_90d0,
        crate::havok::data_containers::hkp_convex_radius_viewer_destruct(e, crate::word_as(this))
    );
    release_storage(e, this, flags)
}

// Typed from 00d69af0
pub fn hkpconstraintviewer_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00d6_9920)
}

// Typed from 00d6a1f0
pub fn deleting_destructor_29(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    typed_call!(FAMILY, 0x00d6_a0a0, viewers::viewer_destruct(e, this));
    release_storage(e, this, flags)
}

// Typed from 00d6a8b0
pub fn hkpmidphaseviewer_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00d6_a750)
}

// Typed from 00d6ada0
pub fn hkpbroadphaseviewer_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00d6_ac40)
}

// Typed from 00d7f060
pub fn hkgpconvexhull_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00d7_6940)
}

// Typed from 00d88000
pub fn hkpconstraintcollisionfilter_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u8,
) -> Ptr {
    typed_call!(
        FAMILY,
        0x00d8_7bf0,
        super::lifecycle::hkpconstraintcollisionfilter_destruct(e, this)
    );
    release_storage(e, this, flags)
}

// Typed from 00d97100
pub fn hkpbroadphase_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    typed_call!(
        crate::havok::FAMILY,
        0x00d9_70c0,
        crate::havok::methods::hkp_broad_phase_destruct(e, crate::word_as(this))
    );
    release_storage(e, this, flags)
}

// Typed from 00d9ee20
pub fn deleting_destructor_30(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00d0_b0d0)
}

// Typed from 00d9fc70
pub fn deleting_destructor_31(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    typed_call!(
        crate::havok::FAMILY,
        0x00d9_fb30,
        crate::havok::fields::install_vtable_8(e, crate::word_as(this))
    );
    release_storage(e, this, flags)
}

// Typed from 00da0860
pub fn hklocalframeclass_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00df_67d0)
}

// Typed from 00da2d70
pub fn deleting_destructor_32(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00da_2930)
}

// Typed from 00da33d0
pub fn hkbsdsocket_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00da_3080)
}

// Typed from 00dba580
pub fn hkversionpatchmanager_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00db_85e0)
}

// Typed from 00dbc640
pub fn hkdataobjectnative_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00db_b3f0)
}

// Typed from 00dbd7f0
pub fn hkbinarypackfilewriter_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    typed_call!(
        FAMILY,
        0x00db_c6e0,
        super::lifecycle::destroy_binary_packfile_writer(e, this)
    );
    release_storage(e, this, flags)
}

// Typed from 00dbe760
pub fn hkpackfilewriter_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00db_df60)
}

// Typed from 00dc0f80
pub fn hknativepackfileutils_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00dc_0f20)
}

// Typed from 00dc9a20
pub fn hkdataobjectdict_deleting_destructor_1(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    typed_call!(
        FAMILY,
        0x00dc_96a0,
        hkdataobjectdict_e::hk_data_object_dict_destruct(e, this)
    );
    release_storage(e, this, flags)
}

// Typed from 00dca190
pub fn hkdataobjectdict_deleting_destructor_2(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    typed_call!(
        FAMILY,
        0x00dc_a0f0,
        hkdataobjectdict_j::pointer_array_destruct(e, this.addr())
    );
    release_storage(e, this, flags)
}

// Typed from 00dca720
pub fn hkdataobjectdict_deleting_destructor_3(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00dc_a6b0)
}

// Typed from 00dcb960
pub fn hkdataobjectdict_deleting_destructor_4(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00dc_b890)
}

// Typed from 00dcbf90
pub fn hkdataobjectdict_deleting_destructor_5(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    typed_call!(
        FAMILY,
        0x00dc_8080,
        hkdataobjectdict_k::hk_data_world_dict_destruct(e, this)
    );
    release_storage(e, this, flags)
}

// Typed from 00dcc100
pub fn hkdataobjectdict_deleting_destructor_6(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00dc_bfc0)
}

// Typed from 00dcca30
pub fn hkistream_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    typed_call!(
        crate::havok::FAMILY,
        0x00dc_c160,
        crate::havok::methods::hk_istream_destruct(e, crate::word_as(this))
    );
    release_storage(e, this, flags)
}

// Typed from 00dcd480
pub fn deleting_destructor_33(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    typed_call!(
        crate::havok::FAMILY,
        0x00d4_bd60,
        crate::havok::methods::hk_array_install_table_and_call(e, crate::word_as(this))
    );
    release_storage(e, this, flags)
}

// Typed from 00dce9e0
pub fn hkpsavecontactpointsutil_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00e0_5d10)
}

// Typed from 00dd0630
pub fn hkpconstraintchaininstance_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00dd_05c0)
}

// Typed from 00dd55a0
pub fn deleting_destructor_34(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    typed_call!(
        FAMILY,
        0x00dd_51d0,
        super::lifecycle::hk_base_object_install_table(e, this.addr())
    );
    release_storage(e, this, flags)
}

// Typed from 00dd5de0
pub fn hkpmoppcachedshapemediator_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    typed_call!(
        crate::havok::FAMILY,
        0x00dd_5d90,
        crate::havok::methods::hkpmoppcachedshapemediator_destruct(e, crate::word_as(this))
    );
    release_storage(e, this, flags)
}

// Typed from 00dd9210
pub fn deleting_destructor_35(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    typed_call!(
        crate::havok::FAMILY,
        0x00dd_91f0,
        crate::havok::methods::hk_i_archive_destruct(e, crate::word_as(this))
    );
    release_storage(e, this, flags)
}

// Typed from 00dd9580
pub fn hkprocessfactory_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    typed_call!(
        crate::havok::FAMILY,
        0x00dd_94c0,
        crate::havok::data_containers::hk_process_factory_destructor(e, crate::word_as(this))
    );
    release_storage(e, this, flags)
}

// Typed from 00dda660
pub fn deleting_destructor_36(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    typed_call!(
        crate::havok::FAMILY,
        0x00dd_9d20,
        crate::havok::methods::hk_base_object_destruct_2(e, crate::word_as(this))
    );
    release_storage(e, this, flags)
}

// Typed from 00ddabb0
pub fn deleting_destructor_37(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    typed_call!(
        FAMILY,
        0x00d6_0590,
        super::lifecycle::hk_oarchive_destructor(e, this)
    );
    release_storage(e, this, flags)
}

// Typed from 00ddbed0
pub fn deleting_destructor_38(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00dd_b670)
}

// Typed from 00ddc840
pub fn hkstatisticsprocess_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00dd_c0b0)
}

// Typed from 00ddcc10
pub fn deleting_destructor_39(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    typed_call!(
        FAMILY,
        0x00dd_cb50,
        super::lifecycle::hk_debug_display_process_dtor(e, this)
    );
    release_storage(e, this, flags)
}

// Typed from 00ddcd70
pub fn deleting_destructor_40(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    typed_call!(
        crate::havok::FAMILY,
        0x00dd_cc60,
        crate::havok::methods::hkpworldviewerbase_destruct(e, crate::word_as(this))
    );
    release_storage(e, this, flags)
}

// Typed from 00ddfb40
pub fn hkstreamstatisticscollector_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u8,
) -> Ptr {
    destroy(e, this, flags, 0x00dd_f240)
}

// Typed from 00deef10
pub fn hkppointtopathconstraintdata_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u8,
) -> Ptr {
    typed_call!(
        crate::havok::FAMILY,
        0x00de_e7d0,
        crate::havok::methods::point_to_path_destruct(e, crate::word_as(this))
    );
    release_storage(e, this, flags)
}

// Typed from 00def500
pub fn deleting_destructor_41(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00de_f160)
}

// Typed from 00dfb7b0
pub fn hkawaveletcompressedanimationclass_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u8,
) -> Ptr {
    destroy(e, this, flags, 0x00df_b720)
}

// Typed from 00dfb8e0
pub fn hkasplinecompressedanimationclass_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u8,
) -> Ptr {
    typed_call!(
        FAMILY,
        0x00e3_45a0,
        super::geometry_vectors::hka_spline_compressed_animation_destructor(e, this)
    );
    release_storage(e, this, flags)
}

// Typed from 00dfbd40
pub fn deleting_destructor_42(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    typed_call!(
        FAMILY,
        0x00e3_60f0,
        contacts::reject_chassis_listener_destruct(e, this)
    );
    release_storage(e, this, flags)
}

// Typed from 00dfbd80
pub fn hkpvehiclelinearcastwheelcollideclass_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u8,
) -> Ptr {
    destroy(e, this, flags, 0x00e3_6b80)
}

// Typed from 00dfbe50
pub fn hkpvehicleinstanceclass_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    typed_call!(
        FAMILY,
        0x00e3_8bf0,
        super::vehicle_meshes::hkp_vehicle_instance_destructor(e, this)
    );
    release_storage(e, this, flags)
}

// Typed from 00dfbff0
pub fn hkpvehicledefaultsuspensionclass_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u8,
) -> Ptr {
    destroy(e, this, flags, 0x00df_bf70)
}

// Typed from 00dfc1e0
pub fn hkpvehicledataclass_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00df_c150)
}

// Typed from 00dfc330
pub fn hkptyremarksinfoclass_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00e3_a360)
}

// Typed from 00dfc490
pub fn hkpserializeddisplayrbtransformsclass_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u8,
) -> Ptr {
    destroy(e, this, flags, 0x00e3_a3d0)
}

// Typed from 00dfc540
pub fn hkppoweredchainmapperclass_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00e3_ad80)
}

// Typed from 00dfd080
pub fn deleting_destructor_43(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00df_cfd0)
}

// Typed from 00dfd8d0
pub fn hkxnodeclass_deleting_destructor_1(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    typed_call!(
        FAMILY,
        0x00e3_eaa0,
        super::vehicle_meshes::hkx_attribute_holder_destructor(e, this)
    );
    release_storage(e, this, flags)
}

// Typed from 00dfd900
pub fn hkxnodeclass_deleting_destructor_2(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00e3_ed80)
}

// Typed from 00dfd9e0
pub fn hkxmaterialclass_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00e3_f110)
}

// Typed from 00dfdc10
pub fn hkxsparselyanimatedenumclass_deleting_destructor_1(
    e: &mut Engine,
    this: Ptr,
    flags: u8,
) -> Ptr {
    destroy(e, this, flags, 0x00df_db90)
}

// Typed from 00dfdcf0
pub fn hkxsparselyanimatedenumclass_deleting_destructor_2(
    e: &mut Engine,
    this: Ptr,
    flags: u8,
) -> Ptr {
    typed_call!(
        crate::havok::FAMILY,
        0x00df_dc40,
        crate::havok::data_containers::hkx_enum_destructor(e, crate::word_as(this))
    );
    release_storage(e, this, flags)
}

// Typed from 00dfe050
pub fn hkmonitorstreamanalyzerclass_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u8,
) -> Ptr {
    typed_call!(
        crate::havok::FAMILY,
        0x00df_dfe0,
        crate::havok::data_containers::hk_monitor_stream_color_table_destruct(
            e,
            crate::word_as(this)
        )
    );
    release_storage(e, this, flags)
}

// Typed from 00dfe3e0
pub fn hkainterleaveduncompressedanimationclass_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u8,
) -> Ptr {
    destroy(e, this, flags, 0x00df_e360)
}

// Typed from 00dfe4b0
pub fn hkafootstepanalysisinfoclass_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u8,
) -> Ptr {
    destroy(e, this, flags, 0x00e4_0fd0)
}

// Typed from 00dfe6b0
pub fn hkaanimationpreviewcolorclass_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u8,
) -> Ptr {
    destroy(e, this, flags, 0x00e4_1e20)
}

// Typed from 00dfe940
pub fn hkaanimationcontainerclass_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00df_e720)
}

// Typed from 00dfea70
pub fn hkaanimationbindingclass_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00df_e9e0)
}

// Typed from 00dfeb10
pub fn hkpvehicleraycastwheelcollideclass_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u8,
) -> Ptr {
    destroy(e, this, flags, 0x00e4_1fc0)
}

// Typed from 00dfeb80
pub fn hkpvehicleraycastbatchingmanagerclass_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u8,
) -> Ptr {
    destroy(e, this, flags, 0x00e4_2740)
}

// Typed from 00dfedb0
pub fn hkpvehicledefaulttransmissionclass_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u8,
) -> Ptr {
    destroy(e, this, flags, 0x00df_ed30)
}

// Typed from 00dff080
pub fn hkpserializeddisplaymarkerlistclass_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u8,
) -> Ptr {
    destroy(e, this, flags, 0x00df_f010)
}

// Typed from 00dff810
pub fn hkpdisplaybindingdataclass_deleting_destructor_1(
    e: &mut Engine,
    this: Ptr,
    flags: u8,
) -> Ptr {
    destroy(e, this, flags, 0x00df_f6a0)
}

// Typed from 00dff840
pub fn hkpdisplaybindingdataclass_deleting_destructor_2(
    e: &mut Engine,
    this: Ptr,
    flags: u8,
) -> Ptr {
    destroy(e, this, flags, 0x00df_f730)
}

// Typed from 00dff930
pub fn hkpdisableentitycollisionfilterclass_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u8,
) -> Ptr {
    destroy(e, this, flags, 0x00e4_6900)
}

// Typed from 00dffb00
pub fn hkpconstrainedsystemfilterclass_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u8,
) -> Ptr {
    typed_call!(
        crate::havok::FAMILY,
        0x00e4_6b80,
        crate::havok::methods::hkpconstrainedsystemfilterclass_destruct(e, crate::word_as(this))
    );
    release_storage(e, this, flags)
}

// Typed from 00dffd50
pub fn hkpconvexpiecestreamdataclass_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u8,
) -> Ptr {
    typed_call!(
        FAMILY,
        0x00df_fca0,
        super::vehicle_meshes::destroy_convex_piece_stream_data(e, this)
    );
    release_storage(e, this, flags)
}

// Typed from 00e00070
pub fn hkplinearparametriccurveclass_deleting_destructor_1(
    e: &mut Engine,
    this: Ptr,
    flags: u8,
) -> Ptr {
    destroy(e, this, flags, 0x00e0_0000)
}

// Typed from 00e008e0
pub fn hkpshapeinfoclass_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00e0_0830)
}

// Typed from 00e00990
pub fn hkplinearparametriccurveclass_deleting_destructor_2(
    e: &mut Engine,
    this: Ptr,
    flags: u8,
) -> Ptr {
    destroy(e, this, flags, 0x00e4_8740)
}

// Typed from 00e00c40
pub fn deleting_destructor_44(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    typed_call!(
        FAMILY,
        0x00e4_8a80,
        super::lifecycle::install_table_3(e, this)
    );
    release_storage(e, this, flags)
}

// Typed from 00e00e40
pub fn hkpconvexverticesconnectivityclass_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u8,
) -> Ptr {
    typed_call!(
        FAMILY,
        0x00e0_0dd0,
        super::vehicle_meshes::hkpconvexverticesconnectivityclass_destruct(e, this)
    );
    release_storage(e, this, flags)
}

// Typed from 00e01010
pub fn hkplinearparametriccurveclass_deleting_destructor_3(
    e: &mut Engine,
    this: Ptr,
    flags: u8,
) -> Ptr {
    typed_call!(FAMILY, 0x00e4_90d0, super::lifecycle::destruct_5(e, this));
    release_storage(e, this, flags)
}

// Typed from 00e012f0
pub fn deleting_destructor_45(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00e4_9f40)
}

// Typed from 00e014d0
pub fn hkmemorymeshshapeclass_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00e4_a460)
}

// Typed from 00e017a0
pub fn hkxtextureinplaceclass_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    typed_call!(
        crate::havok::FAMILY,
        0x00e0_1750,
        crate::havok::methods::hkx_texture_inplace_destruct(e, crate::word_as(this))
    );
    release_storage(e, this, flags)
}

// Typed from 00e019a0
pub fn hkxsparselyanimatedstringclass_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u8,
) -> Ptr {
    typed_call!(
        FAMILY,
        0x00e0_1900,
        super::vehicle_meshes::hkx_sparsely_animated_string_destructor(e, this)
    );
    release_storage(e, this, flags)
}

// Typed from 00e01ac0
pub fn hkxsparselyanimatedboolclass_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u8,
) -> Ptr {
    destroy(e, this, flags, 0x00e0_1a50)
}

// Typed from 00e01be0
pub fn hkxskinbindingclass_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    typed_call!(
        FAMILY,
        0x00e0_1b30,
        super::vehicle_meshes::hkx_skin_binding_destructor(e, this)
    );
    release_storage(e, this, flags)
}

// Typed from 00e01ca0
pub fn hkxsceneclass_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00e4_a750)
}

// Typed from 00e01dd0
pub fn hkxnodeselectionsetclass_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00e0_1d40)
}

// Typed from 00e02090
pub fn hkplinearparametriccurveclass_deleting_destructor_4(
    e: &mut Engine,
    this: Ptr,
    flags: u8,
) -> Ptr {
    destroy(e, this, flags, 0x00e0_1f70)
}

// Typed from 00e02230
pub fn hkplinearparametriccurveclass_deleting_destructor_5(
    e: &mut Engine,
    this: Ptr,
    flags: u8,
) -> Ptr {
    typed_call!(
        FAMILY,
        0x00e0_21d0,
        super::vehicle_meshes::hkx_material_shader_destructor(e, this)
    );
    release_storage(e, this, flags)
}

// Typed from 00e02430
pub fn hkplinearparametriccurveclass_deleting_destructor_6(
    e: &mut Engine,
    this: Ptr,
    flags: u8,
) -> Ptr {
    destroy(e, this, flags, 0x00e0_23c0)
}

// Typed from 00e02e40
pub fn hkplatformobjectwriter_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00e0_2c70)
}

// Typed from 00e049d0
pub fn hkobjectcopier_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    typed_call!(
        crate::havok::FAMILY,
        0x00e0_3160,
        crate::havok::fields::hk_object_copier_destructor(e, crate::word_as(this))
    );
    release_storage(e, this, flags)
}

// Typed from 00e05090
pub fn hkplinearparametriccurveclass_deleting_destructor_7(
    e: &mut Engine,
    this: Ptr,
    flags: u8,
) -> Ptr {
    typed_call!(
        FAMILY,
        0x00e0_4f80,
        super::vehicle_meshes::hk_object_resource_destructor(e, this)
    );
    release_storage(e, this, flags)
}

// Typed from 00e05970
pub fn hkplinearparametriccurveclass_deleting_destructor_8(
    e: &mut Engine,
    this: Ptr,
    flags: u8,
) -> Ptr {
    destroy(e, this, flags, 0x00e0_57c0)
}

// Typed from 00e05bf0
pub fn hkmemorystreamreader_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    typed_call!(
        crate::havok::FAMILY,
        0x00e0_5bb0,
        crate::havok::methods::hk_memory_stream_reader_destructor(e, crate::word_as(this))
    );
    release_storage(e, this, flags)
}

// Typed from 00e066c0
pub fn hkpmoppcodegenerator_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    typed_call!(
        crate::havok::FAMILY,
        0x00e0_6650,
        crate::havok::methods::hkp_mopp_code_generator_destructor(e, crate::word_as(this))
    );
    release_storage(e, this, flags)
}

// Typed from 00e09640
pub fn hkplinearparametriccurveclass_deleting_destructor_9(
    e: &mut Engine,
    this: Ptr,
    flags: u8,
) -> Ptr {
    typed_call!(
        crate::havok::FAMILY,
        0x00e0_9450,
        crate::havok::methods::hkp_mopp_default_assembler_destruct(e, crate::word_as(this))
    );
    release_storage(e, this, flags)
}

// Typed from 00e0ac80
pub fn deleting_destructor_46(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    typed_call!(
        crate::havok::FAMILY,
        0x00e0_9bd0,
        crate::havok::fields::hkpmoppdefaultsplitter_write_vtable_base(e, crate::word_as(this))
    );
    release_storage(e, this, flags)
}

// Typed from 00e24f70
pub fn hkgpmesh_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00e1_8a50)
}

// Typed from 00e2f210
pub fn hkresourcehandle_deleting_destructor_1(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00e2_ea40)
}

// Typed from 00e2f240
pub fn hkresourcehandle_deleting_destructor_2(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00e2_ec00)
}

// Typed from 00e34920
pub fn hkplinearparametriccurveclass_deleting_destructor_10(
    e: &mut Engine,
    this: Ptr,
    flags: u8,
) -> Ptr {
    destroy(e, this, flags, 0x00e3_4820)
}

// Typed from 00e3b4a0
pub fn hkpstiffspringchaindata_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    typed_call!(
        crate::havok::FAMILY,
        0x00e3_b0a0,
        crate::havok::methods::hkpstiffspringchaindata_destruct(e, crate::word_as(this))
    );
    release_storage(e, this, flags)
}

// Typed from 00e3c210
pub fn hkppoweredchaindata_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00e3_b9a0)
}

// Typed from 00e3deb0
pub fn deleting_destructor_47(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00e3_dc50)
}

// Typed from 00e3e7b0
pub fn hkxvertexbuffer_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00e3_e760)
}

// Typed from 00e3f8a0
pub fn hkxenvironment_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    typed_call!(
        FAMILY,
        0x00e3_f820,
        super::vehicle_meshes::hkx_environment_destructor(e, this)
    );
    release_storage(e, this, flags)
}

// Typed from 00e41050
pub fn hkplinearparametriccurveclass_deleting_destructor_11(
    e: &mut Engine,
    this: Ptr,
    flags: u8,
) -> Ptr {
    destroy(e, this, flags, 0x00e4_0cb0)
}

// Typed from 00e450c0
pub fn hkpprojectilegun_deleting_destructor_1(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00e4_4e70)
}

// Typed from 00e450f0
pub fn hkpprojectilegun_deleting_destructor_2(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    typed_call!(
        FAMILY,
        0x00e4_5040,
        super::vehicle_meshes::hkp_projectile_gun_destructor(e, this)
    );
    release_storage(e, this, flags)
}

// Typed from 00e46750
pub fn hkplinearparametriccurveclass_deleting_destructor_12(
    e: &mut Engine,
    this: Ptr,
    flags: u8,
) -> Ptr {
    destroy(e, this, flags, 0x00e4_66e0)
}

// Typed from 00e473c0
pub fn hkpmountedballgun_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00e4_7020)
}

// Typed from 00e4ae20
pub fn hkxmesh_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00e4_ad10)
}

// Typed from 00e4af10
pub fn hkxmaterialshaderset_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    destroy(e, this, flags, 0x00e4_ae90)
}

// Typed from 00ca4510
pub fn delete_from_secondary_base_1(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    from_secondary_base(e, this, flags, 0x10, 0x00ca_4a90)
}

// Typed from 00cbfc00
pub fn delete_from_secondary_base_2(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0x10;
    let object = this.addr().wrapping_sub(OFFSET);
    typed_call!(crate::havok::FAMILY, 0x00df_f470, crate::havok::methods::delete_six_interface_object(e, crate::word_as(object), crate::word_as(flags)); words object, flags).addr()
}

// Typed from 00cd28a0
pub fn delete_from_secondary_base_3(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0x58;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00cd_2900,
        deleting_destructor_3(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00cd28b0
pub fn delete_from_secondary_base_4(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0x5c;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00cd_2900,
        deleting_destructor_3(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00cd28c0
pub fn delete_from_secondary_base_5(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0x60;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00cd_2900,
        deleting_destructor_3(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00cd28d0
pub fn delete_from_secondary_base_6(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0x64;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00cd_2900,
        deleting_destructor_3(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00cd28e0
pub fn delete_from_secondary_base_7(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0x8;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00cd_2900,
        deleting_destructor_3(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00cd28f0
pub fn delete_from_secondary_base_8(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0x68;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00cd_2900,
        deleting_destructor_3(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00cf5820
pub fn delete_from_secondary_base_9(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0x10;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00cf_5890,
        deleting_destructor_4(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00d0a1d0
pub fn delete_from_secondary_base_10(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0x4;
    let object = this.addr().wrapping_sub(OFFSET);
    typed_call!(crate::havok::FAMILY, 0x00d0_a1a0, crate::havok::methods::construct_4(e, crate::word_as(object), crate::word_as(flags)); words object, flags).addr()
}

// Typed from 00d0a200
pub fn delete_from_secondary_base_11(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0x14;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00d0_a240,
        deleting_destructor_8(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00d0a210
pub fn delete_from_secondary_base_12(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0x18;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00d0_a240,
        deleting_destructor_8(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00d0a220
pub fn delete_from_secondary_base_13(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0x1c;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00d0_a240,
        deleting_destructor_8(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00d0a230
pub fn delete_from_secondary_base_14(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0x20;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00d0_a240,
        deleting_destructor_8(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00d0ada0
pub fn delete_from_secondary_base_15(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0x14;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00d0_adc0,
        deleting_destructor_9(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00d0adb0
pub fn delete_from_secondary_base_16(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0x18;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00d0_adc0,
        deleting_destructor_9(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00d0b1c0
pub fn delete_from_secondary_base_17(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    from_secondary_base(e, this, flags, 0x8, 0x00d0_b1e0)
}

// Typed from 00d0b1d0
pub fn delete_from_secondary_base_18(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    from_secondary_base(e, this, flags, 0xc, 0x00d0_b1e0)
}

// Typed from 00d0bbc0
pub fn delete_from_secondary_base_19(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0x8;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00d0_bbf0,
        deleting_destructor_10(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00d0bbd0
pub fn delete_from_secondary_base_20(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0xc;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00d0_bbf0,
        deleting_destructor_10(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00d0bbe0
pub fn delete_from_secondary_base_21(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0x10;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00d0_bbf0,
        deleting_destructor_10(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00d26870
pub fn delete_from_secondary_base_22(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0x10;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00d2_6880,
        deleting_destructor_11(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00d4ad50
pub fn hkpstorageextendedmeshshape_delete_from_secondary_base(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> u32 {
    const OFFSET: u32 = 0x10;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00d4_aec0,
        hkpstorageextendedmeshshape_deleting_destructor_2(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00d4bdf0
pub fn delete_from_secondary_base_23(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0x10;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00d4_be00,
        deleting_destructor_12(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00d57110
pub fn delete_from_secondary_base_24(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0x10;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00d5_7120,
        deleting_destructor_14(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00d5e840
pub fn delete_from_secondary_base_25(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0x14;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00d5_e850,
        deleting_destructor_15(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00d61220
pub fn delete_from_secondary_base_26(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0xc;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00d6_1260,
        deleting_destructor_16(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00d61230
pub fn delete_from_secondary_base_27(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0x8;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00d6_1260,
        deleting_destructor_16(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00d62e90
pub fn hkpweldingviewer_delete_from_secondary_base_1(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0x20;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00d6_2ec0,
        hkpweldingviewer_deleting_destructor(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00d62ea0
pub fn hkpweldingviewer_delete_from_secondary_base_2(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0x8;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00d6_2ec0,
        hkpweldingviewer_deleting_destructor(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00d62eb0
pub fn hkpweldingviewer_delete_from_secondary_base_3(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0x28;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00d6_2ec0,
        hkpweldingviewer_deleting_destructor(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00d63230
pub fn delete_from_secondary_base_28(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0x8;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00d6_3250,
        deleting_destructor_17(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00d63240
pub fn delete_from_secondary_base_29(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0x20;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00d6_3250,
        deleting_destructor_17(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00d63430
pub fn delete_from_secondary_base_30(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0x20;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00d6_3450,
        deleting_destructor_18(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00d63440
pub fn delete_from_secondary_base_31(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0x8;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00d6_3450,
        deleting_destructor_18(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00d63dd0
pub fn delete_from_secondary_base_32(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0x20;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00d6_3e10,
        deleting_destructor_19(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00d63de0
pub fn delete_from_secondary_base_33(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0x8;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00d6_3e10,
        deleting_destructor_19(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00d63df0
pub fn delete_from_secondary_base_34(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0x28;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00d6_3e10,
        deleting_destructor_19(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00d63e00
pub fn delete_from_secondary_base_35(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0x2c;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00d6_3e10,
        deleting_destructor_19(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00d64980
pub fn delete_from_secondary_base_36(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0x8;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00d6_49c0,
        deleting_destructor_20(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00d64990
pub fn delete_from_secondary_base_37(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0x28;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00d6_49c0,
        deleting_destructor_20(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00d649a0
pub fn delete_from_secondary_base_38(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0x2c;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00d6_49c0,
        deleting_destructor_20(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00d649b0
pub fn delete_from_secondary_base_39(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0x20;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00d6_49c0,
        deleting_destructor_20(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00d651f0
pub fn hkpsimulationislandviewer_delete_from_secondary_base_1(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> u32 {
    const OFFSET: u32 = 0x20;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00d6_5220,
        hkpsimulationislandviewer_deleting_destructor(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00d65200
pub fn hkpsimulationislandviewer_delete_from_secondary_base_2(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> u32 {
    const OFFSET: u32 = 0x8;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00d6_5220,
        hkpsimulationislandviewer_deleting_destructor(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00d65210
pub fn hkpsimulationislandviewer_delete_from_secondary_base_3(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> u32 {
    const OFFSET: u32 = 0x28;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00d6_5220,
        hkpsimulationislandviewer_deleting_destructor(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00d661e0
pub fn delete_from_secondary_base_40(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0x20;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00d6_6220,
        deleting_destructor_21(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00d661f0
pub fn delete_from_secondary_base_41(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0x8;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00d6_6220,
        deleting_destructor_21(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00d66200
pub fn delete_from_secondary_base_42(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0x28;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00d6_6220,
        deleting_destructor_21(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00d66210
pub fn delete_from_secondary_base_43(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0x2c;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00d6_6220,
        deleting_destructor_21(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00d66b20
pub fn delete_from_secondary_base_44(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0x20;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00d6_6b60,
        deleting_destructor_22(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00d66b30
pub fn delete_from_secondary_base_45(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0x8;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00d6_6b60,
        deleting_destructor_22(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00d66b40
pub fn delete_from_secondary_base_46(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0x28;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00d6_6b60,
        deleting_destructor_22(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00d66b50
pub fn delete_from_secondary_base_47(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0x2c;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00d6_6b60,
        deleting_destructor_22(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00d66ee0
pub fn delete_from_secondary_base_48(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0x20;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00d6_6f00,
        deleting_destructor_23(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00d66ef0
pub fn delete_from_secondary_base_49(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0x8;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00d6_6f00,
        deleting_destructor_23(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00d678f0
pub fn delete_from_secondary_base_50(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0x2c;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00d6_7930,
        deleting_destructor_24(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00d67900
pub fn delete_from_secondary_base_51(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0x20;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00d6_7930,
        deleting_destructor_24(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00d67910
pub fn delete_from_secondary_base_52(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0x8;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00d6_7930,
        deleting_destructor_24(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00d67920
pub fn delete_from_secondary_base_53(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0x28;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00d6_7930,
        deleting_destructor_24(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00d681e0
pub fn delete_from_secondary_base_54(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0x20;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00d6_8230,
        deleting_destructor_25(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00d681f0
pub fn delete_from_secondary_base_55(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0x8;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00d6_8230,
        deleting_destructor_25(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00d68200
pub fn delete_from_secondary_base_56(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0x28;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00d6_8230,
        deleting_destructor_25(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00d68210
pub fn delete_from_secondary_base_57(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0x2c;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00d6_8230,
        deleting_destructor_25(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00d68220
pub fn delete_from_secondary_base_58(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0x30;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00d6_8230,
        deleting_destructor_25(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00d68710
pub fn hkptoicontactpointviewer_delete_from_secondary_base_1(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> u32 {
    const OFFSET: u32 = 0x20;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00d6_8740,
        deleting_destructor_26(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00d68720
pub fn hkptoicontactpointviewer_delete_from_secondary_base_2(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> u32 {
    const OFFSET: u32 = 0x8;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00d6_8740,
        deleting_destructor_26(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00d68730
pub fn delete_from_secondary_base_59(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0x28;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00d6_8740,
        deleting_destructor_26(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00d68830
pub fn delete_from_secondary_base_60(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0x8;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00d6_8910,
        deleting_destructor_27(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00d68900
pub fn delete_from_secondary_base_61(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0x20;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00d6_8910,
        deleting_destructor_27(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00d69190
pub fn delete_from_secondary_base_62(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0x20;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00d6_91d0,
        deleting_destructor_28(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00d691a0
pub fn delete_from_secondary_base_63(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0x8;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00d6_91d0,
        deleting_destructor_28(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00d691b0
pub fn delete_from_secondary_base_64(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0x28;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00d6_91d0,
        deleting_destructor_28(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00d691c0
pub fn delete_from_secondary_base_65(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0x2c;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00d6_91d0,
        deleting_destructor_28(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00d69ac0
pub fn hkpconstraintviewer_delete_from_secondary_base_1(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> u32 {
    const OFFSET: u32 = 0x20;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00d6_9af0,
        hkpconstraintviewer_deleting_destructor(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00d69ad0
pub fn hkpconstraintviewer_delete_from_secondary_base_2(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> u32 {
    const OFFSET: u32 = 0x8;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00d6_9af0,
        hkpconstraintviewer_deleting_destructor(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00d69ae0
pub fn hkpconstraintviewer_delete_from_secondary_base_3(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> u32 {
    const OFFSET: u32 = 0x28;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00d6_9af0,
        hkpconstraintviewer_deleting_destructor(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00d6a1b0
pub fn delete_from_secondary_base_66(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0x8;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00d6_a1f0,
        deleting_destructor_29(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00d6a1c0
pub fn delete_from_secondary_base_67(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0x28;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00d6_a1f0,
        deleting_destructor_29(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00d6a1d0
pub fn delete_from_secondary_base_68(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0x2c;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00d6_a1f0,
        deleting_destructor_29(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00d6a1e0
pub fn delete_from_secondary_base_69(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0x20;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00d6_a1f0,
        deleting_destructor_29(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00d6a880
pub fn hkpmidphaseviewer_delete_from_secondary_base_1(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> u32 {
    const OFFSET: u32 = 0x20;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00d6_a8b0,
        hkpmidphaseviewer_deleting_destructor(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00d6a890
pub fn hkpmidphaseviewer_delete_from_secondary_base_2(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> u32 {
    const OFFSET: u32 = 0x8;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00d6_a8b0,
        hkpmidphaseviewer_deleting_destructor(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00d6a8a0
pub fn hkpmidphaseviewer_delete_from_secondary_base_3(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> u32 {
    const OFFSET: u32 = 0x28;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00d6_a8b0,
        hkpmidphaseviewer_deleting_destructor(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00d6ad70
pub fn hkpbroadphaseviewer_delete_from_secondary_base_1(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> u32 {
    const OFFSET: u32 = 0x20;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00d6_ada0,
        hkpbroadphaseviewer_deleting_destructor(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00d6ad80
pub fn hkpbroadphaseviewer_delete_from_secondary_base_2(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> u32 {
    const OFFSET: u32 = 0x8;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00d6_ada0,
        hkpbroadphaseviewer_deleting_destructor(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00d6ad90
pub fn hkpbroadphaseviewer_delete_from_secondary_base_3(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> u32 {
    const OFFSET: u32 = 0x28;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00d6_ada0,
        hkpbroadphaseviewer_deleting_destructor(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00d87fc0
pub fn hkpconstraintcollisionfilter_delete_from_secondary_base_1(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> u32 {
    const OFFSET: u32 = 0x14;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00d8_8000,
        hkpconstraintcollisionfilter_deleting_destructor(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00d87fd0
pub fn hkpconstraintcollisionfilter_delete_from_secondary_base_2(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> u32 {
    const OFFSET: u32 = 0x8;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00d8_8000,
        hkpconstraintcollisionfilter_deleting_destructor(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00d87fe0
pub fn hkpconstraintcollisionfilter_delete_from_secondary_base_3(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> u32 {
    const OFFSET: u32 = 0xc;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00d8_8000,
        hkpconstraintcollisionfilter_deleting_destructor(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00d87ff0
pub fn hkpconstraintcollisionfilter_delete_from_secondary_base_4(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> u32 {
    const OFFSET: u32 = 0x10;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00d8_8000,
        hkpconstraintcollisionfilter_deleting_destructor(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00d88030
pub fn delete_from_secondary_base_70(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0x40;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00d8_8000,
        hkpconstraintcollisionfilter_deleting_destructor(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00d9ee10
pub fn delete_from_secondary_base_71(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0x8;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00d9_ee20,
        deleting_destructor_30(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00dcd470
pub fn delete_from_secondary_base_72(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0x10;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00dc_d480,
        deleting_destructor_33(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00dda650
pub fn delete_from_secondary_base_73(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0x8;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00dd_a660,
        deleting_destructor_36(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00ddbec0
pub fn delete_from_secondary_base_74(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0x8;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00dd_bed0,
        deleting_destructor_38(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00ddc830
pub fn hkstatisticsprocess_delete_from_secondary_base(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> u32 {
    const OFFSET: u32 = 0x8;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00dd_c840,
        hkstatisticsprocess_deleting_destructor(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00ddcbf0
pub fn delete_from_secondary_base_75(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0x20;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00dd_cc10,
        deleting_destructor_39(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00ddcc00
pub fn delete_from_secondary_base_76(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0x8;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00dd_cc10,
        deleting_destructor_39(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00ddcd50
pub fn delete_from_secondary_base_77(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0x20;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00dd_cd70,
        deleting_destructor_40(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00ddcd60
pub fn delete_from_secondary_base_78(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0x8;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00dd_cd70,
        deleting_destructor_40(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00de3040
pub fn delete_from_secondary_base_79(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0x28;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00d6_8910,
        deleting_destructor_27(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00def4c0
pub fn delete_from_secondary_base_80(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0x8;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00de_f500,
        deleting_destructor_41(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00def4d0
pub fn delete_from_secondary_base_81(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0xc;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00de_f500,
        deleting_destructor_41(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00def4e0
pub fn delete_from_secondary_base_82(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0x10;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00de_f500,
        deleting_destructor_41(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00def4f0
pub fn delete_from_secondary_base_83(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0x14;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00de_f500,
        deleting_destructor_41(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00df6db0
pub fn delete_from_secondary_base_84(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0x4;
    let object = this.addr().wrapping_sub(OFFSET);
    typed_call!(
        crate::havok::FAMILY,
        0x00df_6dd0,
        crate::havok::methods::destruct_6(e, crate::word_as(object), crate::word_as(flags))
    )
}

// Typed from 00df6dc0
pub fn delete_from_secondary_base_85(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0x8;
    let object = this.addr().wrapping_sub(OFFSET);
    typed_call!(
        crate::havok::FAMILY,
        0x00df_6dd0,
        crate::havok::methods::destruct_6(e, crate::word_as(object), crate::word_as(flags))
    )
}

// Typed from 00df7190
pub fn delete_from_secondary_base_86(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0x4;
    let object = this.addr().wrapping_sub(OFFSET);
    typed_call!(crate::havok::FAMILY, 0x00df_71d0, crate::havok::methods::delete_four_interface_object(e, crate::word_as(object), crate::word_as(flags)); words object, flags).addr()
}

// Typed from 00df71a0
pub fn delete_from_secondary_base_87(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0x8;
    let object = this.addr().wrapping_sub(OFFSET);
    typed_call!(crate::havok::FAMILY, 0x00df_71d0, crate::havok::methods::delete_four_interface_object(e, crate::word_as(object), crate::word_as(flags)); words object, flags).addr()
}

// Typed from 00df8930
pub fn delete_from_secondary_base_88(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0xc;
    let object = this.addr().wrapping_sub(OFFSET);
    typed_call!(crate::havok::FAMILY, 0x00df_9470, crate::havok::methods::hk_cpu_world_ray_cast_collector_destruct(e, crate::word_as(object), crate::word_as(flags)); words object, flags).addr()
}

// Typed from 00df8940
pub fn delete_from_secondary_base_89(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0x4;
    let object = this.addr().wrapping_sub(OFFSET);
    typed_call!(crate::havok::FAMILY, 0x00df_9470, crate::havok::methods::hk_cpu_world_ray_cast_collector_destruct(e, crate::word_as(object), crate::word_as(flags)); words object, flags).addr()
}

// Typed from 00df8950
pub fn delete_from_secondary_base_90(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0x8;
    let object = this.addr().wrapping_sub(OFFSET);
    typed_call!(crate::havok::FAMILY, 0x00df_9470, crate::havok::methods::hk_cpu_world_ray_cast_collector_destruct(e, crate::word_as(object), crate::word_as(flags)); words object, flags).addr()
}

// Typed from 00dff440
pub fn delete_from_secondary_base_93(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0x8;
    let object = this.addr().wrapping_sub(OFFSET);
    typed_call!(crate::havok::FAMILY, 0x00df_f470, crate::havok::methods::delete_six_interface_object(e, crate::word_as(object), crate::word_as(flags)); words object, flags).addr()
}

// Typed from 00dff450
pub fn delete_from_secondary_base_94(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0xc;
    let object = this.addr().wrapping_sub(OFFSET);
    typed_call!(crate::havok::FAMILY, 0x00df_f470, crate::havok::methods::delete_six_interface_object(e, crate::word_as(object), crate::word_as(flags)); words object, flags).addr()
}

// Typed from 00dff960
pub fn hkpdisableentitycollisionfilter_delete_from_secondary_base_1(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> u32 {
    const OFFSET: u32 = 0x8;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00df_f930,
        hkpdisableentitycollisionfilterclass_deleting_destructor(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00dff970
pub fn hkpdisableentitycollisionfilterclass_delete_from_secondary_base(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> u32 {
    const OFFSET: u32 = 0xc;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00df_f930,
        hkpdisableentitycollisionfilterclass_deleting_destructor(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00dff980
pub fn hkpdisableentitycollisionfilter_delete_from_secondary_base_2(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> u32 {
    const OFFSET: u32 = 0x10;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00df_f930,
        hkpdisableentitycollisionfilterclass_deleting_destructor(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00dff990
pub fn delete_from_secondary_base_95(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0x30;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00df_f930,
        hkpdisableentitycollisionfilterclass_deleting_destructor(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00dff9a0
pub fn delete_from_secondary_base_96(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0x14;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00df_f930,
        hkpdisableentitycollisionfilterclass_deleting_destructor(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00dfbd70
pub fn delete_from_secondary_base_91(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const OFFSET: u32 = 0x8;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00df_bd40,
        deleting_destructor_42(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
}

// Typed from 00dfcfc0
pub fn delete_from_secondary_base_92(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    const OFFSET: u32 = 0x10;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00df_d080,
        deleting_destructor_43(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
}

// Typed from 00dffb30
pub fn hkpconstrainedsystemfilter_delete_from_secondary_base_1(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> u32 {
    const OFFSET: u32 = 0x8;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00df_fb00,
        hkpconstrainedsystemfilterclass_deleting_destructor(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00dffb40
pub fn hkpconstrainedsystemfilterclass_delete_from_secondary_base(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> u32 {
    const OFFSET: u32 = 0xc;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00df_fb00,
        hkpconstrainedsystemfilterclass_deleting_destructor(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00dffb50
pub fn hkpconstrainedsystemfilter_delete_from_secondary_base_2(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> u32 {
    const OFFSET: u32 = 0x10;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00df_fb00,
        hkpconstrainedsystemfilterclass_deleting_destructor(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00dffb60
pub fn delete_from_secondary_base_97(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0x30;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00df_fb00,
        hkpconstrainedsystemfilterclass_deleting_destructor(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00dffb70
pub fn delete_from_secondary_base_98(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0x14;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00df_fb00,
        hkpconstrainedsystemfilterclass_deleting_destructor(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00e00980
pub fn hkplinearparametriccurveclass_delete_from_secondary_base_1(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> u32 {
    const OFFSET: u32 = 0x8;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00e0_0990,
        hkplinearparametriccurveclass_deleting_destructor_2(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00e00c00
pub fn delete_from_secondary_base_99(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0x10;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00e0_0c40,
        deleting_destructor_44(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00e00c10
pub fn delete_from_secondary_base_100(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0x14;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00e0_0c40,
        deleting_destructor_44(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00e00c20
pub fn delete_from_secondary_base_101(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0x8;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00e0_0c40,
        deleting_destructor_44(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00e00c30
pub fn delete_from_secondary_base_102(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0xc;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00e0_0c40,
        deleting_destructor_44(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00e01040
pub fn hkplinearparametriccurveclass_delete_from_secondary_base_2(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> u32 {
    const OFFSET: u32 = 0x10;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00e0_1010,
        hkplinearparametriccurveclass_deleting_destructor_3(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00e012b0
pub fn delete_from_secondary_base_103(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0x8;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00e0_12f0,
        deleting_destructor_45(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00e012c0
pub fn delete_from_secondary_base_104(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0xc;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00e0_12f0,
        deleting_destructor_45(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00e012d0
pub fn delete_from_secondary_base_105(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0x10;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00e0_12f0,
        deleting_destructor_45(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00e012e0
pub fn delete_from_secondary_base_106(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0x14;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00e0_12f0,
        deleting_destructor_45(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00e3dc40
pub fn delete_from_secondary_base_107(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0x10;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00e3_deb0,
        deleting_destructor_47(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

// Typed from 00e450a0
pub fn hkpprojectilegun_delete_from_secondary_base(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    const OFFSET: u32 = 0x8;
    let object = Ptr::new(this.addr().wrapping_sub(OFFSET));
    typed_call!(
        FAMILY,
        0x00e4_50c0,
        hkpprojectilegun_deleting_destructor_1(e, object, crate::crt::low_byte(flags));
        words object, flags
    )
    .addr()
}

#[rustfmt::skip]
pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00c6_8bc0, bhk_world_cinfo_delete(Ptr,u8) -> Ptr),
        entry!(0x00c7_e970, bhkragdollcontroller_deleting_destructor(Ptr,u8) -> Ptr),
        entry!(0x00c9_9fb0, hkdebugdisplay_deleting_destructor(Ptr,u8) -> Ptr),
        entry!(0x00c9_d160, hkpentity_deleting_destructor_1(Ptr,u8) -> Ptr),
        entry!(0x00c9_d460, hkpentity_deleting_destructor_2(Ptr,u8) -> Ptr),
        entry!(0x00c9_d490, hkpentity_deleting_destructor_3(Ptr,u8) -> Ptr),
        entry!(0x00c9_e1b0, deleting_destructor_1(Ptr,u8) -> Ptr),
        entry!(0x00c9_eb00, hkpshapephantom_deleting_destructor(Ptr,u8) -> Ptr),
        entry!(0x00ca_40f0, hkpackednitristripsshape_deleting_destructor(Ptr,u8) -> Ptr),
        entry!(0x00ca_4510, delete_from_secondary_base_1(Ptr,u32) -> u32),
        entry!(0x00ca_9b10, bhkmalleableconstraint_deleting_destructor(Ptr,u8) -> Ptr),
        entry!(0x00cb_17b0, deleting_destructor_2(Ptr,u8) -> Ptr),
        entry!(0x00cb_9220, hkplimitedhingeconstraintdata_deleting_destructor(Ptr,u8) -> Ptr),
        entry!(0x00cb_c520, hkpcharacterstatemanager_deleting_destructor(Ptr,u8) -> Ptr),
        entry!(0x00cb_fc00, delete_from_secondary_base_2(Ptr,u32) -> u32),
        entry!(0x00cc_07f0, hkostream_deleting_destructor(Ptr,u8) -> Ptr),
        entry!(0x00cc_0dd0, hkphavoksnapshot_deleting_destructor(Ptr,u8) -> Ptr),
        entry!(0x00cc_9d80, bhkmoppbvtreeshape_deleting_destructor(Ptr,u8) -> Ptr),
        entry!(0x00cd_1e40, hkvisualdebugger_deleting_destructor(Ptr,u8) -> Ptr),
        entry!(0x00cd_28a0, delete_from_secondary_base_3(Ptr,u32) -> u32),
        entry!(0x00cd_28b0, delete_from_secondary_base_4(Ptr,u32) -> u32),
        entry!(0x00cd_28c0, delete_from_secondary_base_5(Ptr,u32) -> u32),
        entry!(0x00cd_28d0, delete_from_secondary_base_6(Ptr,u32) -> u32),
        entry!(0x00cd_28e0, delete_from_secondary_base_7(Ptr,u32) -> u32),
        entry!(0x00cd_28f0, delete_from_secondary_base_8(Ptr,u32) -> u32),
        entry!(0x00cd_2900, deleting_destructor_3(Ptr,u8) -> Ptr),
        entry!(0x00ce_29b0, hkaragdollinstance_deleting_destructor(Ptr,u8) -> Ptr),
        entry!(0x00ce_4ab0, hkaskeletonmapper_deleting_destructor(Ptr,u8) -> Ptr),
        entry!(0x00cf_2f60, hkpaabbphantom_deleting_destructor(Ptr,u8) -> Ptr),
        entry!(0x00cf_4160, hkpconstraintinstance_deleting_destructor(Ptr,u8) -> Ptr),
        entry!(0x00cf_5820, delete_from_secondary_base_9(Ptr,u32) -> u32),
        entry!(0x00cf_5890, deleting_destructor_4(Ptr,u8) -> Ptr),
        entry!(0x00cf_a7a0, deleting_destructor_5(Ptr,u8) -> Ptr),
        entry!(0x00cf_cc30, deleting_destructor_6(Ptr,u8) -> Ptr),
        entry!(0x00cf_dae0, hkpsimpleconstraintcontactmgr_deleting_destructor_1(Ptr,u8) -> Ptr),
        entry!(0x00cf_db10, hkpsimpleconstraintcontactmgr_deleting_destructor_2(Ptr,u8) -> Ptr),
        entry!(0x00d0_4320, hkpmultithreadedsimulation_deleting_destructor(Ptr,u8) -> Ptr),
        entry!(0x00d0_6c00, hkpphysicssystem_deleting_destructor(Ptr,u8) -> Ptr),
        entry!(0x00d0_7070, deleting_destructor_7(Ptr,u8) -> Ptr),
        entry!(0x00d0_78e0, hkpsimulationisland_deleting_destructor(Ptr,u8) -> Ptr),
        entry!(0x00d0_a1d0, delete_from_secondary_base_10(Ptr,u32) -> u32),
        entry!(0x00d0_a200, delete_from_secondary_base_11(Ptr,u32) -> u32),
        entry!(0x00d0_a210, delete_from_secondary_base_12(Ptr,u32) -> u32),
        entry!(0x00d0_a220, delete_from_secondary_base_13(Ptr,u32) -> u32),
        entry!(0x00d0_a230, delete_from_secondary_base_14(Ptr,u32) -> u32),
        entry!(0x00d0_a240, deleting_destructor_8(Ptr,u8) -> Ptr),
        entry!(0x00d0_ada0, delete_from_secondary_base_15(Ptr,u32) -> u32),
        entry!(0x00d0_adb0, delete_from_secondary_base_16(Ptr,u32) -> u32),
        entry!(0x00d0_adc0, deleting_destructor_9(Ptr,u8) -> Ptr),
        entry!(0x00d0_b1c0, delete_from_secondary_base_17(Ptr,u32) -> u32),
        entry!(0x00d0_b1d0, delete_from_secondary_base_18(Ptr,u32) -> u32),
        entry!(0x00d0_bbc0, delete_from_secondary_base_19(Ptr,u32) -> u32),
        entry!(0x00d0_bbd0, delete_from_secondary_base_20(Ptr,u32) -> u32),
        entry!(0x00d0_bbe0, delete_from_secondary_base_21(Ptr,u32) -> u32),
        entry!(0x00d0_bbf0, deleting_destructor_10(Ptr,u8) -> Ptr),
        entry!(0x00d1_f9c0, hkpsimpleshapephantom_deleting_destructor(Ptr,u8) -> Ptr),
        entry!(0x00d2_62e0, hkpsampledheightfieldshape_deleting_destructor(Ptr,u8) -> Ptr),
        entry!(0x00d2_6870, delete_from_secondary_base_22(Ptr,u32) -> u32),
        entry!(0x00d2_6880, deleting_destructor_11(Ptr,u8) -> Ptr),
        entry!(0x00d2_7570, hkbufferedstreamwriter_deleting_destructor(Ptr,u8) -> Ptr),
        entry!(0x00d2_b710, hkdefaulterror_deleting_destructor(Ptr,u8) -> Ptr),
        entry!(0x00d2_bca0, hkbufferedstreamreader_deleting_destructor(Ptr,u8) -> Ptr),
        entry!(0x00d2_be00, hkstdiostreamreader_deleting_destructor(Ptr,u8) -> Ptr),
        entry!(0x00d2_bfd0, hkstdiostreamwriter_deleting_destructor(Ptr,u8) -> Ptr),
        entry!(0x00d2_d3b0, hkcpujobthreadpool_deleting_destructor(Ptr,u8) -> Ptr),
        entry!(0x00d2_f430, hkpmoppagent_deleting_destructor(Ptr,u8) -> Ptr),
        entry!(0x00d4_6cc0, hkarraystreamwriter_deleting_destructor(Ptr,u8) -> Ptr),
        entry!(0x00d4_8370, hkpphysicsdataclass_deleting_destructor(Ptr,u8) -> Ptr),
        entry!(0x00d4_9630, hkpstoragesampledheightfieldshapeclass_deleting_destructor(Ptr,u8) -> Ptr),
        entry!(0x00d4_ad20, hkpstorageextendedmeshshape_deleting_destructor_1(Ptr,u8) -> Ptr),
        entry!(0x00d4_ad50, hkpstorageextendedmeshshape_delete_from_secondary_base(Ptr,u32) -> u32),
        entry!(0x00d4_aec0, hkpstorageextendedmeshshape_deleting_destructor_2(Ptr,u8) -> Ptr),
        entry!(0x00d4_b120, hkpstorageextendedmeshshape_deleting_destructor_3(Ptr,u8) -> Ptr),
        entry!(0x00d4_bd30, hkpstoragemeshshape_deleting_destructor(Ptr,u8) -> Ptr),
        entry!(0x00d4_bdf0, delete_from_secondary_base_23(Ptr,u32) -> u32),
        entry!(0x00d4_be00, deleting_destructor_12(Ptr,u8) -> Ptr),
        entry!(0x00d4_c8e0, hkpphysicsdata_deleting_destructor(Ptr,u8) -> Ptr),
        entry!(0x00d4_d950, deleting_destructor_13(Ptr,u8) -> Ptr),
        entry!(0x00d4_de00, hkpspringaction_deleting_destructor(Ptr,u8) -> Ptr),
        entry!(0x00d4_ffd0, hkpprismaticconstraintdata_deleting_destructor(Ptr,u8) -> Ptr),
        entry!(0x00d5_16f0, hkpgenericconstraintdata_deleting_destructor(Ptr,u8) -> Ptr),
        entry!(0x00d5_4150, hkpballsocketchaindata_deleting_destructor(Ptr,u8) -> Ptr),
        entry!(0x00d5_4930, hkpmoppbvtreeshape_deleting_destructor(Ptr,u8) -> Ptr),
        entry!(0x00d5_7110, delete_from_secondary_base_24(Ptr,u32) -> u32),
        entry!(0x00d5_7120, deleting_destructor_14(Ptr,u8) -> Ptr),
        entry!(0x00d5_8ce0, hkdisplaysphere_deleting_destructor(Ptr,u8) -> Ptr),
        entry!(0x00d5_e840, delete_from_secondary_base_25(Ptr,u32) -> u32),
        entry!(0x00d5_e850, deleting_destructor_15(Ptr,u8) -> Ptr),
        entry!(0x00d6_1220, delete_from_secondary_base_26(Ptr,u32) -> u32),
        entry!(0x00d6_1230, delete_from_secondary_base_27(Ptr,u32) -> u32),
        entry!(0x00d6_1260, deleting_destructor_16(Ptr,u8) -> Ptr),
        entry!(0x00d6_2e90, hkpweldingviewer_delete_from_secondary_base_1(Ptr,u32) -> u32),
        entry!(0x00d6_2ea0, hkpweldingviewer_delete_from_secondary_base_2(Ptr,u32) -> u32),
        entry!(0x00d6_2eb0, hkpweldingviewer_delete_from_secondary_base_3(Ptr,u32) -> u32),
        entry!(0x00d6_2ec0, hkpweldingviewer_deleting_destructor(Ptr,u8) -> Ptr),
        entry!(0x00d6_3230, delete_from_secondary_base_28(Ptr,u32) -> u32),
        entry!(0x00d6_3240, delete_from_secondary_base_29(Ptr,u32) -> u32),
        entry!(0x00d6_3250, deleting_destructor_17(Ptr,u8) -> Ptr),
        entry!(0x00d6_3430, delete_from_secondary_base_30(Ptr,u32) -> u32),
        entry!(0x00d6_3440, delete_from_secondary_base_31(Ptr,u32) -> u32),
        entry!(0x00d6_3450, deleting_destructor_18(Ptr,u8) -> Ptr),
        entry!(0x00d6_3dd0, delete_from_secondary_base_32(Ptr,u32) -> u32),
        entry!(0x00d6_3de0, delete_from_secondary_base_33(Ptr,u32) -> u32),
        entry!(0x00d6_3df0, delete_from_secondary_base_34(Ptr,u32) -> u32),
        entry!(0x00d6_3e00, delete_from_secondary_base_35(Ptr,u32) -> u32),
        entry!(0x00d6_3e10, deleting_destructor_19(Ptr,u8) -> Ptr),
        entry!(0x00d6_4980, delete_from_secondary_base_36(Ptr,u32) -> u32),
        entry!(0x00d6_4990, delete_from_secondary_base_37(Ptr,u32) -> u32),
        entry!(0x00d6_49a0, delete_from_secondary_base_38(Ptr,u32) -> u32),
        entry!(0x00d6_49b0, delete_from_secondary_base_39(Ptr,u32) -> u32),
        entry!(0x00d6_49c0, deleting_destructor_20(Ptr,u8) -> Ptr),
        entry!(0x00d6_51f0, hkpsimulationislandviewer_delete_from_secondary_base_1(Ptr,u32) -> u32),
        entry!(0x00d6_5200, hkpsimulationislandviewer_delete_from_secondary_base_2(Ptr,u32) -> u32),
        entry!(0x00d6_5210, hkpsimulationislandviewer_delete_from_secondary_base_3(Ptr,u32) -> u32),
        entry!(0x00d6_5220, hkpsimulationislandviewer_deleting_destructor(Ptr,u8) -> Ptr),
        entry!(0x00d6_61e0, delete_from_secondary_base_40(Ptr,u32) -> u32),
        entry!(0x00d6_61f0, delete_from_secondary_base_41(Ptr,u32) -> u32),
        entry!(0x00d6_6200, delete_from_secondary_base_42(Ptr,u32) -> u32),
        entry!(0x00d6_6210, delete_from_secondary_base_43(Ptr,u32) -> u32),
        entry!(0x00d6_6220, deleting_destructor_21(Ptr,u8) -> Ptr),
        entry!(0x00d6_6b20, delete_from_secondary_base_44(Ptr,u32) -> u32),
        entry!(0x00d6_6b30, delete_from_secondary_base_45(Ptr,u32) -> u32),
        entry!(0x00d6_6b40, delete_from_secondary_base_46(Ptr,u32) -> u32),
        entry!(0x00d6_6b50, delete_from_secondary_base_47(Ptr,u32) -> u32),
        entry!(0x00d6_6b60, deleting_destructor_22(Ptr,u8) -> Ptr),
        entry!(0x00d6_6ee0, delete_from_secondary_base_48(Ptr,u32) -> u32),
        entry!(0x00d6_6ef0, delete_from_secondary_base_49(Ptr,u32) -> u32),
        entry!(0x00d6_6f00, deleting_destructor_23(Ptr,u8) -> Ptr),
        entry!(0x00d6_78f0, delete_from_secondary_base_50(Ptr,u32) -> u32),
        entry!(0x00d6_7900, delete_from_secondary_base_51(Ptr,u32) -> u32),
        entry!(0x00d6_7910, delete_from_secondary_base_52(Ptr,u32) -> u32),
        entry!(0x00d6_7920, delete_from_secondary_base_53(Ptr,u32) -> u32),
        entry!(0x00d6_7930, deleting_destructor_24(Ptr,u8) -> Ptr),
        entry!(0x00d6_81e0, delete_from_secondary_base_54(Ptr,u32) -> u32),
        entry!(0x00d6_81f0, delete_from_secondary_base_55(Ptr,u32) -> u32),
        entry!(0x00d6_8200, delete_from_secondary_base_56(Ptr,u32) -> u32),
        entry!(0x00d6_8210, delete_from_secondary_base_57(Ptr,u32) -> u32),
        entry!(0x00d6_8220, delete_from_secondary_base_58(Ptr,u32) -> u32),
        entry!(0x00d6_8230, deleting_destructor_25(Ptr,u8) -> Ptr),
        entry!(0x00d6_8710, hkptoicontactpointviewer_delete_from_secondary_base_1(Ptr,u32) -> u32),
        entry!(0x00d6_8720, hkptoicontactpointviewer_delete_from_secondary_base_2(Ptr,u32) -> u32),
        entry!(0x00d6_8730, delete_from_secondary_base_59(Ptr,u32) -> u32),
        entry!(0x00d6_8740, deleting_destructor_26(Ptr,u8) -> Ptr),
        entry!(0x00d6_8830, delete_from_secondary_base_60(Ptr,u32) -> u32),
        entry!(0x00d6_8900, delete_from_secondary_base_61(Ptr,u32) -> u32),
        entry!(0x00d6_8910, deleting_destructor_27(Ptr,u8) -> Ptr),
        entry!(0x00d6_9190, delete_from_secondary_base_62(Ptr,u32) -> u32),
        entry!(0x00d6_91a0, delete_from_secondary_base_63(Ptr,u32) -> u32),
        entry!(0x00d6_91b0, delete_from_secondary_base_64(Ptr,u32) -> u32),
        entry!(0x00d6_91c0, delete_from_secondary_base_65(Ptr,u32) -> u32),
        entry!(0x00d6_91d0, deleting_destructor_28(Ptr,u8) -> Ptr),
        entry!(0x00d6_9ac0, hkpconstraintviewer_delete_from_secondary_base_1(Ptr,u32) -> u32),
        entry!(0x00d6_9ad0, hkpconstraintviewer_delete_from_secondary_base_2(Ptr,u32) -> u32),
        entry!(0x00d6_9ae0, hkpconstraintviewer_delete_from_secondary_base_3(Ptr,u32) -> u32),
        entry!(0x00d6_9af0, hkpconstraintviewer_deleting_destructor(Ptr,u8) -> Ptr),
        entry!(0x00d6_a1b0, delete_from_secondary_base_66(Ptr,u32) -> u32),
        entry!(0x00d6_a1c0, delete_from_secondary_base_67(Ptr,u32) -> u32),
        entry!(0x00d6_a1d0, delete_from_secondary_base_68(Ptr,u32) -> u32),
        entry!(0x00d6_a1e0, delete_from_secondary_base_69(Ptr,u32) -> u32),
        entry!(0x00d6_a1f0, deleting_destructor_29(Ptr,u8) -> Ptr),
        entry!(0x00d6_a880, hkpmidphaseviewer_delete_from_secondary_base_1(Ptr,u32) -> u32),
        entry!(0x00d6_a890, hkpmidphaseviewer_delete_from_secondary_base_2(Ptr,u32) -> u32),
        entry!(0x00d6_a8a0, hkpmidphaseviewer_delete_from_secondary_base_3(Ptr,u32) -> u32),
        entry!(0x00d6_a8b0, hkpmidphaseviewer_deleting_destructor(Ptr,u8) -> Ptr),
        entry!(0x00d6_ad70, hkpbroadphaseviewer_delete_from_secondary_base_1(Ptr,u32) -> u32),
        entry!(0x00d6_ad80, hkpbroadphaseviewer_delete_from_secondary_base_2(Ptr,u32) -> u32),
        entry!(0x00d6_ad90, hkpbroadphaseviewer_delete_from_secondary_base_3(Ptr,u32) -> u32),
        entry!(0x00d6_ada0, hkpbroadphaseviewer_deleting_destructor(Ptr,u8) -> Ptr),
        entry!(0x00d7_f060, hkgpconvexhull_deleting_destructor(Ptr,u8) -> Ptr),
        entry!(0x00d8_7fc0, hkpconstraintcollisionfilter_delete_from_secondary_base_1(Ptr,u32) -> u32),
        entry!(0x00d8_7fd0, hkpconstraintcollisionfilter_delete_from_secondary_base_2(Ptr,u32) -> u32),
        entry!(0x00d8_7fe0, hkpconstraintcollisionfilter_delete_from_secondary_base_3(Ptr,u32) -> u32),
        entry!(0x00d8_7ff0, hkpconstraintcollisionfilter_delete_from_secondary_base_4(Ptr,u32) -> u32),
        entry!(0x00d8_8000, hkpconstraintcollisionfilter_deleting_destructor(Ptr,u8) -> Ptr),
        entry!(0x00d8_8030, delete_from_secondary_base_70(Ptr,u32) -> u32),
        entry!(0x00d9_7100, hkpbroadphase_deleting_destructor(Ptr,u8) -> Ptr),
        entry!(0x00d9_ee10, delete_from_secondary_base_71(Ptr,u32) -> u32),
        entry!(0x00d9_ee20, deleting_destructor_30(Ptr,u8) -> Ptr),
        entry!(0x00d9_fc70, deleting_destructor_31(Ptr,u8) -> Ptr),
        entry!(0x00da_0860, hklocalframeclass_deleting_destructor(Ptr,u8) -> Ptr),
        entry!(0x00da_2d70, deleting_destructor_32(Ptr,u8) -> Ptr),
        entry!(0x00da_33d0, hkbsdsocket_deleting_destructor(Ptr,u8) -> Ptr),
        entry!(0x00db_a580, hkversionpatchmanager_deleting_destructor(Ptr,u8) -> Ptr),
        entry!(0x00db_c640, hkdataobjectnative_deleting_destructor(Ptr,u8) -> Ptr),
        entry!(0x00db_d7f0, hkbinarypackfilewriter_deleting_destructor(Ptr,u8) -> Ptr),
        entry!(0x00db_e760, hkpackfilewriter_deleting_destructor(Ptr,u8) -> Ptr),
        entry!(0x00dc_0f80, hknativepackfileutils_deleting_destructor(Ptr,u8) -> Ptr),
        entry!(0x00dc_9a20, hkdataobjectdict_deleting_destructor_1(Ptr,u8) -> Ptr),
        entry!(0x00dc_a190, hkdataobjectdict_deleting_destructor_2(Ptr,u8) -> Ptr),
        entry!(0x00dc_a720, hkdataobjectdict_deleting_destructor_3(Ptr,u8) -> Ptr),
        entry!(0x00dc_b960, hkdataobjectdict_deleting_destructor_4(Ptr,u8) -> Ptr),
        entry!(0x00dc_bf90, hkdataobjectdict_deleting_destructor_5(Ptr,u8) -> Ptr),
        entry!(0x00dc_c100, hkdataobjectdict_deleting_destructor_6(Ptr,u8) -> Ptr),
        entry!(0x00dc_ca30, hkistream_deleting_destructor(Ptr,u8) -> Ptr),
        entry!(0x00dc_d470, delete_from_secondary_base_72(Ptr,u32) -> u32),
        entry!(0x00dc_d480, deleting_destructor_33(Ptr,u8) -> Ptr),
        entry!(0x00dc_e9e0, hkpsavecontactpointsutil_deleting_destructor(Ptr,u8) -> Ptr),
        entry!(0x00dd_0630, hkpconstraintchaininstance_deleting_destructor(Ptr,u8) -> Ptr),
        entry!(0x00dd_55a0, deleting_destructor_34(Ptr,u8) -> Ptr),
        entry!(0x00dd_5de0, hkpmoppcachedshapemediator_deleting_destructor(Ptr,u8) -> Ptr),
        entry!(0x00dd_9210, deleting_destructor_35(Ptr,u8) -> Ptr),
        entry!(0x00dd_9580, hkprocessfactory_deleting_destructor(Ptr,u8) -> Ptr),
        entry!(0x00dd_a650, delete_from_secondary_base_73(Ptr,u32) -> u32),
        entry!(0x00dd_a660, deleting_destructor_36(Ptr,u8) -> Ptr),
        entry!(0x00dd_abb0, deleting_destructor_37(Ptr,u8) -> Ptr),
        entry!(0x00dd_bec0, delete_from_secondary_base_74(Ptr,u32) -> u32),
        entry!(0x00dd_bed0, deleting_destructor_38(Ptr,u8) -> Ptr),
        entry!(0x00dd_c830, hkstatisticsprocess_delete_from_secondary_base(Ptr,u32) -> u32),
        entry!(0x00dd_c840, hkstatisticsprocess_deleting_destructor(Ptr,u8) -> Ptr),
        entry!(0x00dd_cbf0, delete_from_secondary_base_75(Ptr,u32) -> u32),
        entry!(0x00dd_cc00, delete_from_secondary_base_76(Ptr,u32) -> u32),
        entry!(0x00dd_cc10, deleting_destructor_39(Ptr,u8) -> Ptr),
        entry!(0x00dd_cd50, delete_from_secondary_base_77(Ptr,u32) -> u32),
        entry!(0x00dd_cd60, delete_from_secondary_base_78(Ptr,u32) -> u32),
        entry!(0x00dd_cd70, deleting_destructor_40(Ptr,u8) -> Ptr),
        entry!(0x00dd_fb40, hkstreamstatisticscollector_deleting_destructor(Ptr,u8) -> Ptr),
        entry!(0x00de_3040, delete_from_secondary_base_79(Ptr,u32) -> u32),
        entry!(0x00de_ef10, hkppointtopathconstraintdata_deleting_destructor(Ptr,u8) -> Ptr),
        entry!(0x00de_f4c0, delete_from_secondary_base_80(Ptr,u32) -> u32),
        entry!(0x00de_f4d0, delete_from_secondary_base_81(Ptr,u32) -> u32),
        entry!(0x00de_f4e0, delete_from_secondary_base_82(Ptr,u32) -> u32),
        entry!(0x00de_f4f0, delete_from_secondary_base_83(Ptr,u32) -> u32),
        entry!(0x00de_f500, deleting_destructor_41(Ptr,u8) -> Ptr),
        entry!(0x00df_6db0, delete_from_secondary_base_84(Ptr,u32) -> u32),
        entry!(0x00df_6dc0, delete_from_secondary_base_85(Ptr,u32) -> u32),
        entry!(0x00df_7190, delete_from_secondary_base_86(Ptr,u32) -> u32),
        entry!(0x00df_71a0, delete_from_secondary_base_87(Ptr,u32) -> u32),
        entry!(0x00df_8930, delete_from_secondary_base_88(Ptr,u32) -> u32),
        entry!(0x00df_8940, delete_from_secondary_base_89(Ptr,u32) -> u32),
        entry!(0x00df_8950, delete_from_secondary_base_90(Ptr,u32) -> u32),
        entry!(0x00df_b7b0, hkawaveletcompressedanimationclass_deleting_destructor(Ptr,u8) -> Ptr),
        entry!(0x00df_b8e0, hkasplinecompressedanimationclass_deleting_destructor(Ptr,u8) -> Ptr),
        entry!(0x00df_bd40, deleting_destructor_42(Ptr,u8) -> Ptr),
        entry!(0x00df_bd80, hkpvehiclelinearcastwheelcollideclass_deleting_destructor(Ptr,u8) -> Ptr),
        entry!(0x00df_be50, hkpvehicleinstanceclass_deleting_destructor(Ptr,u8) -> Ptr),
        entry!(0x00df_bff0, hkpvehicledefaultsuspensionclass_deleting_destructor(Ptr,u8) -> Ptr),
        entry!(0x00df_c1e0, hkpvehicledataclass_deleting_destructor(Ptr,u8) -> Ptr),
        entry!(0x00df_c330, hkptyremarksinfoclass_deleting_destructor(Ptr,u8) -> Ptr),
        entry!(0x00df_c490, hkpserializeddisplayrbtransformsclass_deleting_destructor(Ptr,u8) -> Ptr),
        entry!(0x00df_c540, hkppoweredchainmapperclass_deleting_destructor(Ptr,u8) -> Ptr),
        entry!(0x00df_d080, deleting_destructor_43(Ptr,u8) -> Ptr),
        entry!(0x00df_d8d0, hkxnodeclass_deleting_destructor_1(Ptr,u8) -> Ptr),
        entry!(0x00df_d900, hkxnodeclass_deleting_destructor_2(Ptr,u8) -> Ptr),
        entry!(0x00df_d9e0, hkxmaterialclass_deleting_destructor(Ptr,u8) -> Ptr),
        entry!(0x00df_dc10, hkxsparselyanimatedenumclass_deleting_destructor_1(Ptr,u8) -> Ptr),
        entry!(0x00df_dcf0, hkxsparselyanimatedenumclass_deleting_destructor_2(Ptr,u8) -> Ptr),
        entry!(0x00df_e050, hkmonitorstreamanalyzerclass_deleting_destructor(Ptr,u8) -> Ptr),
        entry!(0x00df_e3e0, hkainterleaveduncompressedanimationclass_deleting_destructor(Ptr,u8) -> Ptr),
        entry!(0x00df_e4b0, hkafootstepanalysisinfoclass_deleting_destructor(Ptr,u8) -> Ptr),
        entry!(0x00df_e6b0, hkaanimationpreviewcolorclass_deleting_destructor(Ptr,u8) -> Ptr),
        entry!(0x00df_e940, hkaanimationcontainerclass_deleting_destructor(Ptr,u8) -> Ptr),
        entry!(0x00df_ea70, hkaanimationbindingclass_deleting_destructor(Ptr,u8) -> Ptr),
        entry!(0x00df_eb10, hkpvehicleraycastwheelcollideclass_deleting_destructor(Ptr,u8) -> Ptr),
        entry!(0x00df_eb80, hkpvehicleraycastbatchingmanagerclass_deleting_destructor(Ptr,u8) -> Ptr),
        entry!(0x00df_edb0, hkpvehicledefaulttransmissionclass_deleting_destructor(Ptr,u8) -> Ptr),
        entry!(0x00df_f080, hkpserializeddisplaymarkerlistclass_deleting_destructor(Ptr,u8) -> Ptr),
        entry!(0x00df_f440, delete_from_secondary_base_93(Ptr,u32) -> u32),
        entry!(0x00df_f450, delete_from_secondary_base_94(Ptr,u32) -> u32),
        entry!(0x00df_f810, hkpdisplaybindingdataclass_deleting_destructor_1(Ptr,u8) -> Ptr),
        entry!(0x00df_f840, hkpdisplaybindingdataclass_deleting_destructor_2(Ptr,u8) -> Ptr),
        entry!(0x00df_f930, hkpdisableentitycollisionfilterclass_deleting_destructor(Ptr,u8) -> Ptr),
        entry!(0x00df_f960, hkpdisableentitycollisionfilter_delete_from_secondary_base_1(Ptr,u32) -> u32),
        entry!(0x00df_f970, hkpdisableentitycollisionfilterclass_delete_from_secondary_base(Ptr,u32) -> u32),
        entry!(0x00df_f980, hkpdisableentitycollisionfilter_delete_from_secondary_base_2(Ptr,u32) -> u32),
        entry!(0x00df_f990, delete_from_secondary_base_95(Ptr,u32) -> u32),
        entry!(0x00df_f9a0, delete_from_secondary_base_96(Ptr,u32) -> u32),
        entry!(0x00df_fb00, hkpconstrainedsystemfilterclass_deleting_destructor(Ptr,u8) -> Ptr),
        entry!(0x00df_bd70, delete_from_secondary_base_91(Ptr, u32) -> Ptr),
        entry!(0x00df_cfc0, delete_from_secondary_base_92(Ptr, u32) -> Ptr),
        entry!(0x00df_fb30, hkpconstrainedsystemfilter_delete_from_secondary_base_1(Ptr,u32) -> u32),
        entry!(0x00df_fb40, hkpconstrainedsystemfilterclass_delete_from_secondary_base(Ptr,u32) -> u32),
        entry!(0x00df_fb50, hkpconstrainedsystemfilter_delete_from_secondary_base_2(Ptr,u32) -> u32),
        entry!(0x00df_fb60, delete_from_secondary_base_97(Ptr,u32) -> u32),
        entry!(0x00df_fb70, delete_from_secondary_base_98(Ptr,u32) -> u32),
        entry!(0x00df_fd50, hkpconvexpiecestreamdataclass_deleting_destructor(Ptr,u8) -> Ptr),
        entry!(0x00e0_0070, hkplinearparametriccurveclass_deleting_destructor_1(Ptr,u8) -> Ptr),
        entry!(0x00e0_08e0, hkpshapeinfoclass_deleting_destructor(Ptr,u8) -> Ptr),
        entry!(0x00e0_0980, hkplinearparametriccurveclass_delete_from_secondary_base_1(Ptr,u32) -> u32),
        entry!(0x00e0_0990, hkplinearparametriccurveclass_deleting_destructor_2(Ptr,u8) -> Ptr),
        entry!(0x00e0_0c00, delete_from_secondary_base_99(Ptr,u32) -> u32),
        entry!(0x00e0_0c10, delete_from_secondary_base_100(Ptr,u32) -> u32),
        entry!(0x00e0_0c20, delete_from_secondary_base_101(Ptr,u32) -> u32),
        entry!(0x00e0_0c30, delete_from_secondary_base_102(Ptr,u32) -> u32),
        entry!(0x00e0_0c40, deleting_destructor_44(Ptr,u8) -> Ptr),
        entry!(0x00e0_0e40, hkpconvexverticesconnectivityclass_deleting_destructor(Ptr,u8) -> Ptr),
        entry!(0x00e0_1010, hkplinearparametriccurveclass_deleting_destructor_3(Ptr,u8) -> Ptr),
        entry!(0x00e0_1040, hkplinearparametriccurveclass_delete_from_secondary_base_2(Ptr,u32) -> u32),
        entry!(0x00e0_12b0, delete_from_secondary_base_103(Ptr,u32) -> u32),
        entry!(0x00e0_12c0, delete_from_secondary_base_104(Ptr,u32) -> u32),
        entry!(0x00e0_12d0, delete_from_secondary_base_105(Ptr,u32) -> u32),
        entry!(0x00e0_12e0, delete_from_secondary_base_106(Ptr,u32) -> u32),
        entry!(0x00e0_12f0, deleting_destructor_45(Ptr,u8) -> Ptr),
        entry!(0x00e0_14d0, hkmemorymeshshapeclass_deleting_destructor(Ptr,u8) -> Ptr),
        entry!(0x00e0_17a0, hkxtextureinplaceclass_deleting_destructor(Ptr,u8) -> Ptr),
        entry!(0x00e0_19a0, hkxsparselyanimatedstringclass_deleting_destructor(Ptr,u8) -> Ptr),
        entry!(0x00e0_1ac0, hkxsparselyanimatedboolclass_deleting_destructor(Ptr,u8) -> Ptr),
        entry!(0x00e0_1be0, hkxskinbindingclass_deleting_destructor(Ptr,u8) -> Ptr),
        entry!(0x00e0_1ca0, hkxsceneclass_deleting_destructor(Ptr,u8) -> Ptr),
        entry!(0x00e0_1dd0, hkxnodeselectionsetclass_deleting_destructor(Ptr,u8) -> Ptr),
        entry!(0x00e0_2090, hkplinearparametriccurveclass_deleting_destructor_4(Ptr,u8) -> Ptr),
        entry!(0x00e0_2230, hkplinearparametriccurveclass_deleting_destructor_5(Ptr,u8) -> Ptr),
        entry!(0x00e0_2430, hkplinearparametriccurveclass_deleting_destructor_6(Ptr,u8) -> Ptr),
        entry!(0x00e0_2e40, hkplatformobjectwriter_deleting_destructor(Ptr,u8) -> Ptr),
        entry!(0x00e0_49d0, hkobjectcopier_deleting_destructor(Ptr,u8) -> Ptr),
        entry!(0x00e0_5090, hkplinearparametriccurveclass_deleting_destructor_7(Ptr,u8) -> Ptr),
        entry!(0x00e0_5970, hkplinearparametriccurveclass_deleting_destructor_8(Ptr,u8) -> Ptr),
        entry!(0x00e0_5bf0, hkmemorystreamreader_deleting_destructor(Ptr,u8) -> Ptr),
        entry!(0x00e0_66c0, hkpmoppcodegenerator_deleting_destructor(Ptr,u8) -> Ptr),
        entry!(0x00e0_9640, hkplinearparametriccurveclass_deleting_destructor_9(Ptr,u8) -> Ptr),
        entry!(0x00e0_ac80, deleting_destructor_46(Ptr,u8) -> Ptr),
        entry!(0x00e2_4f70, hkgpmesh_deleting_destructor(Ptr,u8) -> Ptr),
        entry!(0x00e2_f210, hkresourcehandle_deleting_destructor_1(Ptr,u8) -> Ptr),
        entry!(0x00e2_f240, hkresourcehandle_deleting_destructor_2(Ptr,u8) -> Ptr),
        entry!(0x00e3_4920, hkplinearparametriccurveclass_deleting_destructor_10(Ptr,u8) -> Ptr),
        entry!(0x00e3_b4a0, hkpstiffspringchaindata_deleting_destructor(Ptr,u8) -> Ptr),
        entry!(0x00e3_c210, hkppoweredchaindata_deleting_destructor(Ptr,u8) -> Ptr),
        entry!(0x00e3_dc40, delete_from_secondary_base_107(Ptr,u32) -> u32),
        entry!(0x00e3_deb0, deleting_destructor_47(Ptr,u8) -> Ptr),
        entry!(0x00e3_e7b0, hkxvertexbuffer_deleting_destructor(Ptr,u8) -> Ptr),
        entry!(0x00e3_f8a0, hkxenvironment_deleting_destructor(Ptr,u8) -> Ptr),
        entry!(0x00e4_1050, hkplinearparametriccurveclass_deleting_destructor_11(Ptr,u8) -> Ptr),
        entry!(0x00e4_50a0, hkpprojectilegun_delete_from_secondary_base(Ptr,u32) -> u32),
        entry!(0x00e4_50c0, hkpprojectilegun_deleting_destructor_1(Ptr,u8) -> Ptr),
        entry!(0x00e4_50f0, hkpprojectilegun_deleting_destructor_2(Ptr,u8) -> Ptr),
        entry!(0x00e4_6750, hkplinearparametriccurveclass_deleting_destructor_12(Ptr,u8) -> Ptr),
        entry!(0x00e4_73c0, hkpmountedballgun_deleting_destructor(Ptr,u8) -> Ptr),
        entry!(0x00e4_ae20, hkxmesh_deleting_destructor(Ptr,u8) -> Ptr),
        entry!(0x00e4_af10, hkxmaterialshaderset_deleting_destructor(Ptr,u8) -> Ptr),
    ]
}
