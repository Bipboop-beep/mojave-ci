use engine_core::prelude::*;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

layout! {
    /// `ModelLoader` (Xbox PDB), 0x30 bytes: the loader's maps and queues.
    pub struct ModelLoader: 0x30 {
        /// `pModelMap` (Xbox PDB):
        /// `LockFreeCaseInsensitiveStringMap<Model *>*`.
        0x00 pModelMap: Ptr,
        /// `pKFModelMap` (Xbox PDB):
        /// `LockFreeCaseInsensitiveStringMap<KFModel *>*`.
        0x04 pKFModelMap: Ptr,
        /// `pQueuedReferencesMap` (Xbox PDB).
        0x08 pQueuedReferencesMap: Ptr,
        /// `pReferencesToQueueMap` (Xbox PDB).
        0x0C pReferencesToQueueMap: Ptr,
        /// `pQueuedAnimIdleMap` (Xbox PDB).
        0x10 pQueuedAnimIdleMap: Ptr,
        /// `pQueuedReplacementKFListMap` (Xbox PDB).
        0x14 pQueuedReplacementKFListMap: Ptr,
        /// `pQueuedHelmetMap` (Xbox PDB).
        0x18 pQueuedHelmetMap: Ptr,
        /// `pAttachDistant3DTaskQueue` (Xbox PDB).
        0x1C pAttachDistant3DTaskQueue: Ptr,
        /// `pQueuedTextureMap` (Xbox PDB).
        0x20 pQueuedTextureMap: Ptr,
        /// `pLoadedFileMap` (Xbox PDB).
        0x24 pLoadedFileMap: Ptr,
        /// `pBackgroundCloneThread` (Xbox PDB).
        0x28 pBackgroundCloneThread: Ptr,
        /// `bHasDelayedFree` (Xbox PDB).
        0x2C bHasDelayedFree: u8,
    }
}

/// `sprintf_s`-style formatter, `__cdecl(buffer, size, format, ...)`
/// (`00406d00`).
const FORMAT_STRING: u32 = 0x0040_6d00;
/// The log function, `__cdecl(format, ...)` (`005b5e40`).
const LOG_MESSAGE: u32 = 0x005b_5e40;
/// The size of an iterator the destructor keeps on its stack.
const MAP_ITERATOR_SIZE: u32 = 0x114;

/// The `NiPointer` stored at `slot`, dereferenced (`00559450`).
fn ni_pointer_value(e: &mut Engine, slot: Ptr) -> u32 {
    typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, slot))
}

/// `next(iterator, &key, &value, 1)` (`0044c640`) on `map`: the key and the
/// value it wrote, or `None` when it found no entry.
fn map_next(e: &mut Engine, map: Ptr, iterator: Ptr) -> Option<(u32, u32)> {
    e.with_stack(8, |e, out| {
        let value_slot = out.addr() + 4;
        e.mem.set_u32(out.addr(), 0);
        e.mem.set_u32(value_slot, 0);
        let found = typed_call!(
            crate::lockfree::FAMILY,
            0x0044_c640,
            crate::lockfree::map::iterate_words(
                e,
                crate::word_as(map),
                crate::word_as(iterator),
                crate::word_as(out),
                crate::word_as(value_slot),
                crate::word_as(1u32)
            )
        )
        .into_ret()
        .bool();
        found.then(|| (e.mem.u32(out.addr()), e.mem.u32(value_slot)))
    })
}
/// `"MODELS:\t%3d\t%3d\t%3d\t%s\r\n"` and `"ANIMATION:\t%3d\t%3d\t%3d\t%s\r\n"`:
/// the report lines of `OutputModelMapContents`.
const MODELS_REPORT_FORMAT: u32 = 0x0101_6ef0;
const ANIMATION_REPORT_FORMAT: u32 = 0x0101_6ed4;
const STRING_FORMAT: u32 = 0x0040_6f60;
/// Size of the line buffer of the model report.
const REPORT_LINE_SIZE: u32 = 0x400;
/// Message sink slots used by the report: the sink's virtual function `0x48`
/// takes `(text, byte count)` and `0x38` takes `(string object, 1)`.
const SINK_WRITE_TEXT_SLOT: u32 = 0x48;
const SINK_WRITE_STRING_SLOT: u32 = 0x38;

// Typed from 00443270
/// `ModelLoader::OutputModelMapContents` (Xbox PDB): writes a line per
/// loaded model and per loaded KF model to the log (`005b5e40`) and, when
/// `sink` is not 0, to the sink (its virtual function `0x48` with the text
/// and its length plus one for models, `0x38` with the string object and 1
/// for animations). Models are listed when their count ([`fn_00443190`]) is
/// above 0 or `show_all` is not 0, as `"MODELS:\t%3d\t%3d\t%3d\t%s\r\n"` with
/// the sum, the `iRefCount` (`+4`, the getter `00726070`), the
/// `iManualRefCount` (`+8`, `0044ddc0`) and the name; KF models only when
/// their count ([`fn_004431b0`]) is above 0, as `"ANIMATION:\t..."` with the
/// sum, `iRefCount` (`0084e3a0`), `iManualRefCount` (`0044edb0`) and the
/// name. Each map is walked only when its virtual function `0x44` is not 0.
///
/// The exception-unwinding frame and the stack-cookie check are not
/// translated.
pub fn model_loader_output_model_map_contents(
    e: &mut Engine,
    this: Ptr<ModelLoader>,
    sink: Ptr,
    show_all: u8,
) {
    let model_map = e.get(this, ModelLoader::pModelMap);
    if e.vcall(model_map.addr(), 0x44, &args![]).u32() != 0 {
        e.with_stack(MAP_ITERATOR_SIZE, |e, iterator| {
            typed_call!(
                crate::lockfree::FAMILY,
                0x0044_98e0,
                crate::lockfree::string_map::model_iterator_new(e, crate::word_as(iterator))
            );
            while !typed_call!(
                crate::lockfree::FAMILY,
                0x006e_bde0,
                crate::lockfree::map::iterator_at_end(e, crate::word_as(iterator))
            )
            .into_ret()
            .bool()
            {
                let model_map = e.get(this, ModelLoader::pModelMap);
                let Some((key, model)) = map_next(e, model_map, iterator) else {
                    continue;
                };
                let model: Ptr = Ptr::new(model);
                if typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0044_3190,
                    crate::cell_refs::methods::modelloader_address_of_i_ref_count(
                        e,
                        crate::word_as(model.cast::<()>())
                    )
                )
                .into_ret()
                .i32()
                    > 0
                    || show_all != 0
                {
                    let manual = typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, model));
                    let count = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, model));
                    let sum = typed_call!(
                        crate::cell_refs::FAMILY,
                        0x0044_3190,
                        crate::cell_refs::methods::modelloader_address_of_i_ref_count(
                            e,
                            crate::word_as(model.cast::<()>())
                        )
                    )
                    .into_ret()
                    .i32();
                    e.with_stack(REPORT_LINE_SIZE, |e, line| {
                        e.call(
                            FORMAT_STRING,
                            &args![
                                line,
                                REPORT_LINE_SIZE,
                                MODELS_REPORT_FORMAT,
                                sum,
                                count,
                                manual,
                                key
                            ],
                        );
                        e.call(LOG_MESSAGE, &args![line]);
                        if !sink.is_null() {
                            let length = typed_call!(
                                crate::crt::FAMILY,
                                0x00ec_6130,
                                crate::crt::string::strlen(e, crate::word_as(line))
                            )
                            .into_ret()
                            .u32();
                            e.vcall(
                                sink.addr(),
                                SINK_WRITE_TEXT_SLOT,
                                &args![line, length.wrapping_add(1)],
                            );
                        }
                    });
                }
            }
            typed_call!(
                crate::dispatch::FAMILY,
                0x0044_31d0,
                crate::dispatch::forward::modelloader_forward_model_iterator_base_destruct(
                    e,
                    crate::word_as(iterator)
                )
            );
        });
    }
    let kf_map = e.get(this, ModelLoader::pKFModelMap);
    if e.vcall(kf_map.addr(), 0x44, &args![]).u32() != 0 {
        e.with_stack(MAP_ITERATOR_SIZE, |e, iterator| {
            typed_call!(
                crate::lockfree::FAMILY,
                0x0044_9960,
                crate::lockfree::string_map::kf_iterator_new(e, crate::word_as(iterator))
            );
            while !typed_call!(
                crate::lockfree::FAMILY,
                0x006e_bde0,
                crate::lockfree::map::iterator_at_end(e, crate::word_as(iterator))
            )
            .into_ret()
            .bool()
            {
                let kf_map = e.get(this, ModelLoader::pKFModelMap);
                let Some((key, model)) = map_next(e, kf_map, iterator) else {
                    continue;
                };
                let model: Ptr = Ptr::new(model);
                if typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0044_31b0,
                    crate::cell_refs::methods::modelloader_address_of_i_ref_count_2(
                        e,
                        crate::word_as(model.cast::<()>())
                    )
                )
                .into_ret()
                .i32()
                    > 0
                {
                    // A `BSString` local (8 bytes: the text, its length and capacity, `004037b0`).
                    e.with_stack(8, |e, text| {
                        typed_call!(
                            crate::magic::FAMILY,
                            0x0040_37b0,
                            crate::magic::lifecycle::calendar_get_date_string(
                                e,
                                crate::word_as(text)
                            )
                        );
                        let manual = typed_call!(
                            crate::facegen::FAMILY,
                            0x0044_edb0,
                            crate::facegen::keyframe::word_at_10(e, crate::word_as(model))
                        )
                        .into_ret()
                        .u32();
                        let count =
                            typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, model));
                        let sum = typed_call!(
                            crate::cell_refs::FAMILY,
                            0x0044_31b0,
                            crate::cell_refs::methods::modelloader_address_of_i_ref_count_2(
                                e,
                                crate::word_as(model.cast::<()>())
                            )
                        )
                        .into_ret()
                        .i32();
                        e.call(
                            STRING_FORMAT,
                            &args![text, ANIMATION_REPORT_FORMAT, sum, count, manual, key],
                        );
                        let line = ni_pointer_value(e, text);
                        e.call(LOG_MESSAGE, &args![line]);
                        if !sink.is_null() {
                            e.vcall(sink.addr(), SINK_WRITE_STRING_SLOT, &args![text, 1u32]);
                        }
                        typed_call!(
                            crate::magic::FAMILY,
                            0x0040_37d0,
                            crate::magic::lifecycle::destruct(e, crate::word_as(text))
                        );
                    });
                }
            }
            typed_call!(
                crate::dispatch::FAMILY,
                0x0044_3220,
                crate::dispatch::forward::modelloader_forward_kf_iterator_base_destruct(
                    e,
                    crate::word_as(iterator)
                )
            );
        });
    }
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![entry!(
        0x0044_3270,
        model_loader_output_model_map_contents(Ptr<ModelLoader>, Ptr, u8)
    )]
}
