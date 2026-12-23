use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;

const DONT_DEALLOCATE_FLAG: u32 = 0x8000_0000;

const LISTENER_VTABLES: [u32; 3] = [0x010c_cb84, 0x010c_cb94, 0x010c_cba4];

const MAX_PAIRS: u32 = 10000;

const SIMULATION_VTABLE: u32 = 0x010c_cbc4;

const SIM_ADD_PAIRS: u32 = 0x6c;

const SIM_CONFIG: u32 = 0xb4;

const SIM_IN_STEP: u32 = 0x68;

const SIM_LISTENER_BORDER: u32 = 0x58;

const SIM_LISTENER_ENTITY: u32 = 0x50;

const SIM_LISTENER_PHANTOM: u32 = 0x60;

const SIM_REMOVE_PAIRS: u32 = 0x90;

const SIM_WORLD: u32 = 0x0c;

const SPIN_COUNT: u32 = 4000;

// Typed from 00d02c80
pub fn hkp_multi_threaded_simulation_construct(e: &mut Engine, this: Ptr, world: u32) -> Ptr {
    let me = this.addr();
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00d0_d020,
        crate::havok::world_simulation::new(e, crate::word_as(me), crate::word_as(world))
    );
    e.mem.set_u32(me, SIMULATION_VTABLE);
    for (offset, vtable) in [
        SIM_LISTENER_ENTITY,
        SIM_LISTENER_BORDER,
        SIM_LISTENER_PHANTOM,
    ]
    .into_iter()
    .zip(LISTENER_VTABLES)
    {
        e.mem.set_u32(me + offset, vtable);
        e.mem.set_u32(me + offset + 4, 0);
    }
    let border = me + SIM_LISTENER_BORDER;
    let phantom = me + SIM_LISTENER_PHANTOM;
    e.mem.set_u32(me + SIM_ADD_PAIRS, 0);
    e.mem.set_u32(me + SIM_ADD_PAIRS + 4, 0);
    e.mem.set_u32(me + SIM_ADD_PAIRS + 8, DONT_DEALLOCATE_FLAG);
    typed_call!(
        FAMILY,
        0x00cf_6da0,
        crate::havok::lifecycle::hk_critical_section_hk_critical_section(
            e,
            Ptr::new(me + 0x78),
            SPIN_COUNT
        )
    );
    e.mem.set_u32(me + SIM_REMOVE_PAIRS, 0);
    e.mem.set_u32(me + SIM_REMOVE_PAIRS + 4, 0);
    e.mem
        .set_u32(me + SIM_REMOVE_PAIRS + 8, DONT_DEALLOCATE_FLAG);
    typed_call!(
        FAMILY,
        0x00cf_6da0,
        crate::havok::lifecycle::hk_critical_section_hk_critical_section(
            e,
            Ptr::new(me + 0x9c),
            SPIN_COUNT
        )
    );
    typed_call!(
        FAMILY,
        0x00c9_0f30,
        crate::havok::hkpworld_b::multithread_config_new(e, Ptr::new(me + SIM_CONFIG))
    );
    typed_call!(
        FAMILY,
        0x00cf_6da0,
        crate::havok::lifecycle::hk_critical_section_hk_critical_section(
            e,
            Ptr::new(me + 0x100),
            SPIN_COUNT
        )
    );
    typed_call!(
        FAMILY,
        0x00cf_6da0,
        crate::havok::lifecycle::hk_critical_section_hk_critical_section(
            e,
            Ptr::new(me + 0x140),
            SPIN_COUNT
        )
    );
    e.mem.set_u32(me + 0xc0, 0);
    e.mem.set_u8(me + SIM_IN_STEP, 0);
    let own_world = e.mem.u32(me + SIM_WORLD);
    let broad_phase = e.mem.u32(own_world + 0x58);
    typed_call!(
        FAMILY,
        0x00d9_7070,
        crate::havok::methods::hkp_broad_phase_enable_multi_threading(
            e,
            Ptr::new(broad_phase),
            MAX_PAIRS
        )
    );
    e.mem.set_u32(me + 0x54, me);
    e.mem.set_u32(me + 0x5c, me + 0x140);
    let table = e.mem.u32(world + 0x64);
    e.mem.set_u32(table + 0x24, me + SIM_LISTENER_ENTITY);
    for offset in [0x44, 0x28, 0x48] {
        e.mem.set_u32(table + offset, border);
    }
    e.mem.set_u32(me + 0x64, me + 0x140);
    for offset in [0x2c, 0x64, 0x4c, 0x68, 0x6c] {
        e.mem.set_u32(table + offset, phantom);
    }
    this
}
