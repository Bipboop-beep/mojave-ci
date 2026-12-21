//! Combat style blocks are serialized in CSTD, CSAD, CSSD order.
use super::{fields, tesform, FAMILY};
use engine_core::{args, typed_call, Engine, Ptr};

#[derive(Clone, Copy)]
enum Block {
    Cstd,
    Csad,
    Cssd,
}
use Block::*;

const BLOCKS: [(Block, u32, u32, u32); 3] = [
    (Cstd, 0x4454_5343, 0x58, 0x5c),
    (Csad, 0x4441_5343, 0xb4, 0x54),
    (Cssd, 0x4453_5343, 0x18, 0x40),
];

impl Block {
    fn address(self, e: &mut Engine, record: Ptr) -> Ptr {
        match self {
            Cstd => typed_call!(
                crate::cell_refs::FAMILY,
                0x0043_c490,
                crate::cell_refs::fields::modelloader_member_address_at_58(e, record)
            ),
            Csad => typed_call!(
                crate::pathing::FAMILY,
                0x006a_b360,
                crate::pathing::point::member_b4(e, record)
            ),
            Cssd => Ptr::new(typed_call!(
                crate::scripts::FAMILY,
                0x0050_0940,
                crate::scripts::run::plus_18(e, record)
            )),
        }
    }

    fn swap(self, e: &mut Engine, data: Ptr) {
        match self {
            Cstd => typed_call!(FAMILY, 0x0050_59c0, swap_cstd(e, data)),
            Csad => typed_call!(FAMILY, 0x0050_57a0, swap_csad(e, data)),
            Cssd => typed_call!(FAMILY, 0x0050_5610, swap_cssd(e, data)),
        }
    }
}

fn swap_words(e: &mut Engine, this: Ptr, offsets: impl IntoIterator<Item = u32>) {
    for offset in offsets {
        let address = Ptr::new(this.addr() + offset);
        typed_call!(
            crate::crt::FAMILY,
            0x0040_1080,
            crate::crt::game_wrappers::swap_word_in_place(e, address, 0u32)
        );
    }
}

// Typed from 00505610
/// Leave the packed bytes at 0x28 intact and process 0x2c before 0x24.
pub fn swap_cssd(e: &mut Engine, this: Ptr) {
    swap_words(
        e,
        this,
        (0..=0x20)
            .step_by(4)
            .chain([0x2c, 0x24, 0x30, 0x34, 0x38, 0x3c]),
    );
}

// Typed from 005057a0
/// Convert the advanced settings, visiting the word at 0x48 before 0x44.
pub fn swap_csad(e: &mut Engine, this: Ptr) {
    swap_words(
        e,
        this,
        (0..=0x40).step_by(4).chain([0x48, 0x44, 0x4c, 0x50]),
    );
}

// Typed from 005059c0
/// The standard settings mix byte fields with words. Only the listed words swap.
pub fn swap_cstd(e: &mut Engine, this: Ptr) {
    swap_words(
        e,
        this,
        (4..=0x20)
            .step_by(4)
            .chain([0x28, 0x2c, 0x30, 0x38, 0x3c, 0x48, 0x4c, 0x58, 0x50]),
    );
}

fn cast_style(e: &mut Engine, other: u32) -> Ptr {
    Ptr::new(typed_call!(
        crate::crt::FAMILY,
        0x00ec_43fb,
        crate::crt::rtti::rt_dyn_cast(e, other, 0u32, 0x0118_3028u32, 0x0118_627cu32, 0u32)
    ))
}

// Typed from 005054b0
/// A successful combat style cast permits copying both form components and all three settings blocks.
pub fn copy_style(e: &mut Engine, this: Ptr, other: u32) {
    let source = cast_style(e, other);
    if source.is_null() {
        return;
    }
    typed_call!(
        FAMILY,
        0x0048_51b0,
        tesform::copy_all_components(e, this.addr(), source.addr())
    );
    for (block, _, _, size) in BLOCKS {
        let src = block.address(e, source);
        let dst = block.address(e, this);
        typed_call!(
            crate::crt::FAMILY,
            0x0040_1460,
            crate::crt::mem::memcpy_wrapper(e, dst, src, size)
        );
    }
}

// Typed from 00505550
/// Stop on the first differing component or block, including differences in padding.
pub fn style_differs(e: &mut Engine, this: Ptr, other: u32) -> bool {
    let source = cast_style(e, other);
    if source.is_null()
        || typed_call!(
            FAMILY,
            0x0048_5270,
            tesform::compare_all_components(e, this.addr(), source.addr())
        ) != 0
    {
        return true;
    }
    for (block, _, _, size) in BLOCKS {
        let src = block.address(e, source);
        let dst = block.address(e, this);
        if typed_call!(
            crate::crt::FAMILY,
            0x00ec_4835,
            crate::crt::mem::memcmp(e, dst.addr(), src.addr(), size)
        ) != 0
        {
            return true;
        }
    }
    false
}

// Typed from 005053c0
/// Recheck the writer's byte order after each chunk before restoring the live data.
pub fn save_style(e: &mut Engine, this: Ptr) {
    typed_call!(FAMILY, 0x0048_55a0, tesform::start_form(e, this.addr()));
    for (block, tag, offset, size) in BLOCKS {
        let data = Ptr::new(this.addr() + offset);
        if typed_call!(FAMILY, 0x0040_1500, fields::read_byte_order_flag(e)) != 0 {
            block.swap(e, data);
        }
        typed_call!(
            FAMILY,
            0x0048_5990,
            tesform::add_chunk_data(e, tag, data.addr(), size)
        );
        if typed_call!(FAMILY, 0x0040_1500, fields::read_byte_order_flag(e)) != 0 {
            block.swap(e, data);
        }
    }
    typed_call!(FAMILY, 0x0048_5680, tesform::close_form(e, this.addr()));
}

fn chunk_size(e: &mut Engine, file: Ptr) -> u32 {
    typed_call!(
        FAMILY,
        0x0040_1660,
        super::records::get_tes_file_m_actual_chunk_size(e, file)
    )
}
fn read_chunk(e: &mut Engine, file: Ptr, data: Ptr, size: u32) {
    typed_call!(FAMILY,0x0047_2890,super::plugin_loading::read_sized_chunk(e,file.cast(),data,size);registers file,data,size);
}
fn copy_bytes(e: &mut Engine, dst: Ptr, src: Ptr, count: u32) {
    typed_call!(
        crate::crt::FAMILY,
        0x0040_1460,
        crate::crt::mem::memcpy_wrapper(e, dst, src, count)
    );
}

// Typed from 00505180
// Translation incomplete: 00505180 - the security cookie and stack padding of the EDID allocation are not modeled.
/// Load combat settings, retaining the existing suffix of short CSSD chunks.
/// Older records need two defaults after all chunks have been processed.
pub fn load_style(e: &mut Engine, this: Ptr, file: Ptr) -> bool {
    if typed_call!(
        FAMILY,
        0x0047_2660,
        super::operations::tes_file_get_tes_form(e, file)
    ) & 0xff
        != 0x4a
    {
        return false;
    }
    let base = this.addr();
    e.vcall(base, 0x18, &args![]);
    typed_call!(
        FAMILY,
        0x0048_5110,
        tesform::load_form(e, base, file.addr())
    );
    typed_call!(FAMILY, 0x0048_4ab0, tesform::set_flag_8(e, base, false));
    e.with_stack(0x40, |e, saved| loop {
        let tag = typed_call!(
            FAMILY,
            0x0047_26b0,
            super::operations::tes_file_get_tes_chunk(e, file)
        );
        match tag {
            0 => break,
            0x444e_424f => {
                e.vcall(base, 0xe0, &args![file]);
            }
            0x4449_4445 => {
                let size = chunk_size(e, file);
                e.with_stack(size, |e, name| {
                    read_chunk(e, file, name, 0x200);
                    e.vcall(base, 0x134, &args![name]);
                });
            }
            _ => {
                if let Some((block, _, offset, size)) =
                    BLOCKS.into_iter().find(|&(_, code, _, _)| code == tag)
                {
                    let data = Ptr::new(base + offset);
                    read_chunk(e, file, data, size);
                    if typed_call!(
                        FAMILY,
                        0x0040_1680,
                        super::lifecycle::tes_file_get_b_must_endian_convert(e, file)
                    ) != 0
                    {
                        let count = if matches!(block, Cssd) {
                            chunk_size(e, file)
                        } else {
                            size
                        };
                        if count < size {
                            copy_bytes(e, saved, data, size);
                        }
                        block.swap(e, data);
                        if count < size {
                            copy_bytes(
                                e,
                                Ptr::new(data.addr() + count),
                                Ptr::new(saved.addr() + count),
                                size - count,
                            );
                        }
                    }
                }
            }
        }
        if !typed_call!(
            FAMILY,
            0x0047_26f0,
            super::components::tes_file_next_chunk(e, file)
        ) {
            break;
        }
    });
    let version = typed_call!(
        crate::magic::FAMILY,
        0x0040_3570,
        crate::magic::alchemy_item::form_version(e, crate::word_as(file))
    );
    if version < 12 {
        e.mem.set_u32(base + 0x38, 1f32.to_bits());
        e.mem.set_u32(base + 0x44, 1f32.to_bits());
    }
    true
}
