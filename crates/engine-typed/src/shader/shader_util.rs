//! BSShader: shader util.
use super::FAMILY;
use engine_core::prelude::*;

const SCENE_GLOBAL_011F4748: u32 = 0x011f_4748;

const MEMORY_MANAGER: u32 = 0x011f_6238;

const MEMORY_ALLOCATE: u32 = 0x00aa_3e40;

const FIXED_STRING_FROM_TEXT: u32 = 0x00a5_b690;

const CONVERTED_TEXTURE_NAME: u32 = 0x011f_a050;

const BG_CONVERTED_TEXTURE_NAME: u32 = 0x011f_a054;

const CONVERTED_TEXTURE_TEXT: u32 = 0x010a_e658;

const BG_CONVERTED_TEXTURE_TEXT: u32 = 0x010a_e63c;

const TLS_ACCUMULATE_WORD: u32 = 0x2bc;

const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;

const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;

const PIXELS: u32 = 0x50;

const WIDTHS: u32 = 0x54;

const HEIGHTS: u32 = 0x58;

const OFFSETS: u32 = 0x5c;

const LEVELS: u32 = 0x60;

const REVISION: u32 = 0x68;

const FORMAT_PREFS_011A9598: u32 = 0x011a_9598;

const SWITCH_011F4448: u32 = 0x011f_4448;

const MIPMAPPED_011A9595: u32 = 0x011a_9595;

const D3DFMT_A8R8G8B8: u32 = 0x15;

const D3DFMT_A8B8G8R8: u32 = 0x20;

const D3DFMT_DXT1: u32 = 0x3154_5844;

const D3DFMT_DXT3: u32 = 0x3354_5844;

const D3DFMT_DXT5: u32 = 0x3554_5844;
fn new_fixed_string(e: &mut Engine, text: u32) -> u32 {
    let string = e.call(MEMORY_ALLOCATE, &args![MEMORY_MANAGER, 4u32]).u32();
    if string != 0 {
        let handle = e.call(FIXED_STRING_FROM_TEXT, &args![text]).u32();
        e.mem.set_u32(string, handle);
    }
    string
}

fn level_bytes(level: u32) -> &'static [u32] {
    match level.wrapping_sub(1) {
        0 => &[0],
        1 => &[1],
        2 => &[2],
        3 => &[1, 0],
        4 => &[1, 2],
        5 => &[2, 0],
        _ => &[],
    }
}
// Typed from 006503b0
pub fn update_bounds(e: &mut Engine, this: Ptr) {
    let map = this.addr().wrapping_add(4);
    typed_call!(
        crate::facegen::FAMILY,
        0x0065_2140,
        crate::facegen::manager::lock(e)
    );
    let first = typed_call!(
        crate::scene::FAMILY,
        0x004b_9ba0,
        crate::scene::maths::map_first(e, crate::word_as(map))
    );
    e.with_stack(0xc, |e, locals| {
        let position = locals.addr();
        let key = position + 4;
        let value = position + 8;
        e.mem.set_u32(position, first);
        typed_call!(
            crate::animation::FAMILY,
            0x0063_3c90,
            crate::animation::queued::pointer_init(e, crate::word_as(value), Ptr::new(0))
        );
        while e.mem.u32(position) != 0 {
            typed_call!(
                crate::pathing::FAMILY,
                0x0055_9120,
                crate::pathing::obstacle_containers::reference_map_get_next(
                    e,
                    crate::word_as(map),
                    crate::word_as(position),
                    crate::word_as(key),
                    crate::word_as(value)
                )
            );
            let object = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, value));
            let inner = typed_call!(
                leaf::FAMILY,
                0x0055_9450,
                leaf::word_at_0(e, object.wrapping_add(8))
            );
            if typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, inner)) == 1 {
                let k = e.mem.u32(key);
                typed_call!(
                    crate::ai::FAMILY,
                    0x0040_5430,
                    crate::ai::combat_threat_map::remove_at(
                        e,
                        crate::word_as(map),
                        crate::word_as(k)
                    )
                );
            }
            typed_call!(
                crate::scene::FAMILY,
                0x0066_b0d0,
                crate::scene::helpers::pointer_assign(e, crate::word_as(value), Ptr::new(0))
            );
        }
        typed_call!(
            crate::facegen::FAMILY,
            0x0065_2190,
            crate::facegen::manager::unlock(e)
        );
        typed_call!(
            crate::dispatch::FAMILY,
            0x0045_cec0,
            crate::dispatch::refs::release_held(e, crate::word_as(value))
        );
    });
}

// Typed from 00b6b910
pub fn wireframe(e: &mut Engine, object: Ptr, value: u32) {
    typed_call!(
        FAMILY,
        0x00ba_91a0,
        crate::shader::base_property::set_tree_flag(
            e,
            crate::word_as(object),
            0x30,
            crate::word_as(value)
        )
    );
}

// Typed from 00b6b940
pub fn pixels(e: &mut Engine, pixel_data: u32) {
    if pixel_data == 0 {
        return;
    }
    let levels = e.mem.u32(pixel_data + LEVELS);
    let mut level = 1u32;
    while level < levels {
        let width = e
            .mem
            .u32(e.mem.u32(pixel_data + WIDTHS).wrapping_add(level * 4));
        let height = e
            .mem
            .u32(e.mem.u32(pixel_data + HEIGHTS).wrapping_add(level * 4));
        let start = e
            .mem
            .u32(e.mem.u32(pixel_data + OFFSETS).wrapping_add(level * 4))
            .wrapping_add(e.mem.u32(pixel_data + PIXELS));
        let mut row = 0u32;
        for _ in 0..height {
            let mut pixel = row;
            for _ in 0..width {
                for byte in level_bytes(level) {
                    e.mem
                        .set_u8(pixel.wrapping_add(start).wrapping_add(*byte), 0xff);
                }
                pixel = pixel.wrapping_add(4);
            }
            row = row.wrapping_add(width.wrapping_mul(4));
        }
        level += 1;
    }
    let revision = e.mem.u32(pixel_data + REVISION);
    e.mem
        .set_u32(pixel_data + REVISION, revision.wrapping_add(1));
}

// Typed from 00b6ba70
pub fn init_sdm(e: &mut Engine) {
    let name = new_fixed_string(e, CONVERTED_TEXTURE_TEXT);
    e.set_global(CONVERTED_TEXTURE_NAME, name);
    let background = new_fixed_string(e, BG_CONVERTED_TEXTURE_TEXT);
    e.set_global(BG_CONVERTED_TEXTURE_NAME, background);
}

// Typed from 00b6bb30
pub fn fade_alpha(e: &mut Engine, node: Ptr, alpha: f32) {
    if node.is_null() {
        return;
    }
    let bound = e.mem.u32(node.addr() + 0x20);
    if bound == 0 {
        return;
    }

    let radius = x87_m32(e.mem.u32(bound + 0xc));
    if radius == 0.0 {
        return;
    }
    let mut index = 0u32;
    if e.mem.u16(node.addr() + 0xa6) == 0 {
        return;
    }
    loop {
        let children = e.mem.u32(node.addr() + 0xa0);
        let child = e.mem.u32(children.wrapping_add(index * 4));
        if child != 0 {
            let geometry = e.vcall(child, 0x18, &args![]).u32();

            if geometry != 0 && geometry.wrapping_add(0x9c) != 0 {
                let property = e.mem.u32(geometry.wrapping_add(0xa8));
                if property != 0 && e.mem.u32(property.wrapping_add(0x1c)).wrapping_add(1) != 0 {
                    e.mem
                        .set_u32(property.wrapping_add(0x2c), x87_quiet_bits(alpha.to_bits()));
                }
            }
            let next: Ptr = e.vcall(child, 0xc, &args![]).ptr();
            typed_call!(FAMILY, 0x00b6_bb30, fade_alpha(e, next, alpha));
        }
        index += 1;
        if index >= u32::from(e.mem.u16(node.addr() + 0xa6)) {
            break;
        }
    }
}

// Typed from 00b6bbd0
pub fn sample_texture(e: &mut Engine, texture: u32, format: u32) -> u32 {
    let renderer = e.mem.u32(SCENE_GLOBAL_011F4748);
    e.with_stack(0x5c, |e, frame| {
        let f = frame.addr();
        let code_at = f;
        let system_at = f + 4;
        let source_at = f + 8;
        let rect = f + 0x10;
        let copy = f + 0x18;
        for k in 0..0x11u32 {
            let v = e.mem.u32(format.wrapping_add(4 * k));
            e.mem.set_u32(copy + 4 * k, v);
        }
        if texture == 0 || renderer == 0 {
            return 0;
        }
        let code = typed_call!(
            FAMILY,
            0x00e7_bd20,
            crate::shader::d3d_system_desc::d3d_format_from_pixel_format(e, crate::word_as(copy))
        );
        e.mem.set_u32(code_at, code);
        if code.cast_signed() > D3DFMT_DXT1.cast_signed() {
            if code != D3DFMT_DXT3 && code != D3DFMT_DXT5 {
                return 0;
            }
        } else if code != D3DFMT_DXT1 && code != D3DFMT_A8R8G8B8 {
            if code != D3DFMT_A8B8G8R8 {
                return 0;
            }
            e.mem.set_u32(code_at, D3DFMT_A8R8G8B8);
        }
        let device = e.mem.u32(renderer + 0x288);
        let width = e.vcall(texture, 0x94, &args![]).u32();
        let height = e.vcall(texture, 0x98, &args![]).u32();
        let source_pixels = e.mem.u32(texture + 0x3c);
        let levels = if source_pixels != 0 {
            e.mem.u32(source_pixels + LEVELS)
        } else {
            1
        };
        let renderer_data = e.mem.u32(texture + 0x24);
        let d3d_texture = e.vcall(renderer_data, 0x9c, &args![]).u32();
        let code = e.mem.u32(code_at);
        let failed = e
            .vcall(
                device,
                0x5c,
                &args![width, height, levels, 0u32, code, 2u32, system_at, 0u32],
            )
            .u32();
        if failed != 0 || e.mem.u32(system_at) == 0 {
            return 0;
        }
        let block = typed_call!(
            crate::crt::FAMILY,
            0x00aa_13e0,
            crate::crt::ni_file::allocate(e, 0x74)
        );
        let pixel_data = if block != 0 {
            typed_call!(
                crate::nimain::FAMILY,
                0x00a7_c190,
                crate::nimain::pixel_data::sized_constructor(
                    e,
                    crate::word_as(block),
                    crate::word_as(width),
                    crate::word_as(height),
                    crate::word_as(copy),
                    crate::word_as(levels),
                    1
                )
            )
            .addr()
        } else {
            0
        };
        e.with_stack(4, |e, target_at| {
            let mut level = 0u32;
            while level < levels {
                e.vcall(d3d_texture, 0x48, &args![level, source_at]);
                let system = e.mem.u32(system_at);
                e.vcall(system, 0x48, &args![level, target_at]);
                let source = e.mem.u32(source_at);
                let target = e.mem.u32(target_at.addr());
                typed_call!(
                    crate::main_unit::FAMILY,
                    0x00ee_6de6,
                    crate::main_unit::components::d3dxmath_query_import_slot(
                        e,
                        crate::word_as(target),
                        0,
                        0,
                        crate::word_as(source),
                        0,
                        0,
                        0xffff_ffff,
                        0
                    )
                );
                let target = e.mem.u32(target_at.addr());
                e.vcall(target, 0x34, &args![rect, 0u32, 0u32]);
                let code = e.mem.u32(code_at);
                let pitch = e.mem.u32(rect);
                let bits = e.mem.u32(rect + 4);
                let at = |e: &Engine, field: u32| {
                    e.mem
                        .u32(e.mem.u32(pixel_data + field).wrapping_add(level * 4))
                };
                if code == D3DFMT_A8R8G8B8 {
                    let size = at(e, HEIGHTS).wrapping_mul(pitch);
                    let dest = at(e, OFFSETS).wrapping_add(e.mem.u32(pixel_data + PIXELS));
                    typed_call!(
                        crate::crt::FAMILY,
                        0x00ec_44d0,
                        crate::crt::mem::memcpy(
                            e,
                            crate::word_as(dest),
                            crate::word_as(bits),
                            crate::word_as(size)
                        )
                    );
                    let bytes = at(e, WIDTHS).wrapping_mul(at(e, HEIGHTS)).wrapping_mul(4);
                    let mut pixel = at(e, OFFSETS).wrapping_add(e.mem.u32(pixel_data + PIXELS));
                    if bytes != 0 {
                        let count = (bytes.wrapping_sub(1) >> 2).wrapping_add(1);
                        for _ in 0..count {
                            let low = e.mem.u8(pixel);
                            let high = e.mem.u8(pixel.wrapping_add(2));
                            e.mem.set_u8(pixel, high);
                            e.mem.set_u8(pixel.wrapping_add(2), low);
                            pixel = pixel.wrapping_add(4);
                        }
                    }
                } else if code == D3DFMT_DXT1 || code == D3DFMT_DXT3 || code == D3DFMT_DXT5 {
                    let dest = at(e, OFFSETS).wrapping_add(e.mem.u32(pixel_data + PIXELS));
                    let rows = at(e, HEIGHTS).max(4);
                    let size = rows.wrapping_mul(pitch) >> 2;
                    typed_call!(
                        crate::crt::FAMILY,
                        0x00ec_44d0,
                        crate::crt::mem::memcpy(
                            e,
                            crate::word_as(dest),
                            crate::word_as(bits),
                            crate::word_as(size)
                        )
                    );
                }
                let target = e.mem.u32(target_at.addr());
                e.vcall(target, 0x38, &args![]);
                let target = e.mem.u32(target_at.addr());
                e.vcall(target, 8, &args![]);
                let source = e.mem.u32(source_at);
                e.vcall(source, 8, &args![]);
                level += 1;
            }
        });
        let system = e.mem.u32(system_at);
        e.vcall(system, 8, &args![]);
        let kept = e.mem.u8(SWITCH_011F4448);
        let name = e.mem.u32(e.mem.u32(CONVERTED_TEXTURE_NAME));
        e.mem.set_u8(SWITCH_011F4448, 0);
        let created = typed_call!(
            crate::nimain::FAMILY,
            0x00a5_ff10,
            crate::nimain::source_texture::create_from_pixel_data(
                e,
                crate::word_as(pixel_data),
                crate::word_as(name),
                crate::word_as(FORMAT_PREFS_011A9598)
            )
        )
        .addr();
        e.mem.set_u8(MIPMAPPED_011A9595, u8::from(levels > 1));
        e.mem.set_u8(SWITCH_011F4448, kept);
        created
    })
}

// Typed from 00b6bee0
pub fn accumulate_scene(e: &mut Engine, first: u32, second: u32, process: Ptr) {
    let scene = e.global::<u32>(SCENE_GLOBAL_011F4748);
    if scene == 0 || first == 0 || second == 0 {
        return;
    }
    let tls = e.tls();
    if e.mem.u32(tls + TLS_ACCUMULATE_WORD) == 0 {
        let held = e.mem.u32(scene.wrapping_add(8));
        e.with_stack(4, |e, local| {
            e.mem.set_u32(local.addr(), held);
            if held != 0 {
                e.call(INTERLOCKED_INCREMENT, &args![held.wrapping_add(4)]);
            }
            let scene = e.global::<u32>(SCENE_GLOBAL_011F4748);
            let accumulator = e.mem.u32(process.addr().wrapping_add(0xc4));
            typed_call!(
                crate::scene::FAMILY,
                0x004d_c540,
                crate::scene::frame::assign_at_8(
                    e,
                    crate::word_as(scene),
                    crate::word_as(accumulator)
                )
            );
            typed_call!(
                crate::dispatch::FAMILY,
                0x0045_cec0,
                crate::dispatch::refs::release_held(e, crate::word_as(local))
            );
        });
    }
    let accumulator = e.mem.u32(process.addr().wrapping_add(0xc4));
    typed_call!(
        FAMILY,
        0x00b5_4ac0,
        crate::shader::tasks::set_accumulator(e, crate::word_as(accumulator))
    );
    e.vcall(process.addr(), 0x48, &args![first, second, 0u32]);
}

// Typed from 00b6bfc0
pub fn accumulate_list(e: &mut Engine, object: u32, list: Ptr, process: Ptr) {
    let scene = e.global::<u32>(SCENE_GLOBAL_011F4748);
    if scene == 0 || object == 0 {
        return;
    }
    let held = e.mem.u32(scene.wrapping_add(8));
    if held != 0 {
        e.call(INTERLOCKED_INCREMENT, &args![held.wrapping_add(4)]);
    }
    let scene = e.global::<u32>(SCENE_GLOBAL_011F4748);
    let accumulator = e.mem.u32(process.addr().wrapping_add(0xc4));
    typed_call!(
        crate::scene::FAMILY,
        0x004d_c540,
        crate::scene::frame::assign_at_8(e, crate::word_as(scene), crate::word_as(accumulator))
    );
    let accumulator = e.mem.u32(process.addr().wrapping_add(0xc4));
    typed_call!(
        FAMILY,
        0x00b5_4ac0,
        crate::shader::tasks::set_accumulator(e, crate::word_as(accumulator))
    );
    let head = e.mem.u32(list.addr());
    if head != 0 {
        let second = e.mem.u32(head);
        let element = e.mem.u32(head.wrapping_add(8));
        e.vcall(process.addr(), 0x48, &args![object, element, 0u32]);
        if second != 0 {
            let mut node = e.mem.u32(second);
            let mut element = e.mem.u32(second.wrapping_add(8));
            loop {
                let current = element;
                if node != 0 {
                    element = e.mem.u32(node.wrapping_add(8));
                    node = e.mem.u32(node);
                } else {
                    element = 0;
                }
                e.vcall(process.addr(), 0x44, &args![current]);
                if element == 0 {
                    break;
                }
            }
        }
    }
    if held != 0
        && e.call(INTERLOCKED_DECREMENT, &args![held.wrapping_add(4)])
            .u32()
            == 0
    {
        e.vcall(held, 4, &args![]);
    }
}
