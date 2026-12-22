//! Menu XML archives, template creation and fade transitions.
use super::FAMILY;
use engine_core::prelude::*;
use engine_core::x87::x87_step;

use super::widget::Tile;
use engine_core::types::{BSSimpleList, NiTPointerList};
crate::image! {
    /// `Menu` (Xbox PDB), using PC field offsets.
    pub struct Menu / MenuImage: 0x28 {
        0x00 vtable: u32,
        0x04 pMenu: Ptr<Tile>,
        0x08 xTemplates: Inline<BSSimpleList> = [u8; 8],
        0x10 pLastTile: Ptr<Tile>,
        0x14 iIsModal: i32,
        0x18 iMenuThickness: i32,
        0x1c bRenderedMenu: bool,
        0x1d bDeleteTemplates: bool,
        0x1e bytes_1e: [u8; 2],
        0x20 iClass: i32,
        0x24 xFadeState: i32,
    }
}
crate::image! {
    /// `BuildStorage` (Xbox PDB), using PC field offsets.
    pub struct BuildStorage / BuildStorageImage: 0x14 {
        0x00 pTemplate: Ptr<TileTemplate>,
        0x04 xSubTemplates: Inline<BSSimpleList> = [u8; 8],
        0x0c pCurrentTemplate: Ptr<TileTemplate>,
        0x10 bDeleteTemplates: bool,
        0x11 bytes_11: [u8; 3],
    }
}
crate::image! {
    /// `TileTemplate` (Xbox PDB), using PC field offsets.
    pub struct TileTemplate / TileTemplateImage: 0x14 {
        0x00 xName: u32,
        0x04 pParent: Ptr<BuildStorage>,
        0x08 xList: Inline<NiTPointerList> = [u8; 12],
    }
}
crate::image! {
    /// `XmlStorage` (Xbox PDB), using PC field offsets.
    pub struct XmlStorage / XmlStorageImage: 0x08 {
        0x00 iFileSize: u32,
        0x04 pXMLData: Ptr,
    }
}

const FADE_SHOWN: i32 = 1;
const FADING_OUT: i32 = 2;
const FADE_HIDDEN: i32 = 4;
const FADING_IN: i32 = 8;

pub(crate) const TILE_PTR_STRING: u32 = 0x011f_34cc;

const TILEPTR_NAME: u32 = 0x0109_54cc;

pub(crate) const XML_HASH: u32 = 0x011f_34e0;

pub(crate) const XML_PARSED_HASH: u32 = 0x011f_34f4;

const RENDER_BUILD_STORAGE: u32 = 0x011f_32d0;
const NI_FIXED_STRING_CREATE: u32 = 0x00a5_b690;
const EMPTY_FIXED_STRING: u32 = 0x0109_b220;
const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
const FILE_READ_FUNCTION: u32 = 0x08;
const FILE_WRITE_FUNCTION: u32 = 0x0c;
const FILE_OPENED: u32 = 0x2c;
const FILE_SLOT_REWIND: u32 = 0x20;
const FILE_SLOT_SIZE: u32 = 0x28;
const MASTER_MENU_FILE: u32 = 0x0109_54e4;
const FILE_SEPARATOR: u32 = 0x0109_54dc;
const XML_EXTENSION: u32 = 0x0109_54d4;
const FINAL_MASTER_XML: u32 = 0x0109_5504;
const FINAL_MASTER_XML_OUT: u32 = 0x0109_5528;
const ADDED_FORMAT: u32 = 0x0109_5548;
const FINAL_MASTER_VERSION: u32 = 100;
const PACKED_ENTRY_HEADER: u32 = 0x84;
const ZERO: u32 = 0x0101_2060;
const TWO: u32 = 0x0101_1590;
const DEFAULT_FADE_IN_TIME: u32 = 0x0101_622c;
const MENU_TYPE_VALUES: [u32; 4] = [0x0107_04e8, 0x0107_04f0, 0x0109_4bb8, 0x0109_5578];
const MIN_DEPTH: u32 = 0x0101_7b78;
const DEPTH_OFFSET: u32 = 0x0101_7a40;
const DEPTH_SCALE: u32 = 0x0106_f290;
const TRAIT_VISIBLE: u32 = 0xfa3;
const TRAIT_MENU_TYPE: u32 = 0xfa7;
const TRAIT_DEPTH: u32 = 0xfad;
const TRAIT_FADE_TIME: u32 = 0xfc1;
const TRAIT_FADE_TIME_DEFAULT: u32 = 0xfc2;
const TRAIT_FOCUS: u32 = 0xfc3;
const TRAIT_POPS_ENTER_STACK: u32 = 0x1772;
const MENU_SLOT_GET_CLASS: u32 = 0x34;
const VTABLE_XML_ARRAY: u32 = 0x0109_5524;
const VTABLE_XML_PRIMITIVE_ARRAY: u32 = 0x0109_5574;
const VTABLE_STRING_ARRAY: u32 = 0x0103_d418;
const VTABLE_STRING_PRIMITIVE_ARRAY: u32 = 0x0103_d420;

fn release_fixed_string(e: &mut Engine, handle: u32) {
    if handle != e.global::<u32>(EMPTY_FIXED_STRING) {
        e.call(INTERLOCKED_DECREMENT, &args![handle.wrapping_sub(8)]);
    }
}

fn first_map_node(e: &mut Engine, map: u32) -> u32 {
    let mut bucket = 0;
    while bucket < e.mem.u32(map + 4) {
        let node = e.mem.u32(e.mem.u32(map + 8) + bucket * 4);
        if node != 0 {
            return node;
        }
        bucket += 1;
    }
    0
}

fn file_transfer(e: &mut Engine, file: u32, member: u32, buffer: u32, size: u32) -> u32 {
    let function = e.mem.u32(file + member);
    let done = e.with_stack(4, |e, count| {
        e.mem.set_u32(count.addr(), 1);
        e.call(function, &args![file, buffer, size, count, 1u32])
            .u32()
    });
    let position = e.mem.u32(file + 4);
    e.mem.set_u32(file + 4, position.wrapping_add(done));
    done
}

pub(super) fn delete_file(e: &mut Engine, file: u32) {
    if file != 0 {
        e.vcall(file, 0, &args![1u32]);
    }
}

fn delete_build_storage(e: &mut Engine, storage: u32) {
    if storage != 0 {
        typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_ad40,
            crate::dispatch::templates::destroy_build(e, crate::word_as(storage))
        );
        super::tile::deallocate(e, storage);
    }
}

fn archive_lookup(e: &mut Engine, map: u32, key: u32) -> u32 {
    e.with_stack(4, |e, value| {
        e.mem.set_u32(value.addr(), 0);
        typed_call!(
            FAMILY,
            0x00a1_e380,
            super::refs::map_lookup(e, Ptr::new(map), key, value.cast())
        );
        e.mem.u32(value.addr())
    })
}

fn menu_tile(e: &Engine, this: Ptr<Menu>) -> Ptr<Tile> {
    e.get(this, Menu::pMenu)
}

fn set_trait(e: &mut Engine, tile: u32, trait_id: u32, value: f32) {
    typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_12d0,
        crate::dispatch::tile::set_float(
            e,
            crate::word_as(tile),
            crate::word_as(trait_id),
            crate::word_as(value),
            crate::word_as(1u32)
        );
        words tile, trait_id, value, 1u32
    );
}

fn trait_float(e: &mut Engine, tile: u32, trait_id: u32) -> f64 {
    f64::from(typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_11b0,
        crate::dispatch::tile::get_float(e, crate::word_as(tile), crate::word_as(trait_id))
    ))
}

fn fade_model(e: &mut Engine, this: Ptr<Menu>) {
    let tile = menu_tile(e, this);
    let node = e.get(tile, Tile::spModel);
    typed_call!(
        crate::interface::FAMILY,
        0x0070_7010,
        crate::interface::interface_cpp_p2::interface_recursive_fade(
            e,
            crate::word_as(node),
            crate::word_as(1.0f32),
            crate::word_as(0.0f32)
        )
    );
}

fn pop_enter_stack_if_needed(e: &mut Engine, this: Ptr<Menu>) {
    if e.get(this, Menu::iIsModal) != 0 {
        let tile = menu_tile(e, this);
        if typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_1230,
            crate::dispatch::tile::is_true(
                e,
                crate::word_as(tile),
                crate::word_as(TRAIT_POPS_ENTER_STACK)
            )
        ) {
            let id = e.get(this, Menu::iIsModal);
            typed_call!(
                crate::interface::FAMILY,
                0x0070_6fd0,
                crate::interface::interface_cpp_p2::interface_pop_from_enter_stack(
                    e,
                    crate::word_as(id),
                    crate::word_as(0u32)
                );
                words id, 0u32
            );
            typed_call!(
                crate::interface::FAMILY,
                0x0070_6ff0,
                crate::interface::interface_cpp_p2::interface_set_current_focus_target(e, 0)
            );
        }
    }
}

fn write_final_master(e: &mut Engine, header: u32, storages: u32, names: u32) -> bool {
    let mut complete = true;
    e.mem.set_u32(header, FINAL_MASTER_VERSION);
    e.mem.set_u32(header + 8, 0);
    e.mem.set_u32(header + 4, 0);
    typed_call!(
        crate::dispatch::FAMILY,
        0x00a1_e450,
        crate::dispatch::menu_arrays::init_xml_array(
            e,
            crate::word_as(storages),
            crate::word_as(0u32),
            crate::word_as(1u32)
        );
        words storages, 0u32, 1u32
    );
    e.mem.set_u32(storages, VTABLE_XML_PRIMITIVE_ARRAY);
    typed_call!(
        crate::forms::FAMILY,
        0x005e_0a30,
        crate::forms::run_005e::construct_array(
            e,
            crate::word_as(names),
            crate::word_as(0u32),
            crate::word_as(1u32)
        );
        words names, 0u32, 1u32
    );
    e.mem.set_u32(names, VTABLE_STRING_PRIMITIVE_ARRAY);

    e.with_stack(12, |e, locals| {
        let (node, key, value) = (locals.addr(), locals.addr() + 4, locals.addr() + 8);
        let first = first_map_node(e, XML_HASH);
        e.mem.set_u32(node, first);
        while e.mem.u32(node) != 0 {
            engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_c850,
                crate::dispatch::tile_graph::next_entry(
                    e,
                    crate::word_as(XML_HASH),
                    crate::word_as(node),
                    crate::word_as(key),
                    crate::word_as(value)
                )
            );
            let storage = e.mem.u32(value);
            engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_2d40,
                crate::dispatch::tile_graph::insert_included_files(e, crate::word_as(storage))
            );
            let index = u32::from(e.mem.u16(storages + 0xa));
            typed_call!(
                crate::dispatch::FAMILY,
                0x00a1_e4d0,
                crate::dispatch::menu_arrays::grow_and_set(
                    e,
                    crate::word_as(storages),
                    crate::word_as(index),
                    crate::word_as(value)
                )
            );
            typed_call!(
                crate::ai::FAMILY,
                0x0096_a610,
                crate::ai::playercharacter_p4::fn_0096a610(
                    e,
                    crate::word_as(names),
                    crate::word_as(key)
                )
            );
            let name = e.mem.u32(key);
            let storage = e.mem.u32(value);
            let file_size = e.mem.u32(storage);
            e.with_stack(0x104, |e, message| {
                typed_call!(
                    crate::crt::FAMILY,
                    0x0040_6d00,
                    crate::crt::game_wrappers::sprintf_s(
                        e,
                        &args![message, 0x104u32, ADDED_FORMAT, name, file_size]
                    );
                    words message, 0x104u32, ADDED_FORMAT, name, file_size
                );
                typed_call!(leaf::FAMILY, 0x0040_fbe0, leaf::nothing(e); words message);
            });
            let storage = e.mem.u32(value);
            let file_size = e.mem.u32(storage);
            let total = e.mem.u32(header + 8);
            e.mem.set_u32(
                header + 8,
                total
                    .wrapping_add(file_size)
                    .wrapping_add(PACKED_ENTRY_HEADER),
            );
            let count = e.mem.u32(header + 4);
            e.mem.set_u32(header + 4, count.wrapping_add(1));
        }
    });

    let block = super::tile::allocate(e, 0x158);
    let file = if block != 0 {
        typed_call!(
            crate::archives::FAMILY,
            0x00b0_0260,
            crate::archives::files::construct(
                e,
                crate::word_as(block),
                crate::word_as(FINAL_MASTER_XML_OUT),
                1,
                0x4000,
                crate::word_as(0u32)
            );
            words block, FINAL_MASTER_XML_OUT, 1u32, 0x4000u32, 0u32
        )
        .addr()
    } else {
        0
    };
    let written = file_transfer(e, file, FILE_WRITE_FUNCTION, header, 12);
    if written == 12 {
        let mut index = 0u32;
        while index < e.mem.u32(header + 4) {
            let storage = e.mem.u32(e.mem.u32(storages + 4) + index * 4);
            let name = e.mem.u32(e.mem.u32(names + 4) + index * 4);
            e.with_stack(0x80, |e, name_field| {
                typed_call!(
                    crate::crt::FAMILY,
                    0x00ec_61c0,
                    crate::crt::mem::memset(e, crate::word_as(name_field), 0, 0x80)
                );
                typed_call!(
                    crate::crt::FAMILY,
                    0x00ec_65a6,
                    crate::crt::string_b::strcpy_s(
                        e,
                        crate::word_as(name_field),
                        0x80,
                        crate::word_as(name)
                    )
                );
                let done = file_transfer(e, file, FILE_WRITE_FUNCTION, name_field.addr(), 0x80);
                if done != 0x80 {
                    complete = false;
                }
            });
            let done = file_transfer(e, file, FILE_WRITE_FUNCTION, storage, 4);
            if done != 4 {
                complete = false;
            }
            let file_size = e.mem.u32(storage);
            let data = e.mem.u32(storage + 4);
            let done = file_transfer(e, file, FILE_WRITE_FUNCTION, data, file_size);
            if done != e.mem.u32(storage) {
                complete = false;
            }
            if !complete {
                break;
            }
            index += 1;
        }
    } else {
        complete = false;
    }
    delete_file(e, file);

    e.mem.set_u32(names, VTABLE_STRING_ARRAY);
    let buffer = e.mem.u32(names + 4);
    typed_call!(
        crate::dispatch::FAMILY,
        0x00aa_10f0,
        crate::dispatch::object_callbacks::release(e, crate::word_as(buffer))
    );
    e.mem.set_u32(storages, VTABLE_XML_ARRAY);
    let buffer = e.mem.u32(storages + 4);
    typed_call!(
        crate::dispatch::FAMILY,
        0x00aa_10f0,
        crate::dispatch::object_callbacks::release(e, crate::word_as(buffer))
    );
    complete
}

// Typed from 00a1c6f0
pub fn init_tile_name(e: &mut Engine) {
    let block = super::tile::allocate(e, 4);
    let string = if block != 0 {
        let handle = e.call(NI_FIXED_STRING_CREATE, &args![TILEPTR_NAME]).u32();
        e.mem.set_u32(block, handle);
        block
    } else {
        0
    };
    e.set_global(TILE_PTR_STRING, string);
}

// Typed from 00a1c790
pub fn release_tile_name(e: &mut Engine) {
    let string = e.global::<u32>(TILE_PTR_STRING);
    if string != 0 {
        let handle = e.mem.u32(string);
        release_fixed_string(e, handle);
        super::tile::deallocate(e, string);
    }
}

// Typed from 00a1c800
pub fn clear(e: &mut Engine) {
    e.with_stack(12, |e, locals| {
        let (node, key, value) = (locals.addr(), locals.addr() + 4, locals.addr() + 8);
        let first = first_map_node(e, XML_HASH);
        e.mem.set_u32(node, first);
        while e.mem.u32(node) != 0 {
            engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_c850,
                crate::dispatch::tile_graph::next_entry(
                    e,
                    crate::word_as(XML_HASH),
                    crate::word_as(node),
                    crate::word_as(key),
                    crate::word_as(value)
                )
            );
            let storage = e.mem.u32(value);
            if storage != 0 {
                typed_call!(
                    crate::dispatch::FAMILY,
                    0x00a0_be10,
                    crate::dispatch::templates::delete_xml(e, crate::word_as(storage), 1)
                );
            }
        }
    });
    engine_core::typed_call!(
        crate::bs_audio::FAMILY,
        0x00ae_91f0,
        crate::bs_audio::audio_maps::fn_00ae91f0(e, crate::word_as(XML_HASH))
    );
    e.with_stack(12, |e, locals| {
        let (node, key, value) = (locals.addr(), locals.addr() + 4, locals.addr() + 8);
        let first = first_map_node(e, XML_PARSED_HASH);
        e.mem.set_u32(node, first);
        while e.mem.u32(node) != 0 {
            engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_c850,
                crate::dispatch::tile_graph::next_entry(
                    e,
                    crate::word_as(XML_PARSED_HASH),
                    crate::word_as(node),
                    crate::word_as(key),
                    crate::word_as(value)
                )
            );
            let storage = e.mem.u32(value);
            delete_build_storage(e, storage);
        }
    });
    engine_core::typed_call!(
        crate::bs_audio::FAMILY,
        0x00ae_91f0,
        crate::bs_audio::audio_maps::fn_00ae91f0(e, crate::word_as(XML_PARSED_HASH))
    );
}

// Typed from 00a1c970
pub fn strip_file_name(e: &mut Engine, path: Ptr) -> Ptr {
    let slash = (engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_6e30,
        crate::crt::unplaced_b_g5::strrchr(e, crate::word_as(path), crate::word_as(0x5cu32))
    ))
    .addr();
    if slash != 0 {
        Ptr::new(slash + 1)
    } else {
        path
    }
}

// Typed from 00a1c9b0
pub fn get_xml(e: &mut Engine, path: Ptr, store: bool) -> Ptr<XmlStorage> {
    let name = typed_call!(FAMILY, 0x00a1_c970, strip_file_name(e, path));
    let mut storage = archive_lookup(e, XML_HASH, name.addr());
    if storage == 0 {
        storage = typed_call!(FAMILY, 0x00a1_ce70, compress_and_store(e, path, Ptr::NULL)).addr();
        if store {
            engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_c900,
                crate::dispatch::tile_graph::set_at(
                    e,
                    crate::word_as(XML_HASH),
                    crate::word_as(name),
                    crate::word_as(storage)
                )
            );
        }
    }
    Ptr::new(storage)
}

// Typed from 00a1ca20
pub fn remove_xml(e: &mut Engine, path: Ptr, menu: Ptr<Menu>) {
    let name = typed_call!(FAMILY, 0x00a1_c970, strip_file_name(e, path)).addr();
    let storage = archive_lookup(e, XML_HASH, name);
    if storage != 0 {
        typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_be10,
            crate::dispatch::templates::delete_xml(e, crate::word_as(storage), 1)
        );
    }
    typed_call!(
        crate::dispatch::FAMILY,
        0x00a1_e240,
        crate::dispatch::object_callbacks::remove_key(
            e,
            crate::word_as(XML_HASH),
            crate::word_as(name)
        )
    );
    let parsed: Ptr<BuildStorage> = Ptr::new(archive_lookup(e, XML_PARSED_HASH, name));
    if !parsed.is_null() {
        if !menu.is_null() && e.get(parsed, BuildStorage::bDeleteTemplates) {
            e.set(parsed, BuildStorage::bDeleteTemplates, false);
            e.set(menu, Menu::bDeleteTemplates, true);
        }
        delete_build_storage(e, parsed.addr());
    }
    typed_call!(
        crate::dispatch::FAMILY,
        0x00a1_e240,
        crate::dispatch::object_callbacks::remove_key(
            e,
            crate::word_as(XML_PARSED_HASH),
            crate::word_as(name)
        )
    );
}

// Typed from 00a1cb30
pub fn parsed_template(e: &mut Engine, name: Ptr) -> Ptr<BuildStorage> {
    Ptr::new(archive_lookup(e, XML_PARSED_HASH, name.addr()))
}

// Typed from 00a1cb80
pub fn read_master(e: &mut Engine) -> i32 {
    let file = typed_call!(
        crate::archives::FAMILY,
        0x00af_df20,
        crate::archives::finder::get_file_ov2(e, crate::word_as(MASTER_MENU_FILE), 0, 0x4000, 4)
    );
    if file == 0 || e.mem.u8(file + FILE_OPENED) == 0 {
        return 0;
    }
    let size = e
        .vcall(file, FILE_SLOT_SIZE, &args![])
        .u32()
        .wrapping_add(1);
    let buffer = super::tile::allocate(e, size);
    let mut count = 0i32;
    let read = file_transfer(e, file, FILE_READ_FUNCTION, buffer, size);
    delete_file(e, file);
    let mut text = buffer;
    let mut separator = (engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_7750,
        crate::crt::unplaced_b_g5::strstr(e, crate::word_as(text), crate::word_as(FILE_SEPARATOR))
    ))
    .addr();
    let name_size = 0x100u32;
    while separator != 0 {
        e.with_stack(name_size, |e, name| {
            typed_call!(
                crate::crt::FAMILY,
                0x00ec_61c0,
                crate::crt::mem::memset(e, crate::word_as(name), 0, crate::word_as(name_size))
            );
            let mut start = (engine_core::typed_call!(
                crate::crt::FAMILY,
                0x00ec_7750,
                crate::crt::unplaced_b_g5::strstr(
                    e,
                    crate::word_as(text),
                    crate::word_as(XML_EXTENSION)
                )
            ))
            .addr();
            let end = start.wrapping_add(4);
            loop {
                start = start.wrapping_sub(1);
                let c = e.mem.u8(start);
                if c == b' ' || c == b'-' {
                    break;
                }
            }
            start = start.wrapping_add(1);
            let length = end.wrapping_sub(start);
            typed_call!(
                crate::crt::FAMILY,
                0x00ec_44d0,
                crate::crt::mem::memcpy(
                    e,
                    crate::word_as(name),
                    crate::word_as(start),
                    crate::word_as(length)
                )
            );
            e.mem.set_u8(separator, 0);
            let storage = typed_call!(
                FAMILY,
                0x00a1_ce70,
                compress_and_store(e, name, Ptr::new(text))
            );
            let key = typed_call!(FAMILY, 0x00a1_c970, strip_file_name(e, name));
            engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_c900,
                crate::dispatch::tile_graph::set_at(
                    e,
                    crate::word_as(XML_HASH),
                    crate::word_as(key),
                    crate::word_as(storage)
                )
            );
        });
        count = count.wrapping_add(1);
        text = separator.wrapping_add(4);
        separator = 0;
        if (i32::from_ne_bytes(text.wrapping_sub(buffer).to_ne_bytes()))
            < i32::from_ne_bytes(read.to_ne_bytes())
        {
            separator = (engine_core::typed_call!(
                crate::crt::FAMILY,
                0x00ec_7750,
                crate::crt::unplaced_b_g5::strstr(
                    e,
                    crate::word_as(text),
                    crate::word_as(FILE_SEPARATOR)
                )
            ))
            .addr();
        }
    }
    super::tile::deallocate(e, buffer);
    count
}

// Typed from 00a1ce70
pub fn compress_and_store(e: &mut Engine, path: Ptr, text: Ptr) -> Ptr<XmlStorage> {
    let (source, size, owns_text) = if text.is_null() {
        let file = typed_call!(
            crate::archives::FAMILY,
            0x00af_df20,
            crate::archives::finder::get_file_ov2(e, crate::word_as(path), 0, 0x4000, 0x100)
        );
        if file == 0 || e.mem.u8(file + FILE_OPENED) == 0 {
            delete_file(e, file);
            return Ptr::NULL;
        }
        let size = e.vcall(file, FILE_SLOT_SIZE, &args![]).u32();
        let source = super::tile::allocate(e, size);
        file_transfer(e, file, FILE_READ_FUNCTION, source, size);
        delete_file(e, file);
        (source, size, true)
    } else {
        let size = typed_call!(
            crate::crt::FAMILY,
            0x00ec_6130,
            crate::crt::string::strlen(e, crate::word_as(text))
        );
        (text.addr(), size, false)
    };

    let output = super::tile::allocate(e, size);
    let mut since_line_break: u32 = 0;
    let mut in_closing_tag = false;
    let mut break_line = false;
    let mut in_comment = false;
    let mut length: i32 = 0;
    let mut last: u8 = 0;
    let mut second_last: u8 = 0;
    let mut third_last: u8 = 0;
    let mut index: u32 = 0;
    while index < size && e.mem.u8(source.wrapping_add(index)) != 0 {
        let c = e.mem.u8(source.wrapping_add(index));
        index += 1;
        if c == b'\t' || c == b'\n' || c == b'\r' {
            continue;
        }
        if in_comment {
            if second_last == b'-' && last == b'-' && c == b'>' {
                in_comment = false;
            }
            third_last = second_last;
            second_last = last;
            last = c;
            continue;
        }
        if c == b' ' {
            if last == b' ' || last == b'>' {
                continue;
            }
        } else if last == b' ' && (c == b'<' || c == b'>') {
            length = length.wrapping_sub(1);
        } else if second_last == b' ' && last == b'/' && c == b'>' {
            length = length.wrapping_sub(1);
            let at = output
                .wrapping_add(u32::from_ne_bytes(length.to_ne_bytes()))
                .wrapping_sub(1);
            e.mem.set_u8(at, b'/');
        } else if third_last == b'<' && second_last == b'!' && last == b'-' && c == b'-' {
            last = 0;
            second_last = 0;
            third_last = 0;
            length = length.wrapping_sub(3);
            in_comment = true;
            continue;
        }
        if since_line_break > 100_000 {
            if in_closing_tag && c == b'>' {
                break_line = true;
            } else if last == b'<' && c == b'/' {
                in_closing_tag = true;
            }
        }
        e.mem.set_u8(
            output.wrapping_add(u32::from_ne_bytes(length.to_ne_bytes())),
            c,
        );
        length = length.wrapping_add(1);
        third_last = second_last;
        second_last = last;
        last = c;
        since_line_break = since_line_break.wrapping_add(1);
        if break_line {
            in_closing_tag = false;
            break_line = false;
            e.mem.set_u8(
                output.wrapping_add(u32::from_ne_bytes(length.to_ne_bytes())),
                b'\n',
            );
            length = length.wrapping_add(1);
            since_line_break = 0;
        }
    }
    e.mem.set_u8(
        output.wrapping_add(u32::from_ne_bytes(length.to_ne_bytes())),
        0,
    );
    if owns_text {
        super::tile::deallocate(e, source);
    }
    let storage: Ptr<XmlStorage> = Ptr::new(super::tile::allocate(e, 8));
    if storage.is_null() {
        return Ptr::NULL;
    }
    e.set(
        storage,
        XmlStorage::iFileSize,
        u32::from_ne_bytes(length.to_ne_bytes()),
    );
    e.set(storage, XmlStorage::pXMLData, Ptr::new(output));
    storage
}

// Typed from 00a1d280
pub fn read_packed(e: &mut Engine) -> bool {
    let mut loaded = false;
    let file = typed_call!(
        crate::archives::FAMILY,
        0x00af_df00,
        crate::archives::finder::get_file(e, crate::word_as(FINAL_MASTER_XML), 0, 0)
    );
    if file == 0 {
        return false;
    }
    e.vcall(file, FILE_SLOT_REWIND, &args![0u32, 0u32]);
    e.with_stack(12, |e, header| {
        let read = typed_call!(
            crate::archives::FAMILY,
            0x00b0_0650,
            crate::archives::files::read_f(e, crate::word_as(file), crate::word_as(header), 12)
        );
        if read != 12 || e.mem.u32(header.addr()) != FINAL_MASTER_VERSION {
            return;
        }
        let count = e.mem.u32(header.addr() + 4);
        let size = e.mem.u32(header.addr() + 8);
        let data = super::tile::allocate(e, size);
        let read = typed_call!(
            crate::archives::FAMILY,
            0x00b0_0650,
            crate::archives::files::read_f(
                e,
                crate::word_as(file),
                crate::word_as(data),
                crate::word_as(size)
            )
        );
        if read != e.mem.u32(header.addr() + 8) {
            super::tile::deallocate(e, data);
            return;
        }
        loaded = true;
        let mut entry = data;
        let mut index = 0;
        while index < count {
            let length = e.mem.u32(entry + 0x80);
            let storage = engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_1e20,
                crate::dispatch::tile_graph::parse_file(
                    e,
                    crate::word_as(entry),
                    crate::word_as(entry + PACKED_ENTRY_HEADER),
                    crate::word_as(length)
                )
            )
            .addr();
            typed_call!(
                crate::dispatch::FAMILY,
                0x00a1_cb60,
                crate::dispatch::callbacks::store_xml(
                    e,
                    crate::word_as(entry),
                    crate::word_as(storage)
                )
            );
            let length = e.mem.u32(entry + 0x80);
            entry = entry.wrapping_add(length).wrapping_add(PACKED_ENTRY_HEADER);
            index += 1;
        }
        typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_ba50,
            crate::dispatch::templates::drain_items(e)
        );
        super::tile::deallocate(e, data);
    });
    delete_file(e, file);
    loaded
}

// Typed from 00a1d410
pub fn write_packed(e: &mut Engine) -> bool {
    e.with_stack(12, |e, header| {
        e.with_stack(0x10, |e, storages| {
            e.with_stack(0x10, |e, names| {
                write_final_master(e, header.addr(), storages.addr(), names.addr())
            })
        })
    })
}

// Typed from 00a1d910
pub fn start_fade_out(e: &mut Engine, this: Ptr<Menu>) {
    let tile = menu_tile(e, this);
    if !typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_1230,
        crate::dispatch::tile::is_true(e, crate::word_as(tile), crate::word_as(TRAIT_VISIBLE))
    ) {
        return;
    }
    let tile = menu_tile(e, this).addr();
    let mut time = crate::native::to_float(trait_float(e, tile, TRAIT_FADE_TIME));
    if f64::from(x87_quiet(time)) == e.global::<f64>(ZERO) {
        let tile = menu_tile(e, this).addr();
        time = crate::native::to_float(trait_float(e, tile, TRAIT_FADE_TIME_DEFAULT));
    }
    typed_call!(
        crate::interface::FAMILY,
        0x0070_6f50,
        crate::interface::interface_cpp_p2::interface_new_timer(
            e,
            crate::word_as(this),
            crate::word_as(x87_quiet(time))
        )
    );
    e.set(this, Menu::xFadeState, FADING_OUT);
    pop_enter_stack_if_needed(e, this);
    typed_call!(
        crate::interface::FAMILY,
        0x0070_6f70,
        crate::interface::interface_cpp_p2::interface_update_all_timers(e)
    );
}

// Typed from 00a1d9e0
pub fn hide_now(e: &mut Engine, this: Ptr<Menu>) {
    if e.get(this, Menu::xFadeState) == FADE_HIDDEN {
        return;
    }
    let tile = menu_tile(e, this).addr();
    set_trait(e, tile, TRAIT_VISIBLE, 0.0);
    fade_model(e, this);
    e.set(this, Menu::xFadeState, FADING_OUT);
    pop_enter_stack_if_needed(e, this);
    typed_call!(
        crate::interface::FAMILY,
        0x0070_6f90,
        crate::interface::interface_cpp_p2::interface_clear_timer(e, crate::word_as(this))
    );
}

// Typed from 00a1daa0
pub fn end_fade_out(e: &mut Engine, this: Ptr<Menu>) {
    if e.get(this, Menu::xFadeState) != FADING_OUT {
        return;
    }
    let tile = menu_tile(e, this).addr();
    set_trait(e, tile, TRAIT_VISIBLE, 1.0);
    fade_model(e, this);
    e.set(this, Menu::xFadeState, FADE_SHOWN);
    typed_call!(
        crate::interface::FAMILY,
        0x0070_6f90,
        crate::interface::interface_cpp_p2::interface_clear_timer(e, crate::word_as(this))
    );
}

// Typed from 00a1db20
pub fn start_fade_in(e: &mut Engine, this: Ptr<Menu>) {
    let first = if !menu_tile(e, this).is_null() {
        let tile = menu_tile(e, this).addr();
        crate::native::to_float(trait_float(e, tile, TRAIT_FADE_TIME))
    } else {
        x87_quiet(e.global::<f32>(DEFAULT_FADE_IN_TIME))
    };
    let mut time = x87_quiet(first);
    if f64::from(x87_quiet(time)) == e.global::<f64>(ZERO) {
        let tile = menu_tile(e, this).addr();
        time = crate::native::to_float(trait_float(e, tile, TRAIT_FADE_TIME_DEFAULT));
    }
    typed_call!(
        crate::interface::FAMILY,
        0x0070_6f50,
        crate::interface::interface_cpp_p2::interface_new_timer(
            e,
            crate::word_as(this),
            crate::word_as(x87_quiet(time))
        )
    );
    e.set(this, Menu::xFadeState, FADING_IN);
    typed_call!(
        crate::interface::FAMILY,
        0x0070_6f70,
        crate::interface::interface_cpp_p2::interface_update_all_timers(e)
    );
}

// Typed from 00a1dba0
pub fn end_fade_in(e: &mut Engine, this: Ptr<Menu>) {
    if e.get(this, Menu::xFadeState) != FADING_IN {
        return;
    }
    let tile = menu_tile(e, this).addr();
    set_trait(e, tile, TRAIT_VISIBLE, 0.0);
    fade_model(e, this);
    e.set(this, Menu::xFadeState, FADE_HIDDEN);
    typed_call!(
        crate::interface::FAMILY,
        0x0070_6f90,
        crate::interface::interface_cpp_p2::interface_clear_timer(e, crate::word_as(this))
    );
}

// Typed from 00a1dc20
pub fn prepare_visibility(e: &mut Engine, this: Ptr<Menu>, skip_fade: bool) {
    let tile = menu_tile(e, this).addr();
    set_trait(e, tile, TRAIT_VISIBLE, 0.0);
    if !skip_fade {
        typed_call!(FAMILY, 0x00a1_db20, start_fade_in(e, this));
    }
    typed_call!(
        crate::interface::FAMILY,
        0x0070_6ff0,
        crate::interface::interface_cpp_p2::interface_set_current_focus_target(e, 0)
    );
    typed_call!(FAMILY, 0x00a1_dfb0, max_depth(e));
}

// Typed from 00a1dc70
pub fn set_tile(e: &mut Engine, this: Ptr<Menu>, tile: Ptr<Tile>, skip_enter_stack: bool) {
    e.set(this, Menu::pMenu, tile);
    if tile.is_null() {
        return;
    }
    let mut matched = false;
    for constant in MENU_TYPE_VALUES {
        let value = trait_float(e, tile.addr(), TRAIT_MENU_TYPE);
        if value == e.global::<f64>(constant) {
            matched = true;
            break;
        }
    }
    if !matched {
        return;
    }
    let class = e.vcall(this.addr(), MENU_SLOT_GET_CLASS, &args![]).i32();
    e.set(this, Menu::iIsModal, class);
    if !skip_enter_stack {
        let class = e.vcall(this.addr(), MENU_SLOT_GET_CLASS, &args![]).u32();
        typed_call!(
            crate::interface::FAMILY,
            0x0070_6fb0,
            crate::interface::interface_cpp_p2::interface_add_to_enter_stack(
                e,
                crate::word_as(class)
            );
            words class; unused 0u32
        );
    }
    if typed_call!(
        crate::interface::FAMILY,
        0x0070_7070,
        crate::interface::interface_cpp_p2::fn_00707070(e)
    ) != this.addr()
    {
        if typed_call!(
            crate::interface::FAMILY,
            0x0070_7040,
            crate::interface::interface_cpp_p2::fn_00707040(e)
        ) != 0
        {
            let focus = typed_call!(
                crate::interface::FAMILY,
                0x0070_7040,
                crate::interface::interface_cpp_p2::fn_00707040(e)
            );
            set_trait(e, focus, TRAIT_FOCUS, 0.0);
        }
        typed_call!(
            crate::interface::FAMILY,
            0x0070_7050,
            crate::interface::interface_cpp_p2::fn_00707050(e, 0)
        );
        typed_call!(
            crate::interface::FAMILY,
            0x0070_7080,
            crate::interface::interface_cpp_p2::fn_00707080(e, 0)
        );
    }
}

// Typed from 00a1ddb0
pub fn render_template(
    e: &mut Engine,
    this: Ptr<Menu>,
    parent: Ptr<Tile>,
    name: Ptr,
    last_tile: Ptr<Tile>,
) -> Ptr<Tile> {
    let mut root = 0u32;
    if !last_tile.is_null() {
        e.set(this, Menu::pLastTile, last_tile);
    }
    let mut template = 0u32;
    let mut node = this.addr() + 8;
    let handle = if name.is_null() {
        e.global::<u32>(EMPTY_FIXED_STRING)
    } else {
        e.call(NI_FIXED_STRING_CREATE, &args![name]).u32()
    };
    while node != 0 {
        template = e.mem.u32(node);
        if template != 0 {
            let template_name = e.mem.u32(template);
            let equal = if handle == template_name {
                true
            } else if template_name == 0 || handle == 0 {
                false
            } else {
                typed_call!(
                    crate::crt::FAMILY,
                    0x00ec_6da0,
                    crate::crt::string::strcmp(
                        e,
                        crate::word_as(handle),
                        crate::word_as(template_name)
                    )
                ) == 0
            };
            if equal {
                break;
            }
        }
        node = e.mem.u32(node + 4);
    }
    if template != 0 {
        let previous = e.global::<u32>(RENDER_BUILD_STORAGE);
        let block = super::tile::allocate(e, 0x14);
        let storage = if block != 0 {
            typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_ac80,
                crate::dispatch::templates::init_build(e, crate::word_as(block))
            )
            .addr()
        } else {
            0
        };
        e.set_global(RENDER_BUILD_STORAGE, storage);
        let current = e.global::<u32>(RENDER_BUILD_STORAGE);
        typed_call!(
            crate::dispatch::FAMILY,
            0x00a1_e1d0,
            crate::dispatch::templates::replace_template(
                e,
                crate::word_as(current),
                crate::word_as(template)
            )
        );
        root = engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_31b0,
            crate::dispatch::tile_graph::build_and_name_tree(
                e,
                crate::word_as(parent),
                crate::word_as(template)
            )
        )
        .addr();
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_33b0,
            crate::dispatch::tile_graph::connect_traits_to_tree(
                e,
                crate::word_as(root),
                crate::word_as(template)
            )
        );
        let current = e.global::<u32>(RENDER_BUILD_STORAGE);
        e.mem.set_u32(current, 0);
        let current = e.global::<u32>(RENDER_BUILD_STORAGE);
        delete_build_storage(e, current);
        e.set_global(RENDER_BUILD_STORAGE, previous);
    }
    release_fixed_string(e, handle);
    Ptr::new(root)
}

// Typed from 00a1dfb0
pub fn max_depth(e: &mut Engine) -> f32 {
    let mut max_depth = 0.0f32;
    let root = typed_call!(
        crate::interface::FAMILY,
        0x0070_6cd0,
        crate::interface::interface_cpp_p2::interface_get_menus_root(e)
    );
    let mut node = e.mem.u32(root + 4);
    while node != 0 {
        let item = node + 8;
        node = e.mem.u32(node);
        let tile = e.mem.u32(item);
        if tile == 0
            || engine_core::typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_3c90,
                crate::dispatch::tile_graph::get_menu(e, crate::word_as(tile))
            )
            .addr()
                == 0
        {
            continue;
        }
        let menu = engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_3c90,
            crate::dispatch::tile_graph::get_menu(e, crate::word_as(tile))
        )
        .addr();
        let thickness = e.mem.i32(menu + 0x18);
        let depth = trait_float(e, tile, TRAIT_DEPTH);
        let candidate = (x87_step(depth) + f64::from(thickness)).single();
        max_depth = if candidate < max_depth {
            x87_quiet(max_depth)
        } else {
            x87_quiet(candidate)
        };
    }
    let whole = crate::native::to_float(f64::from(
        typed_call!(
            crate::crt::FAMILY,
            0x00ec_62c0,
            crate::crt::math::ftol2_sse(
                e,
                f64::from(max_depth)
            );
            registers f64::from(max_depth)
        )
        .i32(),
    ));
    let minimum = e.global::<f32>(MIN_DEPTH);
    let at_least = if whole < minimum {
        x87_quiet(minimum)
    } else {
        x87_quiet(whole)
    };
    let depth = (x87_step(f64::from(at_least)) + e.global::<f64>(DEPTH_OFFSET)).single();
    if typed_call!(
        crate::interface::FAMILY,
        0x0070_70a0,
        crate::interface::interface_cpp_p2::fn_007070a0(e)
    ) != 0
    {
        let tile = typed_call!(
            crate::interface::FAMILY,
            0x0070_70a0,
            crate::interface::interface_cpp_p2::fn_007070a0(e)
        );
        set_trait(e, tile, TRAIT_DEPTH, x87_quiet(depth));
        let tile = typed_call!(
            crate::interface::FAMILY,
            0x0070_70a0,
            crate::interface::interface_cpp_p2::fn_007070a0(e)
        );
        let model = e.mem.u32(tile + 0x2c);
        let x = e.mem.u32(model + 0x58);
        let z = e.mem.u32(model + 0x60);
        let y = (x87_step(f64::from(depth)) * e.global::<f64>(DEPTH_SCALE)).single();
        let model = e.mem.u32(tile + 0x2c);
        e.mem.set_u32(model + 0x58, x);
        e.mem.set_f32(model + 0x5c, y);
        e.mem.set_u32(model + 0x60, z);
    }
    (x87_step(f64::from(max_depth)) + e.global::<f64>(TWO)).single()
}
