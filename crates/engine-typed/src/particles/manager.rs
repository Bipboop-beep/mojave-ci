//! BSParticleSystemManager maps emitter IDs to child slots. Removing a child
//! leaves its ID available for a later system without shifting other entries.
use super::{shared::rtti_inherits, FAMILY};
use crate::{
    ai,
    archives::{self, tasklets},
    crt, dispatch,
    nimain::{
        self,
        helpers::{ni_new, release_ref},
    },
    scene,
};
use engine_core::prelude::*;

const TABLE: u32 = 0xac;
const CAPACITY: u32 = 0xb0;
const GROUP: u32 = 0xb4;
const POOL: u32 = 0x011f_6238;
const VTABLE: u32 = 0x010c_23fc;
const MASTER: u32 = 0x0120_436c;
const PARTICLE_SYSTEM: u32 = 0x0120_24e0;
const MULTI_TARGET: u32 = 0x0120_3340;
const VOLUME: u32 = 0x0120_27d8;
const PRINT: u32 = 0x005b_5e40;

fn task_manager(e: &mut Engine) -> Ptr {
    Ptr::new(typed_call!(
        archives::FAMILY,
        0x00b0_0a00,
        tasklets::q_instance(e)
    ))
}

fn clear_table(e: &mut Engine, table: u32, count: u32) {
    typed_call!(
        crt::FAMILY,
        0x00ec_61c0,
        crt::mem::memset(e, table, u32::MAX, count << 2)
    );
}

// Typed from 00c503d0
pub fn construct(e: &mut Engine, this: Ptr) -> Ptr {
    typed_call!(
        scene::FAMILY,
        0x00a5_ecb0,
        scene::node::node_new(e, this, 0u32)
    );
    let base = this.addr();
    e.mem.set_u32(base, VTABLE);
    e.mem.set_u32(base + CAPACITY, 10);
    let table = e.call(0x00aa_3e40, &args![POOL, 40u32]).u32();
    e.mem.set_u32(base + TABLE, table);
    let count = e.mem.u32(base + CAPACITY);
    let table = e.mem.u32(base + TABLE);
    clear_table(e, table, count);
    let block = e.call(0x00aa_3e40, &args![POOL, 4u32]).u32();
    if block != 0 {
        e.mem.set_u32(block, 0);
    }
    e.mem.set_u32(base + GROUP, block);
    let group = e.mem.u32(base + GROUP);
    let manager = task_manager(e);
    typed_call!(
        archives::FAMILY,
        0x00b0_0a80,
        tasklets::create_task_group(e, manager, group)
    );
    this
}

// Typed from 00c504e0
pub fn destruct(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.mem.set_u32(base, VTABLE);
    let table = e.mem.u32(base + TABLE);
    e.call(0x00aa_4060, &args![POOL, table]);
    e.mem.set_u32(base + TABLE, 0);
    e.mem.set_u32(base + CAPACITY, 0);
    let group = e.mem.u32(base + GROUP);
    let manager = task_manager(e);
    typed_call!(
        archives::FAMILY,
        0x00b0_0c20,
        tasklets::destroy_task_group(e, manager, group)
    );
    let block = e.mem.u32(base + GROUP);
    if block != 0 {
        e.call(0x00aa_4060, &args![POOL, block]);
    }
    typed_call!(scene::FAMILY, 0x00a5_e930, scene::node::node_drop(e, this));
}

// Typed from 00c505c0
pub fn add_emitter(e: &mut Engine, this: Ptr, index: u32, emitter: Ptr) {
    let system = typed_call!(FAMILY, 0x00c5_0f30, lookup(e, this, index));
    if system == 0 {
        let name = e.mem.u32(emitter.addr() + 8);
        e.call(PRINT, &args![0x010c_2500u32, name, index]);
    } else {
        typed_call!(
            scene::FAMILY,
            0x00c5_dcd0,
            scene::master::add_emitter(e, Ptr::new(system), emitter.addr())
        );
    }
}

fn child_at(e: &Engine, base: u32, index: u32) -> u32 {
    e.mem
        .u32(e.mem.u32(base + 0xa0).wrapping_add(index.wrapping_mul(4)))
}

fn visit_children(
    e: &mut Engine,
    base: u32,
    mut visit: impl FnMut(&mut Engine, u32) -> bool,
) -> bool {
    let count = u32::from(e.mem.u16(base + 0xa6));
    (0..count).all(|index| {
        let child = child_at(e, base, index);
        child == 0 || visit(e, child)
    })
}

// Typed from 00c50610
/// The PC build clears the local tasklet switch before testing it. Only the synchronous walk runs.
pub fn update(e: &mut Engine, this: Ptr, data: u32) {
    visit_children(e, this.addr(), |e, child| {
        e.vcall(child, 0xa4, &args![data, 0u32]);
        true
    });
    e.vcall(this.addr(), 0xfc, &[]);
}

// Typed from 00c50930
pub fn reset(e: &mut Engine, this: Ptr) {
    visit_children(e, this.addr(), |e, child| {
        typed_call!(
            scene::FAMILY,
            0x00c5_dea0,
            scene::master::mark_children(e, Ptr::new(child))
        );
        true
    });
}

// Typed from 00c509a0
pub fn remove(e: &mut Engine, this: Ptr, index: u32) {
    let system = typed_call!(FAMILY, 0x00c5_0f30, lookup(e, this, index));
    if system == 0 {
        e.call(PRINT, &args![0x010c_2580u32, index]);
    } else {
        typed_call!(FAMILY, 0x00c5_1700, remove_child(e, this, system));
    }
}

fn is_class(e: &mut Engine, object: u32, rtti: u32) -> bool {
    object != 0 && e.vcall(object, 8, &[]).u32() == rtti
}
fn entry_address(e: &Engine, base: u32, index: u32) -> u32 {
    e.mem.u32(base + TABLE).wrapping_add(index.wrapping_mul(4))
}

// Typed from 00c509f0
pub fn attach(e: &mut Engine, this: Ptr, child: Ptr, flag: u32) {
    if !is_class(e, child.addr(), MASTER) {
        return;
    }
    let id = e.mem.u32(child.addr() + 0xc4);
    if id == u32::MAX {
        return;
    }
    let base = this.addr();
    let count = e.mem.u32(base + CAPACITY);
    if id < count {
        if e.mem.u32(entry_address(e, base, id)) != u32::MAX {
            return;
        }
    } else {
        let blocks = (id - count + 1) / 10 + 1;
        let capacity = e
            .mem
            .u32(base + CAPACITY)
            .wrapping_add(blocks.wrapping_mul(10));
        let table = e
            .call(0x00aa_3e40, &args![POOL, capacity.saturating_mul(4)])
            .u32();
        clear_table(e, table, capacity);
        let bytes = e.mem.u32(base + CAPACITY) << 2;
        let old = e.mem.u32(base + TABLE);
        typed_call!(
            crt::FAMILY,
            0x00ec_44d0,
            crt::mem::memcpy(e, table, old, bytes)
        );
        let old = e.mem.u32(base + TABLE);
        e.call(0x00aa_4060, &args![POOL, old]);
        e.mem.set_u32(base + TABLE, table);
        e.mem.set_u32(base + CAPACITY, capacity);
    }
    typed_call!(
        scene::FAMILY,
        0x00a5_ed10,
        scene::children::attach_child(e, this, child.addr(), flag & 0xff)
    );
    let index = typed_call!(
        dispatch::FAMILY,
        0x00c5_0ec0,
        dispatch::fields::find_child_index(e, this, child.addr())
    );
    let slot = entry_address(e, base, id);
    e.mem.set_u32(slot, index);
}

fn hand_back(e: &mut Engine, write_child: impl FnOnce(&mut Engine, u32)) {
    e.with_stack(4, |e, local| {
        e.mem.set_u32(local.addr(), 0);
        write_child(e, local.addr());
        let held = e.mem.u32(local.addr());
        release_ref(e, held);
    });
}
fn detach_slot(e: &mut Engine, this: Ptr, child: u32) {
    hand_back(e, |e, out| {
        e.vcall(this.addr(), 0xe4, &args![child, out]);
    });
}

// Typed from 00c50b80
pub fn detach(e: &mut Engine, this: Ptr, child: Ptr) {
    detach_slot(e, this, child.addr());
}

// Typed from 00c50c30
pub fn detach_into(e: &mut Engine, this: Ptr, child: Ptr, result: Ptr) {
    hand_back(e, |e, out| {
        typed_call!(
            scene::FAMILY,
            0x00a5_e780,
            scene::children::detach_child_out(e, this, child.addr(), out)
        );
        let detached = e.mem.u32(out);
        if detached != 0 {
            let slot = entry_address(e, this.addr(), e.mem.u32(detached + 0xc4));
            e.mem.set_u32(slot, u32::MAX);
        }
        typed_call!(
            ai::FAMILY,
            0x006e_5cc0,
            ai::movement::ni_pointer_assign(e, result, Ptr::new(out))
        );
    });
}

// Typed from 00c50d20
pub fn detach_at(e: &mut Engine, this: Ptr, index: u32) {
    hand_back(e, |e, out| {
        e.vcall(this.addr(), 0xec, &args![index, out]);
    });
}

fn clear(e: &mut Engine, result: Ptr) -> u32 {
    typed_call!(
        scene::FAMILY,
        0x0066_b0d0,
        scene::helpers::pointer_assign(e, result, Ptr::NULL)
    )
    .addr()
}

// Typed from 00c50dd0
pub fn detach_at_into(e: &mut Engine, _this: Ptr, _index: u32, result: Ptr) -> u32 {
    clear(e, result)
}

// Typed from 00c50df0
pub fn set_at(e: &mut Engine, this: Ptr, index: u32, child: Ptr) {
    hand_back(e, |e, out| {
        e.vcall(this.addr(), 0xf4, &args![index, child, out]);
    });
}

// Typed from 00c50ea0
pub fn set_at_into(e: &mut Engine, _this: Ptr, _index: u32, _child: Ptr, result: Ptr) -> u32 {
    clear(e, result)
}

// Typed from 00c50f30
pub fn lookup(e: &mut Engine, this: Ptr, index: u32) -> u32 {
    let base = this.addr();
    if index >= e.mem.u32(base + CAPACITY) {
        return 0;
    }
    let slot = e.mem.u32(entry_address(e, base, index));
    if slot == u32::MAX {
        0
    } else {
        child_at(e, base, slot)
    }
}

fn descendants(e: &mut Engine, node: u32, visit: impl FnMut(&mut Engine, u32) -> bool) -> bool {
    let branch = e.vcall(node, 0xc, &[]).u32();
    branch == 0 || visit_children(e, branch, visit)
}
fn emitter_controller(e: &mut Engine, node: u32) -> u32 {
    let mut current = e.mem.u32(node + 0xc);
    while current != 0 && !is_class(e, current, MULTI_TARGET) {
        current = e.mem.u32(current + 0x30);
    }
    current
}
fn warn(e: &mut Engine, node: u32, format: u32) -> bool {
    let name = e.mem.u32(node + 8);
    e.call(PRINT, &args![format, name]);
    false
}

// Typed from 00c50f90
pub fn check_emitter(e: &mut Engine, node: Ptr, root: u32) -> bool {
    let at = node.addr();
    if at == 0 {
        return false;
    }
    if e.vcall(at, 0x30, &[]).u32() == 0 {
        return descendants(e, at, |e, child| {
            typed_call!(FAMILY, 0x00c5_0f90, check_emitter(e, Ptr::new(child), root))
        });
    }
    if is_class(e, at, PARTICLE_SYSTEM) {
        if e.mem.u8(at + 0xc4) == 0 {
            return warn(e, at, 0x010c_2678);
        }
        let controller = emitter_controller(e, at);
        if controller != 0 {
            let emitter = e.mem.u32(controller + 0x3c);
            if root != 0 && e.mem.u32(controller + 0x5c) != root {
                return warn(e, at, 0x010c_2628);
            }
            return emitter != 0 && rtti_inherits(e, emitter, VOLUME);
        }
    }
    warn(e, at, 0x010c_25d8)
}

// Typed from 00c511f0
pub fn check_master(e: &mut Engine, node: Ptr) -> bool {
    is_class(e, node.addr(), MASTER)
        && typed_call!(FAMILY, 0x00c5_0f90, check_emitter(e, node, node.addr()))
}

// Typed from 00c51250
pub fn link_emitter(e: &mut Engine, node: Ptr, system: u32) -> bool {
    let at = node.addr();
    if at == 0 {
        return false;
    }
    if e.vcall(at, 0x30, &[]).u32() == 0 {
        return descendants(e, at, |e, child| {
            typed_call!(
                FAMILY,
                0x00c5_1250,
                link_emitter(e, Ptr::new(child), system)
            )
        });
    }
    if is_class(e, at, PARTICLE_SYSTEM) {
        e.mem.set_u8(at + 0xc4, 1);
        let controller = emitter_controller(e, at);
        if controller != 0 {
            e.mem.set_u32(controller + 0x5c, system);
            return true;
        }
    }
    warn(e, at, 0x010c_25d8)
}

// Typed from 00c513f0
pub fn make_master(e: &mut Engine, node: Ptr) -> u32 {
    if !typed_call!(FAMILY, 0x00c5_0f90, check_emitter(e, node, 0u32)) {
        return 0;
    }
    let block = ni_new(e, 0xe0);
    let system = if block == 0 {
        0
    } else {
        typed_call!(
            scene::FAMILY,
            0x00c5_da70,
            scene::master::construct(e, Ptr::new(block))
        )
        .addr()
    };
    typed_call!(FAMILY, 0x00c5_1250, link_emitter(e, node, system));
    e.vcall(system, 0xdc, &args![node, 1u32]);
    typed_call!(
        scene::FAMILY,
        0x00c5_de70,
        scene::master::update_particle_system_list(e, Ptr::new(system))
    );
    system
}

// Typed from 00c514c0
pub fn create_clone(e: &mut Engine, this: Ptr, cloning: Ptr) -> Ptr {
    let block = ni_new(e, 0xb8);
    let target = if block == 0 {
        Ptr::NULL
    } else {
        typed_call!(FAMILY, 0x00c5_03d0, construct(e, Ptr::new(block)))
    };
    typed_call!(FAMILY, 0x00c5_1550, copy_members(e, this, target, cloning));
    target
}

// Typed from 00c51550
pub fn copy_members(e: &mut Engine, this: Ptr, target: Ptr, cloning: Ptr) {
    typed_call!(
        nimain::FAMILY,
        0x00a5_dc80,
        nimain::node::copy_members(e, this, target.addr(), cloning.addr())
    );
}

// Typed from 00c51570
pub fn viewer(e: &mut Engine, this: Ptr, strings: Ptr) {
    typed_call!(
        nimain::FAMILY,
        0x00a5_ea70,
        nimain::node::get_viewer_strings(e, this, strings.addr())
    );
}

// Typed from 00c515d0
pub fn delete_task(e: &mut Engine, this: Ptr, flags: u32) -> u32 {
    let data = this.addr();
    let block = if flags & 2 != 0 {
        let header = data.wrapping_sub(4);
        let count = e.mem.u32(header);
        typed_call!(
            crt::FAMILY,
            0x00ec_5fce,
            crt::runtime::eh_vector_destructor_iterator(
                e,
                this,
                0x20u32,
                i32::from_ne_bytes(count.to_ne_bytes()),
                0x00c5_16d0u32
            )
        );
        header
    } else {
        engine_core::typed_call!(
            crate::archives::FAMILY,
            0x00b0_0ec0,
            crate::archives::file_cache::destroy_tasklet_data(e, crate::word_as(data))
        );
        data
    };
    if flags & 1 != 0 {
        e.call(0x00aa_4060, &args![POOL, block]);
    }
    block
}

// Typed from 00c51640
pub fn construct_task(e: &mut Engine, this: Ptr) -> Ptr {
    let data = this.addr();
    e.mem.set_u32(data, 0x0106_c814);
    e.mem.set_u8(data + 4, 0);
    e.mem.set_u32(data, 0x0106_c800);
    e.mem.set_u32(data + 8, 0);
    e.mem.set_u8(data + 0xc, 1);
    e.mem.set_u32(data + 0x10, 0);
    e.mem.set_u32(data, 0x010c_256c);
    this
}

// Typed from 00c516a0
pub fn process_task(e: &mut Engine, this: Ptr) {
    let data = e.mem.u32(this.addr() + 0x1c);
    let child = e.mem.u32(this.addr() + 0x18);
    e.vcall(child, 0xa4, &args![data, 0u32]);
}

// Typed from 00c51700
pub fn remove_child(e: &mut Engine, this: Ptr, child: u32) {
    detach_slot(e, this, child);
}
