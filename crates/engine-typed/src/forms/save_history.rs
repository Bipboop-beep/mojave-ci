//! Most recent save name and the next free save number.
use super::{
    actor_base_data::{node_item, node_next},
    models::{allocate, free},
    save_catalog,
    save_files::path_copy,
    save_maps::temporary,
    save_names::{describe, find_text, label_length, save_filename},
    FAMILY,
};
use crate::{ai, cell_refs, crt};
use engine_core::{prelude::*, typed::leaf};

// Typed from 00862150
pub fn remember(e: &mut Engine, game: Ptr, file: Ptr) {
    let field = game.addr() + 0x1c4;
    let old = e.mem.u32(field);
    if old != 0 {
        free(e, old);
        e.mem.set_u32(field, 0);
    }
    if file.is_null()
        || typed_call!(
            ai::FAMILY,
            0x0089_05f0,
            ai::actor_p2_trap::byte_at_2c(e, file)
        ) == 0
    {
        return;
    }
    let mut name = save_filename(e, file);
    loop {
        let separator = find_text(e, name, 0x0101_3444);
        if separator == 0 {
            break;
        }
        name = separator + 1;
    }
    // Leave four bytes before the buffer for the extension cut on short names.
    temporary(e, 264, |e, block| {
        let text = block.byte_add(4);
        path_copy(e, text, Ptr::new(name));
        let length = label_length(e, text.addr());
        e.mem
            .set_u8(text.addr().wrapping_add(length).wrapping_sub(4), 0);
        let size = label_length(e, text.addr()).wrapping_add(1);
        let copy = allocate(e, size);
        e.mem.set_u32(field, copy);
        typed_call!(
            crt::FAMILY,
            0x0040_6d30,
            crt::game_wrappers::strcpy_s(e, Ptr::new(copy), size, text)
        );
    });
}
fn save_list(e: &mut Engine, game: Ptr) -> u32 {
    typed_call!(
        cell_refs::FAMILY,
        0x004f_d380,
        cell_refs::records::tes_world_space_get_parent_world_simple(e, game)
    )
    .addr()
}
// Typed from 008622a0
pub fn reset_number(e: &mut Engine, game: Ptr) -> u32 {
    let mut node = save_list(e, game);
    let refresh = node == 0;
    if refresh {
        typed_call!(FAMILY, 0x0085_f900, save_catalog::refresh_saves(e, game));
        node = save_list(e, game);
    }
    let highest = temporary(e, 4, |e, number| {
        let mut maximum = 0;
        while node != 0 && !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node)) {
            let file = Ptr::new(node_item(e, node));
            e.mem.set_u32(number.addr(), 0);
            typed_call!(
                FAMILY,
                0x0085_fed0,
                describe(
                    e,
                    game,
                    file,
                    number,
                    Ptr::<()>::NULL,
                    Ptr::<()>::NULL,
                    Ptr::<()>::NULL
                )
            );
            maximum = maximum.max(e.mem.u32(number.addr()));
            node = node_next(e, node);
        }
        maximum
    });
    if refresh {
        typed_call!(FAMILY, 0x0085_fbd0, save_catalog::clear_saves(e, game));
    }
    typed_call!(
        FAMILY,
        0x0086_20f0,
        super::lifecycle::tessaveloadgame_initialize_m_c_major_version(e, game)
    );
    typed_call!(
        FAMILY,
        0x0085_6850,
        super::lifecycle::set_m_c_minor_version(e, game)
    );
    let number = highest.wrapping_add(1);
    e.mem.set_u32(game.addr() + 0x8c, number);
    number
}
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0086_2150, remember(Ptr, Ptr)),
        entry!(0x0086_22a0,reset_number(Ptr)->u32),
    ]
}
