//! Numeric and world-space ID tables in the save stream.
use super::{
    record_loaders::location_id,
    save_maps::temporary,
    save_writer::{stats_ptr, write_bytes},
    FAMILY,
};
use crate::crt::low_half;
use engine_core::{prelude::*, typed::leaf};
const WORLD_IDS: u32 = 0x7c;
fn array_at(e: &Engine, game: Ptr, offset: u32) -> u32 {
    e.mem.u32(game.addr() + offset)
}
fn id_at(e: &mut Engine, game: Ptr, offset: u32, index: u32) -> u32 {
    let array = array_at(e, game, offset);
    let slot = typed_call!(
        leaf::FAMILY,
        0x0087_7a30,
        leaf::array_element(e, array, index)
    );
    e.mem.u32(slot)
}
// Typed from 00861c60
pub fn world_index(e: &mut Engine, game: Ptr, id: u32) -> u16 {
    let array = array_at(e, game, WORLD_IDS);
    let count = location_id(e, array);
    for index in 0..count {
        if id_at(e, game, WORLD_IDS, index) == id {
            return low_half(index);
        }
    }
    let array = Ptr::new(array_at(e, game, WORLD_IDS));
    temporary(e, 4, |e, cell| {
        e.mem.set_u32(cell.addr(), id);
        low_half(typed_call!(
            FAMILY,
            0x0086_3d90,
            super::lifecycle::tessaveloadgame_query_array_add_at(e, array, cell.addr())
        ))
    })
}
pub(super) fn write_word(e: &mut Engine, game: Ptr, file: Ptr, value: u32) {
    temporary(e, 4, |e, cell| {
        e.mem.set_u32(cell.addr(), value);
        write_bytes(e, game, file, cell, 4);
    });
}
fn write_array(e: &mut Engine, game: Ptr, file: Ptr, offset: u32) -> u32 {
    let array = array_at(e, game, offset);
    let count = location_id(e, array);
    write_word(e, game, file, count);
    for index in 0..count {
        let id = id_at(e, game, offset, index);
        write_word(e, game, file, id);
    }
    count
}
// Typed from 00861d10
pub fn write_ids(e: &mut Engine, game: Ptr, file: Ptr) {
    let numeric = write_array(e, game, file, 0x78);
    let worlds = write_array(e, game, file, WORLD_IDS);
    let stats = stats_ptr(e, game);
    if !stats.is_null() {
        temporary(e, 260, |e, text| {
            for (label, count) in [(0x0108_1cd8u32, numeric), (0x0108_1cc0, worlds)] {
                e.call(0x0040_6d00, &args![text, 260u32, label, count]);
                let bytes = count.wrapping_mul(4).wrapping_add(4);
                typed_call!(FAMILY,0x0085_58a0,super::record_streams::save_stats_add_extra_stat(e,stats,bytes,text);inline);
            }
        });
    }
}
// Typed from 00863c70
pub fn header_bucket(e: &mut Engine, map: Ptr, key: u8) -> u32 {
    u32::from(key) % e.mem.u32(map.addr() + 4)
}
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0086_1c60,world_index(Ptr,u32)->u16),
        entry!(0x0086_1d10, write_ids(Ptr, Ptr)),
        entry!(0x0086_3c70,header_bucket(Ptr,u8)->u32),
    ]
}
