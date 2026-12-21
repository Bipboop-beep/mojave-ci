//! Model components, their texture records, and lists of model names.
use super::{
    components, operations,
    record_loaders::{read_sized, size_of_chunk},
    records, FAMILY,
};
use crate::{crt, draw_f, sky};
use engine_core::prelude::*;
use engine_core::typed::leaf;
// Typed from 00489280
pub fn is_model_chunk(_e: &mut Engine, tag: u32) -> bool {
    matches!(&tag.to_le_bytes(), b"MODL" | b"MODD" | b"MOSD" | b"MODT")
}
fn current_tag(e: &mut Engine, file: Ptr) -> [u8; 4] {
    typed_call!(
        FAMILY,
        0x0047_26b0,
        operations::tes_file_get_tes_chunk(e, file)
    )
    .to_le_bytes()
}
// Typed from 004892d0
pub fn load_model(e: &mut Engine, model: Ptr, file: Ptr) {
    if file.addr() == 0 || model.addr() == 0 {
        return;
    }
    match &current_tag(e, file) {
        b"MODL" | b"PNAM" => {
            let size = size_of_chunk(e, file);
            let buffer = e.mem.alloc(size);
            read_sized(e, file, Ptr::new(buffer), 0);
            e.vcall(model.addr(), 0x18, &args![buffer]);
            e.mem.free(buffer);
        }
        b"MODD" | b"MOSD" => {
            let flag = e.mem.alloc(1);
            read_sized(e, file, Ptr::new(flag), 1);
            let value = e.mem.u8(flag);
            typed_call!(
                FAMILY,
                0x0048_93c0,
                records::set_tes_model_c_flags(e, model, value)
            );
            e.mem.free(flag);
        }
        b"MODT" => {
            typed_call!(
                FAMILY,
                0x0048_93e0,
                components::tes_model_load_model_texture_chunk(e, model.addr(), file.addr())
            );
        }
        _ => {}
    }
}
// Typed from 00489480
pub fn different_model(e: &mut Engine, model: Ptr, other: u32) -> bool {
    let comparison = typed_call!(
        crt::FAMILY,
        0x00ec_43fb,
        crt::rtti::rt_dyn_cast(e, other, 0u32, 0x0118_3040u32, 0x0118_31e8u32, 0u32)
    );
    if comparison == 0 {
        return true;
    }
    let left = e.vcall(model.addr(), 0x14, &[]).u32();
    let right = e.vcall(comparison, 0x14, &[]).u32();
    match (left, right) {
        (0, 0) => false,
        (name, 0) | (0, name) => e.mem.u8(name) != 0,
        _ => e.call(0x0040_4dc0, &args![left, right]).u32() != 0,
    }
}
use crate::{archives, game_update};
fn texture_option(e: &mut Engine, setting: u32) -> bool {
    let address = typed_call!(
        game_update::FAMILY,
        0x0040_8d60,
        game_update::readers::setting_byte(e, setting)
    );
    e.mem.u8(address) != 0
}
fn texture_key(e: &mut Engine, key: Ptr, record: u32) {
    let word = e.mem.u32(record + 4);
    let [a, b, c, d] = [0, 1, 2, 3].map(|i| e.mem.u8(record + i));
    typed_call!(
        FAMILY,
        0x0048_9860,
        super::lifecycle::tesmodel_construct(e, key, a, b, c, d, word)
    );
}
fn missing_texture(e: &mut Engine, form: u32, name: u32) {
    if name == 0 {
        e.call(0x005b_5e40, &args![0x0101_cf70u32]);
    } else if form == 0 {
        e.call(0x005b_5e40, &args![0x0101_cfc0u32, name]);
    } else {
        let id = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, form));
        let label = e.vcall(form, 0x130, &[]).u32();
        e.call(0x005b_5e40, &args![0x0101_d020u32, name, label, id]);
    }
}
pub(super) fn allocate(e: &mut Engine, bytes: u32) -> u32 {
    typed_call!(crt::FAMILY, 0x0040_1000, crt::crt_a::operator_new(e, bytes)).addr()
}
// Typed from 00489670
pub fn decode_textures(e: &mut Engine, list: Ptr, buffer: u32, count: u32, form: u32, name: u32) {
    let table = typed_call!(FAMILY,0x0048_98f0,super::component_queries::tesmodel_get_primary_table(e,1u32); inline);
    if table == 0
        || !typed_call!(
            FAMILY,
            0x0048_98a0,
            operations::tesmodel_test_argument(e, Ptr::new(table + 0x160))
        )
        || !texture_option(e, 0x011c_5574)
    {
        return;
    }
    e.mem.set_u8(list.addr(), count.to_le_bytes()[0]);
    let array = allocate(e, count.saturating_mul(4));
    e.mem.set_u32(list.addr() + 4, array);
    for index in 0..count {
        let record = buffer.wrapping_add(index.wrapping_mul(0x18));
        let entry = e.with_stack(16, |e, keys| {
            let directory = keys.byte_add(8);
            texture_key(e, keys, record);
            texture_key(e, directory, record + 0x10);
            typed_call!(
                archives::FAMILY,
                0x00af_6540,
                archives::find_file::entry_of_type(e, 1u8, directory.addr(), keys.addr(), 0u32)
            )
        });
        let slot = |e: &Engine| {
            e.mem
                .u32(list.addr() + 4)
                .wrapping_add(index.wrapping_mul(4))
        };
        let target = slot(e);
        e.mem.set_u32(target, entry);
        if texture_option(e, 0x011c_555c)
            && typed_call!(
                FAMILY,
                0x0048_98e0,
                super::fields::tesmodel_read_warn_flag_byte(e)
            ) != 0
            && e.mem.u32(slot(e)) == 0
        {
            missing_texture(e, form, name);
        }
    }
}
// Typed from 00489940
pub fn load_textures(e: &mut Engine, list: Ptr, file: u32, form: u32, name: u32) {
    let file = Ptr::new(file);
    let bytes = size_of_chunk(e, file);
    if bytes == 0 || !bytes.is_multiple_of(0x18) {
        return;
    }
    let buffer = e.mem.alloc(bytes);
    typed_call!(
        crt::FAMILY,
        0x0040_3d30,
        crt::mem::memset_wrapper(e, Ptr::new(buffer), 0i32, bytes)
    );
    read_sized(e, file, Ptr::new(buffer), bytes);
    let count = bytes / 0x18;
    typed_call!(
        FAMILY,
        0x0048_9670,
        decode_textures(e, list, buffer, count, form, name)
    );
    e.mem.free(buffer);
}
use super::{actor_base_data::node_next, component_parts, debug_string, unplaced_members::item};
pub(super) fn free(e: &mut Engine, block: u32) {
    typed_call!(
        draw_f::FAMILY,
        0x0040_1030,
        draw_f::memory::operator_delete(e, Ptr::new(block))
    );
}
fn clear_array(e: &mut Engine, array: Ptr) {
    typed_call!(
        FAMILY,
        0x0048_a010,
        component_parts::pointer_array_clear(e, array.addr())
    );
}
fn name_size(e: &mut Engine, name: u32) -> u32 {
    typed_call!(FAMILY, 0x0044_a670, debug_string::text_length(e, name)).wrapping_add(1)
}
// Typed from 00489b40
pub fn clear_models(e: &mut Engine, models: Ptr) {
    let list = models.addr() + 4;
    while !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, list)) {
        let name = item(e, list);
        typed_call!(
            sky::FAMILY,
            0x0063_f7b0,
            sky::runs::pop_first_node(e, Ptr::new(list))
        );
        free(e, name);
    }
    clear_array(e, models.byte_add(12));
}
fn names(e: &mut Engine, mut node: u32, mut visit: impl FnMut(&mut Engine, u32)) {
    while node != 0 {
        let name = item(e, node);
        if name != 0 {
            visit(e, name);
        }
        node = node_next(e, node);
    }
}
// Typed from 00489ba0
pub fn save_models(e: &mut Engine, models: Ptr, chunk: u32, textures: u32) {
    let list = models.addr() + 4;
    if !typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, list)) {
        let mut size = 1u32;
        names(e, list, |e, name| {
            size = size.wrapping_add(name_size(e, name))
        });
        let buffer = allocate(e, size);
        let mut output = buffer;
        let mut room = size;
        names(e, list, |e, name| {
            typed_call!(
                crt::FAMILY,
                0x0040_6d30,
                crt::game_wrappers::strcpy_s(e, Ptr::new(output), room, Ptr::new(name))
            );
            let step = name_size(e, name);
            output = output.wrapping_add(step);
            room = room.wrapping_sub(step);
        });
        e.mem.set_u8(output, 0);
        typed_call!(
            FAMILY,
            0x0048_56f0,
            super::tesform::add_chunk_array(e, chunk, buffer, size)
        );
        free(e, buffer);
    }
    typed_call!(
        crate::dispatch::FAMILY,
        0x0045_34f0,
        crate::dispatch::refs::nothing_2(e, models.addr() + 12, textures)
    );
}
// Typed from 00489ce0
pub fn load_models(e: &mut Engine, models: Ptr, owner: u32, file: Ptr) {
    if file.addr() == 0 || owner == 0 {
        return;
    }
    match &current_tag(e, file) {
        b"NIFT" => {
            typed_call!(
                FAMILY,
                0x0048_a0d0,
                load_texture_array(e, models.byte_add(12), owner, file)
            );
        }
        b"NIFZ" => {
            let size = size_of_chunk(e, file);
            let buffer = allocate(e, size);
            read_sized(e, file, Ptr::new(buffer), 0);
            let mut name = buffer;
            while e.mem.u8(name) != 0 {
                typed_call!(FAMILY,0x0048_9fa0,super::file_records::tes_model_list_add_nif_file(e,models,name); inline);
                name = name.wrapping_add(name_size(e, name));
            }
            free(e, buffer);
        }
        _ => {}
    }
}
// Typed from 00489f20
pub fn contains_model(e: &mut Engine, models: Ptr, name: u32) -> bool {
    let mut node = models.addr() + 4;
    if typed_call!(leaf::FAMILY, 0x0082_56d0, leaf::both_words_zero(e, node)) || name == 0 {
        return false;
    }
    while node != 0 {
        let candidate = item(e, node);
        if candidate != 0 && e.call(0x0040_4dc0, &args![candidate, name]).u32() == 0 {
            return true;
        }
        node = node_next(e, node);
    }
    false
}
fn array_slot(e: &Engine, array: u32, index: u32) -> u32 {
    e.mem.u32(array + 4).wrapping_add(index.wrapping_mul(4))
}
fn insert_entry(e: &mut Engine, array: u32, index: u32) {
    let block = allocate(e, 8);
    let entry = if block == 0 {
        0
    } else {
        typed_call!(
            FAMILY,
            0x0048_8fd0,
            component_parts::counted_words_construct(e, block)
        )
    };
    let slot = array_slot(e, array, index);
    e.mem.set_u32(slot, entry);
}
fn init_array(e: &mut Engine, array: Ptr) {
    let count = e.mem.u32(array.addr());
    let block = allocate(e, count.saturating_mul(4));
    e.mem.set_u32(array.addr() + 4, block);
}
// Typed from 0048a0d0
pub fn load_texture_array(e: &mut Engine, array: Ptr, owner: u32, file: Ptr) {
    clear_array(e, array);
    let bytes = size_of_chunk(e, file);
    let buffer = e.mem.alloc(bytes.max(1));
    read_sized(e, file, Ptr::new(buffer), bytes);
    typed_call!(
        crt::FAMILY,
        0x0040_1460,
        crt::mem::memcpy_wrapper(e, array, Ptr::new(buffer), 4u32)
    );
    if super::record_loaders::convert_endian(e, file) {
        typed_call!(
            crt::FAMILY,
            0x0040_1080,
            crt::game_wrappers::swap_word_in_place(e, array, 0u32)
        );
    }
    init_array(e, array);
    let mut node = engine_core::typed_call!(
        engine_core::typed::shared::FAMILY,
        0x0071_7e50,
        engine_core::typed::shared::address_plus_4(e, crate::word_as(owner))
    );
    let mut index = 0;
    let mut offset = 4;
    while index < e.mem.u32(array.addr()) {
        let name = if node == 0 { 0 } else { item(e, node) };
        node = node_next(e, node);
        insert_entry(e, array.addr(), index);
        let count = u32::from(e.mem.u8(buffer.wrapping_add(offset)));
        offset += 1;
        let form = typed_call!(
            crt::FAMILY,
            0x00ec_43fb,
            crt::rtti::rt_dyn_cast(e, owner, 0u32, 0x0118_6b14u32, 0x0118_3028u32, 0u32)
        );
        let entry = e.mem.u32(array_slot(e, array.addr(), index));
        typed_call!(
            FAMILY,
            0x0048_9670,
            decode_textures(
                e,
                Ptr::new(entry),
                buffer.wrapping_add(offset),
                count,
                form,
                name
            )
        );
        offset = offset.wrapping_add(count * 0x18);
        index += 1;
    }
    e.mem.free(buffer);
}
// Typed from 0048a2c0
pub fn copy_texture_array(e: &mut Engine, array: Ptr, other: u32) {
    clear_array(e, array);
    let count = e.mem.u32(other);
    if count == 0 {
        return;
    }
    e.mem.set_u32(array.addr(), count);
    init_array(e, array);
    let mut index = 0;
    while index < e.mem.u32(array.addr()) {
        insert_entry(e, array.addr(), index);
        let source = e.mem.u32(array_slot(e, other, index));
        let entry = e.mem.u32(array_slot(e, array.addr(), index));
        typed_call!(
            FAMILY,
            0x0048_99f0,
            component_parts::counted_words_copy(e, entry, source)
        );
        index += 1;
    }
}
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0048_9280,is_model_chunk(u32)->bool),
        entry!(0x0048_92d0, load_model(Ptr, Ptr)),
        entry!(0x0048_9480,different_model(Ptr,u32)->bool),
        entry!(0x0048_9670, decode_textures(Ptr, u32, u32, u32, u32)),
        entry!(0x0048_9940, load_textures(Ptr, u32, u32, u32)),
        entry!(0x0048_9b40, clear_models(Ptr)),
        entry!(0x0048_9ba0, save_models(Ptr, u32, u32)),
        entry!(0x0048_9ce0, load_models(Ptr, u32, Ptr)),
        entry!(0x0048_9f20,contains_model(Ptr,u32)->bool),
        entry!(0x0048_a0d0, load_texture_array(Ptr, u32, Ptr)),
        entry!(0x0048_a2c0, copy_texture_array(Ptr, u32)),
    ]
}
