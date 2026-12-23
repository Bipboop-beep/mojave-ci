//! Portal visibility, pending graph changes and hardware occlusion queries.
use super::room;
use super::FAMILY;
use crate::nimain::helpers::{
    add_ref, release_ref as release, INTERLOCKED_DECREMENT, NI_REF_OBJECT_VTABLE, REF_OBJECT_COUNT,
};
use crate::pathing::layout::SimpleArray;
use crate::shader::layout::NiTArray;
use crate::{
    ai, cell_refs, crt, culling, dispatch, draw, draw_f, extra_data, forms, game_update, garbage,
    magic, pathing, scene, scene_node,
};
use engine_core::prelude::*;
const QUEUE_LOCK: u32 = 0x0120_3328;
const ATTACH: u32 = 0x50;
const DETACH: u32 = 0x5c;
const ALWAYS: u32 = 0x3c;
const UNBOUND: u32 = 0x68;
const SHARED_VTABLE: u32 = 0x010c_21fc;
const QUERY_ACTIVE: u32 = 0x0120_30a4;

fn retain(e: &mut Engine, object: u32) {
    if object != 0 {
        add_ref(e, object);
    }
}
fn new_item(e: &mut Engine, list: u32) -> u32 {
    typed_call!(
        draw_f::FAMILY,
        0x0043_a010,
        draw_f::helpers::allocate_node(e, Ptr::new(list + 8))
    )
    .addr()
}
fn assign(e: &mut Engine, to: u32, from: u32) {
    typed_call!(
        ai::FAMILY,
        0x006e_5cc0,
        ai::movement::ni_pointer_assign(e, Ptr::new(to), Ptr::new(from))
    );
}
fn clear_pointer(e: &mut Engine, slot: u32) {
    typed_call!(
        scene::FAMILY,
        0x0066_b0d0,
        scene::helpers::pointer_assign(e, Ptr::new(slot), Ptr::NULL)
    );
}
fn take_item(e: &mut Engine, list: u32, node: u32, result: u32) {
    let value = e.mem.u32(node + 8);
    retain(e, value);
    clear_pointer(e, node + 8);
    typed_call!(
        game_update::FAMILY,
        0x0045_cee0,
        game_update::tes_settings::free_node(e, Ptr::new(list + 8), Ptr::new(node))
    );
    let count = e.mem.u32(list + 8);
    e.mem.set_u32(list + 8, count.wrapping_sub(1));
    e.mem.set_u32(result, value);
    let stored = e.mem.u32(result);
    retain(e, stored);
    release(e, value);
}

// Typed from 00c5c160
pub fn take_head(e: &mut Engine, this: Ptr, result: u32) -> u32 {
    let list = this.addr();
    let node = e.mem.u32(list);
    let next = e.mem.u32(e.mem.u32(list));
    e.mem.set_u32(list, next);
    if e.mem.u32(list) != 0 {
        let head = e.mem.u32(list);
        e.mem.set_u32(head + 4, 0);
    } else {
        e.mem.set_u32(list + 4, 0);
    }
    take_item(e, list, node, result);
    result
}

// Typed from 00c5c290
pub fn take_tail(e: &mut Engine, this: Ptr, result: u32) -> u32 {
    let list = this.addr();
    let node = e.mem.u32(list + 4);
    let previous = e.mem.u32(e.mem.u32(list + 4) + 4);
    e.mem.set_u32(list + 4, previous);
    if e.mem.u32(list + 4) != 0 {
        let tail = e.mem.u32(list + 4);
        e.mem.set_u32(tail, 0);
    } else {
        e.mem.set_u32(list, 0);
    }
    take_item(e, list, node, result);
    result
}

// Typed from 00c5bfb0
pub fn take_at(e: &mut Engine, this: Ptr, result: u32, iterator: u32) -> u32 {
    let list = this.addr();
    let node = e.mem.u32(iterator);
    if node == e.mem.u32(list) {
        let next = e.mem.u32(node);
        e.mem.set_u32(iterator, next);
        typed_call!(FAMILY, 0x00c5_c160, take_head(e, this, result));
        return result;
    }
    if node == e.mem.u32(list + 4) {
        e.mem.set_u32(iterator, 0);
        typed_call!(FAMILY, 0x00c5_c290, take_tail(e, this, result));
        return result;
    }
    let previous = e.mem.u32(node + 4);
    let next = e.mem.u32(node);
    e.mem.set_u32(iterator, next);
    if previous != 0 {
        e.mem.set_u32(previous, next);
    }
    if next != 0 {
        e.mem.set_u32(next + 4, previous);
    }
    take_item(e, list, node, result);
    result
}

// Typed from 00c5bda0
pub fn take_room(e: &mut Engine, this: Ptr, result: u32, object: u32) -> u32 {
    let mut node = e.mem.u32(this.addr());
    let mut found = 0;
    while node != 0 {
        let current = node;
        node = e.mem.u32(current);
        if e.mem.u32(object) == e.mem.u32(current + 8) {
            found = current;
            break;
        }
    }
    e.with_stack(8, |e, slots| {
        let temp = slots.addr();
        let source = if found == 0 {
            object
        } else {
            e.mem.set_u32(temp + 4, found);
            typed_call!(FAMILY, 0x00c5_bfb0, take_at(e, this, temp, temp + 4))
        };
        let value = e.mem.u32(source);
        e.mem.set_u32(result, value);
        let stored = e.mem.u32(result);
        retain(e, stored);
        if found != 0 {
            let held = e.mem.u32(temp);
            release(e, held);
        }
    });
    result
}

fn add_to_list(e: &mut Engine, list: u32, object: u32) {
    if object != 0 {
        let item = new_item(e, list);
        e.mem.set_u32(item.wrapping_add(8), object);
        engine_core::typed_call!(
            crate::cell_refs::FAMILY,
            0x0055_9a70,
            crate::cell_refs::cell_queries::fn_00559a70(
                e,
                crate::word_as(list),
                crate::word_as(item)
            )
        );
    }
}
fn with_copy(e: &mut Engine, node: u32, work: impl FnOnce(&mut Engine, Ptr)) {
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), node);
        retain(e, node);
        work(e, slot);
        let held = e.mem.u32(slot.addr());
        release(e, held);
    });
}

// Typed from 00c5ae70
pub fn add_occluder(e: &mut Engine, this: Ptr, occluder: u32) {
    add_to_list(e, this.addr() + 8, occluder);
}

// Typed from 00c5b140
pub fn add_portal(e: &mut Engine, this: Ptr, portal: u32) {
    add_to_list(e, this.addr() + 0x14, portal);
}

// Typed from 00c5aec0
pub fn remove_occluder(e: &mut Engine, this: Ptr, occluder: u32) {
    if occluder != 0 {
        e.with_stack(4, |e, slot| {
            e.mem.set_u32(slot.addr(), occluder);
            typed_call!(
                scene_node::FAMILY,
                0x00c3_a250,
                scene_node::pointer_list::remove_room_element(e, this.byte_add(8), slot)
            );
        });
    }
}

// Typed from 00c5b190
pub fn remove_portal(e: &mut Engine, this: Ptr, portal: u32) {
    if portal != 0 {
        e.with_stack(4, |e, slot| {
            e.mem.set_u32(slot.addr(), portal);
            typed_call!(
                cell_refs::FAMILY,
                0x0057_c730,
                cell_refs::reference_lifecycle::tesobjectrefr_update_frame_bytes_3(
                    e,
                    this.byte_add(0x14),
                    slot.addr()
                )
            );
        });
    }
}

// Typed from 00c5aef0
pub fn add_room(e: &mut Engine, this: Ptr, room: u32) {
    if room == 0 {
        return;
    }
    add_ref(e, room);
    let list = this.addr() + 0x20;
    let mut item = e.mem.u32(list);
    let mut present = false;
    while item != 0 {
        let element = e.mem.u32(item + 8);
        item = e.mem.u32(item);
        if element == room {
            present = true;
            break;
        }
    }
    release(e, room);
    if !present {
        with_copy(e, room, |e, slot| {
            typed_call!(
                cell_refs::FAMILY,
                0x00a5_a310,
                cell_refs::lighting::list_add_tail(e, list, slot.addr())
            );
        });
    }
}

// Typed from 00c5b060
pub fn remove_room(e: &mut Engine, this: Ptr, room: u32) {
    if room != 0 {
        e.with_stack(8, |e, out| {
            let arg = out.addr() + 4;
            e.mem.set_u32(arg, room);
            add_ref(e, room);
            typed_call!(
                FAMILY,
                0x00c5_bda0,
                take_room(e, this.byte_add(0x20), out.addr(), arg)
            );
            let held = e.mem.u32(out.addr());
            release(e, held);
            let arg = e.mem.u32(arg);
            release(e, arg);
        });
    }
}

fn with_queues(e: &mut Engine, work: impl FnOnce(&mut Engine)) {
    e.call(0x00fd_f05c, &args![QUEUE_LOCK]);
    work(e);
    e.call(0x00fd_f100, &args![QUEUE_LOCK]);
}
fn enqueue(e: &mut Engine, queue: u32, object: u32) {
    with_copy(e, object, |e, slot| {
        let item = new_item(e, queue);
        assign(e, item.wrapping_add(8), slot.addr());
        typed_call!(
            scene_node::FAMILY,
            0x00b5_a9a0,
            scene_node::pointer_list::append_item(e, Ptr::new(queue), Ptr::new(item))
        );
    });
}
fn cancel(e: &mut Engine, queue: Ptr, object: u32, first_only: bool) {
    let mut item = e.mem.u32(queue.addr());
    while item != 0 {
        let current = item;
        let element = e.mem.u32(item + 8);
        item = e.mem.u32(item);
        if object == element {
            e.with_stack(8, |e, out| {
                let slot = out.addr() + 4;
                e.mem.set_u32(slot, current);
                typed_call!(FAMILY, 0x00c5_bfb0, take_at(e, queue, out.addr(), slot));
                let held = e.mem.u32(out.addr());
                release(e, held);
            });
            if first_only {
                break;
            }
        }
    }
}

// Typed from 00c5b1c0
pub fn queue_attach(e: &mut Engine, this: Ptr, object: u32) {
    if object == 0 {
        return;
    }
    with_queues(e, |e| {
        let attach = this.addr() + ATTACH;
        let mut item = e.mem.u32(attach);
        // The check uses the successor, so a match at the tail still appends.
        while item != 0 {
            let element = e.mem.u32(item + 8);
            item = e.mem.u32(item);
            if element == object {
                break;
            }
        }
        if item == 0 {
            enqueue(e, attach, object);
            cancel(e, this.byte_add(DETACH), object, false);
        }
    });
}

// Typed from 00c5b370
pub fn queue_detach(e: &mut Engine, this: Ptr, object: u32) {
    with_queues(e, |e| {
        enqueue(e, this.addr() + DETACH, object);
        cancel(e, this.byte_add(ATTACH), object, true);
    });
}

fn clear_array(e: &mut Engine, base: u32) {
    typed_call!(
        garbage::FAMILY,
        0x004d_ffa0,
        garbage::collector::ni_t_array_ni_pointer_bs_temp_effect_remove_all(e, Ptr::new(base))
    );
}
fn visible_nodes(e: &mut Engine, graph: Ptr, mut visit: impl FnMut(&mut Engine, u32, u32) -> bool) {
    let array = Ptr::<NiTArray>::new(graph.addr() + ALWAYS);
    let mut index = 0;
    while index < u32::from(e.get(array, NiTArray::m_usSize)) {
        let base = e.get(array, NiTArray::m_pBase);
        let node = e.mem.u32(base.wrapping_add(4 * index));
        if node != 0 {
            add_ref(e, node);
            let stop = visit(e, node, index);
            release(e, node);
            if stop {
                break;
            }
        }
        index += 1;
    }
}
fn clear_flag(e: &mut Engine, node: u32) {
    let flags = node.wrapping_add(0x30);
    let value = e.mem.u32(flags);
    e.mem.set_u32(flags, value & !1);
}

// Typed from 00c5b4d0
pub fn reset_visible(e: &mut Engine, this: Ptr) {
    visible_nodes(e, this, |e, node, _| {
        clear_flag(e, node);
        false
    });
    clear_array(e, this.addr() + ALWAYS);
}

// Typed from 00c5b5f0
pub fn attach(e: &mut Engine, this: Ptr, node: u32) {
    if node == 0 {
        return;
    }
    let mut found = false;
    visible_nodes(e, this, |_, element, _| {
        found |= node == element;
        false
    });
    if !found {
        with_copy(e, node, |e, slot| {
            typed_call!(
                scene::FAMILY,
                0x00a5_eb20,
                scene::children::add_first_empty(e, this.byte_add(ALWAYS), slot)
            );
        });
    }
}

// Typed from 00c5b740
pub fn detach(e: &mut Engine, this: Ptr, node: u32) {
    visible_nodes(e, this, |e, element, index| {
        if element != node {
            return false;
        }
        let removed = e.with_stack(4, |e, out| {
            typed_call!(
                FAMILY,
                0x00c5_bb60,
                take_visible(e, this.byte_add(ALWAYS), out, index)
            );
            e.mem.u32(out.addr())
        });
        release(e, removed);
        clear_flag(e, element);
        true
    });
}

fn empty_queue(e: &mut Engine, queue: u32) {
    typed_call!(
        scene_node::FAMILY,
        0x00e7_4d40,
        scene_node::lists::remove_all(e, Ptr::new(queue))
    );
}

// Typed from 00c5b8d0
pub fn drain_queues(e: &mut Engine, this: Ptr) {
    with_queues(e, |e| {
        for offset in [ATTACH, DETACH] {
            let queue = this.addr() + offset;
            let mut item = e.mem.u32(queue);
            while item != 0 {
                let next = e.mem.u32(item);
                let node = e.mem.u32(item + 8);
                item = next;
                if node != 0 {
                    if offset == ATTACH {
                        typed_call!(FAMILY, 0x00c5_b5f0, attach(e, this, node));
                    } else {
                        typed_call!(FAMILY, 0x00c5_b740, detach(e, this, node));
                    }
                }
            }
            empty_queue(e, queue);
        }
    });
}

// Typed from 00c5b9a0
pub fn add_unbound(e: &mut Engine, this: Ptr, node: u32) {
    if node != 0 {
        with_copy(e, node, |e, slot| {
            typed_call!(
                pathing::FAMILY,
                0x006c_61b0,
                pathing::ni_pointer_map::array_add(e, Ptr::new(this.addr() + UNBOUND), slot.addr())
            );
        });
    }
}

// Typed from 00c5ba50
pub fn remove_unbound(e: &mut Engine, this: Ptr, node: u32) {
    let array = Ptr::<SimpleArray>::new(this.addr() + UNBOUND);
    let size = e.get(array, SimpleArray::size);
    for index in 0..size {
        let base = e.get(array, SimpleArray::data);
        if base != 0 && e.mem.u32(base.wrapping_add(index.wrapping_mul(4))) == node {
            typed_call!(FAMILY, 0x00c5_bef0, remove_range(e, array.cast(), index, 1));
            break;
        }
    }
}

// Typed from 00c5bb60
pub fn take_visible(e: &mut Engine, this: Ptr, out: Ptr, index: u32) -> Ptr {
    let array = this.cast::<NiTArray>();
    let size = e.get(array, NiTArray::m_usSize);
    if index >= u32::from(size) {
        e.mem.set_u32(out.addr(), 0);
        return out;
    }
    let size = size - 1;
    e.set(array, NiTArray::m_usSize, size);
    let base = e.get(array, NiTArray::m_pBase);
    let dest = base.wrapping_add(4 * index);
    let removed = e.mem.u32(dest);
    retain(e, removed);
    assign(e, dest, base.wrapping_add(4 * u32::from(size)));
    e.with_stack(4, |e, null| {
        e.mem.set_u32(null.addr(), 0);
        let base = e.get(array, NiTArray::m_pBase);
        let size = e.get(array, NiTArray::m_usSize);
        assign(e, base.wrapping_add(4 * u32::from(size)), null.addr());
    });
    if removed != 0 {
        let count = e.get(array, NiTArray::m_usESize);
        e.set(array, NiTArray::m_usESize, count.wrapping_sub(1));
    }
    e.mem.set_u32(out.addr(), removed);
    retain(e, removed);
    release(e, removed);
    out
}

// Typed from 00c5bef0
pub fn remove_range(e: &mut Engine, this: Ptr, index: u32, count: u32) {
    let array = this.cast::<SimpleArray>();
    let size = e.get(array, SimpleArray::size);
    let moved = size.wrapping_sub(index).wrapping_sub(count).min(count);
    let start = e
        .get(array, SimpleArray::data)
        .wrapping_add(index.wrapping_mul(4));
    for n in 0..count {
        typed_call!(
            magic::FAMILY,
            0x0082_28f0,
            magic::arrays::element_delete(e, Ptr::new(start.wrapping_add(n.wrapping_mul(4))), 0)
        );
    }
    let base = e.get(array, SimpleArray::data);
    let size = e.get(array, SimpleArray::size);
    let source = base
        .wrapping_add(size.wrapping_mul(4))
        .wrapping_sub(moved.wrapping_mul(4));
    let gap = e
        .get(array, SimpleArray::data)
        .wrapping_add(index.wrapping_mul(4));
    typed_call!(
        extra_data::FAMILY,
        0x0042_fb60,
        extra_data::arrays::move_words(e, this.addr(), gap, source, moved)
    );
    let size = e.get(array, SimpleArray::size);
    e.set(array, SimpleArray::size, size.wrapping_sub(count));
}

fn clear_list(e: &mut Engine, list: u32) {
    typed_call!(
        forms::FAMILY,
        0x004a_4650,
        forms::record_values::update_free_node(e, Ptr::new(list))
    );
}
fn clear_portals(e: &mut Engine, list: u32) {
    typed_call!(draw::FAMILY, 0x00b7_1300, draw::own::remove_all(e, list));
}

// Typed from 00c5ac00
pub fn destroy_graph(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.mem.set_u32(base, 0x010c_2d44);
    clear_portals(e, base + 0x14);
    clear_list(e, base + 0x20);
    engine_core::typed_call!(
        crate::main_unit::FAMILY,
        0x004e_d900,
        crate::main_unit::script_profiler::ni_t_pointer_list_base_remove_all(
            e,
            crate::word_as(base + 8)
        )
    );
    clear_array(e, base + ALWAYS);
    clear_pointer(e, base + 0x2c);
    clear_pointer(e, base + 0x4c);
    typed_call!(
        dispatch::FAMILY,
        0x0087_d480,
        dispatch::lifecycle::destruct_7(e, this.byte_add(UNBOUND))
    );
    empty_queue(e, base + DETACH);
    empty_queue(e, base + ATTACH);
    let portal = e.mem.u32(base + 0x4c);
    release(e, portal);
    e.mem.set_u32(base + ALWAYS, 0x0101_fbcc);
    let storage = e.mem.u32(base + 0x40);
    if storage != 0 {
        typed_call!(
            scene::FAMILY,
            0x0066_7120,
            scene::tree_model::delete_pointer_array(e, Ptr::new(storage), 3)
        );
    }
    clear_list(e, base + 0x30);
    let room = e.mem.u32(base + 0x2c);
    release(e, room);
    clear_list(e, base + 0x20);
    clear_portals(e, base + 0x14);
    engine_core::typed_call!(
        crate::main_unit::FAMILY,
        0x004e_d900,
        crate::main_unit::script_profiler::ni_t_pointer_list_base_remove_all(
            e,
            crate::word_as(base + 8)
        )
    );
    e.mem.set_u32(base, NI_REF_OBJECT_VTABLE);
    e.call(INTERLOCKED_DECREMENT, &args![REF_OBJECT_COUNT]);
}

// Typed from 00c4f390
pub fn clone_portal(e: &mut Engine, this: Ptr, cloning: Ptr) -> Ptr {
    let block = typed_call!(crt::FAMILY, 0x00aa_13e0, crt::ni_file::allocate(e, 0x108));
    let clone = if block == 0 {
        Ptr::NULL
    } else {
        typed_call!(FAMILY, 0x00c4_f8e0, construct(e, Ptr::new(block)))
    };
    typed_call!(
        dispatch::FAMILY,
        0x00c4_f420,
        dispatch::fields::copy_portal_sides(e, this, clone, cloning)
    );
    clone
}

// Typed from 00c4f460
pub fn new_shared(e: &mut Engine, this: Ptr, portal: u32) -> Ptr {
    let base = this.addr();
    typed_call!(
        scene::FAMILY,
        0x00a5_ecb0,
        scene::node::node_new(e, this, 0)
    );
    e.mem.set_u32(base, SHARED_VTABLE);
    typed_call!(
        FAMILY,
        0x00c3_a220,
        room::light_array_new(e, this.byte_add(0xb0))
    );
    let block = dispatch::tile::allocate(e, 0xa4);
    let frustum = if block == 0 {
        0
    } else {
        typed_call!(
            culling::FAMILY,
            0x00c4_7660,
            culling::compound_arrays::new(e, Ptr::new(block))
        )
        .addr()
    };
    e.mem.set_u32(base + 0xac, frustum);
    let flags = e.mem.u32(base + 0x30);
    e.mem.set_u32(base + 0x30, flags | 0x800);
    e.mem.set_u32(base + 0xc0, portal);
    this
}

// Typed from 00c4f550
pub fn destroy_shared(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.mem.set_u32(base, SHARED_VTABLE);
    let frustum = e.mem.u32(base + 0xac);
    if frustum != 0 {
        typed_call!(
            culling::FAMILY,
            0x00c4_7770,
            culling::compound_arrays::destroy(e, Ptr::new(frustum))
        );
        dispatch::tile::deallocate(e, frustum);
    }
    let lights = this.byte_add(0xb0);
    typed_call!(
        scene_node::FAMILY,
        0x00b5_af80,
        scene_node::lists::clear(e, lights, 1)
    );
    e.mem.set_u32(base + 0xc0, 0);
    typed_call!(FAMILY, 0x00c3_a620, room::light_array_destruct(e, lights));
    typed_call!(scene::FAMILY, 0x00a5_e930, scene::node::node_drop(e, this));
}

// Typed from 00c4f620
pub fn clone_shared(e: &mut Engine, this: Ptr, cloning: Ptr) -> Ptr {
    let block = typed_call!(crt::FAMILY, 0x00aa_13e0, crt::ni_file::allocate(e, 0xc4));
    let clone = if block == 0 {
        Ptr::NULL
    } else {
        let portal = e.mem.u32(this.addr() + 0xc0);
        typed_call!(FAMILY, 0x00c4_f460, new_shared(e, Ptr::new(block), portal))
    };
    typed_call!(
        dispatch::FAMILY,
        0x00c4_f6c0,
        dispatch::answers::shared_node_copy_members(e, this, clone, cloning)
    );
    clone
}

// Typed from 00c4f6d0
pub fn cull_children(e: &mut Engine, this: Ptr, culler: Ptr) {
    let node = this.addr();
    if e.mem.u16(node + 0xa8) == 0 {
        return;
    }
    let field = culler.addr() + 0xc0;
    let saved = e.mem.u32(field);
    let frustum = e.mem.u32(node + 0xac);
    e.mem.set_u32(field, frustum);
    if e.mem.u32(node + 0xac) != 0 {
        let frustum = e.mem.u32(node + 0xac);
        engine_core::typed_call!(
            crate::culling::FAMILY,
            0x00c4_9850,
            crate::culling::bscompoundfrustum::bs_compound_frustum_prethread_op_list(
                e,
                crate::word_as(frustum)
            )
        );
    }
    let count = e.mem.u16(node + 0xa6);
    for i in 0..u32::from(count) {
        let child = e.mem.u32(e.mem.u32(node + 0xa0) + 4 * i);
        if child != 0 {
            typed_call!(
                culling::FAMILY,
                0x00a5_9e00,
                culling::visible::cull(e, Ptr::new(child), culler.cast())
            );
        }
    }
    e.mem.set_u32(field, saved);
}

// Typed from 00c4f7b0
pub fn either_side(e: &mut Engine, this: Ptr) -> u32 {
    let mut result = 0;
    for offset in [0xfc, 0x100] {
        let side = e.mem.u32(this.addr() + offset);
        if side != 0 {
            let kind = typed_call!(FAMILY, 0x00c4_f860, bound_kind(e, Ptr::new(side)));
            result |= u32::from(kind == 1);
        }
    }
    result
}

// Typed from 00c4f860
pub fn bound_kind(e: &mut Engine, this: Ptr) -> u32 {
    let slot = this.addr() + 0xac;
    if e.mem.u32(slot) == 0 || e.mem.u32(e.mem.u32(slot) + 12) == 0 {
        return 0;
    }
    let shape = e.mem.u32(e.mem.u32(slot) + 12);
    e.mem.u32(shape + 8)
}

// Typed from 00c4f8e0
pub fn construct(e: &mut Engine, this: Ptr) -> Ptr {
    engine_core::typed_call!(
        crate::geometry::FAMILY,
        0x00c3_35d0,
        crate::geometry::occlusion::construct(e, crate::word_as(this))
    );
    e.mem.set_u32(this.addr(), 0x0101_e82c);
    let slot = this.addr().wrapping_add(0x104);
    e.mem.set_u32(slot, 0);
    let held = e.mem.u32(slot);
    retain(e, held);
    clear_pointer(e, slot);
    this
}

// Typed from 00c4ecf0
pub fn new_query(e: &mut Engine, this: Ptr) -> Ptr {
    e.mem.set_u32(this.addr(), 0);
    let renderer = e.mem.u32(0x011f_4748);
    let device = e.mem.u32(renderer.wrapping_add(0x288));
    e.vcall(device, 0x1d8, &args![9u32, this]);
    this
}

// Typed from 00c4ed40
pub fn release_query(e: &mut Engine, this: Ptr) {
    let query = e.mem.u32(this.addr());
    if query != 0 {
        e.vcall(query, 8, &[]);
    }
}

// Typed from 00c4ed70
pub fn begin_query(e: &mut Engine, this: Ptr) -> bool {
    if e.mem.u8(QUERY_ACTIVE) != 0 {
        return false;
    }
    e.mem.set_u8(QUERY_ACTIVE, 1);
    let query = e.mem.u32(this.addr());
    e.vcall(query, 0x18, &args![2u32]);
    true
}

// Typed from 00c4edb0
pub fn end_query(e: &mut Engine, this: Ptr) {
    if e.mem.u8(QUERY_ACTIVE) != 0 {
        e.mem.set_u8(QUERY_ACTIVE, 0);
        let query = e.mem.u32(this.addr());
        e.vcall(query, 0x18, &args![1u32]);
    }
}

fn read_pixels(e: &mut Engine, this: Ptr, result: Ptr, flush: u8) -> bool {
    let query = e.mem.u32(this.addr());
    e.vcall(query, 0x1c, &args![result, 4u32, u32::from(flush != 0)])
        .u32()
        == 0
}

// Typed from 00c4edf0
pub fn query_status(e: &mut Engine, this: Ptr, result: Ptr, flush: u8) -> u8 {
    u8::from(read_pixels(e, this, result, flush))
}

// Typed from 00c4ee40
pub fn query_ready(e: &mut Engine, this: Ptr, result: Ptr, flush: u8) -> bool {
    read_pixels(e, this, result, flush)
}
