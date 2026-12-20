//! BSShader: texture pool.
use super::FAMILY;
use engine_core::prelude::*;

crate::image! {
    /// `RenderedTextureData` (Xbox PDB), using PC field offsets.
    pub struct RenderedTextureData / RenderedTextureDataImage: 0x18 {
        0x00 spRenderedTexture: u32,
        0x04 iD3DFormat: u32,
        0x08 iEDRAMFormat: u32,
        0x0c uFlags: u32,
        0x10 bUsedThisFrame: u8,
        0x11 bytes_11: [u8; 3],
        0x14 eType: u32,
    }
}

const MEMORY_MANAGER: u32 = 0x011f_6238;

const MEMORY_ALLOCATE: u32 = 0x00aa_3e40;

const IMPORT_INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;

const IMPORT_INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;

const FORMAT_0X24_REPLACEMENT: u32 = 0x71;
fn returned_texture_lists(kind: i32) -> Option<(u32, u32)> {
    match kind {
        0x2b => Some((0, 0x3c)),
        0x11 => Some((0xc, 0x48)),
        9 => Some((0x18, 0x54)),
        0x16 => Some((0x24, 0x60)),
        0x13 => Some((0x30, 0x6c)),
        _ => None,
    }
}

fn format_byte_set(e: &Engine, format: u32) -> bool {
    let byte = |address: u32| e.global::<u8>(address) != 0;
    match format {
        0x14 => byte(0x011f_9199),
        0x15 => byte(0x011f_919a),
        0x16 => byte(0x011f_919b),
        0x17 => byte(0x011f_9194),
        0x18 => byte(0x011f_9195),
        0x19 => byte(0x011f_9196),
        0x1a => byte(0x011f_9197),
        0x22 => byte(0x011f_91a1),
        0x24 => byte(0x011f_919e),
        0x32 => {
            let first = byte(0x011f_91a0);
            byte(0x011f_91a1) || first
        }
        0x51 => byte(0x011f_9198),
        0x70 => byte(0x011f_91a2),
        0x71 => byte(0x011f_919d),
        0x72 => byte(0x011f_919c),
        0x74 => byte(0x011f_919f),
        _ => false,
    }
}

fn texture_size(e: &mut Engine, entry: Ptr<RenderedTextureData>, slot: u32) -> u32 {
    let texture = e.get(entry, RenderedTextureData::spRenderedTexture);
    let buffer = e.mem.u32(texture.wrapping_add(0x30));
    if buffer == 0 {
        0
    } else {
        e.vcall(buffer, slot, &args![]).u32()
    }
}

fn entry_matches(
    e: &mut Engine,
    entry: Ptr<RenderedTextureData>,
    sizes: [u32; 4],
    flags: u32,
    format: u32,
    edram_format: u32,
    texture_type: u32,
) -> bool {
    let [width, height, default_width, default_height] = sizes;
    if texture_size(e, entry, 0x94) != width
        && (width != 0 || texture_size(e, entry, 0x94) != default_width)
    {
        return false;
    }
    if texture_size(e, entry, 0x98) != height
        && (height != 0 || texture_size(e, entry, 0x98) != default_height)
    {
        return false;
    }
    if e.get(entry, RenderedTextureData::iD3DFormat) != format
        || e.get(entry, RenderedTextureData::iEDRAMFormat) != edram_format
    {
        return false;
    }
    if (texture_type == 9 || texture_type == 0x16)
        && e.get(entry, RenderedTextureData::eType) != texture_type
    {
        return false;
    }
    e.get(entry, RenderedTextureData::uFlags) | 0x22 == flags | 0x22
}
// Typed from 00b6d5e0
#[allow(clippy::too_many_arguments)]
pub fn borrow(
    e: &mut Engine,
    this: Ptr,
    renderer: Ptr,
    width: u32,
    height: u32,
    flags: u32,
    format: u32,
    edram_format: u32,
    texture_type: u32,
    multisample: u32,
    rendered_texture: u32,
    last: u32,
) -> u32 {
    let base = this.addr();
    let target = e.vcall(renderer.addr(), 0xc8, &args![]).u32();
    let default_width = e.vcall(target, 0x8c, &args![0u32]).u32();
    let target = e.vcall(renderer.addr(), 0xc8, &args![]).u32();
    let default_height = e.vcall(target, 0x90, &args![0u32]).u32();
    let mut format = format;
    if format != 0 && flags & 8 == 0 && !format_byte_set(e, format) && format == 0x24 {
        format = FORMAT_0X24_REPLACEMENT;
    }

    let unused = base.wrapping_add(0x78);
    let mut node = e.mem.u32(unused);
    let mut found = 0u32;
    if node != 0 {
        while found == 0 {
            let entry = Ptr::<RenderedTextureData>::new(e.mem.u32(node.wrapping_add(8)));
            if entry_matches(
                e,
                entry,
                [width, height, default_width, default_height],
                flags,
                format,
                edram_format,
                texture_type,
            ) {
                found = entry.addr();
            } else {
                node = e.mem.u32(node);
            }
            if node == 0 {
                break;
            }
        }
    }
    if found != 0 {
        e.with_stack(4, |e, position| {
            e.mem.set_u32(position.addr(), node);
            typed_call!(
                crate::scene_node::FAMILY,
                0x00e7_d7f0,
                crate::scene_node::pointer_list::remove_at(
                    e,
                    crate::word_as(unused),
                    crate::word_as(position)
                )
            );
        });
        e.set(
            Ptr::<RenderedTextureData>::new(found),
            RenderedTextureData::bUsedThisFrame,
            1,
        );
    } else {
        let block = e
            .call(MEMORY_ALLOCATE, &args![MEMORY_MANAGER, 0x18u32])
            .u32();
        if block != 0 {
            e.mem.set_u32(block, 0);
        }
        let entry = Ptr::<RenderedTextureData>::new(block);
        found = block;
        e.set(entry, RenderedTextureData::iD3DFormat, format);
        e.set(entry, RenderedTextureData::iEDRAMFormat, edram_format);
        e.set(entry, RenderedTextureData::uFlags, flags);
        e.set(entry, RenderedTextureData::bUsedThisFrame, 1);
        let (made_width, made_height) = if width != 0 && height != 0 {
            (width, height)
        } else {
            (default_width, default_height)
        };
        let made = typed_call!(
            FAMILY,
            0x00b6_d170,
            crate::shader::texture_kinds::make_target(
                e,
                crate::word_as(this),
                crate::word_as(renderer),
                crate::word_as(made_width),
                crate::word_as(made_height),
                crate::word_as(format),
                crate::word_as(edram_format),
                crate::word_as(flags),
                crate::word_as(texture_type),
                crate::word_as(multisample),
                crate::word_as(rendered_texture),
                crate::word_as(last)
            )
        );
        let old = e.get(entry, RenderedTextureData::spRenderedTexture);
        if old != made {
            if old != 0 {
                let left = e
                    .call(IMPORT_INTERLOCKED_DECREMENT, &args![old.wrapping_add(4)])
                    .u32();
                if left == 0 {
                    e.vcall(old, 4, &args![]);
                }
            }
            e.set(entry, RenderedTextureData::spRenderedTexture, made);
            if made != 0 {
                e.call(IMPORT_INTERLOCKED_INCREMENT, &args![made.wrapping_add(4)]);
            }
        }
    }

    let count = base.wrapping_add(0x8c);
    let item = typed_call!(
        crate::draw_f::FAMILY,
        0x0043_a010,
        crate::draw_f::helpers::allocate_node(e, crate::word_as(count))
    )
    .addr();
    e.mem.set_u32(item.wrapping_add(8), found);
    e.mem.set_u32(item, 0);
    let tail = e.mem.u32(base.wrapping_add(0x88));
    e.mem.set_u32(item.wrapping_add(4), tail);
    let tail = e.mem.u32(base.wrapping_add(0x88));
    if tail != 0 {
        e.mem.set_u32(tail, item);
        e.mem.set_u32(count, e.mem.u32(count).wrapping_add(1));
        e.mem.set_u32(base.wrapping_add(0x88), item);
    } else {
        e.mem.set_u32(count, e.mem.u32(count).wrapping_add(1));
        e.mem.set_u32(base.wrapping_add(0x84), item);
        e.mem.set_u32(base.wrapping_add(0x88), item);
    }
    e.mem.u32(found)
}

// Typed from 00b6da10
pub fn give_back(e: &mut Engine, this: Ptr, texture: Ptr) {
    let base = this.addr();
    if texture.is_null() {
        return;
    }
    let kind = e.mem.i32(texture.addr().wrapping_add(0x2c));
    if kind > -1 {
        let Some((free_list, used_list)) = returned_texture_lists(kind) else {
            return;
        };
        e.with_stack(8, |e, locals| {
            let pointer = locals.addr();
            let removed = pointer.wrapping_add(4);
            typed_call!(
                crate::animation::FAMILY,
                0x0063_3c90,
                crate::animation::queued::pointer_init(
                    e,
                    crate::word_as(pointer),
                    crate::word_as(texture)
                )
            );
            typed_call!(
                crate::scene_node::FAMILY,
                0x00c1_b4a0,
                crate::scene_node::pointer_list::add_head(
                    e,
                    crate::word_as(base.wrapping_add(free_list)),
                    crate::word_as(pointer)
                )
            );
            typed_call!(
                crate::dispatch::FAMILY,
                0x0045_cec0,
                crate::dispatch::refs::release_held(e, crate::word_as(pointer))
            );
            typed_call!(
                crate::animation::FAMILY,
                0x0063_3c90,
                crate::animation::queued::pointer_init(
                    e,
                    crate::word_as(pointer),
                    crate::word_as(texture)
                )
            );
            typed_call!(
                crate::lights::FAMILY,
                0x00b9_fcc0,
                crate::lights::lifetime::remove(
                    e,
                    crate::word_as(base.wrapping_add(used_list)),
                    crate::word_as(removed),
                    crate::word_as(pointer)
                )
            );
            typed_call!(
                crate::dispatch::FAMILY,
                0x0045_cec0,
                crate::dispatch::refs::release_held(e, crate::word_as(removed))
            );
            typed_call!(
                crate::dispatch::FAMILY,
                0x0045_cec0,
                crate::dispatch::refs::release_held(e, crate::word_as(pointer))
            );
        });
        return;
    }
    let borrowed = base.wrapping_add(0x84);
    let mut node = e.mem.u32(borrowed);
    let mut found = 0u32;
    if node == 0 {
        return;
    }
    loop {
        if found != 0 {
            break;
        }
        let entry = e.mem.u32(node.wrapping_add(8));
        if e.mem.u32(entry) == texture.addr() {
            found = entry;
        } else {
            node = e.mem.u32(node);
        }
        if node == 0 {
            break;
        }
    }
    if found == 0 {
        return;
    }
    e.with_stack(8, |e, locals| {
        let element = locals.addr();
        let position = element.wrapping_add(4);
        e.mem.set_u32(element, found);
        e.mem.set_u32(position, node);
        typed_call!(
            crate::scene_node::FAMILY,
            0x00b5_8570,
            crate::scene_node::pointer_list::add_tail(
                e,
                crate::word_as(base.wrapping_add(0x78)),
                crate::word_as(element)
            )
        );
        typed_call!(
            crate::scene_node::FAMILY,
            0x00e7_d7f0,
            crate::scene_node::pointer_list::remove_at(
                e,
                crate::word_as(borrowed),
                crate::word_as(position)
            )
        );
    });
}
