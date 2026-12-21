//! Old-format reaction records.
use super::{
    actor_base_data::{node_item, node_next},
    models::free,
    old_save::{
        begin_read, blocks, diagnostic, game, loading_record, lookup, position, read, report,
        reports, write, write_block,
    },
    reactions,
    record_loaders::location_id,
    record_streams, FAMILY,
};
use crate::sky;
use engine_core::prelude::*;
const SOURCE: u32 = 0x0101_d4c8;
// Typed from 0048c2e0
pub fn save_size(e: &mut Engine, owner: Ptr, flags: u32) -> u16 {
    if flags & 4 == 0 {
        return 0;
    }
    let overhead: u16 = if blocks(e) { 8 } else { 2 };
    let list = reactions::list(e, owner);
    let count = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::ai::FAMILY,
        0x005a_e380,
        crate::ai::vats::vats_get_count(e, crate::word_as(list))
    ))
    .u16();
    let bytes = overhead.wrapping_add(count.wrapping_mul(8));
    if reports(e) {
        report(e, SOURCE, u32::from(bytes), 0x557, 0x0101_2cb0, 0x0101_2c78)
    }
    bytes
}
// Typed from 0048c400
pub fn save_game(e: &mut Engine, owner: Ptr, flags: u32) {
    if flags & 4 == 0 {
        return;
    }
    write_block(e, SOURCE, 0x57b, |e, count, id| {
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
        e.mem.u16(count.addr())
    });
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
    diagnostic(
        SOURCE,
        e,
        record,
        form,
        formats,
        0x599,
        Some(now.abs_diff(end)),
    );
}
// Typed from 0048c640
pub fn load_game(e: &mut Engine, owner: Ptr, flags: u32, _unused: u32) {
    if flags & 4 == 0 {
        return;
    }
    e.with_stack(20, |e, frame| {
        let count = frame.byte_add(8);
        let id = frame.byte_add(12);
        let modifier = frame.byte_add(16);
        let start = begin_read(e, frame, SOURCE, 0x587);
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
