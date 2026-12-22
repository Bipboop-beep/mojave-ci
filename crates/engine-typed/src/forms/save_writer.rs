//! Write the save stream, then patch its form count and end offset.
use super::{
    components, lifecycle, methods, models, operations, record_streams, save_files,
    save_maps::{self, scoped, temporary},
    save_report, save_sections, FAMILY,
};
use crate::crt::low_word;
use crate::{ai, dispatch, draw};
use engine_core::{prelude::*, typed::leaf};

pub(super) fn measuring(e: &mut Engine, game: Ptr) -> bool {
    typed_call!(
        draw::FAMILY,
        0x0047_c850,
        draw::shapes::answers_false(e, game.addr())
    )
}
fn allowed(e: &mut Engine, game: Ptr, name: Ptr) -> bool {
    measuring(e, game)
        || typed_call!(
            FAMILY,
            0x0086_16f0,
            record_streams::tes_save_load_game_get_saving_allowed(e, game)
        )
        || (!name.is_null()
            && typed_call!(
                dispatch::FAMILY,
                0x0040_8b20,
                dispatch::forward::forward_strcmp(e, name.addr(), 0x0107_fae0u32)
            ) == 0)
}

fn begin_stats(e: &mut Engine, game: Ptr) {
    let block = models::allocate(e, 8);
    let stats = if block == 0 {
        Ptr::NULL
    } else {
        typed_call!(
            FAMILY,
            0x0085_5660,
            methods::tessaveloadgame_initialize(e, Ptr::new(block))
        )
    };
    e.mem.set_u32(game.addr().wrapping_add(0x44), stats.addr());
}

pub(super) fn stats_ptr(e: &Engine, game: Ptr) -> Ptr {
    Ptr::new(e.mem.u32(game.addr().wrapping_add(0x44)))
}

fn finish_stats(e: &mut Engine, game: Ptr, file: Ptr) {
    let stats = stats_ptr(e, game);
    if stats.is_null() {
        return;
    }
    let name = e.vcall(file.addr(), 0x18, &args![]).ptr();
    typed_call!(
        FAMILY,
        0x0085_5ba0,
        save_report::print_stats(e, stats, name)
    );
    let stats = stats_ptr(e, game);
    if !stats.is_null() {
        typed_call!(
            FAMILY,
            0x0085_7250,
            components::tessaveloadgame_destruct_3(e, stats, 1u32)
        );
    }
    e.mem.set_u32(game.addr().wrapping_add(0x44), 0);
}

pub(super) fn write_bytes(e: &mut Engine, game: Ptr, file: Ptr, data: Ptr, size: u32) {
    typed_call!(
        FAMILY,
        0x0085_7b50,
        components::tessaveloadgame_update_file_write(e, game, file, data, size)
    );
}

struct SaveFrame {
    game: Ptr,
    file: Ptr,
    singleton: Ptr,
    header: Ptr,
    count: Ptr,
}
impl SaveFrame {
    fn write_header(&self, e: &mut Engine) {
        write_bytes(e, self.singleton, self.file, self.header, 10);
        let count = e.mem.u32(self.count.addr());
        e.mem.set_u32(self.count.addr(), count.wrapping_add(1));
    }
    fn track_size(&self, e: &mut Engine, size: u16) {
        let stats = stats_ptr(e, self.game);
        if !stats.is_null() {
            typed_call!(
                FAMILY,
                0x0085_5970,
                save_maps::record_size(e, stats, self.header, size)
            );
        }
    }
    fn buffered_change(&self, e: &mut Engine) {
        let info = self.header.byte_add(0x10);
        typed_call!(
            FAMILY,
            0x0085_79e0,
            operations::tessaveloadgame_invoke_memcpy_2(e, self.singleton, info, 4u32)
        );
        let kind = e.mem.u8(info.addr() + 2);
        let version = e.mem.u8(info.addr() + 3);
        e.mem.set_u8(self.header.addr() + 4, kind);
        e.mem.set_u8(self.header.addr() + 9, version);
        self.write_header(e);
        write_bytes(e, self.game, self.file, info, 2);
        let size = e.mem.u16(info.addr());
        let current = self.game.addr().wrapping_add(0x14);
        if size != 0 {
            let saved = Ptr::new(e.mem.u32(current));
            write_bytes(e, self.game, self.file, saved, u32::from(size));
        }
        self.track_size(e, size);
        e.mem.set_u32(current, 0);
    }
    fn set_header(&self, e: &mut Engine, header: Ptr) {
        typed_call!(
            FAMILY,
            0x0085_7230,
            super::records::set_tes_save_load_game_m_p_currently_saving_form_header(
                e, self.game, header
            )
        );
    }
    fn live_change(&self, e: &mut Engine, id: u32) {
        let form = typed_call!(FAMILY, 0x0048_39c0, super::tesform::form_by_id(e, id));
        if form == 0 {
            return;
        }
        let kind = typed_call!(
            dispatch::FAMILY,
            0x0040_1170,
            dispatch::form_words::byte_at_4(e, Ptr::new(form))
        );
        e.mem.set_u8(self.header.addr() + 4, kind);
        let flags = e.mem.u32(self.header.addr() + 5);
        let flags = typed_call!(
            FAMILY,
            0x0085_91b0,
            super::initial_data::check_flags(e, self.game, Ptr::new(form), flags)
        );
        e.mem.set_u32(self.header.addr() + 5, flags);
        self.write_header(e);
        self.set_header(e, self.header);
        let delta = e.vcall(form, 0x50, &args![flags]).u16();
        let initial = typed_call!(
            FAMILY,
            0x0085_a450,
            components::tes_save_load_game_get_initial_data_save_size(
                e,
                self.game,
                Ptr::new(form),
                flags
            )
        );
        let size = delta.wrapping_add(initial);
        let cell = self.header.byte_add(0x14);
        e.mem.set_u16(cell.addr(), size);
        write_bytes(e, self.game, self.file, cell, 2);
        if size != 0 {
            save_sections::buffered(e, self.game, self.file, u32::from(size), |e| {
                typed_call!(
                    FAMILY,
                    0x0085_a520,
                    super::initial_data::save_initial(e, self.game, Ptr::new(form), flags)
                );
                e.vcall(form, 0x58, &args![flags]);
            });
        }
        self.set_header(e, Ptr::NULL);
        self.track_size(e, size);
    }
    fn change(&self, e: &mut Engine, id: u32, data: Ptr) {
        if id == 0 || data.is_null() {
            return;
        }
        let buffer = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, data));
        e.mem.set_u32(self.game.addr().wrapping_add(0x14), buffer);
        let flags = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, data));
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, self.header));
        e.mem.set_u32(self.header.addr(), id);
        e.mem.set_u32(self.header.addr() + 5, flags);
        let version = typed_call!(
            ai::FAMILY,
            0x008d_f040,
            ai::fields::highprocess_read_u8_at_80(e, self.game)
        );
        e.mem.set_u8(self.header.addr() + 9, version);
        if buffer != 0 {
            self.buffered_change(e);
        } else {
            self.live_change(e, id);
        }
    }
}

fn seek(e: &mut Engine, file: Ptr, offset: u32) {
    let mode: u32 = e.global(0x010a_2480);
    e.vcall(file.addr(), 0x14, &args![offset, mode]);
}
pub(super) fn position(e: &mut Engine, file: Ptr) -> u32 {
    typed_call!(FAMILY, 0x0047_20a0, methods::tesfile_get_offset(e, file))
}
fn write_body(e: &mut Engine, game: Ptr, file: Ptr, frame: Ptr) {
    let start = if measuring(e, game) {
        0
    } else {
        position(e, file)
    };
    let reserved = frame.byte_add(0x18);
    e.mem.set_u32(reserved.addr(), 0);
    for _ in 0..2 {
        write_bytes(e, game, file, reserved, 4);
    }
    typed_call!(
        FAMILY,
        0x0085_8030,
        save_sections::save_global_data(e, game, file)
    );
    let count = frame.byte_add(0x20);
    e.mem.set_u32(count.addr(), 0);
    let writer = SaveFrame {
        game,
        file,
        singleton: Ptr::new(e.global(0x011d_e45c)),
        header: frame,
        count,
    };
    let changes = Ptr::new(e.mem.u32(game.addr()));
    save_maps::visit_entries(e, changes, |e, key, value| writer.change(e, key, value));
    typed_call!(
        FAMILY,
        0x0085_8570,
        save_sections::save_effects(e, game, file)
    );
    let end = frame.byte_add(0x1c);
    e.mem.set_u32(end.addr(), 0);
    if !measuring(e, game) {
        let offset = position(e, file);
        e.mem.set_u32(end.addr(), offset);
    }
    typed_call!(
        FAMILY,
        0x0086_1d10,
        super::save_arrays::write_ids(e, game, file)
    );
    if !measuring(e, game) {
        // NV_SAVE_PICTURE_LATER finishes its readback while the body is written.
        if let Some(picture) = engine_core::save_picture::take(e) {
            let size = low_word(picture.bytes.len() as u64);
            temporary(e, size.max(1), |e, block| {
                e.mem.write(block.addr(), &picture.bytes);
                seek(e, file, picture.offset);
                write_bytes(e, game, file, block, size);
            });
        }
        seek(e, file, start);
        write_bytes(e, game, file, end, 4);
        write_bytes(e, game, file, count, 4);
    }
}

// Typed from 00856ca0
pub fn save_game(e: &mut Engine, game: Ptr, file: Ptr, name: Ptr, collect_stats: bool) -> bool {
    scoped(e, 0x466, |e| {
        if !allowed(e, game, name) {
            let queue = typed_call!(
                dispatch::FAMILY,
                0x004c_69f0,
                dispatch::forward::inventorychanges_forward_string_object_to_chars(
                    e,
                    Ptr::new(0x011d_2364)
                )
            );
            let time: f32 = e.global(0x0101_62c0);
            e.call(
                0x0070_52f0,
                &args![queue, 0u32, 0x0102_08a0u32, 0u32, time, 0u32],
            );
            return false;
        }
        let lock: u32 = e.global(0x0120_2d98);
        engine_core::typed_call!(
            crate::io_tasks::FAMILY,
            0x00c3_e310,
            crate::io_tasks::fn_00c3e310(e, crate::word_as(lock))
        );
        typed_call!(
            FAMILY,
            0x0086_27b0,
            super::prune_changes::prune_changes(e, game)
        );
        let stream = if measuring(e, game) {
            Ptr::NULL
        } else {
            typed_call!(
                FAMILY,
                0x0085_7370,
                save_files::open_save(e, game, file, name, 0u32)
            )
        };
        if collect_stats {
            begin_stats(e, game);
        }
        typed_call!(
            FAMILY,
            0x0086_20f0,
            lifecycle::tessaveloadgame_initialize_m_c_major_version(e, game)
        );
        typed_call!(
            FAMILY,
            0x0085_6850,
            lifecycle::set_m_c_minor_version(e, game)
        );
        typed_call!(
            FAMILY,
            0x0086_1130,
            super::save_output::write_header(e, game, stream, name)
        );
        typed_call!(
            FAMILY,
            0x0085_b240,
            super::save_records::write_plugins(e, game, stream)
        );
        temporary(e, 0x24, |e, frame| write_body(e, game, stream, frame));
        finish_stats(e, game, stream);
        if !measuring(e, game) {
            typed_call!(
                dispatch::FAMILY,
                0x0085_7210,
                dispatch::forward::tessaveloadgame_forward_file_flush(e, stream)
            );
            typed_call!(
                FAMILY,
                0x0086_2150,
                super::save_history::remember(e, game, stream)
            );
            typed_call!(
                FAMILY,
                0x0085_78b0,
                record_streams::tessaveloadgame_destruct(e, game, stream, 0u32)
            );
        }
        engine_core::typed_call!(
            crate::io_tasks::FAMILY,
            0x00c3_e340,
            crate::io_tasks::fn_00c3e340(e, crate::word_as(lock))
        );
        true
    })
}
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![entry!(0x0085_6ca0,save_game(Ptr,Ptr,Ptr,bool)->bool)]
}
