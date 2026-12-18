//! `NiUnionBV` (22 functions including the folded `NiTArray::AddFirstEmpty`
//! at `00a64330`): composite bounding volume lifecycle, intersection dispatch over child volumes,
//! binary streaming and viewer strings.

use super::bounding_volume;
use super::bv_common::{
    append_formatted_viewer_string, stream_transfer, BINARY_STREAM_READ, BINARY_STREAM_WRITE,
    MEMORY_ALLOCATE, MEMORY_DEALLOCATE, MEMORY_MANAGER, NI_SPRINTF, STREAM_INPUT, STREAM_OUTPUT,
};
use super::bv_dispatch;
use super::FAMILY;
use crate::{dispatch, image, scene};
use engine_core::ptr::Ptr;
use engine_core::x87::x87_quiet_bits;
use engine_core::{args, entry, typed_call, AbiFn, Engine};

/// `NiTArray::SetSize` (`00a90180`, `thiscall(array, new_capacity)`).
/// `NiUnionBV` vtable (`010f1778`), child array vtables (`010f1770`, `010f17ac`), base vtable.
const NI_UNION_BV_VTABLE: u32 = 0x010f_1778;
const BOUNDING_VOLUME_ARRAY_VTABLE: u32 = 0x010f_1770;
const BOUNDING_VOLUME_PRIMITIVE_ARRAY_VTABLE: u32 = 0x010f_17ac;
const NI_BOUNDING_VOLUME_VTABLE: u32 = 0x010f_16f4;
/// `"%s = UNION_BV"` and `"   child %i"` in `.rdata`.
const UNION_BV_FORMAT: u32 = 0x010f_17bc;
const CHILD_FORMAT: u32 = 0x010f_17b0;

image! {
    /// `NiTArray<T>` header (0x10 bytes): vtable, base pointer, 16-bit capacity, size,
    /// non-null count (`m_usESize`), and grow-by step.
    pub struct NiPointerArray / NiPointerArrayImage: 0x10 {
        0x00 m_vtable: u32,
        0x04 m_pBase: u32,
        0x08 m_usMaxSize: u16,
        0x0a m_usSize: u16,
        0x0c m_usESize: u16,
        0x0e m_usGrowBy: u16,
    }

    /// `NiUnionBV` (Xbox PDB), 0x18 bytes: vtable, embedded `NiTPrimitiveArray<NiBoundingVolume*>`
    /// at `+0x04`, and `m_uiWhichObjectIntersect` at `+0x14`.
    pub struct NiUnionBV / NiUnionBVImage: 0x18 {
        0x00 m_vtable: u32,
        0x04 m_kBoundingVolume_vtable: u32,
        0x08 m_kBoundingVolume_pBase: u32,
        0x0c m_kBoundingVolume_usMaxSize: u16,
        0x0e m_kBoundingVolume_usSize: u16,
        0x10 m_kBoundingVolume_usESize: u16,
        0x12 m_kBoundingVolume_usGrowBy: u16,
        0x14 m_uiWhichObjectIntersect: u32,
    }
}

#[inline]
fn child(e: &Engine, union: Ptr<NiUnionBV>, index: u32) -> u32 {
    let base = e.get(union, NiUnionBV::m_kBoundingVolume_pBase);
    e.mem.u32(base.wrapping_add(index.wrapping_mul(4)))
}

#[inline]
fn child_count(e: &Engine, union: Ptr<NiUnionBV>) -> u32 {
    u32::from(e.get(union, NiUnionBV::m_kBoundingVolume_usSize))
}

#[inline]
fn volume_array(union: Ptr<NiUnionBV>) -> Ptr {
    Ptr::new(union.addr().wrapping_add(4))
}

/// Tests each child of `union` in order, recording the first hitting index into
/// `m_uiWhichObjectIntersect`.
fn any_child_hit(
    e: &mut Engine,
    union: Ptr<NiUnionBV>,
    mut test_child: impl FnMut(&mut Engine, u32) -> bool,
) -> bool {
    let mut index = 0u32;
    while index < child_count(e, union) {
        let volume = child(e, union, index);
        if test_child(e, volume) {
            e.set(union, NiUnionBV::m_uiWhichObjectIntersect, index);
            return true;
        }
        index = index.wrapping_add(1);
    }
    false
}

/// Tests every `(first_child, second_child)` pair in row-major order, recording both hitting
/// indices into their respective `m_uiWhichObjectIntersect`.
fn any_child_pair_hit(
    e: &mut Engine,
    first: Ptr<NiUnionBV>,
    second: Ptr<NiUnionBV>,
    mut test_pair: impl FnMut(&mut Engine, u32, u32) -> bool,
) -> bool {
    let mut outer = 0u32;
    while outer < child_count(e, first) {
        let first_child = child(e, first, outer);
        let mut inner = 0u32;
        while inner < child_count(e, second) {
            let second_child = child(e, second, inner);
            if test_pair(e, first_child, second_child) {
                e.set(first, NiUnionBV::m_uiWhichObjectIntersect, outer);
                e.set(second, NiUnionBV::m_uiWhichObjectIntersect, inner);
                return true;
            }
            inner = inner.wrapping_add(1);
        }
        outer = outer.wrapping_add(1);
    }
    false
}

// Typed from 00a64330
/// `NiTArray<T*>::AddFirstEmpty` (folded with `NiUnionBV::AddBoundingVolume` in ICF).
pub fn array_add_first_empty(e: &mut Engine, this: Ptr<NiPointerArray>, element: Ptr) -> u32 {
    let value = e.mem.u32(element.addr());
    if value == 0 {
        return u32::MAX;
    }
    let size = e.get(this, NiPointerArray::m_usSize);
    let mut index = 0u16;
    if size != 0 {
        loop {
            let base = e.get(this, NiPointerArray::m_pBase);
            let slot = base.wrapping_add(u32::from(index).wrapping_mul(4));
            if e.mem.u32(slot) == 0 {
                e.mem.set_u32(slot, value);
                let present = e.get(this, NiPointerArray::m_usESize);
                e.set(this, NiPointerArray::m_usESize, present.wrapping_add(1));
                return u32::from(index);
            }
            index = index.wrapping_add(1);
            if index >= e.get(this, NiPointerArray::m_usSize) {
                break;
            }
        }
    }
    let used = u32::from(e.get(this, NiPointerArray::m_usSize));
    if used >= u32::from(e.get(this, NiPointerArray::m_usMaxSize)) {
        let grow = u32::from(e.get(this, NiPointerArray::m_usGrowBy));
        engine_core::typed_call!(
            crate::nimain::FAMILY,
            0x00a9_0180,
            crate::nimain::old_screen_space::element_array_set_size(
                e,
                crate::word_as(this),
                crate::word_as(grow.wrapping_add(used))
            )
        );
    }
    typed_call!(
        scene::FAMILY,
        0x00ba_3aa0,
        scene::frame::texture_array_set_at(e, Ptr::new(this.addr()), used, element)
    );
    used
}

// Typed from 00e9e860
/// `NiUnionBV::RemoveAllBoundingVolumes`: deletes every non-null child via virtual slot `+8`
/// (flag 1), clears every slot below size, and resets `m_usSize` and `m_usESize` to 0.
pub fn remove_all_bounding_volumes(e: &mut Engine, this: Ptr<NiUnionBV>) {
    let mut index = 0u32;
    while index < child_count(e, this) {
        let volume = child(e, this, index);
        if volume != 0 {
            e.vcall(volume, 8, &args![1u32]);
        }
        index = index.wrapping_add(1);
    }
    let mut index = 0u16;
    while u32::from(index) < child_count(e, this) {
        let base = e.get(this, NiUnionBV::m_kBoundingVolume_pBase);
        e.mem
            .set_u32(base.wrapping_add(u32::from(index).wrapping_mul(4)), 0);
        index = index.wrapping_add(1);
    }
    e.set(this, NiUnionBV::m_kBoundingVolume_usSize, 0);
    e.set(this, NiUnionBV::m_kBoundingVolume_usESize, 0);
}

// Typed from 00e9e8c0
/// `NiUnionBV::operator==` (vtable slot `+0x24`).
pub fn equal(e: &mut Engine, this: Ptr<NiUnionBV>, other: Ptr<NiUnionBV>) -> bool {
    if e.vcall(other.addr(), 0xc, &args![]).u32() != 4 {
        return false;
    }
    if e.get(this, NiUnionBV::m_kBoundingVolume_usSize)
        != e.get(other, NiUnionBV::m_kBoundingVolume_usSize)
    {
        return false;
    }
    let mut index = 0u32;
    while index < child_count(e, this) {
        let mine = child(e, this, index);
        let theirs = child(e, other, index);
        if e.vcall(mine, 0x28, &args![theirs]).bool() {
            return false;
        }
        index = index.wrapping_add(1);
    }
    true
}

// Typed from 00e9e930
/// `NiUnionBV::UpdateWorldData`.
pub fn update_world_data(
    e: &mut Engine,
    this: Ptr<NiUnionBV>,
    model: Ptr<NiUnionBV>,
    transform: Ptr,
) {
    let mut index = 0u32;
    while index < child_count(e, this) {
        let volume = child(e, this, index);
        let model_child = child(e, model, index);
        e.vcall(volume, 0x14, &args![model_child, transform]);
        index = index.wrapping_add(1);
    }
}

// Typed from 00e9e980
/// `NiUnionBV::UnionOtherTestIntersect`.
pub fn union_other_test_intersect(
    e: &mut Engine,
    time: f32,
    union: Ptr<NiUnionBV>,
    other: Ptr,
    union_velocity: Ptr,
    other_velocity: Ptr,
) -> bool {
    any_child_hit(e, union, |e, volume| {
        let t = f32::from_bits(x87_quiet_bits(time.to_bits()));
        typed_call!(
            FAMILY,
            0x00e9_c8c0,
            bv_dispatch::test_volume_pair(
                e,
                t,
                Ptr::new(volume),
                other,
                union_velocity,
                other_velocity
            )
        ) != 0
    })
}

// Typed from 00e9e9e0
/// `NiUnionBV::UnionUnionTestIntersect`.
pub fn union_union_test_intersect(
    e: &mut Engine,
    time: f32,
    first: Ptr<NiUnionBV>,
    first_velocity: Ptr,
    second: Ptr<NiUnionBV>,
    second_velocity: Ptr,
) -> bool {
    any_child_pair_hit(e, first, second, |e, first_child, second_child| {
        let t = f32::from_bits(x87_quiet_bits(time.to_bits()));
        typed_call!(
            FAMILY,
            0x00e9_c8c0,
            bv_dispatch::test_volume_pair(
                e,
                t,
                Ptr::new(first_child),
                first_velocity,
                Ptr::new(second_child),
                second_velocity
            )
        ) != 0
    })
}

// Typed from 00e9ea70
/// `NiUnionBV::UnionTriTestIntersect`.
#[allow(clippy::too_many_arguments)]
pub fn union_tri_test_intersect(
    e: &mut Engine,
    time: f32,
    union: Ptr<NiUnionBV>,
    word2: u32,
    word3: u32,
    word4: u32,
    word5: u32,
    word6: u32,
) -> bool {
    any_child_hit(e, union, |e, volume| {
        let t = f32::from_bits(x87_quiet_bits(time.to_bits()));
        typed_call!(
            FAMILY,
            0x00e9_ca10,
            bv_dispatch::test_volume_triangle(
                e,
                t,
                Ptr::new(volume),
                Ptr::new(word2),
                Ptr::new(word3),
                Ptr::new(word4),
                Ptr::new(word5),
                Ptr::new(word6)
            )
        ) != 0
    })
}

// Typed from 00e9eae0
/// `NiUnionBV::UnionOtherFindIntersect`.
#[allow(clippy::too_many_arguments)]
pub fn union_other_find_intersect(
    e: &mut Engine,
    time: f32,
    union: Ptr<NiUnionBV>,
    word2: u32,
    word3: u32,
    word4: u32,
    word5: u32,
    word6: u32,
    word7: u32,
    word8: u32,
    word9: u32,
) -> bool {
    any_child_hit(e, union, |e, volume| {
        let t = f32::from_bits(x87_quiet_bits(time.to_bits()));
        typed_call!(
            FAMILY,
            0x00e9_c950,
            bv_dispatch::find_volume_pair(
                e,
                t,
                Ptr::new(volume),
                Ptr::new(word2),
                Ptr::new(word3),
                Ptr::new(word4),
                Ptr::new(word5),
                Ptr::new(word6),
                word7,
                Ptr::new(word8),
                Ptr::new(word9)
            )
        ) != 0
    })
}

// Typed from 00e9eb60
/// `NiUnionBV::UnionUnionFindIntersect`.
#[allow(clippy::too_many_arguments)]
pub fn union_union_find_intersect(
    e: &mut Engine,
    time: f32,
    first: Ptr<NiUnionBV>,
    word2: u32,
    second: Ptr<NiUnionBV>,
    word4: u32,
    word5: u32,
    word6: u32,
    word7: u32,
    word8: u32,
    word9: u32,
) -> bool {
    any_child_pair_hit(e, first, second, |e, first_child, second_child| {
        let t = f32::from_bits(x87_quiet_bits(time.to_bits()));
        typed_call!(
            FAMILY,
            0x00e9_c950,
            bv_dispatch::find_volume_pair(
                e,
                t,
                Ptr::new(first_child),
                Ptr::new(word2),
                Ptr::new(second_child),
                Ptr::new(word4),
                Ptr::new(word5),
                Ptr::new(word6),
                word7,
                Ptr::new(word8),
                Ptr::new(word9)
            )
        ) != 0
    })
}

// Typed from 00e9ec10
/// `NiUnionBV::UnionTriFindIntersect`.
#[allow(clippy::too_many_arguments)]
pub fn union_tri_find_intersect(
    e: &mut Engine,
    time: f32,
    union: Ptr<NiUnionBV>,
    word2: u32,
    word3: u32,
    word4: u32,
    word5: u32,
    word6: u32,
    word7: u32,
    word8: u32,
    word9: u32,
    word10: u32,
    word11: u32,
) -> bool {
    any_child_hit(e, union, |e, volume| {
        let t = f32::from_bits(x87_quiet_bits(time.to_bits()));
        typed_call!(
            FAMILY,
            0x00e9_ca50,
            bv_dispatch::find_volume_triangle(
                e,
                t,
                Ptr::new(volume),
                Ptr::new(word2),
                Ptr::new(word3),
                Ptr::new(word4),
                Ptr::new(word5),
                Ptr::new(word6),
                Ptr::new(word7),
                Ptr::new(word8),
                word9,
                Ptr::new(word10),
                Ptr::new(word11)
            )
        ) != 0
    })
}

// Typed from 00e9ec90
/// `NiTArray<NiBoundingVolume*>::_scalar_deleting_destructor_`.
pub fn bv_array_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.mem.set_u32(this.addr(), BOUNDING_VOLUME_ARRAY_VTABLE);
    let elements = e.mem.u32(this.addr().wrapping_add(4));
    typed_call!(
        dispatch::FAMILY,
        0x00aa_10f0,
        dispatch::object_callbacks::release(e, Ptr::new(elements))
    );
    if flags & 1 != 0 {
        e.call(MEMORY_DEALLOCATE, &args![MEMORY_MANAGER, this]);
    }
    this
}

// Typed from 00e9ecc0
/// `NiUnionBV::Type` (vtable slot `+0xc`): 4 (`UNION_BV`).
pub fn bv_type(_e: &mut Engine, _this: Ptr<NiUnionBV>) -> u32 {
    4
}

// Typed from 00e9ecd0
/// `NiUnionBV::Copy`.
pub fn copy(e: &mut Engine, this: Ptr<NiUnionBV>, other: Ptr<NiUnionBV>) {
    if e.vcall(other.addr(), 0xc, &args![]).u32() != 4 {
        return;
    }
    typed_call!(FAMILY, 0x00e9_e860, remove_all_bounding_volumes(e, this));
    let count = u32::from(e.get(other, NiUnionBV::m_kBoundingVolume_usSize));
    engine_core::typed_call!(
        crate::nimain::FAMILY,
        0x00a9_0180,
        crate::nimain::old_screen_space::element_array_set_size(
            e,
            crate::word_as(volume_array(this)),
            crate::word_as(count)
        )
    );
    e.with_stack(4, |e, created_slot| {
        let mut index = 0u32;
        while index < child_count(e, other) {
            let source = child(e, other, index);
            let created = e.vcall(source, 0x18, &args![]).u32();
            e.mem.set_u32(created_slot.addr(), created);
            e.vcall(created, 0x20, &args![source]);
            typed_call!(
                scene::FAMILY,
                0x00ba_3aa0,
                scene::frame::texture_array_set_at(e, volume_array(this), index, created_slot)
            );
            index = index.wrapping_add(1);
        }
    });
}

// Typed from 00e9ed50
/// `NiUnionBV::SaveBinary`.
pub fn save_binary(e: &mut Engine, this: Ptr<NiUnionBV>, stream: Ptr) {
    typed_call!(
        FAMILY,
        0x00e9_cb10,
        bounding_volume::save_binary(e, Ptr::new(this.addr()), stream)
    );
    e.with_stack(4, |e, count| {
        let value = child_count(e, this);
        e.mem.set_u32(count.addr(), value);
        let writer = e.mem.u32(stream.addr().wrapping_add(STREAM_OUTPUT));
        stream_transfer(e, writer, BINARY_STREAM_WRITE, count.addr(), 4);
    });
    let mut index = 0u32;
    while index < child_count(e, this) {
        let volume = child(e, this, index);
        if volume != 0 {
            e.vcall(volume, 4, &args![stream]);
        }
        index = index.wrapping_add(1);
    }
}

// Typed from 00e9edd0
/// `NiUnionBV::NiUnionBV`: default constructor (initial capacity 2, grow-by 1).
pub fn construct(e: &mut Engine, this: Ptr<NiUnionBV>) -> Ptr<NiUnionBV> {
    e.mem.set_u32(this.addr(), NI_UNION_BV_VTABLE);
    e.set(this, NiUnionBV::m_kBoundingVolume_usMaxSize, 2);
    e.set(
        this,
        NiUnionBV::m_kBoundingVolume_vtable,
        BOUNDING_VOLUME_ARRAY_VTABLE,
    );
    e.set(this, NiUnionBV::m_kBoundingVolume_usGrowBy, 1);
    e.set(this, NiUnionBV::m_kBoundingVolume_usSize, 0);
    e.set(this, NiUnionBV::m_kBoundingVolume_usESize, 0);
    let elements = typed_call!(
        dispatch::FAMILY,
        0x00aa_1070,
        dispatch::runtime_objects::allocate_bytes(e, 8u32)
    )
    .addr();
    e.set(this, NiUnionBV::m_kBoundingVolume_pBase, elements);
    e.set(
        this,
        NiUnionBV::m_kBoundingVolume_vtable,
        BOUNDING_VOLUME_PRIMITIVE_ARRAY_VTABLE,
    );
    e.set(this, NiUnionBV::m_uiWhichObjectIntersect, 0);
    this
}

// Typed from 00e9ee20
/// `NiUnionBV::_scalar_deleting_destructor_`.
pub fn scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr<NiUnionBV>,
    flags: u32,
) -> Ptr<NiUnionBV> {
    e.mem.set_u32(this.addr(), NI_UNION_BV_VTABLE);
    typed_call!(FAMILY, 0x00e9_e860, remove_all_bounding_volumes(e, this));
    let elements = e.get(this, NiUnionBV::m_kBoundingVolume_pBase);
    e.set(
        this,
        NiUnionBV::m_kBoundingVolume_vtable,
        BOUNDING_VOLUME_ARRAY_VTABLE,
    );
    typed_call!(
        dispatch::FAMILY,
        0x00aa_10f0,
        dispatch::object_callbacks::release(e, Ptr::new(elements))
    );
    e.mem.set_u32(this.addr(), NI_BOUNDING_VOLUME_VTABLE);
    if flags & 1 != 0 {
        e.call(MEMORY_DEALLOCATE, &args![MEMORY_MANAGER, this]);
    }
    this
}

// Typed from 00e9ee60
/// `NiUnionBV` copy constructor.
pub fn copy_construct(
    e: &mut Engine,
    this: Ptr<NiUnionBV>,
    other: Ptr<NiUnionBV>,
) -> Ptr<NiUnionBV> {
    e.mem.set_u32(this.addr(), NI_UNION_BV_VTABLE);
    e.set(this, NiUnionBV::m_kBoundingVolume_usGrowBy, 1);
    e.set(this, NiUnionBV::m_kBoundingVolume_usMaxSize, 0);
    e.set(this, NiUnionBV::m_kBoundingVolume_usSize, 0);
    e.set(this, NiUnionBV::m_kBoundingVolume_usESize, 0);
    e.set(this, NiUnionBV::m_kBoundingVolume_pBase, 0);
    e.set(
        this,
        NiUnionBV::m_kBoundingVolume_vtable,
        BOUNDING_VOLUME_PRIMITIVE_ARRAY_VTABLE,
    );
    let count = u32::from(e.get(other, NiUnionBV::m_kBoundingVolume_usSize));
    engine_core::typed_call!(
        crate::nimain::FAMILY,
        0x00a9_0180,
        crate::nimain::old_screen_space::element_array_set_size(
            e,
            crate::word_as(volume_array(this)),
            crate::word_as(count)
        )
    );
    e.with_stack(4, |e, clone_slot| {
        let mut index = 0u32;
        while index < child_count(e, other) {
            let source = child(e, other, index);
            if source != 0 {
                let clone = e.vcall(source, 0x1c, &args![]).u32();
                e.mem.set_u32(clone_slot.addr(), clone);
                typed_call!(
                    scene::FAMILY,
                    0x00ba_3aa0,
                    scene::frame::texture_array_set_at(e, volume_array(this), index, clone_slot)
                );
            }
            index = index.wrapping_add(1);
        }
    });
    this
}

// Typed from 00e9eef0
/// `NiUnionBV::Create`: builds a matching union of newly created empty children.
pub fn create(e: &mut Engine, this: Ptr<NiUnionBV>) -> Ptr<NiUnionBV> {
    let block = e
        .call(MEMORY_ALLOCATE, &args![MEMORY_MANAGER, 0x18u32])
        .u32();
    let created: Ptr<NiUnionBV> = if block != 0 {
        typed_call!(FAMILY, 0x00e9_edd0, construct(e, Ptr::new(block)))
    } else {
        Ptr::NULL
    };
    let count = u32::from(e.get(this, NiUnionBV::m_kBoundingVolume_usSize));
    engine_core::typed_call!(
        crate::nimain::FAMILY,
        0x00a9_0180,
        crate::nimain::old_screen_space::element_array_set_size(
            e,
            crate::word_as(volume_array(created)),
            crate::word_as(count)
        )
    );
    let mut index = 0u32;
    while index < child_count(e, this) {
        let source = child(e, this, index);
        let value = e.vcall(source, 0x18, &args![]).u32();
        let base = e.get(created, NiUnionBV::m_kBoundingVolume_pBase);
        let slot = base.wrapping_add(index.wrapping_mul(4));
        if index >= u32::from(e.get(created, NiUnionBV::m_kBoundingVolume_usSize)) {
            let [low, high, _, _] = index.wrapping_add(1).to_le_bytes();
            e.set(
                created,
                NiUnionBV::m_kBoundingVolume_usSize,
                u16::from_le_bytes([low, high]),
            );
            if value != 0 {
                let present = e.get(created, NiUnionBV::m_kBoundingVolume_usESize);
                e.set(
                    created,
                    NiUnionBV::m_kBoundingVolume_usESize,
                    present.wrapping_add(1),
                );
            }
        } else if value != 0 {
            if e.mem.u32(slot) == 0 {
                let present = e.get(created, NiUnionBV::m_kBoundingVolume_usESize);
                e.set(
                    created,
                    NiUnionBV::m_kBoundingVolume_usESize,
                    present.wrapping_add(1),
                );
            }
        } else if e.mem.u32(slot) != 0 {
            let present = e.get(created, NiUnionBV::m_kBoundingVolume_usESize);
            e.set(
                created,
                NiUnionBV::m_kBoundingVolume_usESize,
                present.wrapping_sub(1),
            );
        }
        let base = e.get(created, NiUnionBV::m_kBoundingVolume_pBase);
        e.mem
            .set_u32(base.wrapping_add(index.wrapping_mul(4)), value);
        index = index.wrapping_add(1);
    }
    created
}

// Typed from 00e9efb0
/// `NiUnionBV::Clone`.
pub fn clone(e: &mut Engine, this: Ptr<NiUnionBV>) -> Ptr<NiUnionBV> {
    let block = e
        .call(MEMORY_ALLOCATE, &args![MEMORY_MANAGER, 0x18u32])
        .u32();
    if block == 0 {
        return Ptr::NULL;
    }
    typed_call!(
        FAMILY,
        0x00e9_ee60,
        copy_construct(e, Ptr::new(block), this)
    )
}

// Typed from 00e9efe0
/// `NiUnionBV::CreateFromStream` loader callback.
pub fn load_from_stream(e: &mut Engine, stream: Ptr) -> Ptr<NiUnionBV> {
    let block = e
        .call(MEMORY_ALLOCATE, &args![MEMORY_MANAGER, 0x18u32])
        .u32();
    let union: Ptr<NiUnionBV> = if block != 0 {
        typed_call!(FAMILY, 0x00e9_edd0, construct(e, Ptr::new(block)))
    } else {
        Ptr::NULL
    };
    e.vcall(union.addr(), 0, &args![stream]);
    union
}

// Typed from 00e9f020
/// `NiUnionBV::LoadBinary`.
pub fn load_binary(e: &mut Engine, this: Ptr<NiUnionBV>, stream: Ptr) {
    typed_call!(
        scene::FAMILY,
        0x00a8_9af0,
        scene::helpers::nothing(e, Ptr::new(this.addr()), stream.addr())
    );
    e.with_stack(8, |e, locals| {
        let count_slot = locals.addr();
        let volume_slot = count_slot.wrapping_add(4);
        let reader = e.mem.u32(stream.addr().wrapping_add(STREAM_INPUT));
        stream_transfer(e, reader, BINARY_STREAM_READ, count_slot, 4);
        let mut read = 0u32;
        while read < e.mem.u32(count_slot) {
            let volume = typed_call!(
                FAMILY,
                0x00e9_cab0,
                bounding_volume::create_from_stream(e, stream)
            );
            e.mem.set_u32(volume_slot, volume);
            if volume != 0 {
                let size = child_count(e, this);
                let base = e.get(this, NiUnionBV::m_kBoundingVolume_pBase);
                let mut found = false;
                let mut index = 0u32;
                while index < size {
                    if e.mem.u32(base.wrapping_add(index.wrapping_mul(4))) == volume {
                        found = true;
                        break;
                    }
                    index = index.wrapping_add(1);
                }
                if !found {
                    typed_call!(
                        FAMILY,
                        0x00a6_4330,
                        array_add_first_empty(
                            e,
                            Ptr::<NiPointerArray>::new(volume_array(this).addr()),
                            Ptr::new(volume_slot)
                        )
                    );
                }
            }
            read = read.wrapping_add(1);
        }
    });
}

// Typed from 00e9f0b0
/// `NiUnionBV::AddViewerStrings`.
pub fn add_viewer_strings(e: &mut Engine, this: Ptr<NiUnionBV>, name: Ptr, strings: Ptr) {
    append_formatted_viewer_string(e, name, 0xc, UNION_BV_FORMAT, strings);
    let mut index = 0u32;
    while index < child_count(e, this) {
        let child_name = typed_call!(
            dispatch::FAMILY,
            0x00aa_1070,
            dispatch::runtime_objects::allocate_bytes(e, 0xdu32)
        )
        .addr();
        e.call(NI_SPRINTF, &args![child_name, 0xdu32, CHILD_FORMAT, index]);
        let volume = if index < child_count(e, this) {
            child(e, this, index)
        } else {
            0
        };
        e.vcall(volume, 0x2c, &args![child_name, strings]);
        index = index.wrapping_add(1);
    }
}

/// This module's functions, by exe address.
#[rustfmt::skip]
pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x00a6_4330, array_add_first_empty(Ptr<NiPointerArray>, Ptr) -> u32),
        entry!(0x00e9_e860, remove_all_bounding_volumes(Ptr<NiUnionBV>)),
        entry!(0x00e9_e8c0, equal(Ptr<NiUnionBV>, Ptr<NiUnionBV>) -> bool),
        entry!(0x00e9_e930, update_world_data(Ptr<NiUnionBV>, Ptr<NiUnionBV>, Ptr)),
        entry!(0x00e9_e980, union_other_test_intersect(f32, Ptr<NiUnionBV>, Ptr, Ptr, Ptr) -> bool),
        entry!(0x00e9_e9e0, union_union_test_intersect(f32, Ptr<NiUnionBV>, Ptr, Ptr<NiUnionBV>, Ptr) -> bool),
        entry!(0x00e9_ea70, union_tri_test_intersect(f32, Ptr<NiUnionBV>, u32, u32, u32, u32, u32) -> bool),
        entry!(0x00e9_eae0, union_other_find_intersect(f32, Ptr<NiUnionBV>, u32, u32, u32, u32, u32, u32, u32, u32) -> bool),
        entry!(0x00e9_eb60, union_union_find_intersect(f32, Ptr<NiUnionBV>, u32, Ptr<NiUnionBV>, u32, u32, u32, u32, u32, u32) -> bool),
        entry!(0x00e9_ec10, union_tri_find_intersect(f32, Ptr<NiUnionBV>, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32) -> bool),
        entry!(0x00e9_ec90, bv_array_scalar_deleting_destructor(Ptr, u32) -> Ptr),
        entry!(0x00e9_ecc0, bv_type(Ptr<NiUnionBV>) -> u32),
        entry!(0x00e9_ecd0, copy(Ptr<NiUnionBV>, Ptr<NiUnionBV>)),
        entry!(0x00e9_ed50, save_binary(Ptr<NiUnionBV>, Ptr)),
        entry!(0x00e9_edd0, construct(Ptr<NiUnionBV>) -> Ptr<NiUnionBV>),
        entry!(0x00e9_ee20, scalar_deleting_destructor(Ptr<NiUnionBV>, u32) -> Ptr<NiUnionBV>),
        entry!(0x00e9_ee60, copy_construct(Ptr<NiUnionBV>, Ptr<NiUnionBV>) -> Ptr<NiUnionBV>),
        entry!(0x00e9_eef0, create(Ptr<NiUnionBV>) -> Ptr<NiUnionBV>),
        entry!(0x00e9_efb0, clone(Ptr<NiUnionBV>) -> Ptr<NiUnionBV>),
        entry!(0x00e9_efe0, load_from_stream(Ptr) -> Ptr<NiUnionBV>),
        entry!(0x00e9_f020, load_binary(Ptr<NiUnionBV>, Ptr)),
        entry!(0x00e9_f0b0, add_viewer_strings(Ptr<NiUnionBV>, Ptr, Ptr)),
    ]
}
