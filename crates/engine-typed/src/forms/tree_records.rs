//! Tree model variants, billboard filenames and record serialization.
use super::{
    caravan_load::component,
    components, fields, impact_records, methods, models,
    object_records::{chunks, record_kind},
    record_loaders::{convert_endian, read_sized, size_of_chunk},
    tesform, FAMILY,
};
use crate::{ai, crt, dispatch, extra_data};
use engine_core::prelude::*;
use engine_core::typed::leaf;

fn count_variants(e: &mut Engine, list: Ptr) -> u32 {
    typed_call!(dispatch::FAMILY,0x0065_8930,dispatch::scene::array_size(e,list);registers list)
        .u32()
}
fn variant(e: &mut Engine, list: Ptr, index: u32) -> u32 {
    let slot = typed_call!(
        leaf::FAMILY,
        0x0087_7a30,
        leaf::array_element(e, list, index)
    );
    e.mem.u32(slot)
}
// Typed from 0051c360
pub fn random_variant(e: &mut Engine, tree: Ptr) -> u32 {
    let list = tree.byte_add(0x5c);
    let count = count_variants(e, list);
    if count == 0 {
        return 0;
    }
    let random = typed_call!(FAMILY, 0x0048_7f50, super::leveled_list::random_number(e));
    variant(e, list, random % count)
}
fn copy_until(e: &mut Engine, mut src: u32, out: &mut u32, stop: u8) -> u8 {
    loop {
        let byte = e.mem.u8(src);
        if byte == 0 || byte == stop {
            return byte;
        }
        e.mem.set_u8(*out, byte);
        *out = out.wrapping_add(1);
        src = src.wrapping_add(1);
    }
}
// Typed from 0051c3b0
pub fn billboard_filename(e: &mut Engine, tree: Ptr, buffer: Ptr) {
    let mut out = buffer.addr();
    copy_until(e, 0x0102_bed0, &mut out, 0);
    let model = e.vcall(tree.addr().wrapping_add(0x30), 0x14, &[]).u32();
    if copy_until(e, model, &mut out, b'.') == b'.' {
        for byte in *b".dds" {
            e.mem.set_u8(out, byte);
            out = out.wrapping_add(1);
        }
    }
    e.mem.set_u8(out, 0);
}
fn swap_parameters(e: &mut Engine, at: u32) {
    typed_call!(
        extra_data::FAMILY,
        0x0041_4290,
        extra_data::records::swap_primitive(e, at)
    );
}
fn clamp_limit(e: &mut Engine, tree: Ptr) {
    let limit = tree.addr() + 0x80;
    if e.mem.i32(limit) < 0 {
        e.mem.set_u32(limit, 0x80);
    }
}
fn swap_value(e: &mut Engine, at: u32) {
    typed_call!(
        crt::FAMILY,
        0x0040_1080,
        crt::game_wrappers::swap_word_in_place(e, Ptr::new(at), 0u32)
    );
}
fn cleared_words(e: &mut Engine, count: u32) -> u32 {
    let block = models::allocate(e, count.saturating_mul(4));
    typed_call!(
        crt::FAMILY,
        0x0040_3d30,
        crt::mem::memset_wrapper(e, Ptr::new(block), 0i32, count << 2)
    );
    block
}
fn read_variants(e: &mut Engine, file: Ptr, list: Ptr) {
    let size = size_of_chunk(e, file);
    if size == 0 || size & 3 != 0 {
        return;
    }
    let block = cleared_words(e, size >> 2);
    read_sized(e, file, Ptr::new(block), size);
    typed_call!(
        crate::scripts::FAMILY,
        0x005e_03d0,
        crate::scripts::reputation_commands::clear_pointer_array(e, crate::word_as(list))
    );
    for offset in (0..size).step_by(4) {
        let entry = block + offset;
        if convert_endian(e, file) {
            swap_value(e, entry);
        }
        if e.mem.u32(entry) != 0 {
            typed_call!(
                ai::FAMILY,
                0x0096_a610,
                ai::playercharacter_p4::fn_0096a610(e, list, entry)
            );
        }
    }
    models::free(e, block);
}
// Typed from 0051bbc0
pub fn load_tree(e: &mut Engine, tree: Ptr, file: Ptr) -> bool {
    if record_kind(e, file) != 0x25 {
        return false;
    }
    let base = tree.addr();
    typed_call!(
        FAMILY,
        0x0048_5110,
        tesform::load_form(e, base, file.addr())
    );
    chunks(e, file, |e, tag| match tag {
        b"CNAM" if size_of_chunk(e, file) == 32 => {
            read_sized(e, file, tree.byte_add(0x6c), 32);
            if convert_endian(e, file) {
                swap_parameters(e, base + 0x6c);
            }
            clamp_limit(e, tree);
        }
        b"BNAM" if size_of_chunk(e, file) == 8 => {
            read_sized(e, file, tree.byte_add(0x8c), 8);
            if convert_endian(e, file) {
                swap_value(e, base + 0x8c);
                swap_value(e, base + 0x90);
            }
        }
        b"SNAM" => read_variants(e, file, tree.byte_add(0x5c)),
        b"EDID" => {
            let size = size_of_chunk(e, file);
            e.with_stack(size.wrapping_add(15) & !15, |e, buffer| {
                read_sized(e, file, buffer, 0x200);
                e.vcall(base, 0x134, &args![buffer]);
            });
        }
        b"OBND" => {
            e.vcall(base, 0xe0, &args![file]);
        }
        b"MODL" | b"MODT" => {
            typed_call!(
                FAMILY,
                0x0048_92d0,
                models::load_model(e, Ptr::new(component(tree, 0x30)), file)
            );
        }
        b"ICON" => {
            engine_core::typed_call!(
                crate::forms::FAMILY,
                0x0048_e3d0,
                crate::forms::record_loaders::load_texture(
                    e,
                    crate::word_as(component(tree, 0x48)),
                    crate::word_as(file)
                )
            );
        }
        b"DSTD" | b"DEST" => {
            typed_call!(
                FAMILY,
                0x0047_81e0,
                impact_records::bgs_destructible_object_form_load_chunk(
                    e,
                    Ptr::new(component(tree, 0x54)),
                    file
                )
            );
        }
        _ => {}
    });
    true
}
fn prepare_parameters(e: &mut Engine, at: u32) {
    if typed_call!(FAMILY, 0x0040_1500, fields::read_byte_order_flag(e)) != 0 {
        swap_parameters(e, at);
    }
}
// Typed from 0051bfb0
pub fn save_tree(e: &mut Engine, tree: Ptr) {
    let base = tree.addr();
    typed_call!(FAMILY, 0x0048_55a0, tesform::start_form(e, base));
    typed_call!(
        FAMILY,
        0x0048_91d0,
        components::tes_model_save(
            e,
            tree.byte_add(0x30),
            u32::from_le_bytes(*b"MODL"),
            u32::from_le_bytes(*b"MODT")
        )
    );
    typed_call!(
        FAMILY,
        0x0048_e370,
        methods::tes_texture_save(e, tree.byte_add(0x48), u32::from_le_bytes(*b"ICON"))
    );
    typed_call!(
        FAMILY,
        0x0047_7f20,
        impact_records::bgs_destructible_object_form_save(e, Ptr::new(base + 0x54))
    );
    let list = tree.byte_add(0x5c);
    if count_variants(e, list) != 0 {
        let count = count_variants(e, list);
        let block = cleared_words(e, count);
        for i in 0..count {
            let word = variant(e, list, i);
            if word != 0 {
                e.mem.set_u32(block.wrapping_add(i.wrapping_mul(4)), word);
            }
        }
        typed_call!(
            FAMILY,
            0x0048_5710,
            tesform::add_chunk_array_words(e, u32::from_le_bytes(*b"SNAM"), block, count)
        );
    }
    clamp_limit(e, tree);
    prepare_parameters(e, base + 0x6c);
    typed_call!(
        FAMILY,
        0x0048_5990,
        tesform::add_chunk_data(e, u32::from_le_bytes(*b"CNAM"), base + 0x6c, 32u32)
    );
    prepare_parameters(e, base + 0x6c);
    typed_call!(
        FAMILY,
        0x0048_5710,
        tesform::add_chunk_array_words(e, u32::from_le_bytes(*b"BNAM"), base + 0x8c, 2u32)
    );
    typed_call!(FAMILY, 0x0048_5680, tesform::close_form(e, base));
}
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0051_bbc0,load_tree(Ptr,Ptr)->bool),
        entry!(0x0051_bfb0, save_tree(Ptr)),
        entry!(0x0051_c360,random_variant(Ptr)->u32),
        entry!(0x0051_c3b0, billboard_filename(Ptr, Ptr)),
    ]
}
