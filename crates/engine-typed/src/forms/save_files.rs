//! Save path construction, backup rotation and stream selection.
use super::{models, record_values, FAMILY};
use crate::{archives, cell_refs, crt, dispatch, game_update};
use engine_core::prelude::*;

const CAPACITY: u32 = 0x104;
const AUTO_SAVE: u32 = 0x0107_fae0;

pub(super) fn path_copy(e: &mut Engine, to: Ptr, from: Ptr) {
    typed_call!(
        crt::FAMILY,
        0x0040_6d30,
        crt::game_wrappers::strcpy_s(e, to, CAPACITY, from)
    );
}
pub(super) fn path_append(e: &mut Engine, to: Ptr, from: Ptr) {
    typed_call!(
        crt::FAMILY,
        0x0040_6d50,
        crt::game_wrappers::strcat_s(e, to, CAPACITY, from)
    );
}
pub(super) fn exists(e: &mut Engine, path: Ptr) -> bool {
    typed_call!(
        game_update::FAMILY,
        0x0045_6a20,
        game_update::tes_helpers::file_finder_exist(e, path.addr(), 0u32, 0u32, u32::MAX)
    ) != 0
}
pub(super) fn folder(e: &mut Engine) -> u32 {
    let path = typed_call!(
        game_update::FAMILY,
        0x0040_3df0,
        game_update::readers::setting_string(e, 0x011c_3f74u32)
    );
    typed_call!(
        FAMILY,
        0x0046_4f30,
        super::fields::tesdatahandler_return_self(e, path)
    )
}
pub(super) fn prefix(e: &mut Engine) -> u32 {
    typed_call!(
        cell_refs::FAMILY,
        0x004d_c110,
        cell_refs::fields::renderer_return_constant_1(e)
    )
}
fn directory_path(e: &mut Engine, path: Ptr) {
    let base = prefix(e);
    path_copy(e, path, Ptr::new(base));
    let middle = folder(e);
    path_append(e, path, Ptr::new(middle));
}

fn rotate_save(e: &mut Engine, path: Ptr, name: Ptr) {
    let directory = path.byte_add(2 * CAPACITY);
    let current = path.byte_add(3 * CAPACITY);
    let backup = path.byte_add(4 * CAPACITY);
    directory_path(e, directory);
    e.call(0x00fd_f0b8, &args![directory, 0u32]);

    // The game keeps one backup, replacing the extension with .bak.
    directory_path(e, current);
    path_append(e, current, name);
    path_copy(e, backup, current);
    path_append(e, backup, Ptr::new(0x0107_facc));
    path_copy(e, current, path);
    if exists(e, current) {
        if exists(e, backup) {
            e.call(0x00fd_f0d4, &args![backup]);
        }
        // xNVSE RenameGameHook moves the co-save before the save itself.
        e.site(0x0085_762b, &[current.addr(), backup.addr()]);
        typed_call!(
            crt::FAMILY,
            0x00ec_862c,
            crt::stdio_b::rename(e, current, backup)
        );
    }
}

fn open_stream(e: &mut Engine, path: Ptr, read: bool) -> Ptr {
    let block = models::allocate(e, 0x158);
    let file = if block == 0 {
        Ptr::NULL
    } else {
        typed_call!(
            archives::FAMILY,
            0x00b0_0260,
            archives::files::construct(e, Ptr::new(block), path, u32::from(!read), 0x20000u32, 0u8)
        )
    };
    if read {
        e.vcall(file.addr(), 0x20, &args![0u32, 0u32]);
    }
    file
}
pub(super) fn matches_prefix(e: &mut Engine, text: Ptr, expected: u32, count: u32) -> bool {
    typed_call!(
        crt::FAMILY,
        0x00ec_7ec0,
        crt::string::strnicmp(e, text.addr(), expected, count)
    ) == 0
}

fn replacement_name(e: &mut Engine, game: Ptr, file: Ptr, trimmed: Ptr) -> Ptr {
    let filename = e.vcall(file.addr(), 0x18, &args![]).ptr();
    let slash = typed_call!(
        dispatch::FAMILY,
        0x0040_ab30,
        dispatch::forward::magicitem_forward_crt_strrchr(e, filename, 0x5cu32)
    );
    path_copy(e, trimmed, slash.byte_add(1));
    let length = typed_call!(
        FAMILY,
        0x0044_a670,
        super::debug_string::text_length(e, trimmed.addr())
    );
    if length > 4 {
        let tail = trimmed.byte_add(length - 4);
        if matches_prefix(e, tail, 0x0108_06b0, 4) {
            e.mem.set_u8(tail.addr(), 0);
        }
    }
    typed_call!(FAMILY,0x0085_7950,record_values::tessaveloadgame_invoke_file_delete(e,game,file,Ptr::NULL);inline);
    if matches_prefix(e, trimmed, 0x0108_06a8, 5)
        || typed_call!(
            FAMILY,
            0x0048_12f0,
            super::component_members::find_substring(e, trimmed.addr(), AUTO_SAVE)
        ) != 0
    {
        Ptr::NULL
    } else {
        trimmed
    }
}

// Typed from 00857370
pub fn open_save(e: &mut Engine, game: Ptr, file: Ptr, name: Ptr, mode: u32) -> Ptr {
    super::save_maps::temporary(e, 6 * CAPACITY, |e, path| {
        if file.is_null() {
            let local = path.byte_add(CAPACITY);
            if name.is_null() {
                typed_call!(
                    super::FAMILY,
                    0x0086_0ae0,
                    super::save_output::automatic_name(e, game, local)
                );
            } else {
                path_copy(e, local, name);
            }
            let middle = folder(e);
            let base = prefix(e);
            e.call(
                0x0040_6d00,
                &args![path, CAPACITY, 0x0108_06b8u32, base, middle, local],
            );
            if mode == 0 {
                rotate_save(e, path, local);
            }
        } else {
            let filename = e.vcall(file.addr(), 0x18, &args![]).ptr();
            path_copy(e, path, filename);
        }
        match mode {
            0 if !file.is_null() => {
                let name = replacement_name(e, game, file, path.byte_add(5 * CAPACITY));
                typed_call!(
                    FAMILY,
                    0x0085_7370,
                    open_save(e, game, Ptr::NULL, name, 0u32)
                )
            }
            0 => open_stream(e, path, false),
            1 => open_stream(e, path, true),
            2 => {
                e.vcall(file.addr(), 0x20, &args![0u32, 0u32]);
                file
            }
            _ => file,
        }
    })
}
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![entry!(0x0085_7370,open_save(Ptr,Ptr,Ptr,u32)->Ptr)]
}
