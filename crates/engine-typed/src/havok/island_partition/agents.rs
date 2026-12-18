use engine_core::prelude::*;


const ENTITY_COLLIDABLE: u32 = 0x10;

const ENTITY_ISLAND: u32 = 0xcc;

const ENTITY_MOTION_TYPE: u32 = 0xe8;

const ISLAND_AGENT_TRACK: u32 = 0x58;

const MOTION_FIXED: u32 = 5;

// Typed from 00cb3ee0
pub fn remove_fixed_partner_agents(
    e: &mut Engine,
    island_track: Ptr,
    entity: Ptr,
    fixed_partner_track: Ptr,
    new_type: u32,
) {
    let entity_addr = entity.addr();
    let entries = engine_core::typed_call!(crate::havok::FAMILY, 0x00d0_81e0, crate::havok::lifecycle::hkp_linked_collidable_get_collision_entries_deterministic_unchecked_ov2(e,crate::word_as(entity_addr + ENTITY_COLLIDABLE)); registers entity_addr + ENTITY_COLLIDABLE)
        .u32();
    let mut index = 0i32;
    while index < e.mem.i32(entries + 4) {
        let entry = e
            .mem
            .u32(entries)
            .wrapping_add((index as u32).wrapping_mul(8));
        let partner = e.mem.u32(entry + 4);
        let owner = partner.wrapping_add(e.mem.i8(partner + 0x10) as i32 as u32);
        if e.mem.u8(owner + ENTITY_MOTION_TYPE) as u32 == MOTION_FIXED {
            let agent = e.mem.u32(entry);
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00cf_eca0,
                crate::havok::collision_manifolds::hk_agent_nn_machine_copy_and_relink_agent_entry(
                    e,
                    crate::word_as(fixed_partner_track.addr()),
                    crate::word_as(agent)
                )
            );
            engine_core::typed_call!(
                crate::havok::FAMILY,
                0x00cf_e020,
                crate::havok::collision_manifolds::hk_agent_nn_machine_internal_deallocate_entry(
                    e,
                    crate::word_as(island_track.addr()),
                    crate::word_as(agent)
                )
            );
        } else if new_type == MOTION_FIXED {
            let agent = e.mem.u32(entry);
            let entity_island = e.mem.u32(entity_addr + ENTITY_ISLAND);
            let owner_island = e.mem.u32(owner + ENTITY_ISLAND);
            let found = engine_core::typed_call!(crate::havok::FAMILY, 0x00cc_0e20, crate::havok::world_utilities::hkpworldagentutil_dispatch::hkp_world_agent_util_get_island_from_agent_entry(e,crate::word_as(agent),crate::word_as(entity_island),crate::word_as(owner_island)); registers agent, entity_island, owner_island)
                .u32();
            if found == e.mem.u32(entity_addr + ENTITY_ISLAND) {
                let agent = e.mem.u32(entry);
                let owner_island = e.mem.u32(owner + ENTITY_ISLAND);
                engine_core::typed_call!(crate::havok::FAMILY, 0x00cf_eca0, crate::havok::collision_manifolds::hk_agent_nn_machine_copy_and_relink_agent_entry(e,crate::word_as(owner_island + ISLAND_AGENT_TRACK),crate::word_as(agent)));
                engine_core::typed_call!(crate::havok::FAMILY, 0x00cf_e020, crate::havok::collision_manifolds::hk_agent_nn_machine_internal_deallocate_entry(e,crate::word_as(island_track.addr()),crate::word_as(agent)));
            }
        }
        index += 1;
    }
}
