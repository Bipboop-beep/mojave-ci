//! Rectangle node creation and tile extra data.
use super::FAMILY;
use engine_core::prelude::*;

use super::widget::{Tile, TRAIT_VISIBLE, TRAIT_X, TRAIT_Y};

crate::image! {
    /// `TileExtra` (Xbox PDB), using PC field offsets.
    pub struct TileExtra / TileExtraImage: 0x14 {
        0x00 bytes_00: [u8; 8],
        0x08 m_kName: u32,
        0x0c pTile: Ptr<Tile>,
        0x10 pNode: Ptr,
    }
}

const NI_FIXED_STRING_EMPTY: u32 = 0x0109_b220;
const NI_FIXED_STRING_CREATE: u32 = 0x00a5_b690;

const NODE_ATTACH_CHILD_SLOT: u32 = 0xdc;
const TILE_EXTRA_VTABLE: u32 = 0x0109_4cfc;
const TILE_EXTRA_NAME: u32 = 0x0109_54cc;
const ONE: f32 = 1.0;

// Typed from 00a1f370
pub fn init(e: &mut Engine, this: Ptr<Tile>, parent: Ptr<Tile>, name: Ptr, set_parent_arg: u32) {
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
    typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_12d0,
        crate::dispatch::tile::set_float(
            e,
            crate::word_as(this),
            crate::word_as(TRAIT_VISIBLE),
            crate::word_as(ONE),
            crate::word_as(1u32)
        );
        words this, TRAIT_VISIBLE, ONE, 1u32
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_74d0,
        crate::dispatch::tile_graph::set_needs_update(e, crate::word_as(this), 3)
    );
}

// Typed from 00a1f3b0
pub fn make_node(e: &mut Engine, this: Ptr<Tile>) -> Ptr {
    let mut parent = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_89c0,
        crate::dispatch::tile_graph::get_parent_model(e, crate::word_as(this))
    )
    .addr();
    let block = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, 0xac)
    );
    let node = if block == 0 {
        0
    } else {
        typed_call!(
            crate::scene::FAMILY,
            0x00a5_ecb0,
            crate::scene::node::node_new(e, crate::word_as(block), 0)
        )
        .addr()
    };
    typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(
            e,
            crate::word_as(this.byte_add(0x2c)),
            crate::word_as(node)
        )
    );
    if parent == 0 {
        parent = typed_call!(
            crate::interface::FAMILY,
            0x0070_6d30,
            crate::interface::interface_cpp_p2::interface_get_interface_root(e)
        );
    }
    let model = e.get(this, Tile::spModel);
    e.vcall(parent, NODE_ATTACH_CHILD_SLOT, &args![model, 1u32]);

    let name = e.mem.u32(this.addr() + 0x20);
    let handle = if name == 0 {
        e.global::<u32>(NI_FIXED_STRING_EMPTY)
    } else {
        e.call(NI_FIXED_STRING_CREATE, &args![name]).u32()
    };
    super::tile_image::release_after_use(e, handle, |e, local| {
        let model = e.get(this, Tile::spModel);
        typed_call!(
            crate::nimain::FAMILY,
            0x00a5_b950,
            crate::nimain::object_net::set_name(e, crate::word_as(model), crate::word_as(local))
        );
    });

    let model = e.get(this, Tile::spModel);
    let visible = typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_1230,
        crate::dispatch::tile::is_true(e, crate::word_as(this), crate::word_as(TRAIT_VISIBLE))
    );
    let flags = e.mem.u32(model.addr() + 0x30);
    if !visible {
        e.mem.set_u32(model.addr() + 0x30, flags | 1);
    } else {
        e.mem.set_u32(model.addr() + 0x30, flags & !1);
    }
    let model = e.get(this, Tile::spModel);
    typed_call!(
        crate::scene::FAMILY,
        0x00a5_a040,
        crate::scene::properties::update_properties(e, crate::word_as(model))
    );
    typed_call!(
        crate::interface::FAMILY,
        0x0070_7930,
        crate::interface::interface_cpp_p2::interface_set_need_to_update(
            e,
            crate::word_as(1u32)
        );
        words 1u32
    );

    let block = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, 0x14)
    );
    let extra = if block == 0 {
        Ptr::NULL
    } else {
        let model = e.get(this, Tile::spModel);
        typed_call!(FAMILY, 0x00a1_f610, extra(e, Ptr::new(block), this, model))
    };
    let model = e.get(this, Tile::spModel);
    typed_call!(
        crate::nimain::FAMILY,
        0x00a5_bca0,
        crate::nimain::object_net::add_extra_data_unnamed(
            e,
            crate::word_as(model),
            crate::word_as(extra)
        )
    );

    for trait_id in [TRAIT_X, TRAIT_Y] {
        let value = typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_11b0,
            crate::dispatch::tile::get_float(e, crate::word_as(this), crate::word_as(trait_id))
        );
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_37e0,
            crate::dispatch::tile_graph::final_post_parse(
                e,
                crate::word_as(this),
                crate::word_as(trait_id),
                crate::word_as(value),
                0
            )
        );
    }
    e.get(this, Tile::spModel)
}

// Typed from 00a1f610
pub fn extra(e: &mut Engine, this: Ptr<TileExtra>, tile: Ptr<Tile>, node: Ptr) -> Ptr<TileExtra> {
    typed_call!(
        crate::nimain::FAMILY,
        0x00a7_b2e0,
        crate::nimain::extra_data::construct(e, crate::word_as(this))
    );
    e.mem.set_u32(this.addr(), TILE_EXTRA_VTABLE);
    e.set(this, TileExtra::pTile, tile);
    e.set(this, TileExtra::pNode, node);

    let name = std::hint::black_box(TILE_EXTRA_NAME);
    let handle = if name == 0 {
        e.global::<u32>(NI_FIXED_STRING_EMPTY)
    } else {
        e.call(NI_FIXED_STRING_CREATE, &args![name]).u32()
    };
    super::tile_image::release_after_use(e, handle, |e, local| {
        typed_call!(
            crate::nimain::FAMILY,
            0x00a5_b950,
            crate::nimain::object_net::set_name(e, crate::word_as(this), crate::word_as(local))
        );
    });
    this
}
