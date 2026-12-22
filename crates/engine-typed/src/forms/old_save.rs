//! Old-format save blocks shared by reaction and spell components.
use super::{operations, record_streams, tesform, FAMILY};
use crate::crt::low_half;
use crate::{game_update, multibound, scene};
use engine_core::{prelude::*, typed::leaf};
pub(super) const MARKER: u32 = 0x424c_4f4b;
pub(super) fn game(e: &Engine) -> Ptr {
    Ptr::new(e.global(0x011d_e45c))
}
pub(super) fn blocks(e: &mut Engine) -> bool {
    let save = game(e);
    typed_call!(
        FAMILY,
        0x0086_2110,
        record_streams::tes_save_load_game_use_save_game_blocks(e, save)
    )
}
pub(super) fn position(e: &mut Engine) -> u32 {
    let save = game(e);
    typed_call!(
        scene::FAMILY,
        0x0082_5c00,
        scene::frame::word_at_14(e, save)
    )
}
pub(super) fn write(e: &mut Engine, addr: Ptr, size: u32) {
    let save = game(e);
    typed_call!(
        FAMILY,
        0x0085_79b0,
        operations::tessaveloadgame_invoke_memcpy(e, save, addr, size)
    );
}
pub(super) fn read(e: &mut Engine, addr: Ptr, size: u32) {
    let save = game(e);
    typed_call!(
        FAMILY,
        0x0085_79e0,
        operations::tessaveloadgame_invoke_memcpy_2(e, save, addr, size)
    );
}
pub(super) fn reports(e: &mut Engine) -> bool {
    let byte = typed_call!(
        game_update::FAMILY,
        0x0040_8d60,
        game_update::readers::setting_byte(e, 0x011d_e4e8u32)
    );
    e.mem.u8(byte) != 0
}
pub(super) fn lookup(e: &mut Engine, record: u32) -> u32 {
    let id = e.mem.u32(record);
    typed_call!(FAMILY, 0x0048_39c0, tesform::form_by_id(e, id))
}
pub(super) fn report(e: &mut Engine, source: u32, size: u32, line: u32, full: u32, short: u32) {
    let save = game(e);
    let record = typed_call!(
        multibound::FAMILY,
        0x004f_d3e0,
        multibound::getters::world_space(e, save.cast())
    );
    if record == 0 {
        typed_call!(leaf::FAMILY,0x0040_fbe0,leaf::nothing(e);words short,size,line,source);
    } else {
        let form = lookup(e, record);
        let word = e.mem.u32(record.wrapping_add(5));
        let name = e.vcall(form, 0x130, &[]).u32();
        let id = e.mem.u32(record);
        typed_call!(leaf::FAMILY,0x0040_fbe0,leaf::nothing(e);words full,size,id,name,word,line,source);
    }
}
pub(super) fn loading_record(e: &mut Engine) -> u32 {
    let save = game(e);
    typed_call!(FAMILY, 0x004f_d3c0, super::fields::read_u32_at_84(e, save))
}
pub(super) fn diagnostic(
    source: u32,
    e: &mut Engine,
    record: u32,
    form: u32,
    formats: [u32; 2],
    line: u32,
    delta: Option<u32>,
) {
    let mut args = vec![formats[usize::from(record != 0)]];
    args.extend(delta);
    args.extend([source, line]);
    if record == 0 {
        let save = game(e);
        args.push(u32::from(super::initial_data::version(e, save)));
    } else {
        let word = e.mem.u32(record.wrapping_add(5));
        let flag = u32::from(e.mem.u8(record.wrapping_add(9)));
        let name = e.vcall(form, 0x130, &[]).u32();
        args.extend([e.mem.u32(record), name, flag, word]);
    }
    e.call(0x005b_5e40, &args);
}

pub(super) fn begin_read(e: &mut Engine, frame: Ptr, source: u32, line: u32) -> u32 {
    e.mem.set_u16(frame.addr(), 0);
    if !blocks(e) {
        return 0;
    }
    let marker = frame.byte_add(4);
    read(e, marker, 4);
    if e.mem.u32(marker.addr()) != MARKER {
        let record = loading_record(e);
        let form = if record == 0 { 0 } else { lookup(e, record) };
        diagnostic(
            source,
            e,
            record,
            form,
            [0x0101_56a8, 0x0101_5718],
            line,
            None,
        );
    }
    let start = position(e);
    read(e, frame, 2);
    start
}
pub(super) fn write_block(
    e: &mut Engine,
    source: u32,
    line: u32,
    emit_entries: impl FnOnce(&mut Engine, Ptr, Ptr) -> u16,
) {
    e.with_stack(16, |e, frame| {
        let marker = frame.byte_add(4);
        let count = frame.byte_add(8);
        let id = frame.byte_add(12);
        e.mem.set_u16(frame.addr(), 0);
        let mut start = position(e);
        if reports(e) {
            start = position(e)
        }
        let mut size_slot = 0;
        if blocks(e) {
            e.mem.set_u32(marker.addr(), MARKER);
            write(e, marker, 4);
            size_slot = position(e);
            write(e, frame, 2);
        }
        e.mem.set_u16(count.addr(), 0);
        let count_slot = position(e);
        write(e, count, 2);
        let written = emit_entries(e, count, id);
        e.mem.set_u16(count_slot, written);
        if reports(e) {
            let bytes = position(e).wrapping_sub(start);
            report(e, source, bytes, line, 0x0101_53a0, 0x0101_536c);
        }
        if blocks(e) {
            let end = position(e);
            if end > size_slot.wrapping_add(0xffff) {
                e.call(0x005b_5e40, &args![0x0101_5318u32, source, line]);
            }
            e.mem
                .set_u16(size_slot, low_half(end.wrapping_sub(size_slot)));
        }
    });
}
