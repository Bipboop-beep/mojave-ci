//! Saved games in the configured folder, ordered by last write time.
use super::{
    actor_base_data::{node_item, node_next},
    actor_forms, lifecycle, models,
    save_files::{folder, prefix},
    save_maps::{delete_list, temporary},
    FAMILY,
};
use crate::{ai, crt, magic};
use engine_core::prelude::*;
const LIST: u32 = 0x70;
const FIND_FIRST: u32 = 0x00fd_f070;
const FIND_CLOSE: u32 = 0x00fd_f064;
const FIND_DATA_BYTES: u32 = 0x140;

// Typed from 0085fbd0
pub fn clear_saves(e: &mut Engine, game: Ptr) {
    let field = game.addr().wrapping_add(LIST);
    let mut node = e.mem.u32(field);
    if node == 0 {
        return;
    }
    while node != 0 {
        let file = node_item(e, node);
        if file != 0 {
            e.vcall(file, 0, &args![1u32]);
        }
        node = node_next(e, node);
    }
    let list = Ptr::new(e.mem.u32(field));
    delete_list(e, list);
    e.mem.set_u32(field, 0);
}

fn insert_file(e: &mut Engine, game: Ptr, path: Ptr, filename: u32) {
    let middle = folder(e);
    let base = prefix(e);
    e.call(
        0x0040_6d00,
        &args![path, 0x104u32, 0x0104_f208u32, base, middle, filename],
    );
    let block = models::allocate(e, 0x164);
    let file = if block == 0 {
        Ptr::NULL
    } else {
        typed_call!(FAMILY,0x0085_fb40,actor_forms::save_game_file_construct(e,Ptr::new(block),path,0u32,0x20000u32);inline)
    };
    let list = Ptr::new(e.mem.u32(game.addr().wrapping_add(LIST)));
    typed_call!(
        magic::FAMILY,
        0x007a_7eb0,
        magic::active_effect::bs_simple_list_active_effect_insert(
            e,
            list,
            file.addr(),
            0x0085_fc90u32
        )
    );
}

// Typed from 0085f900
pub fn refresh_saves(e: &mut Engine, game: Ptr) {
    let field = game.addr().wrapping_add(LIST);
    if e.mem.u32(field) != 0 {
        typed_call!(FAMILY, 0x0085_fbd0, clear_saves(e, game));
    }
    let block = models::allocate(e, 8);
    let list = if block == 0 {
        0
    } else {
        typed_call!(
            ai::FAMILY,
            0x0096_a2d0,
            ai::playercharacter_p4::fn_0096a2d0(e, Ptr::new(block))
        )
        .addr()
    };
    e.mem.set_u32(field, list);

    let pattern = e.mem.alloc(0x104);
    let data = e.mem.alloc(FIND_DATA_BYTES);
    let path = e.mem.alloc(0x104);
    let base = prefix(e);
    e.call(0x00fd_f078, &args![pattern, base]);
    let middle = folder(e);
    e.call(0x00fd_f074, &args![pattern, middle]);
    e.call(0x00fd_f074, &args![pattern, 0x0108_1a4cu32]);
    let handle = e.call(FIND_FIRST, &args![pattern, data]).u32();
    if handle != u32::MAX {
        loop {
            if e.mem.u32(data + 0x1c) != 0 || e.mem.u32(data + 0x20) != 0 {
                insert_file(e, game, Ptr::new(path), data + 0x2c);
            }
            if e.call(0x00fd_f068, &args![handle, data]).u32() == 0 {
                break;
            }
        }
        e.call(FIND_CLOSE, &args![handle]);
    }
    e.mem.free(pattern);
    e.mem.free(data);
    e.mem.free(path);
}
fn copy_time(e: &mut Engine, to: Ptr, from: Ptr) {
    for offset in [0, 4] {
        let word = e.mem.u32(from.addr().wrapping_add(offset));
        e.mem.set_u32(to.addr() + offset, word);
    }
}
fn timestamp(e: &mut Engine, file: Ptr) -> (u32, u32) {
    temporary(e, 8, |e, time| {
        typed_call!(
            crt::FAMILY,
            0x0040_3d30,
            crt::mem::memset_wrapper(e, time, 0i32, 8u32)
        );
        if typed_call!(
            FAMILY,
            0x0085_feb0,
            lifecycle::tessaveloadgame_get_b_has_file_time(e, file)
        ) != 0
        {
            temporary(e, 8, |e, out| {
                let cached = typed_call!(
                    FAMILY,
                    0x0085_fe50,
                    lifecycle::tessaveloadgame_initialize_file_time_low(e, file, out)
                );
                copy_time(e, time, cached);
            });
        } else {
            temporary(e, FIND_DATA_BYTES, |e, data| {
                let name = e.vcall(file.addr(), 0x18, &args![]).u32();
                let handle = e.call(FIND_FIRST, &args![name, data]).u32();
                if handle != u32::MAX {
                    copy_time(e, time, data.byte_add(0x14));
                }
                // The game closes even a failed lookup and caches the zero timestamp.
                e.call(FIND_CLOSE, &args![handle]);
                let low = e.mem.u32(time.addr());
                let high = e.mem.u32(time.addr() + 4);
                typed_call!(FAMILY,0x0085_fe80,actor_forms::tessaveloadgame_initialize_file_time_low(e,file,low,high);inline);
            });
        }
        (e.mem.u32(time.addr() + 4), e.mem.u32(time.addr()))
    })
}

// Typed from 0085fc90
pub fn newest_first(e: &mut Engine, left: Ptr, right: Ptr) -> i32 {
    let first = timestamp(e, left);
    let second = timestamp(e, right);
    match second.cmp(&first) {
        std::cmp::Ordering::Less => -1,
        std::cmp::Ordering::Equal => 0,
        std::cmp::Ordering::Greater => 1,
    }
}
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0085_f900, refresh_saves(Ptr)),
        entry!(0x0085_fbd0, clear_saves(Ptr)),
        entry!(0x0085_fc90,newest_first(Ptr,Ptr)->i32),
    ]
}
