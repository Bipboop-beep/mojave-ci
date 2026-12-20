//! Image paths, texture references and quad creation.
use super::FAMILY;
use engine_core::prelude::*;

use super::widget::{
    Tile, TRAIT_ALPHA, TRAIT_BLUE, TRAIT_BRIGHTNESS, TRAIT_CLIPS, TRAIT_DEPTH, TRAIT_FILENAME,
    TRAIT_GREEN, TRAIT_HEIGHT, TRAIT_RED, TRAIT_TEX_ATLAS, TRAIT_VISIBLE, TRAIT_WIDTH, TRAIT_X,
    TRAIT_Y,
};

crate::image! {
    /// `TileImage` (Xbox PDB), using PC field offsets.
    pub struct TileImage / TileImageImage: 0x48 {
        0x00 bytes_00: [u8; 56],
        0x38 fScale: f32,
        0x3c spTexture: Ptr,
        0x40 spTSP: Ptr,
        0x44 bIsScissor: bool,
        0x45 bytes_45: [u8; 3],
    }
}

const TEXTURE_FORMAT_PREFS: u32 = 0x011a_9598;
const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
const NI_FIXED_STRING_EMPTY: u32 = 0x0109_b220;
const NI_FIXED_STRING_CREATE: u32 = 0x00a5_b690;
const ALLOCATE: u32 = 0x00aa_3e40;
const MEMORY_MANAGER: u32 = 0x011f_6238;
pub(super) fn release_after_use(e: &mut Engine, handle: u32, f: impl FnOnce(&mut Engine, Ptr)) {
    e.with_stack(4, |e, local| {
        e.mem.set_u32(local.addr(), handle);
        f(e, local);
        let handle = e.mem.u32(local.addr());
        if handle != e.global::<u32>(NI_FIXED_STRING_EMPTY) {
            e.call(INTERLOCKED_DECREMENT, &args![handle.wrapping_sub(8)]);
        }
    });
}

const FILE_FINDER: u32 = 0x011f_81dc;

const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
const NODE_ATTACH_CHILD_SLOT: u32 = 0xdc;
const DELETE_THIS_SLOT: u32 = 4;
const ALLOCATION_TAG_OFFSET: u32 = 0x2b4;
const ALLOCATION_TAG: u32 = 0xd;
const FULL: u32 = 0x0102_3cd8;
const MINUS_ONE: u32 = 0x0101_2054;
const ONE: u32 = 0x0101_2070;
const TEXTURES_FOLDER: u32 = 0x0103_3e9c;
const MISSING_TEXTURE: u32 = 0x011d_33f0;
const LOADING_SCREEN_PART: u32 = 0x0109_5700;
const COULD_NOT_CREATE_TEXTURE: u32 = 0x0109_56d4;
const TILE_IMAGE_NAME: u32 = 0x0109_5710;
const EMPTY_STRING: u32 = 0x0101_1584;
const PATH_SIZE: u32 = 0x104;

fn release_object(e: &mut Engine, object: u32) {
    if object != 0 && e.call(INTERLOCKED_DECREMENT, &args![object + 4]).u32() == 0 {
        e.vcall(object, DELETE_THIS_SLOT, &args![]);
    }
}

fn fixed_string(e: &mut Engine, text: u32) -> u32 {
    if text == 0 {
        e.global::<u32>(NI_FIXED_STRING_EMPTY)
    } else {
        e.call(NI_FIXED_STRING_CREATE, &args![text]).u32()
    }
}

fn release_fixed_string(e: &mut Engine, handle: u32) {
    if handle != e.global::<u32>(NI_FIXED_STRING_EMPTY) {
        e.call(INTERLOCKED_DECREMENT, &args![handle.wrapping_sub(8)]);
    }
}

fn missing_texture_path(e: &mut Engine) -> u32 {
    let global = std::hint::black_box(MISSING_TEXTURE);
    if global == 0 {
        0
    } else {
        e.mem.u32(global + 4)
    }
}

// Typed from 00a1f6e0
pub fn init(
    e: &mut Engine,
    this: Ptr<TileImage>,
    parent: Ptr<Tile>,
    name: Ptr,
    set_parent_arg: u32,
) {
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x009f_f600,
        crate::dispatch::tile_graph::init(
            e,
            crate::word_as(this),
            crate::word_as(parent),
            crate::word_as(name),
            crate::word_as(set_parent_arg)
        )
    );
    for trait_id in [
        TRAIT_BRIGHTNESS,
        TRAIT_RED,
        TRAIT_GREEN,
        TRAIT_BLUE,
        TRAIT_ALPHA,
    ] {
        let full = x87_quiet_bits(e.global::<u32>(FULL));
        typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_12d0,
            crate::dispatch::tile::set_float(
                e,
                crate::word_as(this),
                crate::word_as(trait_id),
                crate::word_as(full),
                crate::word_as(1u32)
            );
            words this, trait_id, full, 1u32
        );
    }
    for trait_id in [TRAIT_DEPTH, TRAIT_VISIBLE] {
        typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_12d0,
            crate::dispatch::tile::set_float(
                e,
                crate::word_as(this),
                crate::word_as(trait_id),
                crate::word_as(1.0f32),
                crate::word_as(1u32)
            );
            words this, trait_id, 1.0f32, 1u32
        );
    }
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_74d0,
        crate::dispatch::tile_graph::set_needs_update(e, crate::word_as(this), 3)
    );
    e.set(this, TileImage::fScale, 1.0);
    typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(e, crate::word_as(this.byte_add(0x3c)), Ptr::new(0))
    );
    e.set(this, TileImage::bIsScissor, false);
}

// Typed from 00a1f7d0
pub fn resolve_path(e: &mut Engine, path: Ptr, scale: Ptr, _unused_2: u32, buffer: Ptr) {
    if path.is_null() {
        return;
    }
    let first = e.mem.i8(path.addr());
    if first == 0 || first == 0x20 {
        return;
    }
    typed_call!(
        crate::interface::FAMILY,
        0x0070_6e70,
        crate::interface::interface_cpp_p2::interface_get_screen_aspect_ratio(e)
    );
    e.mem.set_f32(scale.addr(), 1.0);
    typed_call!(
        crate::crt::FAMILY,
        0x00ec_65a6,
        crate::crt::string_b::strcpy_s(
            e,
            crate::word_as(buffer),
            crate::word_as(PATH_SIZE),
            crate::word_as(TEXTURES_FOLDER)
        )
    );
    typed_call!(
        crate::crt::FAMILY,
        0x00ec_6bd2,
        crate::crt::string::strcat_s(
            e,
            crate::word_as(buffer),
            crate::word_as(PATH_SIZE),
            crate::word_as(path)
        )
    );
    e.with_stack(4, |e, texture| {
        let start = std::hint::black_box(0u32);
        if start != 0 {
            e.call(INTERLOCKED_INCREMENT, &args![start + 4]);
        }
        e.mem.set_u32(texture.addr(), start);
        let handle = fixed_string(e, buffer.addr());
        typed_call!(
            crate::render::FAMILY,
            0x00a6_1b90,
            crate::render::texture_palette::get_texture_by_path(
                e,
                crate::word_as(handle),
                crate::word_as(texture)
            )
        );
        if e.mem.u32(texture.addr()) == 0 {
            let finder = e.global::<u32>(FILE_FINDER);
            let found = typed_call!(
                crate::archives::FAMILY,
                0x00af_e0d0,
                crate::archives::finder::find(
                    e,
                    crate::word_as(finder),
                    crate::word_as(buffer),
                    crate::word_as(buffer),
                    6,
                    crate::word_as(-1i32)
                )
            );
            if found == 0 {
                let current = f64::from(e.mem.f32(scale.addr()));
                if current == e.global::<f64>(ONE) {
                    let missing = missing_texture_path(e);
                    typed_call!(
                        crate::crt::FAMILY,
                        0x00ec_65a6,
                        crate::crt::string_b::strcpy_s(
                            e,
                            crate::word_as(buffer),
                            crate::word_as(PATH_SIZE),
                            crate::word_as(missing)
                        )
                    );
                } else {
                    typed_call!(
                        crate::crt::FAMILY,
                        0x00ec_65a6,
                        crate::crt::string_b::strcpy_s(
                            e,
                            crate::word_as(buffer),
                            crate::word_as(PATH_SIZE),
                            crate::word_as(TEXTURES_FOLDER)
                        )
                    );
                    typed_call!(
                        crate::crt::FAMILY,
                        0x00ec_6bd2,
                        crate::crt::string::strcat_s(
                            e,
                            crate::word_as(buffer),
                            crate::word_as(PATH_SIZE),
                            crate::word_as(path)
                        )
                    );
                    let finder = e.global::<u32>(FILE_FINDER);
                    let found = typed_call!(
                        crate::archives::FAMILY,
                        0x00af_e0d0,
                        crate::archives::finder::find(
                            e,
                            crate::word_as(finder),
                            crate::word_as(buffer),
                            Ptr::new(0),
                            6,
                            crate::word_as(-1i32)
                        )
                    );
                    if found != 0 {
                        e.mem.set_f32(scale.addr(), 1.0);
                    } else {
                        let missing = missing_texture_path(e);
                        typed_call!(
                            crate::crt::FAMILY,
                            0x00ec_65a6,
                            crate::crt::string_b::strcpy_s(
                                e,
                                crate::word_as(buffer),
                                crate::word_as(PATH_SIZE),
                                crate::word_as(missing)
                            )
                        );
                    }
                }
            }
        }
        release_fixed_string(e, handle);
        let texture = e.mem.u32(texture.addr());
        release_object(e, texture);
    });
}

// Typed from 00a1fa20
pub fn register_texture(
    e: &mut Engine,
    path: Ptr,
    scale: Ptr,
    texture: Ptr,
    hint: f32,
    source: Ptr,
) {
    e.with_stack(4, |e, source_slot| {
        e.mem.set_u32(source_slot.addr(), source.addr());
        if source.is_null() {
            e.with_stack(0x400, |e, buffer| {
                e.mem.set_u8(buffer.addr(), 0);
                typed_call!(
                    crate::crt::FAMILY,
                    0x00ec_61c0,
                    crate::crt::mem::memset(e, crate::word_as(buffer.addr() + 1), 0, 0x3ff)
                );
                typed_call!(
                    FAMILY,
                    0x00a1_f7d0,
                    resolve_path(e, path, scale, hint.to_bits(), buffer)
                );
                if e.mem.i8(buffer.addr()) != 0 {
                    let mut handle = fixed_string(e, buffer.addr());
                    typed_call!(crate::render::FAMILY, 0x00a6_1b90, crate::render::texture_palette::get_texture_by_path(e, crate::word_as(handle), crate::word_as(texture)));
                    if e.mem.u32(texture.addr()) == 0 {
                        let finder = e.global::<u32>(FILE_FINDER);
                        let found = typed_call!(crate::archives::FAMILY, 0x00af_e0d0, crate::archives::finder::find(e, crate::word_as(finder), crate::word_as(buffer), Ptr::new(0), 0, crate::word_as(-1i32)));
                        if found != 0 {


                            if handle != buffer.addr() {
                                let old = handle;
                                handle = e.call(NI_FIXED_STRING_CREATE, &args![buffer]).u32();
                                release_fixed_string(e, old);
                            }
                            let tls = e.tls();
                            let saved = e.mem.u32(tls + ALLOCATION_TAG_OFFSET);
                            e.mem.set_u32(tls + ALLOCATION_TAG_OFFSET, ALLOCATION_TAG);
                            let created = e.with_stack(4, |e, name| {
                                e.mem.set_u32(name.addr(), handle);
                                let created = typed_call!(crate::nimain::FAMILY, 0x00a5_fd70, crate::nimain::source_texture::create(e, crate::word_as(name), crate::word_as(TEXTURE_FORMAT_PREFS), 1, 0)).addr();
                                handle = e.mem.u32(name.addr());
                                created
                            });
                            typed_call!(crate::scene::FAMILY, 0x0066_b0d0, crate::scene::helpers::pointer_assign(e, crate::word_as(texture), crate::word_as(created)));
                            let made = e.mem.u32(texture.addr());
                            if made != 0 {
                                let loading =
                                    (engine_core::typed_call!(crate::crt::FAMILY, 0x00ec_7750, crate::crt::unplaced_b_g5::strstr(e, crate::word_as(buffer), crate::word_as(LOADING_SCREEN_PART)))).addr();
                                if loading == 0 {
                                    let made = e.mem.u32(texture.addr());
                                    typed_call!(crate::render::FAMILY, 0x00a6_1c50, crate::render::texture_palette::set_texture(e, crate::word_as(made), 0));
                                }
                            } else {
                                typed_call!(leaf::FAMILY, 0x0040_fbe0, leaf::nothing(e); words COULD_NOT_CREATE_TEXTURE, buffer);
                            }
                            let tls = e.tls();
                            e.mem.set_u32(tls + ALLOCATION_TAG_OFFSET, saved);
                        }
                    }
                    release_fixed_string(e, handle);
                }
            });
        } else {
            typed_call!(crate::ai::FAMILY, 0x006e_5cc0, crate::ai::movement::ni_pointer_assign(e, crate::word_as(texture), crate::word_as(source_slot)));
        }
        let source = e.mem.u32(source_slot.addr());
        release_object(e, source);
    });
}

fn allocate_points(e: &mut Engine, bytes: u32) -> u32 {
    e.call(ALLOCATE, &args![MEMORY_MANAGER, bytes]).u32()
}

fn put_floats(e: &mut Engine, address: u32, values: &[u32]) {
    for (i, value) in (0u32..).zip(values.iter()) {
        e.mem.set_u32(address + 4 * i, *value);
    }
}

// Typed from 00a1fd50
pub fn make_node(e: &mut Engine, this: Ptr<TileImage>) -> Ptr {
    let tile = this.cast::<Tile>();
    let mut parent = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_89c0,
        crate::dispatch::tile_graph::get_parent_model(e, crate::word_as(this))
    )
    .addr();
    e.with_stack(4, |e, geometry_slot| {


        let start = std::hint::black_box(0u32);
        if start != 0 {
            e.call(INTERLOCKED_INCREMENT, &args![start + 4]);
        }
        e.mem.set_u32(geometry_slot.addr(), start);

        let vertices = allocate_points(e, 0x30);
        let uvs = allocate_points(e, 0x20);
        let triangles = typed_call!(crate::dispatch::FAMILY, 0x00aa_1070, crate::dispatch::runtime_objects::allocate_bytes(e, 0x0c)).addr();
        let normals = 0u32;
        let minus_one = x87_quiet_bits(e.global::<u32>(MINUS_ONE));
        let zero = 0.0f32.to_bits();
        let one = 1.0f32.to_bits();
        put_floats(e, vertices, &[zero, zero, zero]);
        put_floats(e, vertices + 0x0c, &[zero, zero, minus_one]);
        put_floats(e, vertices + 0x18, &[one, zero, zero]);
        let minus_one = x87_quiet_bits(e.global::<u32>(MINUS_ONE));
        put_floats(e, vertices + 0x24, &[one, zero, minus_one]);
        for (i, index) in (0u32..).zip([0u16, 1, 2, 2, 1, 3].iter()) {
            e.mem.set_u16(triangles + 2 * i, *index);
        }
        put_floats(e, uvs, &[zero, zero, zero, one, one, zero, one, one]);

        if typed_call!(crate::dispatch::FAMILY, 0x00a0_1230, crate::dispatch::tile::is_true(e, crate::word_as(this), crate::word_as(TRAIT_CLIPS))) {
            let block = typed_call!(crate::crt::FAMILY, 0x00aa_13e0, crate::crt::ni_file::allocate(e, 0xd4));
            let shape = if block == 0 {
                0
            } else {
                let height = f64::from(typed_call!(crate::interface::FAMILY, 0x0070_6df0, crate::interface::interface_cpp_p2::interface_get_screen_height(e)));
                let height = typed_call!(crate::crt::FAMILY, 0x00ec_62c0, crate::crt::math::ftol2_sse(e, height); registers height).u32();
                let width = f64::from(typed_call!(crate::interface::FAMILY, 0x0070_6e00, crate::interface::interface_cpp_p2::interface_get_screen_width(e)));
                let width = typed_call!(crate::crt::FAMILY, 0x00ec_62c0, crate::crt::math::ftol2_sse(e, width); registers width).u32();
                engine_core::typed_call!(
                    crate::scene::FAMILY, 0x00c5_cf30,
                    crate::scene::bsscissortrishape::bs_scissor_tri_shape_bs_scissor_tri_shape(e,
                        crate::word_as(block),
                        crate::word_as(4u32),
                        crate::word_as(vertices),
                        crate::word_as(normals),
                        crate::word_as(0u32),
                        crate::word_as(uvs),
                        crate::word_as(1u32),
                        crate::word_as(0u32),
                        crate::word_as(2u32),
                        crate::word_as(triangles),
                        crate::word_as(0u32),
                        crate::word_as(0u32),
                        crate::word_as(width),
                        crate::word_as(height)
                    ); registers block, 4u32, vertices, normals, 0u32, uvs, 1u32, 0u32, 2u32, triangles, 0u32, 0u32, width, height
                )
                .u32()
            };
            typed_call!(crate::scene::FAMILY, 0x0066_b0d0, crate::scene::helpers::pointer_assign(e, crate::word_as(geometry_slot), crate::word_as(shape)));
            e.set(this, TileImage::bIsScissor, true);
        } else {
            let block = typed_call!(crate::crt::FAMILY, 0x00aa_13e0, crate::crt::ni_file::allocate(e, 0xc4));
            let shape = if block == 0 {
                0
            } else {
                typed_call!(crate::nimain::FAMILY, 0x00a7_4410, crate::nimain::tri_shape::construct_from_arrays(e, crate::word_as(block), 4, crate::word_as(vertices), crate::word_as(normals), 0, crate::word_as(uvs), 1, 0, 2, crate::word_as(triangles))).addr()
            };
            typed_call!(crate::scene::FAMILY, 0x0066_b0d0, crate::scene::helpers::pointer_assign(e, crate::word_as(geometry_slot), crate::word_as(shape)));
            e.set(this, TileImage::bIsScissor, false);
        }


        let name = std::hint::black_box(TILE_IMAGE_NAME);
        let handle = fixed_string(e, name);
        release_after_use(e, handle, |e, local| {
            let geometry = e.mem.u32(geometry_slot.addr());
            typed_call!(crate::nimain::FAMILY, 0x00a5_b950, crate::nimain::object_net::set_name(e, crate::word_as(geometry), crate::word_as(local)));
        });

        let geometry = e.mem.u32(geometry_slot.addr());
        let data = e.mem.u32(geometry + 0xb8);
        typed_call!(crate::nimain::FAMILY, 0x00a6_7050, crate::nimain::geometry_data::set_consistency(e, crate::word_as(data), 0));

        let block = typed_call!(crate::crt::FAMILY, 0x00aa_13e0, crate::crt::ni_file::allocate(e, 0xb0));
        let property = if block == 0 {
            0
        } else {
            engine_core::typed_call!(crate::shader::FAMILY, 0x00bb_7c30, crate::shader::tile_property::construct(e, crate::word_as(block), crate::word_as(0u32)); words block, 0u32).addr()
        };
        typed_call!(crate::scene::FAMILY, 0x0066_b0d0, crate::scene::helpers::pointer_assign(e, crate::word_as(this.byte_add(0x40)), crate::word_as(property)));
        let property = e.get(this, TileImage::spTSP);
        let geometry = e.mem.u32(geometry_slot.addr());
        typed_call!(crate::cell_refs::FAMILY, 0x0043_9410, crate::cell_refs::reference_lifecycle::ni_av_object_attach_property(e, crate::word_as(geometry), crate::word_as(property)));
        let shader = engine_core::typed_call!(crate::shader::FAMILY, 0x00b5_5560, crate::shader::manager::get_shader(e, 0x20)).addr();

        let geometry = e.mem.u32(geometry_slot.addr());
        e.mem.set_u32(geometry + 0xc0, shader);

        let block = typed_call!(crate::crt::FAMILY, 0x00aa_13e0, crate::crt::ni_file::allocate(e, 0xac));
        let node = if block == 0 {
            0
        } else {
            typed_call!(crate::scene::FAMILY, 0x00a5_ecb0, crate::scene::node::node_new(e, crate::word_as(block), 0)).addr()
        };
        typed_call!(crate::scene::FAMILY, 0x0066_b0d0, crate::scene::helpers::pointer_assign(e, crate::word_as(this.byte_add(0x2c)), crate::word_as(node)));
        let model = e.get(tile, Tile::spModel);
        let geometry = e.mem.u32(geometry_slot.addr());
        e.vcall(model.addr(), NODE_ATTACH_CHILD_SLOT, &args![geometry, 1u32]);
        if parent == 0 {
            parent = typed_call!(crate::interface::FAMILY, 0x0070_6d30, crate::interface::interface_cpp_p2::interface_get_interface_root(e));
        }
        let model = e.get(tile, Tile::spModel);
        e.vcall(parent, NODE_ATTACH_CHILD_SLOT, &args![model, 1u32]);

        let name = e.mem.u32(this.addr() + 0x20);
        let handle = fixed_string(e, name);
        release_after_use(e, handle, |e, local| {
            let model = e.get(tile, Tile::spModel);
            typed_call!(crate::nimain::FAMILY, 0x00a5_b950, crate::nimain::object_net::set_name(e, crate::word_as(model), crate::word_as(local)));
        });
        let geometry = e.mem.u32(geometry_slot.addr());
        typed_call!(crate::interface::FAMILY, 0x0070_6d50, crate::interface::interface_cpp_p2::interface_attach_default_alpha_property(e, crate::word_as(geometry)));
        let model = e.get(tile, Tile::spModel);
        typed_call!(crate::scene::FAMILY, 0x00a5_a040, crate::scene::properties::update_properties(e, crate::word_as(model)));
        typed_call!(
            crate::interface::FAMILY,
            0x0070_7930,
            crate::interface::interface_cpp_p2::interface_set_need_to_update(
                e,
                crate::word_as(1u32)
            );
            words 1u32
        );

        let block = typed_call!(crate::crt::FAMILY, 0x00aa_13e0, crate::crt::ni_file::allocate(e, 0x14));
        let extra = if block == 0 {
            0
        } else {
            let model = e.get(tile, Tile::spModel);
            typed_call!(crate::dispatch::FAMILY, 0x00a1_f610, super::tile_rect::extra(e, crate::word_as(block), crate::word_as(this), crate::word_as(model))).addr()
        };
        let model = e.get(tile, Tile::spModel);
        typed_call!(crate::nimain::FAMILY, 0x00a5_bca0, crate::nimain::object_net::add_extra_data_unnamed(e, crate::word_as(model), crate::word_as(extra)));
        let depth = typed_call!(crate::dispatch::FAMILY, 0x00a0_11b0, crate::dispatch::tile::get_float(e, crate::word_as(this), crate::word_as(TRAIT_DEPTH)));
        engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_37e0, crate::dispatch::tile_graph::final_post_parse(e, crate::word_as(this), crate::word_as(TRAIT_DEPTH), crate::word_as(depth), 0));
        if typed_call!(crate::dispatch::FAMILY, 0x00a0_1230, crate::dispatch::tile::is_true(e, crate::word_as(this), crate::word_as(TRAIT_CLIPS))) {
            engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_7530, crate::dispatch::tile_graph::add_needs_update(e, crate::word_as(this), 0x100));
        }
        engine_core::typed_call!(crate::dispatch::FAMILY, 0x00a0_7530, crate::dispatch::tile_graph::add_needs_update(e, crate::word_as(this), 0x3d));
        let model = e.get(tile, Tile::spModel);
        let geometry = e.mem.u32(geometry_slot.addr());
        release_object(e, geometry);
        model
    })
}

#[allow(clippy::if_same_then_else)]
// Typed from 00a20580
pub fn post_parse(
    e: &mut Engine,
    this: Ptr<TileImage>,
    trait_id: i32,
    _unused_2: u32,
    _unused_3: u32,
) -> u32 {
    let flags = e.get(this.cast::<Tile>(), Tile::uiFlags);
    if (trait_id == TRAIT_X || trait_id == TRAIT_Y) && flags & 1 == 0 {
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_7530,
            crate::dispatch::tile_graph::add_needs_update(e, crate::word_as(this), 1)
        );
    } else if (trait_id == TRAIT_WIDTH || trait_id == TRAIT_HEIGHT) && flags & 0x10 == 0 {
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_7530,
            crate::dispatch::tile_graph::add_needs_update(e, crate::word_as(this), 0x10)
        );
    } else if trait_id == TRAIT_FILENAME
        && typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_0f30,
            crate::dispatch::tile::get_value(
                e,
                crate::word_as(this),
                crate::word_as(TRAIT_TEX_ATLAS)
            )
        )
        .addr()
            != 0
    {
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_7530,
            crate::dispatch::tile_graph::add_needs_update(e, crate::word_as(this), 0x10)
        );
    }
    0
}

// Typed from 00a20610
pub fn set_source_texture(e: &mut Engine, this: Ptr<TileImage>, texture: Ptr) {
    typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_1350,
        crate::dispatch::tile::set_string(
            e,
            crate::word_as(this),
            crate::word_as(TRAIT_FILENAME),
            crate::word_as(EMPTY_STRING),
            crate::word_as(1u32)
        );
        words this, TRAIT_FILENAME, EMPTY_STRING, 1u32
    );
    typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(
            e,
            crate::word_as(this.byte_add(0x3c)),
            crate::word_as(texture)
        )
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_7530,
        crate::dispatch::tile_graph::add_needs_update(e, crate::word_as(this), 0x30)
    );
}
