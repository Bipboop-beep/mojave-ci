//! Differential tests for `NiNIFImageReader` (`00a8ad80`..`00a8aec0`).

use super::math_world::{stream_lifecycle_doubles, sync_doubles, STREAM_LIFECYCLE};
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_core::typed::MAIN_THREAD;
use engine_typed::nimain::{nif_image_reader, NIMAIN};

const NI_STRICMP: u32 = 0x00aa_1360;
const MEMORY_DEALLOCATE: u32 = 0x00aa_4060;
const NI_PIXEL_DATA_RTTI: u32 = 0x011f_4a90;

const FAKE_READ_FILE: u32 = 0x00ff_2960;
const FAKE_DELETE_THIS: u32 = 0x00ff_2964;
const FAKE_STREAM_LOAD: u32 = 0x00ff_2968;
const FAKE_GET_RTTI: u32 = 0x00ff_296c;

#[test]
fn nif_image_reader_lifecycle_and_can_read_file() {
    Diff::new(entry!(0x00a8_ae50, nif_image_reader::construct(Ptr) -> Ptr))
        .family(&NIMAIN)
        .goes_by_address(STREAM_LIFECYCLE)
        .control_words(&[MAIN_THREAD])
        .inputs(&[Input::Of(&[0])])
        .setup(|e, _| {
            sync_doubles(e);
            stream_lifecycle_doubles(e);
            // The reader holds an `NiStream` (0x5c4 bytes) at +0x100.
            let this = e.mem.alloc(0x800);
            vec![this]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00a8_ada0, nif_image_reader::destruct(Ptr)))
        .family(&NIMAIN)
        .goes_by_address(STREAM_LIFECYCLE)
        .control_words(&[MAIN_THREAD])
        .inputs(&[Input::Of(&[0])])
        .setup(|e, _| {
            sync_doubles(e);
            stream_lifecycle_doubles(e);
            // The reader holds an `NiStream` (0x5c4 bytes) at +0x100.
            let this = e.mem.alloc(0x800);
            vec![this]
        })
        .goes_by_address(&[0x00a6_44a0])
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00a8_ae80,
        nif_image_reader::scalar_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .family(&NIMAIN)
    .goes_by_address(STREAM_LIFECYCLE)
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        sync_doubles(e);
        stream_lifecycle_doubles(e);
        e.register(MEMORY_DEALLOCATE, |_, _| Ret::default());
        let this = e.mem.alloc(0x800);
        vec![this, c.word(0)]
    })
    .goes_by_address(&[0x00a6_44a0])
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a8_ad80,
        nif_image_reader::can_read_file(Ptr, Ptr) -> bool
    ))
    .family(&NIMAIN)
    .goes_by_address(&[NI_STRICMP])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        let rc = c.word(0);
        e.register_double(NI_STRICMP, move |_, _| rc.into_ret());
        let this = e.mem.alloc(0x10);
        let ext = e.mem.alloc(0x10);
        vec![this, ext]
    })
    .run()
    .assert_same();
}

#[test]
fn nif_image_reader_read_header_and_read_file() {
    Diff::new(entry!(
        0x00a8_add0,
        nif_image_reader::read_header(Ptr, Ptr, Ptr, Ptr, Ptr, Ptr, Ptr) -> bool
    ))
    .family(&NIMAIN)
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        sync_doubles(e);
        let reader_vt = e.mem.alloc(0x10);
        e.mem.set_u32(reader_vt + 8, FAKE_READ_FILE);
        let data_vt = e.mem.alloc(0x10);
        e.mem.set_u32(data_vt + 4, FAKE_DELETE_THIS);
        e.register(FAKE_DELETE_THIS, |_, _| Ret::default());

        let data = e.mem.alloc(0x74);
        e.mem.set_u32(data, data_vt);
        e.mem.set_u32(data + 4, if c.word(0) == 1 { 0 } else { 2 });
        let widths = e.mem.alloc(8);
        let heights = e.mem.alloc(8);
        e.mem.set_u32(widths, 256);
        e.mem.set_u32(heights, 128);
        e.mem.set_u32(data + 0x54, widths);
        e.mem.set_u32(data + 0x58, heights);
        for i in 0..0x11u32 {
            e.mem.set_u32(data + 8 + 4 * i, 0x100 + i);
        }
        e.mem
            .set_u32(data + 0x60, if c.word(0) == 1 { 1 } else { 4 });
        e.mem.set_u32(data + 0x6c, 6);

        let ret_data = if c.word(0) == 0 { 0 } else { data };
        e.register_double(FAKE_READ_FILE, move |_, _| ret_data.into_ret());
        let this = e.mem.alloc(0x10);
        e.mem.set_u32(this, reader_vt);
        let file = e.mem.alloc(0x10);
        let w = e.mem.alloc(4);
        let h = e.mem.alloc(4);
        let fmt = e.mem.alloc(0x44);
        let mip = e.mem.alloc(4);
        let faces = e.mem.alloc(4);
        vec![this, file, w, h, fmt, mip, faces]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a8_aec0,
        nif_image_reader::read_file(Ptr, Ptr, u32) -> Ptr
    ))
    .family(&NIMAIN)
    .goes_by_address(STREAM_LIFECYCLE)
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, c| {
        sync_doubles(e);
        let stream_vt = e.mem.alloc(0x10);
        e.mem.set_u32(stream_vt + 4, FAKE_STREAM_LOAD);
        stream_lifecycle_doubles(e);

        let obj_vt = e.mem.alloc(0x10);
        e.mem.set_u32(obj_vt + 8, FAKE_GET_RTTI);
        let derived_rtti = e.mem.alloc(8);
        let other_rtti = e.mem.alloc(8);
        e.mem.set_u32(derived_rtti + 4, NI_PIXEL_DATA_RTTI);
        e.mem.set_u32(other_rtti + 4, 0);

        let mode = c.word(0);
        e.register_double(FAKE_GET_RTTI, move |_, _| {
            match mode {
                2 => NI_PIXEL_DATA_RTTI,
                3 => derived_rtti,
                _ => other_rtti,
            }
            .into_ret()
        });

        let this = e.mem.alloc(0x800);
        e.mem.set_u32(this + 0x100, stream_vt);
        let top = e.mem.alloc(8);
        let obj = e.mem.alloc(8);
        e.mem.set_u32(obj, obj_vt);
        e.mem.set_u32(top, if mode == 1 { 0 } else { obj });
        // Load publishes the roots after RemoveAllObjects clears the previous ones.
        e.register_double(FAKE_STREAM_LOAD, move |e, a| {
            e.mem.set_u32(a[0] + 0x220, top);
            e.mem.set_u32(a[0] + 0x228, if mode == 0 { 2 } else { 1 });
            true.into_ret()
        });
        let file = e.mem.alloc(0x10);
        vec![this, file, 0]
    })
    .run()
    .assert_same();
}
