//! Saved reactions carry the modifier only. The optional block size includes its own word.
use super::{
    actor_base_data::{node_item, node_next},
    models::free,
    operations, reactions,
    record_loaders::location_id,
    record_streams, tesform, FAMILY,
};
use crate::{game_update, multibound, scene, sky};
use engine_core::{prelude::*, typed::leaf};
const SOURCE: u32 = 0x0101_d4c8;
const MARKER: u32 = 0x424c_4f4b;
fn game(e: &Engine) -> Ptr {
    Ptr::new(e.global(0x011d_e45c))
}
fn blocks(e: &mut Engine) -> bool {
    let save = game(e);
    typed_call!(
        FAMILY,
        0x0086_2110,
        record_streams::tes_save_load_game_use_save_game_blocks(e, save)
    )
}
fn position(e: &mut Engine) -> u32 {
    let save = game(e);
    typed_call!(
        scene::FAMILY,
        0x0082_5c00,
        scene::frame::word_at_14(e, save)
    )
}
fn write(e: &mut Engine, addr: Ptr, size: u32) {
    let save = game(e);
    typed_call!(
        FAMILY,
        0x0085_79b0,
        operations::tessaveloadgame_invoke_memcpy(e, save, addr, size)
    );
}
fn read(e: &mut Engine, addr: Ptr, size: u32) {
    let save = game(e);
    typed_call!(
        FAMILY,
        0x0085_79e0,
        operations::tessaveloadgame_invoke_memcpy_2(e, save, addr, size)
    );
}
fn reports(e: &mut Engine) -> bool {
    let byte = typed_call!(
        game_update::FAMILY,
        0x0040_8d60,
        game_update::readers::setting_byte(e, 0x011d_e4e8u32)
    );
    e.mem.u8(byte) != 0
}
fn lookup(e: &mut Engine, record: u32) -> u32 {
    let id = e.mem.u32(record);
    typed_call!(FAMILY, 0x0048_39c0, tesform::form_by_id(e, id))
}
fn report(e: &mut Engine, size: u32, line: u32, full: u32, short: u32) {
    let save = game(e);
    let record = typed_call!(
        multibound::FAMILY,
        0x004f_d3e0,
        multibound::getters::world_space(e, save.cast())
    );
    if record == 0 {
        typed_call!(leaf::FAMILY,0x0040_fbe0,leaf::nothing(e);words short,size,line,SOURCE);
    } else {
        let form = lookup(e, record);
        let word = e.mem.u32(record + 5);
        let name = e.vcall(form, 0x130, &[]).u32();
        let id = e.mem.u32(record);
        typed_call!(leaf::FAMILY,0x0040_fbe0,leaf::nothing(e);words full,size,id,name,word,line,SOURCE);
    }
}
// Typed from 0048c2e0
pub fn save_size(e: &mut Engine, owner: Ptr, flags: u32) -> u16 {
    if flags & 4 == 0 {
        return 0;
    }
    let overhead: u16 = if blocks(e) { 8 } else { 2 };
    let list = reactions::list(e, owner);
    let count = e.call(0x005a_e380, &args![list]).u16();
    let bytes = overhead.wrapping_add(count.wrapping_mul(8));
    if reports(e) {
        report(e, u32::from(bytes), 0x557, 0x0101_2cb0, 0x0101_2c78)
    }
    bytes
}
// Typed from 0048c400
pub fn save_game(e: &mut Engine, owner: Ptr, flags: u32) {
    if flags & 4 == 0 {
        return;
    }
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
        let mut node = reactions::list(e, owner);
        while node != 0 {
            let item = node_item(e, node);
            if item != 0 {
                let form = e.mem.u32(item);
                let key = location_id(e, form);
                e.mem.set_u32(id.addr(), key);
                let save = game(e);
                typed_call!(
                    FAMILY,
                    0x0085_7a10,
                    record_streams::tes_save_load_game_save_numeric_id(e, save, id, 4u32)
                );
                write(e, Ptr::new(item + 4), 4);
                e.mem
                    .set_u16(count.addr(), e.mem.u16(count.addr()).wrapping_add(1));
            }
            node = node_next(e, node);
        }
        e.mem.set_u16(count_slot, e.mem.u16(count.addr()));
        if reports(e) {
            let bytes = position(e).wrapping_sub(start);
            report(e, bytes, 0x57b, 0x0101_53a0, 0x0101_536c);
        }
        if blocks(e) {
            let end = position(e);
            if end > size_slot.wrapping_add(0xffff) {
                e.call(0x005b_5e40, &args![0x0101_5318u32, SOURCE, 0x57bu32]);
            }
            e.mem.set_u16(size_slot, end.wrapping_sub(size_slot) as u16);
        }
    });
}
fn loading_record(e: &mut Engine) -> u32 {
    let save = game(e);
    typed_call!(FAMILY, 0x004f_d3c0, super::fields::read_u32_at_84(e, save))
}
fn diagnostic(
    e: &mut Engine,
    record: u32,
    form: u32,
    formats: [u32; 2],
    line: u32,
    delta: Option<u32>,
) {
    let mut args = vec![formats[usize::from(record != 0)]];
    args.extend(delta);
    args.extend([SOURCE, line]);
    if record == 0 {
        let save = game(e);
        args.push(u32::from(super::initial_data::version(e, save)));
    } else {
        let word = e.mem.u32(record + 5);
        let flag = u32::from(e.mem.u8(record + 9));
        let name = e.vcall(form, 0x130, &[]).u32();
        args.extend([e.mem.u32(record), name, flag, word]);
    }
    e.call(0x005b_5e40, &args);
}
fn check_end(e: &mut Engine, start: u32, size_at: Ptr) {
    let now = position(e);
    let record = loading_record(e);
    let end = start.wrapping_add(u32::from(e.mem.u16(size_at.addr())));
    let form = if record == 0 { 0 } else { lookup(e, record) };
    let formats = match now.cmp(&end) {
        std::cmp::Ordering::Equal => return,
        std::cmp::Ordering::Greater => [0x0101_54a0, 0x0101_5588],
        std::cmp::Ordering::Less => [0x0101_5440, 0x0101_5500],
    };
    diagnostic(e, record, form, formats, 0x599, Some(now.abs_diff(end)));
}
// Typed from 0048c640
pub fn load_game(e: &mut Engine, owner: Ptr, flags: u32, _unused: u32) {
    if flags & 4 == 0 {
        return;
    }
    e.with_stack(20, |e, frame| {
        let marker = frame.byte_add(4);
        let count = frame.byte_add(8);
        let id = frame.byte_add(12);
        let modifier = frame.byte_add(16);
        e.mem.set_u16(frame.addr(), 0);
        let mut start = 0;
        if blocks(e) {
            read(e, marker, 4);
            if e.mem.u32(marker.addr()) != MARKER {
                let record = loading_record(e);
                let form = if record == 0 { 0 } else { lookup(e, record) };
                diagnostic(e, record, form, [0x0101_56a8, 0x0101_5718], 0x587, None);
            }
            start = position(e);
            read(e, frame, 2);
        }
        e.inline_helper().call(0x0048_bb10, &args![owner]);
        read(e, count, 2);
        let mut index = 0;
        while index < u32::from(e.mem.u16(count.addr())) {
            let save = game(e);
            typed_call!(
                FAMILY,
                0x0085_7aa0,
                super::actor_forms::tes_save_load_game_load_numeric_id(e, save, id, 4u32)
            );
            read(e, modifier, 4);
            let form = e.mem.u32(id.addr());
            let value = e.mem.u32(modifier.addr());
            typed_call!(
                FAMILY,
                0x0048_bfc0,
                reactions::set_modifier(e, owner, form, value)
            );
            index += 1;
        }
        if blocks(e) {
            check_end(e, start, frame)
        }
    });
}
// Typed from 0048c930
pub fn resolve_loaded(e: &mut Engine, owner: Ptr, flags: u32, _unused: u32) {
    if flags & 4 == 0 {
        return;
    }
    let mut node = reactions::list(e, owner);
    while node != 0 {
        let item = node_item(e, node);
        if item != 0 {
            let form = lookup(e, item);
            e.mem.set_u32(item, form);
            if form == 0 {
                typed_call!(
                    sky::FAMILY,
                    0x0063_f7b0,
                    sky::runs::pop_first_node(e, Ptr::new(node))
                );
                free(e, item);
                continue;
            }
        }
        node = node_next(e, node);
    }
}
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0048_c2e0,save_size(Ptr,u32)->u16),
        entry!(0x0048_c400, save_game(Ptr, u32)),
        entry!(0x0048_c640, load_game(Ptr, u32, u32)),
        entry!(0x0048_c930, resolve_loaded(Ptr, u32, u32)),
    ]
}
