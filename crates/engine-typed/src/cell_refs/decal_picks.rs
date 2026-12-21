use engine_core::prelude::*;
use engine_core::types::NiTPointerList;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

layout! {
    /// `BGSDecalManager` (Xbox PDB), 0x28 bytes. One instance (`pInstance`).
    pub struct BGSDecalManager: 0x28 {
        /// `spQueryTexture` (Xbox PDB): `NiPointer<BSRenderedTexture>`.
        0x00 spQueryTexture: Ptr,
        /// `bClearQueryTexture` (Xbox PDB).
        0x04 bClearQueryTexture: bool,
        /// `PendingSimpleDecalList` (Xbox PDB):
        /// `NiTPointerList<NiPointer<BSTempEffectSimpleDecal>>`.
        0x08 PendingSimpleDecalList: Inline<NiTPointerList>,
        /// `DecalEmitterList` (Xbox PDB): `NiTPointerList<BGSDecalEmitter*>`.
        0x14 DecalEmitterList: Inline<NiTPointerList>,
        /// `spQueryAccum` (Xbox PDB): `NiPointer<BSShaderAccumulator>`.
        0x20 spQueryAccum: Ptr,
        /// `spQueryCamera` (Xbox PDB): `NiPointer<NiCamera>`.
        0x24 spQueryCamera: Ptr,
    }
}

layout! {
    /// `bhkPickData` (Xbox PDB), 0xB0 bytes (the constructor
    /// `fn_004a3c20` writes up to +0xAC; offsets agree with the PC code).
    pub struct BhkPickData: 0xb0 {
        /// Base class `hkpWorldRayCastInput`.
        0x00 input: Inline<HkpWorldRayCastInput>,
        /// Base class `hkpWorldRayCastOutput`.
        0x30 output: Inline<HkpWorldRayCastOutput>,
        /// `hkLength` (Xbox PDB).
        0x90 hkLength: Inline<HkVector4>,
        /// `pCache` (Xbox PDB): `char*`.
        0xA0 pCache: Ptr,
        /// `pCloseCollector` (Xbox PDB): `hkpClosestRayHitCollector*`.
        0xA4 pCloseCollector: Ptr,
        /// `pAllCollector` (Xbox PDB): `hkpAllRayHitCollector*`.
        0xA8 pAllCollector: Ptr,
        /// `bPickFailed` (Xbox PDB).
        0xAC bPickFailed: bool,
    }
}

layout! {
    /// `hkpWorldRayCastOutput` (Havok), 0x60 bytes.
    pub struct HkpWorldRayCastOutput: 0x60 {
        /// The base class `hkpShapeRayCastOutput`.
        0x00 shape_output: Inline<HkpShapeRayCastOutput>,
        /// `m_rootCollidable` (`const hkpCollidable*`).
        0x50 m_rootCollidable: Ptr,
    }
}

layout! {
    /// `hkpShapeRayCastOutput` (Havok), 0x50 bytes: the collector output
    /// followed by the shape keys.
    pub struct HkpShapeRayCastOutput: 0x50 {
        /// The base class `hkpShapeRayCastCollectorOutput`.
        0x00 collector_output: Inline<HkpShapeRayCastCollectorOutput>,
        /// `m_shapeKeys[0]` (32 entries from here).
        0x20 m_shapeKey_0: i32,
        /// `m_shapeKeyIndex`.
        0x40 m_shapeKeyIndex: i32,
    }
}

layout! {
    /// `hkpShapeRayCastCollectorOutput` (Havok), 0x20 bytes.
    pub struct HkpShapeRayCastCollectorOutput: 0x20 {
        /// `m_normal`.
        0x00 m_normal: Inline<HkVector4>,
        /// `m_hitFraction`.
        0x10 m_hitFraction: f32,
        /// `m_extraInfo`.
        0x14 m_extraInfo: i32,
    }
}

layout! {
    /// `hkVector4` (Havok), 16 bytes.
    pub struct HkVector4: 0x10 {
        0x00 x: f32,
        0x04 y: f32,
        0x08 z: f32,
        0x0C w: f32,
    }
}

layout! {
    /// `hkpWorldRayCastInput` (Havok), 0x30 bytes.
    pub struct HkpWorldRayCastInput: 0x30 {
        /// `m_from`.
        0x00 m_from: Inline<HkVector4>,
        /// `m_to`.
        0x10 m_to: Inline<HkVector4>,
        /// `m_enableShapeCollectionFilter` (`hkBool`).
        0x20 m_enableShapeCollectionFilter: u8,
        /// `m_filterInfo`.
        0x24 m_filterInfo: u32,
    }
}
/// `NiTPointerListBase::RemoveAll`.
const LIST_REMOVE_ALL: u32 = 0x004e_d900;
/// Called on that singleton before the clean-up.
const PENDING_LOCK_BEGIN: u32 = 0x004a_0370;
/// Called on that singleton after the clean-up.
const PENDING_LOCK_END: u32 = 0x004a_03c0;
/// The four decal counters of `BGSDecalManager` (`iDecalsThisFrame`,
/// `iSkinnedDecalsThisFrame`, `iDecalCount`, `iSkinnedDecalCount`).
const DECAL_COUNTERS: u32 = 0x011c_57e4;

// Typed from 004a3f10
/// Copies the 16 bytes at `source` to `this` (the same `movaps` copy as
/// `fn_004a3c90`, without a return value).
pub fn fn_004a3f10(e: &mut Engine, this: Ptr, source: Ptr) {
    let bytes = e.mem.bytes(source.addr(), 16);
    e.mem.write(this.addr(), &bytes);
}

// Typed from 004a3c20
/// `bhkPickData` constructor (layout from the Xbox PDB): constructs the
/// input (`fn_004a3cc0`) and output (`fn_004a3d00`), copies the default
/// length vector (the global `0x01267e30`, from `0x00458b20`) to
/// `hkLength` and clears the cache, both collectors and `bPickFailed`.
/// Returns `this`.
pub fn fn_004a3c20(e: &mut Engine, this: Ptr<BhkPickData>) -> Ptr<BhkPickData> {
    typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_3cc0,
        crate::cell_refs::methods::hk_bool_construct(
            e,
            crate::word_as(this.at(BhkPickData::input))
        )
    );
    typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_3d00,
        crate::cell_refs::operations::hkp_world_ray_cast_output_construct(
            e,
            crate::word_as(this.at(BhkPickData::output))
        )
    );
    let default_length = typed_call!(
        crate::scene::FAMILY,
        0x0045_8b20,
        crate::scene::frame::zero_vector(e)
    )
    .into_ret()
    .ptr::<()>();
    let length = this.at(BhkPickData::hkLength).cast::<()>();
    typed_call!(
        crate::dispatch::FAMILY,
        0x004a_3c90,
        crate::dispatch::math::copy_16(e, crate::word_as(length), crate::word_as(default_length))
    )
    .into_ret()
    .ptr::<()>();
    e.set(this, BhkPickData::pCache, Ptr::NULL);
    e.set(this, BhkPickData::pCloseCollector, Ptr::NULL);
    e.set(this, BhkPickData::pAllCollector, Ptr::NULL);
    e.set(this, BhkPickData::bPickFailed, false);
    this
}

// Typed from 004a3da0
/// Converts the vector at `input` with `fn_004a3e00` into a temporary
/// `hkVector4` and passes it to the setter `0x0056d340` on `this`.
pub fn fn_004a3da0(e: &mut Engine, this: Ptr, input: Ptr) {
    e.with_stack(16, |e, temp| {
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, temp));
        let converted = typed_call!(
            crate::dispatch::FAMILY,
            0x004a_3e00,
            crate::dispatch::math::havok_vector(e, crate::word_as(temp), crate::word_as(input))
        )
        .into_ret()
        .ptr::<()>();
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_d340,
            crate::cell_refs::havok_members::copy_vector4(
                e,
                crate::word_as(this),
                crate::word_as(converted)
            )
        );
    });
}

// Typed from 004a3eb0
/// Like `fn_004a3da0`, but passes the converted temporary vector to
/// `fn_004a3f40` (`bhkPickData`: set the end point).
pub fn fn_004a3eb0(e: &mut Engine, this: Ptr<BhkPickData>, input: Ptr) {
    e.with_stack(16, |e, temp| {
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, temp));
        let converted = typed_call!(
            crate::dispatch::FAMILY,
            0x004a_3e00,
            crate::dispatch::math::havok_vector(e, crate::word_as(temp), crate::word_as(input))
        )
        .into_ret()
        .ptr::<()>();
        typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_3f40,
            crate::cell_refs::operations::hk_length_call_member_default_length_vector(
                e,
                crate::word_as(this),
                crate::word_as(converted)
            )
        );
    });
}

// Typed from 004a42a0
/// `BGSDecalManager` shutdown: zeroes the four decal counters, resets the
/// pending simple decal list (`0x004a4650` on `pInstance + 8`), then
/// destroys every emitter of `DecalEmitterList` (the scalar deleting
/// destructor `0x004a0490`, flag 1) and empties the list.
pub fn fn_004a42a0(e: &mut Engine) {
    for index in 0..4u32 {
        e.mem.set_u32(DECAL_COUNTERS + 4 * index, 0);
    }
    let manager = typed_call!(
        crate::cell_refs::FAMILY,
        0x0049_fef0,
        crate::cell_refs::operations::initialize_globals(e)
    )
    .into_ret()
    .ptr::<BGSDecalManager>();
    let pending = manager.at(BGSDecalManager::PendingSimpleDecalList);
    typed_call!(
        crate::forms::FAMILY,
        0x004a_4650,
        crate::forms::record_values::update_free_node(e, crate::word_as(pending))
    );
    let list = manager.at(BGSDecalManager::DecalEmitterList);
    e.with_stack(4, |e, iterator| {
        let head = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, list));
        e.mem.set_u32(iterator.addr(), head);
        while e.mem.u32(iterator.addr()) != 0 {
            let element = typed_call!(
                crate::scene::FAMILY,
                0x0057_cbe0,
                crate::scene::frame::list_step(e, crate::word_as(list), crate::word_as(iterator))
            )
            .into_ret()
            .ptr::<()>();
            let emitter = e.mem.u32(element.addr());
            if emitter != 0 {
                typed_call!(
                    crate::cell_refs::FAMILY,
                    0x004a_0490,
                    crate::cell_refs::destroy::bgsdecalmanager_scalar_deleting_destructor_1(
                        e,
                        crate::word_as(emitter),
                        crate::word_as(1u32)
                    )
                );
            }
        }
    });
    e.call(LIST_REMOVE_ALL, &args![list]);
}

// Typed from 004a4340
/// `BGSDecalManager` (`this`): when the pending simple decal list is not
/// empty, brackets the work with `0x004a0370` / `0x004a03c0` on the
/// singleton `0x011f4748` and, for every pending decal that holds an
/// occlusion query (`pOcclusionQuery`, +0x1C), releases it (`0x00c4edf0`
/// with a pointer to a zero word and `1`), destroys it (`fn_004a4410`,
/// flag 1) and clears the pointer. The list itself is left as it is.
pub fn fn_004a4340(e: &mut Engine, this: Ptr<BGSDecalManager>) {
    let list = this.at(BGSDecalManager::PendingSimpleDecalList);
    if typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, list)) == 0 {
        return;
    }
    let lock_owner = typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_c4b0,
        crate::cell_refs::fields::model_loader_renderer(e)
    )
    .into_ret()
    .u32();
    e.call(PENDING_LOCK_BEGIN, &args![lock_owner]);
    e.with_stack(8, |e, iterator| {
        let zero_word = iterator.addr() + 4;
        let head = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, list));
        e.mem.set_u32(iterator.addr(), head);
        while e.mem.u32(iterator.addr()) != 0 {
            let element = typed_call!(
                crate::scene::FAMILY,
                0x0057_cbe0,
                crate::scene::frame::list_step(e, crate::word_as(list), crate::word_as(iterator))
            )
            .into_ret()
            .ptr::<()>();
            let decal = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, element));
            if decal == 0 {
                continue;
            }
            // BSTempEffectSimpleDecal::pOcclusionQuery (Xbox PDB) +0x1C
            let query = e.mem.u32(decal + 0x1c);
            if query == 0 {
                continue;
            }
            e.mem.set_u32(zero_word, 0);
            typed_call!(
                crate::multibound::FAMILY,
                0x00c4_edf0,
                crate::multibound::portals::query_status(
                    e,
                    crate::word_as(query),
                    crate::word_as(zero_word),
                    crate::word_as(1u32)
                )
            );
            let query = e.mem.u32(decal + 0x1c);
            if query != 0 {
                typed_call!(
                    crate::cell_refs::FAMILY,
                    0x004a_4410,
                    crate::cell_refs::destroy::scalar_deleting_destructor_9(
                        e,
                        crate::word_as(Ptr::<()>::new(query)),
                        crate::word_as(1u32)
                    )
                );
            }
            e.mem.set_u32(decal + 0x1c, 0);
        }
    });
    let lock_owner = typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_c4b0,
        crate::cell_refs::fields::model_loader_renderer(e)
    )
    .into_ret()
    .u32();
    e.call(PENDING_LOCK_END, &args![lock_owner]);
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(
            0x004a_3c20,
            fn_004a3c20(Ptr<BhkPickData>) -> Ptr<BhkPickData>
        ),
        entry!(0x004a_3da0, fn_004a3da0(Ptr, Ptr)),
        entry!(0x004a_3eb0, fn_004a3eb0(Ptr<BhkPickData>, Ptr)),
        entry!(0x004a_3f10, fn_004a3f10(Ptr, Ptr)),
        entry!(0x004a_42a0, fn_004a42a0()),
        entry!(0x004a_4340, fn_004a4340(Ptr<BGSDecalManager>)),
    ]
}
