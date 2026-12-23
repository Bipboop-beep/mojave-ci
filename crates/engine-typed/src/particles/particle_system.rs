//! `NiParticleSystem` lifecycle, modifier list management, cloning, reset, streaming and viewer
//! strings (`gamebryo-041`).

use super::shared::{
    push_viewer_class_name, push_viewer_string, rtti_inherits, stream_read, stream_write,
};
use super::{NiParticleSystem, FAMILY};
use crate::nimain::helpers::{
    add_ref, assign_ref_counted, ni_new, release_ref, viewer_bool_raw, viewer_u16, viewer_u32,
};
use engine_core::ptr::Ptr;
use engine_core::types::{NiTListItem, NiTPointerList};
use engine_core::x87::x87_quiet_bits;
use engine_core::{args, typed_call, Engine};

/// `NiParticleSystem` vtable, size, RTTI record and initial time global (`-FLT_MAX`).
const VTABLE: u32 = 0x010b_d44c;
const OBJECT_SIZE: u32 = 0x110;
const RTTI: u32 = 0x0120_24e0;
const INITIAL_TIME: u32 = 0x0101_5f5c;
const RESET_CONTROLLER_RTTI: u32 = 0x0120_27c8;

/// Field offsets on `NiParticleSystem`, `NiPSysData`, `NiPSysModifier` and `NiTimeController`.
const CONTROLLERS_HEAD: u32 = 0x0c;
const CONTROLLER_NEXT: u32 = 0x30;
const MODEL_DATA: u32 = 0xb8;
const WORLD_SPACE: u32 = 0xc4;
const MODIFIER_LIST: u32 = 0xc8;
const MODIFIER_TAIL: u32 = 0xcc;
const MODIFIER_COUNT: u32 = 0xd0;
const DYNAMIC_BOUNDS: u32 = 0xd9;
const DATA_VERTICES: u32 = 0x08;
const DATA_ACTIVE: u32 = 0x50;
const DATA_NUM_ADDED: u32 = 0x78;
const DATA_ADDED_BASE: u32 = 0x7a;
const MODIFIER_NAME: u32 = 0x08;
const MODIFIER_ORDER: u32 = 0x0c;

/// Viewer string labels.
const WORLD_SPACE_NAME: u32 = 0x0101_fe88;
const NUM_MODS_NAME: u32 = 0x010b_d564;
const NUM_PARTICLES_NAME: u32 = 0x010b_d554;
const MAX_PARTICLES_NAME: u32 = 0x010b_d544;

/// Vtable slots.
const SAVE_LINK_ID_SLOT: u32 = 0x30;
const CREATE_CLONE_SLOT: u32 = 0x48;
const REGISTER_STREAMABLES_SLOT: u32 = 0x54;
const IS_EQUAL_SLOT: u32 = 0x5c;
const PROCESS_CLONE_SLOT: u32 = 0x68;
const SET_ACTIVE_VERTICES_SLOT: u32 = 0x8c;
const HANDLE_RESET_SLOT: u32 = 0x94;
const SET_TARGET_SLOT: u32 = 0x9c;
const CONTROLLER_RESET_SLOT: u32 = 0xec;

fn for_each_modifier(
    e: &mut Engine,
    this: Ptr<NiParticleSystem>,
    mut f: impl FnMut(&mut Engine, u32),
) {
    let mut item = e.mem.u32(this.addr().wrapping_add(MODIFIER_LIST));
    while item != 0 {
        let element = e.mem.u32(item.wrapping_add(8));
        item = e.mem.u32(item);
        f(e, element);
    }
}

// Typed from 00c1ad80
pub fn set_model_data(e: &mut Engine, this: Ptr, data: Ptr) {
    typed_call!(
        crate::nimain::FAMILY,
        0x00a8_0680,
        crate::nimain::geometry::set_model_data(e, this, data)
    );
}

// Typed from 00c1b060
pub fn process_clone(e: &mut Engine, this: Ptr<NiParticleSystem>, cloning: Ptr) {
    let cloning_addr = cloning.addr();
    typed_call!(
        crate::nimain::FAMILY,
        0x00a8_0a10,
        crate::nimain::geometry::process_clone(e, Ptr::new(this.addr()), cloning)
    );
    let map = e.mem.u32(cloning_addr);
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), cloning_addr);
        engine_core::typed_call!(
            crate::animation::FAMILY,
            0x00a5_3c30,
            crate::animation::sequence_map::pointer_map_get_at(
                e,
                crate::word_as(map),
                crate::word_as(this),
                crate::word_as(slot)
            )
        );
    });
    for_each_modifier(e, this, |e, modifier| {
        e.vcall(modifier, PROCESS_CLONE_SLOT, &args![cloning_addr]);
    });
    let data = e.mem.u32(this.addr().wrapping_add(MODEL_DATA));
    e.vcall(data, PROCESS_CLONE_SLOT, &args![cloning_addr]);
}

// Typed from 00c1b0b0
pub fn register_streamables(e: &mut Engine, this: Ptr<NiParticleSystem>, stream: Ptr) -> bool {
    if !typed_call!(
        crate::nimain::FAMILY,
        0x00a9_b190,
        crate::nimain::lines::register_streamables(e, Ptr::new(this.addr()), stream)
    ) {
        return false;
    }
    for_each_modifier(e, this, |e, modifier| {
        e.vcall(modifier, REGISTER_STREAMABLES_SLOT, &args![stream]);
    });
    true
}

// Typed from 00c1b0f0
pub fn find_modifier_by_name(e: &mut Engine, this: Ptr<NiParticleSystem>, name: Ptr) -> u32 {
    let mut item = e.mem.u32(this.addr().wrapping_add(MODIFIER_LIST));
    while item != 0 {
        let modifier = e.mem.u32(item.wrapping_add(8));
        item = e.mem.u32(item);
        if modifier != 0
            && e.mem.u32(modifier.wrapping_add(MODIFIER_NAME)) == e.mem.u32(name.addr())
        {
            return modifier;
        }
    }
    0
}

// Typed from 00c1b120
pub fn perform_system_reset(e: &mut Engine, this: Ptr<NiParticleSystem>) {
    let data = e.mem.u32(this.addr().wrapping_add(MODEL_DATA));
    e.vcall(data, SET_ACTIVE_VERTICES_SLOT, &args![0u32]);
    let start = x87_quiet_bits(e.global::<u32>(INITIAL_TIME));
    e.mem.set_u16(data.wrapping_add(DATA_NUM_ADDED), 0);
    e.mem.set_u16(data.wrapping_add(DATA_ADDED_BASE), 0);
    e.set(this, NiParticleSystem::m_fLastTime, start);
    for_each_modifier(e, this, |e, modifier| {
        e.vcall(modifier, HANDLE_RESET_SLOT, &args![]);
    });
    let mut controller = e.mem.u32(this.addr().wrapping_add(CONTROLLERS_HEAD));
    while controller != 0 {
        if rtti_inherits(e, controller, RESET_CONTROLLER_RTTI) {
            e.vcall(controller, CONTROLLER_RESET_SLOT, &args![]);
        }
        controller = e.mem.u32(controller.wrapping_add(CONTROLLER_NEXT));
    }
}

// Typed from 00c1b1d0
pub fn is_equal(e: &mut Engine, this: Ptr<NiParticleSystem>, other: Ptr<NiParticleSystem>) -> bool {
    if !typed_call!(
        crate::nimain::FAMILY,
        0x00a8_9770,
        crate::nimain::lines::is_equal(e, Ptr::new(this.addr()), Ptr::new(other.addr()))
    ) {
        return false;
    }
    if e.mem.u8(this.addr().wrapping_add(WORLD_SPACE))
        != e.mem.u8(other.addr().wrapping_add(WORLD_SPACE))
        || e.mem.u8(this.addr().wrapping_add(DYNAMIC_BOUNDS))
            != e.mem.u8(other.addr().wrapping_add(DYNAMIC_BOUNDS))
    {
        return false;
    }
    let mut item = e.mem.u32(this.addr().wrapping_add(MODIFIER_LIST));
    while item != 0 {
        let modifier = e.mem.u32(item.wrapping_add(8));
        item = e.mem.u32(item);
        let mut theirs = e.mem.u32(other.addr().wrapping_add(MODIFIER_LIST));
        let mut found = 0u32;
        while theirs != 0 {
            let candidate = e.mem.u32(theirs.wrapping_add(8));
            theirs = e.mem.u32(theirs);
            if candidate != 0
                && e.mem.u32(candidate.wrapping_add(MODIFIER_NAME))
                    == e.mem.u32(modifier.wrapping_add(MODIFIER_NAME))
            {
                found = candidate;
                break;
            }
        }
        if !e.vcall(modifier, IS_EQUAL_SLOT, &args![found]).bool() {
            return false;
        }
    }
    true
}

// Typed from 00c1b3a0
pub fn load_binary(e: &mut Engine, this: Ptr<NiParticleSystem>, stream: Ptr) {
    let stream_addr = stream.addr();
    typed_call!(
        crate::nimain::FAMILY,
        0x00a9_b180,
        crate::nimain::lines::load_binary(e, Ptr::new(this.addr()), stream)
    );
    let byte = e.with_stack(8, |e, frame| {
        let slot = frame.addr();
        let size = slot + 4;
        e.mem.set_u32(slot, stream_addr);
        stream_read(e, stream_addr, slot, 1, 1, size);
        e.mem.u8(slot)
    });
    e.set(this, NiParticleSystem::m_bWorldSpace, u8::from(byte != 0));
    typed_call!(
        crate::nimain::FAMILY,
        0x00a6_4670,
        crate::nimain::stream::read_multiple_link_ids(e, Ptr::new(stream_addr))
    );
}

// Typed from 00c1b400
pub fn save_binary(e: &mut Engine, this: Ptr<NiParticleSystem>, stream: Ptr) {
    typed_call!(
        crate::nimain::FAMILY,
        0x00a9_b1a0,
        crate::nimain::lines::save_binary(e, Ptr::new(this.addr()), stream)
    );
    e.with_stack(0x0c, |e, frame| {
        let (size_slot, word_slot, argument_slot) =
            (frame.addr(), frame.addr() + 4, frame.addr() + 8);
        e.mem.set_u32(argument_slot, stream.addr());
        let world_space = e.mem.u8(this.addr().wrapping_add(WORLD_SPACE));
        e.mem.set_u8(argument_slot, world_space);
        stream_write(e, stream.addr(), argument_slot, 1, size_slot);
        let count = e.mem.u32(this.addr().wrapping_add(MODIFIER_COUNT));
        e.mem.set_u32(word_slot, count);
        stream_write(e, stream.addr(), word_slot, 4, size_slot);
    });
    for_each_modifier(e, this, |e, modifier| {
        e.vcall(stream.addr(), SAVE_LINK_ID_SLOT, &args![modifier]);
    });
}

// Typed from 00c1b520
pub fn list_insert_before(
    e: &mut Engine,
    this: Ptr<NiTPointerList>,
    before: Ptr<NiTListItem>,
    element: Ptr,
) -> Ptr<NiTListItem> {
    let count = this.addr().wrapping_add(8);
    let item_ptr = typed_call!(
        crate::draw_f::FAMILY,
        0x0043_a010,
        crate::draw_f::helpers::allocate_node(e, Ptr::new(count))
    );
    let item = Ptr::<NiTListItem>::new(item_ptr.addr());
    let held = e.get(item, NiTListItem::m_element);
    if held != e.mem.u32(element.addr()) {
        if held != 0 {
            release_ref(e, held);
        }
        let object = e.mem.u32(element.addr());
        e.set(item, NiTListItem::m_element, object);
        if object != 0 {
            add_ref(e, object);
        }
    }
    e.set(item, NiTListItem::m_pkNext, before.addr());
    let previous = e.get(before, NiTListItem::m_pkPrev);
    e.set(item, NiTListItem::m_pkPrev, previous);
    let previous = e.get(before, NiTListItem::m_pkPrev);
    if previous != 0 {
        e.set(
            Ptr::<NiTListItem>::new(previous),
            NiTListItem::m_pkNext,
            item.addr(),
        );
    } else {
        e.set(this, NiTPointerList::m_pkHead, item.addr());
    }
    e.set(before, NiTListItem::m_pkPrev, item.addr());
    let n = e.get(this, NiTPointerList::m_uiCount).wrapping_add(1);
    e.set(this, NiTPointerList::m_uiCount, n);
    item
}

// Typed from 00c1b5c0
pub fn construct(e: &mut Engine, this: Ptr<NiParticleSystem>) -> Ptr<NiParticleSystem> {
    typed_call!(
        crate::nimain::FAMILY,
        0x00a9_b120,
        crate::nimain::particles::construct(e, this.cast())
    );
    let initial = x87_quiet_bits(e.global::<u32>(INITIAL_TIME));
    let base = this.addr();
    e.mem.set_u32(base, VTABLE);
    e.set(this, NiParticleSystem::m_bWorldSpace, 1);
    e.mem.set_u32(base.wrapping_add(MODIFIER_COUNT), 0);
    e.mem.set_u32(base.wrapping_add(MODIFIER_LIST), 0);
    e.mem.set_u32(base.wrapping_add(MODIFIER_TAIL), 0);
    e.set(this, NiParticleSystem::m_fLastTime, initial);
    e.set(this, NiParticleSystem::m_bResetSystem, 0);
    e.set(this, NiParticleSystem::m_bDynamicBounds, 0);
    this
}

// Typed from 00c1b610
pub fn add_modifier(e: &mut Engine, this: Ptr<NiParticleSystem>, modifier: Ptr) {
    let modifier_addr = modifier.addr();
    let list = this.addr().wrapping_add(MODIFIER_LIST);
    let mut item = e.mem.u32(list);
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), modifier_addr);
        if item == 0 {
            if modifier_addr != 0 {
                add_ref(e, modifier_addr);
            }
            typed_call!(
                crate::scene_node::FAMILY,
                0x00c1_b4a0,
                crate::scene_node::pointer_list::add_head(e, Ptr::new(list), slot)
            );
            if modifier_addr != 0 {
                release_ref(e, modifier_addr);
            }
            return;
        }
        let order = e.mem.u32(modifier_addr.wrapping_add(MODIFIER_ORDER));
        while item != 0 {
            let element = e.mem.u32(item.wrapping_add(8));
            if e.mem.u32(element.wrapping_add(MODIFIER_ORDER)) > order {
                add_ref(e, modifier_addr);
                typed_call!(
                    FAMILY,
                    0x00c1_b520,
                    list_insert_before(e, Ptr::new(list), Ptr::new(item), slot)
                );
                release_ref(e, modifier_addr);
                return;
            }
            item = e.mem.u32(item);
        }
        add_ref(e, modifier_addr);
        typed_call!(
            crate::cell_refs::FAMILY,
            0x00a5_a310,
            crate::cell_refs::lighting::list_add_tail(e, list, slot.addr())
        );
        release_ref(e, modifier_addr);
    });
    e.vcall(modifier_addr, SET_TARGET_SLOT, &args![this]);
}

// Typed from 00c1b6f0
pub fn copy_members(
    e: &mut Engine,
    this: Ptr<NiParticleSystem>,
    clone: Ptr<NiParticleSystem>,
    cloning: Ptr,
) {
    let cloning_addr = cloning.addr();
    typed_call!(
        crate::nimain::FAMILY,
        0x00a9_b140,
        crate::nimain::particle_meshes::copy_members(
            e,
            Ptr::new(this.addr()),
            Ptr::new(clone.addr()),
            cloning
        )
    );
    let world_space = e.mem.u8(this.addr().wrapping_add(WORLD_SPACE));
    e.mem
        .set_u8(clone.addr().wrapping_add(WORLD_SPACE), world_space);
    let clone_list = clone.addr().wrapping_add(MODIFIER_LIST);
    for_each_modifier(e, this, |e, modifier| {
        let copy = e
            .vcall(modifier, CREATE_CLONE_SLOT, &args![cloning_addr])
            .u32();
        e.with_stack(4, |e, slot| {
            e.mem.set_u32(slot.addr(), copy);
            if copy != 0 {
                add_ref(e, copy);
            }
            typed_call!(
                crate::cell_refs::FAMILY,
                0x00a5_a310,
                crate::cell_refs::lighting::list_add_tail(e, clone_list, slot.addr())
            );
            if copy != 0 {
                release_ref(e, copy);
            }
        });
    });
    let last_time = x87_quiet_bits(e.get(this, NiParticleSystem::m_fLastTime));
    e.set(clone, NiParticleSystem::m_fLastTime, last_time);
    let dynamic = e.mem.u8(this.addr().wrapping_add(DYNAMIC_BOUNDS));
    e.mem
        .set_u8(clone.addr().wrapping_add(DYNAMIC_BOUNDS), dynamic);
    let data = e.mem.u32(this.addr().wrapping_add(MODEL_DATA));
    let copy = e.vcall(data, CREATE_CLONE_SLOT, &args![cloning_addr]).u32();
    assign_ref_counted(e, clone.addr().wrapping_add(MODEL_DATA), copy);
}

// Typed from 00c1b7f0
pub fn factory(e: &mut Engine) -> Ptr<NiParticleSystem> {
    let block = ni_new(e, OBJECT_SIZE);
    if block == 0 {
        return Ptr::NULL;
    }
    typed_call!(FAMILY, 0x00c1_b5c0, construct(e, Ptr::new(block)))
}

// Typed from 00c1b810
pub fn link_object(e: &mut Engine, this: Ptr<NiParticleSystem>, stream: Ptr) {
    typed_call!(
        crate::nimain::FAMILY,
        0x00a7_4780,
        crate::nimain::lines::link_object(e, Ptr::new(this.addr()), stream)
    );
    let mut count = typed_call!(
        crate::nimain::FAMILY,
        0x00a6_3460,
        crate::nimain::stream::get_number_of_link_ids(e, stream.cast())
    );
    while count != 0 {
        let object = typed_call!(
            crate::nimain::FAMILY,
            0x00a6_3430,
            crate::nimain::stream::get_object_from_link_id(e, stream.cast())
        );
        typed_call!(FAMILY, 0x00c1_b610, add_modifier(e, this, Ptr::new(object)));
        count -= 1;
    }
}

// Typed from 00c1b850
pub fn get_viewer_strings(e: &mut Engine, this: Ptr<NiParticleSystem>, strings: Ptr) {
    typed_call!(
        crate::nimain::FAMILY,
        0x00a9_b2e0,
        crate::nimain::particles::get_viewer_strings(e, Ptr::new(this.addr()), strings)
    );
    push_viewer_class_name(e, strings, RTTI);
    let world_space = e.mem.u8(this.addr().wrapping_add(WORLD_SPACE));
    let text = viewer_bool_raw(e, WORLD_SPACE_NAME, world_space);
    push_viewer_string(e, strings, text);
    let count = e.mem.u32(this.addr().wrapping_add(MODIFIER_COUNT));
    let text = viewer_u32(e, NUM_MODS_NAME, count);
    push_viewer_string(e, strings, text);
    let data = e.mem.u32(this.addr().wrapping_add(MODEL_DATA));
    let particles = e.mem.u16(data.wrapping_add(DATA_ACTIVE));
    let text = viewer_u16(e, NUM_PARTICLES_NAME, particles);
    push_viewer_string(e, strings, text);
    let data = e.mem.u32(this.addr().wrapping_add(MODEL_DATA));
    let maximum = e.mem.u16(data.wrapping_add(DATA_VERTICES));
    let text = viewer_u16(e, MAX_PARTICLES_NAME, maximum);
    push_viewer_string(e, strings, text);
}

// Typed from 00c1b9e0
pub fn create_clone(
    e: &mut Engine,
    this: Ptr<NiParticleSystem>,
    cloning: Ptr,
) -> Ptr<NiParticleSystem> {
    let block = ni_new(e, OBJECT_SIZE);
    let clone = if block != 0 {
        typed_call!(FAMILY, 0x00c1_b5c0, construct(e, Ptr::new(block)))
    } else {
        Ptr::NULL
    };
    typed_call!(FAMILY, 0x00c1_b6f0, copy_members(e, this, clone, cloning));
    clone
}
