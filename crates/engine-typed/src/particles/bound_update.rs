//! `NiPSysBoundUpdateModifier` lifecycle, cloning, streaming, equality, viewer strings, and strip
//! and mesh bound updates (`gamebryo-042`: 11 functions; `SetUpdateSkip` and `Update` are already
//! native in `modifiers.rs`).

use super::shared::{
    copy_global_point3, copy_words, push_viewer_class_name, push_viewer_string, stream_read,
    stream_write,
};
use super::{modifier_base, modifiers, strip_data, NiPSysBoundUpdateModifier, NiPSysData, FAMILY};
use crate::nimain::helpers::{ni_new, ni_sized_delete, viewer_i16};
use engine_core::ptr::Ptr;
use engine_core::x87::{
    x87_add, x87_load32, x87_m32, x87_mul, x87_quiet_bits, x87_store32, x87_sub,
};
use engine_core::{args, typed_call, Engine};

/// `NiPSysBoundUpdateModifier` vtable, size, RTTI record and label.
const VTABLE: u32 = 0x010c_0134;
const OBJECT_SIZE: u32 = 0x20;
const RTTI: u32 = 0x0120_2788;
const LABEL_UPDATE_SKIP: u32 = 0x010c_01d8;

/// Globals and overridable `MemoryManager::Deallocate` seam.
const MEMORY_MANAGER: u32 = 0x011f_6238;
const DEALLOCATE: u32 = 0x00aa_4060;
const POINT_ZERO: u32 = 0x011f_426c;
const EMPTY_BOUND: u32 = 0x011f_4288;
const HALF: u32 = 0x0101_1588;

/// Field offsets and stream version threshold.
const MODIFIER_TARGET: u32 = 0x10;
const SYSTEM_HAS_BOUND_UPDATE: u32 = 0xd9;
const STREAM_VERSION: u32 = 0xd8;
const VERSION_SKIP_FIELD: u32 = 0x0a01_0064;
const MESH_DATA_ROOT: u32 = 0x7c;
const ROOT_CHILDREN: u32 = 0xa0;
const CHILD_BOUND: u32 = 0x20;

fn clear_bound(e: &mut Engine, this: Ptr<NiPSysBoundUpdateModifier>, index: u32) {
    let bound = e
        .get(this, NiPSysBoundUpdateModifier::m_pkSkipBounds)
        .wrapping_add(0x10 * index);
    copy_global_point3(e, bound, POINT_ZERO);
    e.mem.set_u32(bound.wrapping_add(0x0c), 0.0f32.to_bits());
}

fn bound_step(skip: i16, active: u32, divisor: u32) -> i32 {
    let limit = (active / divisor) as i32 + 1;
    let step = i32::from(skip).min(limit);
    step.max(1)
}

fn advance_update_count(e: &mut Engine, this: Ptr<NiPSysBoundUpdateModifier>, step: i32) {
    let count = e
        .get(this, NiPSysBoundUpdateModifier::m_usUpdateCount)
        .wrapping_add(1);
    e.set(this, NiPSysBoundUpdateModifier::m_usUpdateCount, count);
    if i32::from(count) >= step {
        e.set(this, NiPSysBoundUpdateModifier::m_usUpdateCount, 0);
    }
}

fn first_particle_radius(e: &Engine, data: Ptr<NiPSysData>) -> u32 {
    let size = x87_load32(e.mem.u32(e.get(data, NiPSysData::m_pfSizes)));
    let radius = x87_m32(e.mem.u32(e.get(data, NiPSysData::m_pfRadii)));
    x87_store32(x87_mul(size, radius))
}

fn child_bound(e: &Engine, root: u32, index: u32) -> u32 {
    let children = e.mem.u32(root.wrapping_add(ROOT_CHILDREN));
    let child = e.mem.u32(children.wrapping_add(4 * index));
    let bound = e.mem.u32(child.wrapping_add(CHILD_BOUND));
    if bound == 0 {
        EMPTY_BOUND
    } else {
        bound
    }
}

fn merge_bounds(e: &mut Engine, this: Ptr<NiPSysBoundUpdateModifier>, step: i32, bound: u32) {
    if step <= 1 {
        return;
    }
    for index in 1..step as u32 {
        let bounds = e.get(this, NiPSysBoundUpdateModifier::m_pkSkipBounds);
        let other = bounds.wrapping_add(0x10 * index);
        if !(0.0 == x87_m32(e.mem.u32(other.wrapping_add(0x0c)))) {
            typed_call!(
                crate::culling::FAMILY,
                0x00a7_f3f0,
                crate::culling::bound::merge(e, Ptr::new(bound), Ptr::new(other))
            );
        }
    }
}

// Typed from 00c2d710
pub fn get_rtti(_e: &mut Engine) -> u32 {
    RTTI
}

// Typed from 00c2d6d0
pub fn link_object(e: &mut Engine, this: Ptr, stream: Ptr) {
    typed_call!(
        FAMILY,
        0x00c3_1650,
        modifier_base::link_object(e, this.cast(), stream)
    );
}

// Typed from 00c2d6e0
pub fn is_equal(
    e: &mut Engine,
    this: Ptr<NiPSysBoundUpdateModifier>,
    other: Ptr<NiPSysBoundUpdateModifier>,
) -> bool {
    if !typed_call!(
        FAMILY,
        0x00c3_1830,
        modifier_base::is_equal(e, this.cast(), other.cast())
    ) {
        return false;
    }
    e.get(other, NiPSysBoundUpdateModifier::m_sUpdateSkip)
        == e.get(this, NiPSysBoundUpdateModifier::m_sUpdateSkip)
}

// Typed from 00c2dc70
pub fn set_system_pointer(e: &mut Engine, this: Ptr<NiPSysBoundUpdateModifier>, system: u32) {
    let old = e.mem.u32(this.addr().wrapping_add(MODIFIER_TARGET));
    if old != 0 {
        e.mem.set_u8(old.wrapping_add(SYSTEM_HAS_BOUND_UPDATE), 0);
    }
    if system != 0 {
        e.mem
            .set_u8(system.wrapping_add(SYSTEM_HAS_BOUND_UPDATE), 1);
    }
    typed_call!(
        FAMILY,
        0x00c3_1640,
        modifier_base::set_system_pointer(e, this.cast(), system)
    );
}

// Typed from 00c2dca0
pub fn scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr<NiPSysBoundUpdateModifier>,
    flags: u32,
) -> Ptr<NiPSysBoundUpdateModifier> {
    let bounds = e.get(this, NiPSysBoundUpdateModifier::m_pkSkipBounds);
    e.mem.set_u32(this.addr(), VTABLE);
    e.call(DEALLOCATE, &args![MEMORY_MANAGER, bounds]);
    typed_call!(FAMILY, 0x00c3_1750, modifier_base::destruct(e, this.cast()));
    if flags & 1 != 0 {
        ni_sized_delete(e, this.addr(), OBJECT_SIZE);
    }
    this
}

// Typed from 00c2dec0
pub fn create_clone(
    e: &mut Engine,
    this: Ptr<NiPSysBoundUpdateModifier>,
    process: Ptr,
) -> Ptr<NiPSysBoundUpdateModifier> {
    let clone = Ptr::<NiPSysBoundUpdateModifier>::new(ni_new(e, OBJECT_SIZE));
    if !clone.is_null() {
        typed_call!(
            FAMILY,
            0x00c3_1720,
            modifier_base::construct(e, clone.cast())
        );
        e.mem.set_u32(clone.addr(), VTABLE);
        e.set(clone, NiPSysBoundUpdateModifier::m_sUpdateSkip, 0);
        e.set(clone, NiPSysBoundUpdateModifier::m_usUpdateCount, 0);
        e.set(clone, NiPSysBoundUpdateModifier::m_pkSkipBounds, 0);
    }
    typed_call!(
        FAMILY,
        0x00c3_1780,
        modifier_base::copy_members(e, this.cast(), clone.cast(), process)
    );
    let skip_i16 = e.get(this, NiPSysBoundUpdateModifier::m_sUpdateSkip);
    let skip = u32::from(u16::from_ne_bytes(skip_i16.to_ne_bytes()));
    typed_call!(
        FAMILY,
        0x00c2_d720,
        modifiers::set_update_skip(e, clone, skip)
    );
    clone
}

// Typed from 00c2d880
pub fn strip_bound_update(
    e: &mut Engine,
    this: Ptr<NiPSysBoundUpdateModifier>,
    _time: f32,
    data: Ptr<NiPSysData>,
) {
    type B = NiPSysBoundUpdateModifier;
    let active = u32::from(e.get(data, NiPSysData::m_usActive));
    if e.get(this, B::m_sUpdateSkip) == -1 {
        let vertices = u32::from(e.get(data, NiPSysData::m_usVertices));
        typed_call!(
            FAMILY,
            0x00c2_d720,
            modifiers::set_update_skip(e, this, vertices / 10 + 1)
        );
    }
    let step = bound_step(e.get(this, B::m_sUpdateSkip), active, 10);
    let first = e.get(data, NiPSysData::m_pkVertex);
    let mut low = [
        x87_quiet_bits(e.mem.u32(first)),
        x87_quiet_bits(e.mem.u32(first.wrapping_add(4))),
        x87_quiet_bits(e.mem.u32(first.wrapping_add(8))),
    ];
    let mut high = low;
    let mut index = i32::from(e.get(this, B::m_usUpdateCount));
    while index < active as i32 {
        let particle = (index as u32) & 0xffff;
        let count = typed_call!(
            FAMILY,
            0x00c2_5db0,
            strip_data::point_count(e, data.cast(), particle)
        );
        let mut point_index: u16 = 0;
        while point_index < count {
            let j = u32::from(point_index);
            let point = typed_call!(
                FAMILY,
                0x00c2_5e00,
                strip_data::point_at(e, data.cast(), particle, j)
            );
            let factor = typed_call!(
                FAMILY,
                0x00c2_5e40,
                strip_data::point_radius(e, data.cast(), particle, j)
            );
            let other = typed_call!(
                FAMILY,
                0x00c2_5e20,
                strip_data::point_size(e, data.cast(), particle, j)
            );
            let reach = x87_load32(x87_store32(x87_mul(other, factor)));
            let x = x87_load32(e.mem.u32(point));
            let t = x87_store32(x87_sub(x, reach));
            if !PartialOrd::gt(&x87_load32(t), &x87_load32(low[0])) {
                low[0] = t;
            }
            let t = x87_store32(x87_add(x87_load32(e.mem.u32(point)), reach));
            if !PartialOrd::lt(&x87_load32(t), &x87_load32(high[0])) {
                high[0] = t;
            }
            let t = x87_store32(x87_sub(x87_load32(e.mem.u32(point + 4)), reach));
            if !PartialOrd::gt(&x87_load32(t), &x87_load32(low[1])) {
                low[1] = t;
            }
            let t = x87_store32(x87_add(reach, x87_m32(e.mem.u32(point + 4))));
            if !PartialOrd::lt(&x87_load32(t), &x87_load32(high[1])) {
                high[1] = t;
            }
            let t = x87_store32(x87_sub(x87_load32(e.mem.u32(point + 8)), reach));
            if !PartialOrd::gt(&x87_load32(t), &x87_load32(low[2])) {
                low[2] = t;
            }
            let t = x87_store32(x87_add(reach, x87_m32(e.mem.u32(point + 8))));
            if !PartialOrd::lt(&x87_load32(t), &x87_load32(high[2])) {
                high[2] = t;
            }
            point_index = point_index.wrapping_add(1);
        }
        index = index.wrapping_add(step);
    }
    let low = low.map(x87_load32);
    let high = high.map(x87_load32);
    let slot_index = u32::from(e.get(this, B::m_usUpdateCount));
    let slot = e
        .get(this, B::m_pkSkipBounds)
        .wrapping_add(slot_index * 0x10);
    let sum: [u32; 3] = std::array::from_fn(|i| x87_store32(x87_add(high[i], low[i])));
    let half = e.global::<f64>(HALF);
    let center = [
        x87_store32(x87_mul(x87_load32(sum[0]), half)),
        x87_store32(x87_mul(x87_load32(sum[1]), half)),
        x87_store32(x87_mul(half, x87_m32(sum[2]))),
    ];
    for (i, word) in (0u32..).zip(center) {
        e.mem.set_u32(slot.wrapping_add(4 * i), word);
    }
    let extent: [u32; 3] = std::array::from_fn(|i| x87_store32(x87_sub(high[i], low[i])));
    let extent = extent.map(x87_load32);
    let xx = x87_mul(extent[0], extent[0]);
    let yy = x87_mul(extent[1], extent[1]);
    let zz = x87_mul(extent[2], extent[2]);
    let squared = x87_store32(x87_add(x87_add(yy, xx), zz));
    let root = typed_call!(
        crate::crt::FAMILY,
        0x00ec_6040,
        crate::crt::math::ci_sqrt(e, x87_load32(squared))
    );
    let radius = x87_store32(x87_mul(x87_load32(x87_store32(root)), half));
    let slot_index = u32::from(e.get(this, B::m_usUpdateCount));
    let slot = e
        .get(this, B::m_pkSkipBounds)
        .wrapping_add(slot_index * 0x10);
    e.mem.set_u32(slot.wrapping_add(0x0c), radius);
    e.with_stack(0x10, |e, bound| {
        let bound = bound.addr();
        let mut index = step;
        while index < i32::from(e.get(this, B::m_sUpdateSkip)) {
            clear_bound(e, this, index as u32);
            index += 1;
        }
        let slot_index = u32::from(e.get(this, B::m_usUpdateCount));
        let slot = e
            .get(this, B::m_pkSkipBounds)
            .wrapping_add(slot_index * 0x10);
        copy_words(e, bound, slot, 3);
        e.mem.set_u32(
            bound.wrapping_add(0x0c),
            x87_quiet_bits(e.mem.u32(slot.wrapping_add(0x0c))),
        );
        merge_bounds(e, this, step, bound);
        let radius = x87_quiet_bits(e.mem.u32(bound.wrapping_add(0x0c)));
        let center_addr = data.addr().wrapping_add(NiPSysData::m_kBound.off);
        e.mem.set_u32(center_addr.wrapping_add(0x0c), radius);
        copy_words(e, center_addr, bound, 3);
        if 0.0 == x87_load32(radius) {
            let radius = first_particle_radius(e, data);
            e.mem.set_u32(center_addr.wrapping_add(0x0c), radius);
        }
    });
    advance_update_count(e, this, step);
}

// Typed from 00c2dce0
pub fn mesh_bound_update(
    e: &mut Engine,
    this: Ptr<NiPSysBoundUpdateModifier>,
    _time: f32,
    data: Ptr<NiPSysData>,
) {
    type B = NiPSysBoundUpdateModifier;
    let active = u32::from(e.get(data, NiPSysData::m_usActive));
    let root = e.mem.u32(data.addr().wrapping_add(MESH_DATA_ROOT));
    if e.get(this, B::m_sUpdateSkip) == -1 {
        let vertices = u32::from(e.get(data, NiPSysData::m_usVertices));
        typed_call!(
            FAMILY,
            0x00c2_d720,
            modifiers::set_update_skip(e, this, vertices / 20 + 1)
        );
    }
    let step = bound_step(e.get(this, B::m_sUpdateSkip), active, 20);
    e.with_stack(0x10, |e, bound| {
        let bound = bound.addr();
        let first = child_bound(e, root, 0);
        copy_words(e, bound, first, 4);
        let mut index = i32::from(e.get(this, B::m_usUpdateCount));
        while index < active as i32 {
            let other = child_bound(e, root, index as u32);
            typed_call!(
                crate::culling::FAMILY,
                0x00a7_f3f0,
                crate::culling::bound::merge(e, Ptr::new(bound), Ptr::new(other))
            );
            index = index.wrapping_add(step);
        }
        let slot_index = u32::from(e.get(this, B::m_usUpdateCount));
        let slot = e
            .get(this, B::m_pkSkipBounds)
            .wrapping_add(slot_index * 0x10);
        copy_words(e, slot, bound, 3);
        let slot_index = u32::from(e.get(this, B::m_usUpdateCount));
        let slot = e
            .get(this, B::m_pkSkipBounds)
            .wrapping_add(slot_index * 0x10);
        e.mem.set_u32(
            slot.wrapping_add(0x0c),
            x87_quiet_bits(e.mem.u32(bound.wrapping_add(0x0c))),
        );
        let mut index = step;
        while index < i32::from(e.get(this, B::m_sUpdateSkip)) {
            clear_bound(e, this, index as u32);
            index += 1;
        }
        merge_bounds(e, this, step, bound);
        if 0.0 == x87_m32(e.mem.u32(bound.wrapping_add(0x0c))) {
            let radius = first_particle_radius(e, data);
            e.mem.set_u32(bound.wrapping_add(0x0c), radius);
        }
        let radius = x87_quiet_bits(e.mem.u32(bound.wrapping_add(0x0c)));
        let target = e.mem.u32(root.wrapping_add(CHILD_BOUND));
        e.mem.set_u32(target, e.mem.u32(bound));
        e.mem.set_u32(target.wrapping_add(4), e.mem.u32(bound + 4));
        e.mem
            .set_u32(target.wrapping_add(0x0c), x87_quiet_bits(radius));
        e.mem.set_u32(target.wrapping_add(8), e.mem.u32(bound + 8));
    });
    advance_update_count(e, this, step);
}

// Typed from 00c2e370
pub fn load_binary(e: &mut Engine, this: Ptr<NiPSysBoundUpdateModifier>, stream: Ptr) {
    let s = stream.addr();
    typed_call!(
        FAMILY,
        0x00c3_18b0,
        modifier_base::load_binary(e, this.cast(), stream)
    );
    let version = e.mem.u32(s.wrapping_add(STREAM_VERSION));
    let skip = e.with_stack(8, |e, frame| {
        let local = frame.addr();
        let argument_slot = frame.addr() + 4;
        e.mem.set_u32(local, this.addr());
        if version <= VERSION_SKIP_FIELD {
            stream_read(e, s, local, 2, 2, argument_slot);
            e.mem.u32(local)
        } else {
            let field = this
                .addr()
                .wrapping_add(NiPSysBoundUpdateModifier::m_sUpdateSkip.off);
            stream_read(e, s, field, 2, 2, argument_slot);
            u32::from(e.mem.u16(field))
        }
    });
    typed_call!(
        FAMILY,
        0x00c2_d720,
        modifiers::set_update_skip(e, this, skip)
    );
}

// Typed from 00c2e3f0
pub fn save_binary(e: &mut Engine, this: Ptr<NiPSysBoundUpdateModifier>, stream: Ptr) {
    typed_call!(
        FAMILY,
        0x00c3_1950,
        modifier_base::save_binary(e, this.cast(), stream)
    );
    e.with_stack(4, |e, slot| {
        let skip = this
            .addr()
            .wrapping_add(NiPSysBoundUpdateModifier::m_sUpdateSkip.off);
        stream_write(e, stream.addr(), skip, 2, slot.addr());
    });
}

// Typed from 00c2e430
pub fn get_viewer_strings(e: &mut Engine, this: Ptr<NiPSysBoundUpdateModifier>, strings: Ptr) {
    typed_call!(
        FAMILY,
        0x00c3_19e0,
        modifier_base::get_viewer_strings(e, this.cast(), strings)
    );
    push_viewer_class_name(e, strings, RTTI);
    let skip = e.get(this, NiPSysBoundUpdateModifier::m_sUpdateSkip);
    let text = viewer_i16(e, LABEL_UPDATE_SKIP, skip);
    push_viewer_string(e, strings, text);
}
