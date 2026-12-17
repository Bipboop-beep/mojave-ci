//! `NiSwitchNode`: child attachment/detachment, culling, update passes, lifecycle,
//! cloning, binary streaming and viewer strings (`00a93ca0`..`00a94680`).

use super::helpers::{
    add_ref, append_viewer_text, ni_alloc, ni_free, ni_new, ni_sized_delete, release_ref,
    stream_io_stack, STRING_ARRAY_SET_SIZE, VIEWER_STRING_BOOL, VIEWER_STRING_INT,
    VIEWER_STRING_NAME,
};
use super::node;
use engine_core::layout;
use engine_core::ptr::{Inline, Ptr};
use engine_core::types::NiTArray;
use engine_core::{args, entry, typed_call, AbiFn, Engine};

layout! {
    /// `NiSwitchNode` (Xbox PDB, PC offsets), 0xcc bytes.
    pub struct NiSwitchNode: 0xcc {
        0x20 m_kWorldBound: u32,
        0x30 m_uFlagsAV: u32,
        0x9c m_kChildren: Inline<NiTArray>,
        0xac m_uFlags: u16,
        0xb0 m_iIndex: i32,
        0xb4 m_fSavedTime: f32,
        0xb8 m_uiRevID: u32,
        0xbc m_kChildRevID: Inline<NiTArray>,
    }
}

/// `NiSwitchNode` vtables, RTTI, globals, sizes and labels.
const NULL_BOUND: u32 = 0x011f_4288;
const SWITCH_NODE_VTABLE: u32 = 0x010a_001c;
const REVISION_ARRAY_VTABLE: u32 = 0x0101_a3ac;
const REVISION_ARRAY_BASE_VTABLE: u32 = 0x0101_a3a4;
const SWITCH_NODE_RTTI: u32 = 0x011f_5eb4;
const SWITCH_NODE_SIZE: u32 = 0xcc;
const TEXT_INDEX: u32 = 0x0109_fff8;
const TEXT_UPDATE_ONLY_ACTIVE: u32 = 0x010a_011c;

/// Stream offsets and file version thresholds.
const STREAM_FILE_VERSION: u32 = 0xd8;
const LEGACY_FLAGS_VERSION: u32 = 0x0a00_0102;
const STREAM_LEGACY_FLAGS: u32 = 0x284;

/// Flag masks and stack frame layout constants.
const FLAG_UPDATE_ONLY_ACTIVE: u16 = 1;
const FLAG_CONTROLLERS_ENABLED: u16 = 2;
const DETACH_FRAME_BYTES: u32 = 0x18;
const DETACH_LOCAL_OFFSET: u32 = 0x10;
const DETACH_OUT_OFFSET: u32 = 0x14;
const UPDATE_DATA_BYTES: u32 = 12;

/// Unconverted `NiTPrimitiveArray<u32>::RemoveAt`.
const REVISION_ARRAY_REMOVE_AT: u32 = 0x00a9_3c50;

/// Child virtual slots.
const SLOT_UPDATE_CONTROLLERS: u32 = 0x8c;
const SLOT_UPDATE_DOWNWARD_PASS: u32 = 0xa4;
const SLOT_UPDATE_SELECTED_DOWNWARD_PASS: u32 = 0xa8;
const SLOT_UPDATE_RIGID_DOWNWARD_PASS: u32 = 0xac;
const SLOT_UPDATE_WORLD_DATA: u32 = 0xb8;

/// Reads the child pointer at `index` of `m_kChildren`.
fn child_at(e: &Engine, this: Ptr<NiSwitchNode>, index: i32) -> u32 {
    let children = this.at(NiSwitchNode::m_kChildren);
    let base = e.get(children, NiTArray::m_pBase);
    e.mem.u32(base.wrapping_add((index as u32).wrapping_mul(4)))
}

/// Returns the currently selected non-null child, if `m_iIndex >= 0`.
fn selected_child(e: &Engine, this: Ptr<NiSwitchNode>) -> Option<u32> {
    let index = e.get(this, NiSwitchNode::m_iIndex);
    if index < 0 {
        return None;
    }
    match child_at(e, this, index) {
        0 => None,
        child => Some(child),
    }
}

/// Stores `&m_uiRevID` into `m_kChildRevID[index]`.
fn record_revision(e: &mut Engine, this: Ptr<NiSwitchNode>, index: i32) {
    let array = this.at(NiSwitchNode::m_kChildRevID);
    typed_call!(
        crate::process::FAMILY,
        0x0096_ae90,
        crate::process::array::set_element(
            e,
            array.cast(),
            index as u32,
            Ptr::new(this.addr().wrapping_add(NiSwitchNode::m_uiRevID.off)),
        )
    );
}

/// Writes `0` to `m_kChildRevID[index]`, growing the array first if `index >= capacity`.
fn add_empty_revision(e: &mut Engine, this: Ptr<NiSwitchNode>, index: u32, capacity: u16) {
    let array = this.at(NiSwitchNode::m_kChildRevID);
    if index >= u32::from(capacity) {
        let grow_by = u32::from(e.get(array, NiTArray::m_usGrowBy));
        e.call(
            STRING_ARRAY_SET_SIZE,
            &args![array, grow_by.wrapping_add(index)],
        );
    }
    e.with_stack(4, |e, zero| {
        e.mem.set_u32(zero.addr(), 0);
        typed_call!(
            crate::process::FAMILY,
            0x0096_ae90,
            crate::process::array::set_element(e, array.cast(), index, zero)
        );
    });
}

/// Copies the selected child's `BSNiBound` (or `NULL_BOUND` if null) into `this.m_kWorldBound`.
fn take_bound_from(e: &mut Engine, this: Ptr<NiSwitchNode>, child: u32) {
    let mut source = e
        .mem
        .u32(child.wrapping_add(NiSwitchNode::m_kWorldBound.off));
    if source == 0 {
        source = NULL_BOUND;
    }
    let destination = e.get(this, NiSwitchNode::m_kWorldBound);
    for word in 0..3u32 {
        let value = e.mem.u32(source.wrapping_add(word * 4));
        e.mem.set_u32(destination.wrapping_add(word * 4), value);
    }
    let radius = e.mem.f32(source.wrapping_add(12));
    e.mem.set_f32(destination.wrapping_add(12), radius);
}

/// Invalidates `m_iIndex` if its child was removed, transfers `detached` to `*out` and drops the local ref.
fn finish_detach(e: &mut Engine, this: Ptr<NiSwitchNode>, out: u32, detached: u32) {
    let index = e.get(this, NiSwitchNode::m_iIndex);
    if index > -1 {
        let children = this.at(NiSwitchNode::m_kChildren);
        let size = i32::from(e.get(children, NiTArray::m_usSize));
        if index >= size || child_at(e, this, index) == 0 {
            e.set(this, NiSwitchNode::m_iIndex, -1);
        }
    }
    let held = e.mem.u32(out);
    if held != detached {
        if held != 0 {
            release_ref(e, held);
        }
        e.mem.set_u32(out, detached);
        if detached == 0 {
            return;
        }
        add_ref(e, detached);
    }
    if detached != 0 {
        release_ref(e, detached);
    }
}

/// Shared body for `UpdateSelectedDownwardPass` and `UpdateRigidDownwardPass` when `m_bUpdateOnlyActive` is set.
fn selected_or_rigid_pass(
    e: &mut Engine,
    this: Ptr<NiSwitchNode>,
    update_data: u32,
    flags: u32,
    rigid_only: bool,
) {
    let revision = e.get(this, NiSwitchNode::m_uiRevID);
    e.set(this, NiSwitchNode::m_uiRevID, revision.wrapping_add(1));
    let controller_flag = e.mem.u8(update_data.wrapping_add(4));
    let node_flags = e.get(this, NiSwitchNode::m_uFlagsAV);
    e.mem.set_u8(
        update_data.wrapping_add(4),
        (node_flags >> 3).to_le_bytes()[0] & 1,
    );
    typed_call!(
        crate::dispatch::FAMILY,
        0x004e_ff50,
        crate::dispatch::scene::update_object_controllers(e, this.cast(), Ptr::new(update_data), 1,)
    );
    e.mem.set_u8(update_data.wrapping_add(4), controller_flag);
    e.vcall(this.addr(), SLOT_UPDATE_WORLD_DATA, &args![update_data]);
    if let Some(child) = selected_child(e, this) {
        let child_flags = e.mem.u32(child.wrapping_add(NiSwitchNode::m_uFlagsAV.off));
        if (child_flags >> 1) & 1 != 0 {
            let slot = if rigid_only || (child_flags >> 4) & 1 != 0 {
                SLOT_UPDATE_RIGID_DOWNWARD_PASS
            } else {
                SLOT_UPDATE_SELECTED_DOWNWARD_PASS
            };
            e.vcall(child, slot, &args![update_data, flags]);
        }
        let index = e.get(this, NiSwitchNode::m_iIndex);
        record_revision(e, this, index);
        take_bound_from(e, this, child);
    }
}

// Typed from 00a93ca0
/// `NiSwitchNode::DetachChild`: removes child's revision entry, calls `NiNode::DetachChild` and updates `m_iIndex`/`out`.
pub fn detach_child(e: &mut Engine, this: Ptr<NiSwitchNode>, child: u32, out: u32) {
    e.set(this, NiSwitchNode::m_uiRevID, 1);
    let children = this.at(NiSwitchNode::m_kChildren);
    let size = u32::from(e.get(children, NiTArray::m_usSize));
    let base = e.get(children, NiTArray::m_pBase);
    for index in 0..size {
        if e.mem.u32(base.wrapping_add(index.wrapping_mul(4))) == child {
            let revisions = this.at(NiSwitchNode::m_kChildRevID);
            let rev_size_u16 = e.get(revisions, NiTArray::m_usSize);
            if index < u32::from(rev_size_u16) {
                let slot = e
                    .get(revisions, NiTArray::m_pBase)
                    .wrapping_add(index.wrapping_mul(4));
                let old = e.mem.u32(slot);
                e.mem.set_u32(slot, 0);
                if old != 0 {
                    let count = e.get(revisions, NiTArray::m_usESize);
                    e.set(revisions, NiTArray::m_usESize, count.wrapping_sub(1));
                }
                let last = rev_size_u16.wrapping_sub(1);
                if index == u32::from(last) {
                    e.set(revisions, NiTArray::m_usSize, last);
                }
            }
            break;
        }
    }
    e.with_stack(DETACH_FRAME_BYTES, |e, frame| {
        let frame = frame.addr();
        let local = frame.wrapping_add(DETACH_LOCAL_OFFSET);
        e.mem.set_u32(local, 0);
        e.mem.set_u32(frame.wrapping_add(DETACH_OUT_OFFSET), out);
        typed_call!(
            crate::scene::FAMILY,
            0x00a5_e780,
            crate::scene::children::detach_child_out(e, this.cast(), child, local)
        );
        let detached = e.mem.u32(local);
        finish_detach(e, this, out, detached);
    });
}

// Typed from 00a93dd0
/// `NiSwitchNode::DetachChildAt`: removes revision entry via `00a93c50`, calls `NiNode::DetachChildAt` and updates `m_iIndex`/`out`.
pub fn detach_child_at(e: &mut Engine, this: Ptr<NiSwitchNode>, index: u32, out: u32) {
    e.set(this, NiSwitchNode::m_uiRevID, 1);
    let children = this.at(NiSwitchNode::m_kChildren);
    let size = u32::from(e.get(children, NiTArray::m_usSize));
    if index < size {
        let revisions = this.at(NiSwitchNode::m_kChildRevID);
        e.call(REVISION_ARRAY_REMOVE_AT, &args![revisions, index]);
    }
    e.with_stack(DETACH_FRAME_BYTES, |e, frame| {
        let frame = frame.addr();
        let local = frame.wrapping_add(DETACH_LOCAL_OFFSET);
        e.mem.set_u32(local, 0);
        e.mem.set_u32(frame.wrapping_add(DETACH_OUT_OFFSET), out);
        typed_call!(
            crate::scene::FAMILY,
            0x00a5_e690,
            crate::scene::children::detach_child_at_out(e, this.cast(), index, local)
        );
        let detached = e.mem.u32(local);
        finish_detach(e, this, out, detached);
    });
}

// Typed from 00a93ef0
/// `NiSwitchNode::OnVisible`: updates selected child on revision mismatch, then culls it.
pub fn on_visible(e: &mut Engine, this: Ptr<NiSwitchNode>, culling_process: u32) {
    let Some(child) = selected_child(e, this) else {
        return;
    };
    let index = e.get(this, NiSwitchNode::m_iIndex);
    let revisions = this.at(NiSwitchNode::m_kChildRevID);
    let rev_base = e.get(revisions, NiTArray::m_pBase);
    let recorded = e
        .mem
        .u32(rev_base.wrapping_add((index as u32).wrapping_mul(4)));
    if recorded != e.get(this, NiSwitchNode::m_uiRevID) {
        record_revision(e, this, index);
        let flags = e.get(this, NiSwitchNode::m_uFlags);
        let time = e.get(this, NiSwitchNode::m_fSavedTime);
        e.with_stack(UPDATE_DATA_BYTES, |e, data| {
            e.mem.set_f32(data.addr(), time);
            e.mem.set_u8(
                data.addr().wrapping_add(4),
                (flags >> 1).to_le_bytes()[0] & 1,
            );
            e.vcall(child, SLOT_UPDATE_DOWNWARD_PASS, &args![data, 0u32]);
        });
    }
    typed_call!(
        crate::culling::FAMILY,
        0x00a5_9e00,
        crate::culling::visible::cull(e, Ptr::new(child), Ptr::new(culling_process))
    );
}

// Typed from 00a93f90
/// `NiSwitchNode::UpdateWorldBound`: delegates to `NiNode` unless `m_bUpdateOnlyActive` is set.
pub fn update_world_bound(e: &mut Engine, this: Ptr<NiSwitchNode>) {
    if e.get(this, NiSwitchNode::m_uFlags) & FLAG_UPDATE_ONLY_ACTIVE == 0 {
        typed_call!(
            crate::culling::FAMILY,
            0x00a5_e2d0,
            crate::culling::update::node_update_world_bound(e, this.cast())
        );
        return;
    }
    match selected_child(e, this) {
        Some(child) => take_bound_from(e, this, child),
        None => {
            let bound = e.get(this, NiSwitchNode::m_kWorldBound);
            e.mem.set_f32(bound.wrapping_add(12), 0.0);
        }
    }
}

// Typed from 00a94000
/// `NiSwitchNode::IsEqual`: requires `NiNode::IsEqual`, matching `m_iIndex` and matching `m_bUpdateOnlyActive`.
pub fn is_equal(e: &mut Engine, this: Ptr<NiSwitchNode>, other: Ptr<NiSwitchNode>) -> bool {
    let base_equal = typed_call!(
        super::FAMILY,
        0x00a5_e600,
        node::is_equal(e, this.cast(), other.addr())
    );
    if !base_equal {
        return false;
    }
    if e.get(this, NiSwitchNode::m_iIndex) != e.get(other, NiSwitchNode::m_iIndex) {
        return false;
    }
    (e.get(other, NiSwitchNode::m_uFlags) ^ e.get(this, NiSwitchNode::m_uFlags))
        & FLAG_UPDATE_ONLY_ACTIVE
        == 0
}

// Typed from 00a94040
/// `NiSwitchNode::UpdateDownwardPass`: saves controller bit and time; updates only selected child if active-only.
pub fn update_downward_pass(e: &mut Engine, this: Ptr<NiSwitchNode>, update_data: u32, flags: u32) {
    let mut node_flags = e.get(this, NiSwitchNode::m_uFlags);
    if e.mem.u8(update_data.wrapping_add(4)) != 0 {
        node_flags |= FLAG_CONTROLLERS_ENABLED;
    } else {
        node_flags &= !FLAG_CONTROLLERS_ENABLED;
    }
    e.set(this, NiSwitchNode::m_uFlags, node_flags);
    let time = e.mem.f32(update_data);
    e.set(this, NiSwitchNode::m_fSavedTime, time);
    if node_flags & FLAG_UPDATE_ONLY_ACTIVE == 0 {
        typed_call!(
            crate::dispatch::FAMILY,
            0x00a5_dd70,
            crate::dispatch::scene::update_downward(e, this.cast(), update_data, flags)
        );
        return;
    }
    let revision = e.get(this, NiSwitchNode::m_uiRevID);
    e.set(this, NiSwitchNode::m_uiRevID, revision.wrapping_add(1));
    if e.mem.u8(update_data.wrapping_add(4)) != 0 {
        typed_call!(
            crate::dispatch::FAMILY,
            0x004e_ff50,
            crate::dispatch::scene::update_object_controllers(
                e,
                this.cast(),
                Ptr::new(update_data),
                1,
            )
        );
    }
    e.vcall(this.addr(), SLOT_UPDATE_WORLD_DATA, &args![update_data]);
    if let Some(child) = selected_child(e, this) {
        e.vcall(child, SLOT_UPDATE_DOWNWARD_PASS, &args![update_data, flags]);
        let index = e.get(this, NiSwitchNode::m_iIndex);
        record_revision(e, this, index);
        take_bound_from(e, this, child);
    }
}

// Typed from 00a94130
/// `NiSwitchNode::UpdateSelectedDownwardPass`.
pub fn update_selected_downward_pass(
    e: &mut Engine,
    this: Ptr<NiSwitchNode>,
    update_data: u32,
    flags: u32,
) {
    let time = e.mem.f32(update_data);
    e.set(this, NiSwitchNode::m_fSavedTime, time);
    if e.get(this, NiSwitchNode::m_uFlags) & FLAG_UPDATE_ONLY_ACTIVE == 0 {
        typed_call!(
            crate::dispatch::FAMILY,
            0x00a5_ded0,
            crate::dispatch::scene::update_selected_downward(e, this.cast(), update_data, flags)
        );
        return;
    }
    selected_or_rigid_pass(e, this, update_data, flags, false);
}

// Typed from 00a94220
/// `NiSwitchNode::UpdateRigidDownwardPass`.
pub fn update_rigid_downward_pass(
    e: &mut Engine,
    this: Ptr<NiSwitchNode>,
    update_data: u32,
    flags: u32,
) {
    let time = e.mem.f32(update_data);
    e.set(this, NiSwitchNode::m_fSavedTime, time);
    if e.get(this, NiSwitchNode::m_uFlags) & FLAG_UPDATE_ONLY_ACTIVE == 0 {
        typed_call!(
            crate::scene::FAMILY,
            0x00a5_e1f0,
            crate::scene::passes::node_update_rigid(e, this.cast(), update_data, flags)
        );
        return;
    }
    selected_or_rigid_pass(e, this, update_data, flags, true);
}

// Typed from 00a94300
/// `NiSwitchNode::UpdateControllers`: delegates to `NiNode` unless active-only, then updates self + selected child.
pub fn update_controllers(e: &mut Engine, this: Ptr<NiSwitchNode>, update_data: u32) {
    if e.get(this, NiSwitchNode::m_uFlags) & FLAG_UPDATE_ONLY_ACTIVE == 0 {
        typed_call!(
            crate::scene::FAMILY,
            0x00a5_e280,
            crate::scene::passes::node_update_controllers(e, this.cast(), update_data)
        );
        return;
    }
    if e.get(this, NiSwitchNode::m_iIndex) >= 0 {
        typed_call!(
            crate::dispatch::FAMILY,
            0x004e_ff50,
            crate::dispatch::scene::update_object_controllers(
                e,
                this.cast(),
                Ptr::new(update_data),
                1,
            )
        );
        let index = e.get(this, NiSwitchNode::m_iIndex);
        let child = child_at(e, this, index);
        if child != 0 {
            e.vcall(child, SLOT_UPDATE_CONTROLLERS, &args![update_data]);
        }
    }
}

// Typed from 00a94360
/// `NiSwitchNode` constructor: initializes `NiNode`, switch fields and 1-slot `m_kChildRevID`.
pub fn construct(e: &mut Engine, this: Ptr<NiSwitchNode>) -> Ptr<NiSwitchNode> {
    typed_call!(
        crate::scene::FAMILY,
        0x00a5_ecb0,
        crate::scene::node::node_new(e, this.cast(), 0)
    );
    e.set(this, NiSwitchNode::m_fSavedTime, 0.0);
    e.mem.set_u32(this.addr(), SWITCH_NODE_VTABLE);
    e.set(this, NiSwitchNode::m_iIndex, -1);
    e.set(this, NiSwitchNode::m_uiRevID, 1);
    e.set(this, NiSwitchNode::m_uFlags, 0);
    let revisions = this.at(NiSwitchNode::m_kChildRevID);
    e.set(revisions, NiTArray::m_usMaxSize, 1);
    e.mem.set_u32(revisions.addr(), REVISION_ARRAY_BASE_VTABLE);
    e.set(revisions, NiTArray::m_usGrowBy, 1);
    e.set(revisions, NiTArray::m_usSize, 0);
    e.set(revisions, NiTArray::m_usESize, 0);
    let buffer = ni_alloc(e, 4);
    e.set(revisions, NiTArray::m_pBase, buffer);
    e.mem.set_u32(revisions.addr(), REVISION_ARRAY_VTABLE);
    let flags = e.get(this, NiSwitchNode::m_uFlags);
    e.set(
        this,
        NiSwitchNode::m_uFlags,
        flags | FLAG_UPDATE_ONLY_ACTIVE | FLAG_CONTROLLERS_ENABLED,
    );
    this
}

// Typed from 00a943f0
/// `NiSwitchNode::GetRTTI`.
pub fn get_rtti(_e: &mut Engine) -> u32 {
    SWITCH_NODE_RTTI
}

// Typed from 00a94400
/// `NiSwitchNode` scalar deleting destructor: frees `m_kChildRevID`, runs `NiNode` destructor, frees 0xcc bytes if bit 0 is set.
pub fn scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr<NiSwitchNode>,
    flags: u8,
) -> Ptr<NiSwitchNode> {
    let revisions = this.at(NiSwitchNode::m_kChildRevID);
    e.mem.set_u32(revisions.addr(), REVISION_ARRAY_BASE_VTABLE);
    let buffer = e.get(revisions, NiTArray::m_pBase);
    ni_free(e, buffer);
    typed_call!(
        crate::scene::FAMILY,
        0x00a5_e930,
        crate::scene::node::node_drop(e, this.cast())
    );
    if flags & 1 != 0 {
        ni_sized_delete(e, this.addr(), SWITCH_NODE_SIZE);
    }
    this
}

// Typed from 00a94440
/// `NiSwitchNode::AttachChild`: attaches via `NiNode`, resets `m_uiRevID` to 1 and appends an empty revision slot.
pub fn attach_child(e: &mut Engine, this: Ptr<NiSwitchNode>, child: u32, first_available: u32) {
    typed_call!(
        crate::scene::FAMILY,
        0x00a5_ed10,
        crate::scene::children::attach_child(e, this.cast(), child, first_available)
    );
    e.set(this, NiSwitchNode::m_uiRevID, 1);
    let revisions = this.at(NiSwitchNode::m_kChildRevID);
    let size = u32::from(e.get(revisions, NiTArray::m_usSize));
    let capacity = e.get(revisions, NiTArray::m_usMaxSize);
    add_empty_revision(e, this, size, capacity);
}

// Typed from 00a944a0
/// `NiSwitchNode::SetAt`: resets `m_uiRevID`, writes empty revision at `index` and calls `NiNode::SetAt`.
pub fn set_at(e: &mut Engine, this: Ptr<NiSwitchNode>, index: u32, child: u32, previous: u32) {
    e.set(this, NiSwitchNode::m_uiRevID, 1);
    let revisions = this.at(NiSwitchNode::m_kChildRevID);
    let capacity = e.get(revisions, NiTArray::m_usMaxSize);
    add_empty_revision(e, this, index, capacity);
    typed_call!(
        crate::scene::FAMILY,
        0x00a5_ee30,
        crate::scene::children::set_at(e, this.cast(), index, child, previous)
    );
}

// Typed from 00a94500
/// `NiSwitchNode::CreateClone`: allocates and constructs a clone, copies `NiNode` members, flags and index.
pub fn create_clone(
    e: &mut Engine,
    this: Ptr<NiSwitchNode>,
    cloning_process: u32,
) -> Ptr<NiSwitchNode> {
    let memory = Ptr::<NiSwitchNode>::new(ni_new(e, SWITCH_NODE_SIZE));
    let clone = if memory.is_null() {
        memory
    } else {
        typed_call!(super::FAMILY, 0x00a9_4360, construct(e, memory))
    };
    typed_call!(
        super::FAMILY,
        0x00a5_dc80,
        node::copy_members(e, this.cast(), clone.addr(), cloning_process)
    );
    let flags = e.get(this, NiSwitchNode::m_uFlags);
    e.set(clone, NiSwitchNode::m_uFlags, flags);
    let index = e.get(this, NiSwitchNode::m_iIndex);
    e.set(clone, NiSwitchNode::m_iIndex, index);
    clone
}

// Typed from 00a94550
/// `NiSwitchNode` stream creator (`CreateObject`): allocates 0xcc bytes and runs `construct`.
pub fn create_object(e: &mut Engine) -> Ptr<NiSwitchNode> {
    let memory = Ptr::<NiSwitchNode>::new(ni_new(e, SWITCH_NODE_SIZE));
    if memory.is_null() {
        return Ptr::NULL;
    }
    typed_call!(super::FAMILY, 0x00a9_4360, construct(e, memory))
}

// Typed from 00a94570
/// `NiSwitchNode::LoadBinary`: loads `NiNode`, flags (legacy or 2-byte stream read), 4-byte index, and sets flag bit 1.
pub fn load_binary(e: &mut Engine, this: Ptr<NiSwitchNode>, stream: u32) {
    typed_call!(
        super::FAMILY,
        0x00a5_dd40,
        node::load_binary(e, this.cast(), stream)
    );
    let flags_address = this.addr().wrapping_add(NiSwitchNode::m_uFlags.off);
    if e.mem.u32(stream.wrapping_add(STREAM_FILE_VERSION)) < LEGACY_FLAGS_VERSION {
        let old = e.mem.u16(stream.wrapping_add(STREAM_LEGACY_FLAGS));
        e.mem.set_u16(flags_address, (old >> 6) & 0x1ff);
    } else {
        stream_io_stack(e, Ptr::new(stream), false, flags_address, 2);
    }
    stream_io_stack(
        e,
        Ptr::new(stream),
        false,
        this.addr().wrapping_add(NiSwitchNode::m_iIndex.off),
        4,
    );
    let flags = e.get(this, NiSwitchNode::m_uFlags);
    e.set(
        this,
        NiSwitchNode::m_uFlags,
        flags | FLAG_CONTROLLERS_ENABLED,
    );
}

// Typed from 00a94610
/// `NiSwitchNode::SaveBinary`: saves `NiNode`, 2-byte flags and 4-byte index.
pub fn save_binary(e: &mut Engine, this: Ptr<NiSwitchNode>, stream: u32) {
    typed_call!(
        super::FAMILY,
        0x00a5_e880,
        node::save_binary(e, this.cast(), stream)
    );
    stream_io_stack(
        e,
        Ptr::new(stream),
        true,
        this.addr().wrapping_add(NiSwitchNode::m_uFlags.off),
        2,
    );
    stream_io_stack(
        e,
        Ptr::new(stream),
        true,
        this.addr().wrapping_add(NiSwitchNode::m_iIndex.off),
        4,
    );
}

// Typed from 00a94680
/// `NiSwitchNode::GetViewerStrings`: appends `NiNode` strings, class name, `m_iIndex` and `m_bUpdateOnlyActive`.
pub fn get_viewer_strings(e: &mut Engine, this: Ptr<NiSwitchNode>, strings: Ptr<NiTArray>) {
    typed_call!(
        super::FAMILY,
        0x00a5_ea70,
        node::get_viewer_strings(e, this.cast(), strings.addr())
    );
    let class_name = e.mem.u32(SWITCH_NODE_RTTI);
    let text = e.call(VIEWER_STRING_NAME, &args![class_name]).u32();
    append_viewer_text(e, strings.cast(), text);
    let index = e.get(this, NiSwitchNode::m_iIndex);
    let text = e.call(VIEWER_STRING_INT, &args![TEXT_INDEX, index]).u32();
    append_viewer_text(e, strings.cast(), text);
    let only_active = e.get(this, NiSwitchNode::m_uFlags) & FLAG_UPDATE_ONLY_ACTIVE != 0;
    let text = e
        .call(
            VIEWER_STRING_BOOL,
            &args![TEXT_UPDATE_ONLY_ACTIVE, only_active],
        )
        .u32();
    append_viewer_text(e, strings.cast(), text);
}

/// This unit's functions, by exe address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00a9_3ca0, detach_child(Ptr<NiSwitchNode>, u32, u32)),
        entry!(0x00a9_3dd0, detach_child_at(Ptr<NiSwitchNode>, u32, u32)),
        entry!(0x00a9_3ef0, on_visible(Ptr<NiSwitchNode>, u32)),
        entry!(0x00a9_3f90, update_world_bound(Ptr<NiSwitchNode>)),
        entry!(
            0x00a9_4000,
            is_equal(Ptr<NiSwitchNode>, Ptr<NiSwitchNode>) -> bool
        ),
        entry!(
            0x00a9_4040,
            update_downward_pass(Ptr<NiSwitchNode>, u32, u32)
        ),
        entry!(
            0x00a9_4130,
            update_selected_downward_pass(Ptr<NiSwitchNode>, u32, u32)
        ),
        entry!(
            0x00a9_4220,
            update_rigid_downward_pass(Ptr<NiSwitchNode>, u32, u32)
        ),
        entry!(0x00a9_4300, update_controllers(Ptr<NiSwitchNode>, u32)),
        entry!(
            0x00a9_4360,
            construct(Ptr<NiSwitchNode>) -> Ptr<NiSwitchNode>
        ),
        entry!(0x00a9_43f0, get_rtti() -> u32),
        entry!(
            0x00a9_4400,
            scalar_deleting_destructor(Ptr<NiSwitchNode>, u8) -> Ptr<NiSwitchNode>
        ),
        entry!(0x00a9_4440, attach_child(Ptr<NiSwitchNode>, u32, u32)),
        entry!(0x00a9_44a0, set_at(Ptr<NiSwitchNode>, u32, u32, u32)),
        entry!(
            0x00a9_4500,
            create_clone(Ptr<NiSwitchNode>, u32) -> Ptr<NiSwitchNode>
        ),
        entry!(0x00a9_4550, create_object() -> Ptr<NiSwitchNode>),
        entry!(0x00a9_4570, load_binary(Ptr<NiSwitchNode>, u32)),
        entry!(0x00a9_4610, save_binary(Ptr<NiSwitchNode>, u32)),
        entry!(
            0x00a9_4680,
            get_viewer_strings(Ptr<NiSwitchNode>, Ptr<NiTArray>)
        ),
    ]
}
