//! Model loading, controller sequences and shader properties.
use super::FAMILY;
use engine_core::prelude::*;

use super::widget::{
    Tile, FLAG_RELEASED, TRAIT_ALPHA, TRAIT_BLUE, TRAIT_BRIGHTNESS, TRAIT_FILENAME, TRAIT_GREEN,
    TRAIT_LOCUS, TRAIT_RED, TRAIT_STRING, TRAIT_VISIBLE,
};

crate::image! {
    /// `Tile3D` (Xbox PDB), using PC field offsets.
    pub struct Tile3D / Tile3DImage: 0x50 {
        0x00 bytes_00: [u8; 56],
        0x38 pAniManager: Ptr,
        0x3c pCurrentSequence: Ptr,
        0x40 strCurrentName: u32,
        0x44 strCurrentNameLength: u16,
        0x46 bytes_46: [u8; 2],
        0x48 strFilename: u32,
        0x4c bytes_4c: [u8; 4],
    }
}

const UPDATE_NIF_FILE: u32 = 0x40;
const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
const NI_FIXED_STRING_EMPTY: u32 = 0x0109_b220;
const NI_FIXED_STRING_CREATE: u32 = 0x00a5_b690;
const BS_STRING_FORMAT: u32 = 0x0040_6f60;
const CHILDREN_COMPACT: u32 = 0x004a_fc80;
const SEQUENCE_ACTIVATE: u32 = 0x00a3_4f20;
const BS_TIMER_TICK: u32 = 0x00aa_4ee0;
const TIMER: u32 = 0x011f_3560;
const GET_TICK_COUNT: u32 = 0x00fd_f060;
const NI_CONTROLLER_MANAGER_RTTI: u32 = 0x011f_36ac;
const TILE_3D_VTABLE: u32 = 0x0109_48ac;
const IS_NODE_SLOT: u32 = 0x0c;
const IS_GEOMETRY_SLOT: u32 = 0x18;
const NODE_ATTACH_CHILD_SLOT: u32 = 0xdc;
const SET_ALPHA_AND_COLOR_SLOT: u32 = 0x24;
const SEQUENCE_DEACTIVATE_SLOT: u32 = 0x8c;
const FULL: u32 = 0x0102_3cd8;
const EMPTY_STRING: u32 = 0x0101_1584;
const DATA_FOLDER: u32 = 0x0109_5738;
const FORMAT_ONE: u32 = 0x0101_9f08;
const FORMAT_TWO: u32 = 0x0101_dcc4;
const FLOAT_MAX: u32 = 0x0109_5728;
const MINUS_ONE: u32 = 0x0101_a6b0;
const ONE: u32 = 0x0101_2070;
const TIME_STEP: u32 = 0x011f_356c;
const TRAIT_ANIMATION: i32 = 0xfd2;
const FLAG_MODEL_FILE: u32 = 0x2_0000;
const TILE_SHADER_TYPE: u32 = 0x13;
const SHADE_PROPERTY: u32 = 3;
const TEXTURING_PROPERTY: u32 = 5;
const MANAGER_ACTIVE_FLAG: u16 = 8;

fn child_at(e: &Engine, node: u32, i: u32) -> u32 {
    let base = e.mem.u32(node + 0xa0);
    e.mem.u32(base.wrapping_add(i.wrapping_mul(4)))
}

fn update_model(e: &mut Engine, this: Ptr<Tile3D>, time: u32) {
    e.with_stack(0x0c, |e, data| {
        e.mem.set_u32(data.addr(), time);
        e.mem.set_u8(data.addr() + 4, 1);
        for i in 5..9 {
            e.mem.set_u8(data.addr() + i, 0);
        }
        let model = e.get(this.cast::<Tile>(), Tile::spModel);
        typed_call!(
            crate::scene::FAMILY,
            0x00a5_9c60,
            crate::scene::walk::update(e, crate::word_as(model), crate::word_as(data))
        );
    });
}

fn show_or_hide(e: &mut Engine, this: Ptr<Tile3D>) {
    let model = e.get(this.cast::<Tile>(), Tile::spModel);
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
}

fn set_manager_active(e: &mut Engine, this: Ptr<Tile3D>, set: bool) {
    let manager = e.get(this, Tile3D::pAniManager);
    let flags = e.mem.u16(manager.addr() + 8);
    if set {
        e.mem
            .set_u16(manager.addr() + 8, flags | MANAGER_ACTIVE_FLAG);
    } else {
        e.mem
            .set_u16(manager.addr() + 8, flags & !MANAGER_ACTIVE_FLAG);
    }
}

// Typed from 00a20650
pub fn destroy(e: &mut Engine, this: Ptr<Tile3D>) {
    e.mem.set_u32(this.addr(), TILE_3D_VTABLE);
    let tile = this.cast::<Tile>();
    if e.get(tile, Tile::uiFlags) & FLAG_MODEL_FILE != 0 {
        let file = e.get(this, Tile3D::strFilename);
        typed_call!(
            crate::interface::FAMILY,
            0x0070_7640,
            crate::interface::interface_cpp_p2::interface_release_model_file(
                e,
                crate::word_as(file)
            )
        );
    }
    if e.get(tile, Tile::uiFlags) & FLAG_RELEASED == 0 {
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x009f_f690,
            crate::dispatch::tile_graph::release(e, crate::word_as(this))
        );
    }
    typed_call!(
        crate::magic::FAMILY,
        0x0040_37f0,
        crate::magic::effect_processing::bs_string_set(
            e,
            crate::word_as(this.byte_add(0x48)),
            Ptr::new(0),
            0
        )
    );
    typed_call!(
        crate::magic::FAMILY,
        0x0040_37f0,
        crate::magic::effect_processing::bs_string_set(
            e,
            crate::word_as(this.byte_add(0x40)),
            Ptr::new(0),
            0
        )
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x009f_f340,
        crate::dispatch::tile_graph::destructor(e, crate::word_as(this))
    );
}

// Typed from 00a20720
pub fn init(e: &mut Engine, this: Ptr<Tile3D>, parent: Ptr<Tile>, name: Ptr, set_parent_arg: u32) {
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
    typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_12d0,
        crate::dispatch::tile::set_float(
            e,
            crate::word_as(this),
            crate::word_as(TRAIT_VISIBLE),
            crate::word_as(1.0f32),
            crate::word_as(1u32)
        );
        words this, TRAIT_VISIBLE, 1.0f32, 1u32
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_74d0,
        crate::dispatch::tile_graph::set_needs_update(e, crate::word_as(this), 3)
    );
    engine_core::typed_call!(
        crate::bs_core::FAMILY,
        0x00aa_5040,
        crate::bs_core::bstimer::bs_timer_enable(e, crate::word_as(TIMER))
    );
    let now = e.call(GET_TICK_COUNT, &args![]).u32();
    e.call(BS_TIMER_TICK, &args![TIMER, now]);
}

// Typed from 00a20800
pub fn make_node(e: &mut Engine, this: Ptr<Tile3D>) -> Ptr {
    let tile = this.cast::<Tile>();
    let old = e.get(tile, Tile::spModel);
    if !old.is_null() {
        let old = e.get(tile, Tile::spModel);
        e.mem.set_u32(old.addr() + 0x18, 0);
        typed_call!(
            crate::scene::FAMILY,
            0x0066_b0d0,
            crate::scene::helpers::pointer_assign(
                e,
                crate::word_as(this.byte_add(0x2c)),
                Ptr::new(0)
            )
        );
    }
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
    typed_call!(FAMILY, 0x00a2_0980, update_nif(e, this));
    if !e.get(tile, Tile::spModel).is_null() {
        let parent_tile = e.get(tile, Tile::pParent);
        let mut parent = engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_89c0,
            crate::dispatch::tile_graph::get_parent_model(e, crate::word_as(parent_tile))
        )
        .addr();
        if parent == 0 {
            parent = typed_call!(
                crate::interface::FAMILY,
                0x0070_6d30,
                crate::interface::interface_cpp_p2::interface_get_interface_root(e)
            );
        }
        let model = e.get(tile, Tile::spModel);
        e.vcall(parent, NODE_ATTACH_CHILD_SLOT, &args![model, 1u32]);
        let block = typed_call!(
            crate::crt::FAMILY,
            0x00aa_13e0,
            crate::crt::ni_file::allocate(e, 0x14)
        );
        let extra = if block == 0 {
            0
        } else {
            let model = e.get(tile, Tile::spModel);
            typed_call!(
                crate::dispatch::FAMILY,
                0x00a1_f610,
                super::tile_rect::extra(
                    e,
                    crate::word_as(block),
                    crate::word_as(this),
                    crate::word_as(model)
                )
            )
            .addr()
        };
        let model = e.get(tile, Tile::spModel);
        typed_call!(
            crate::nimain::FAMILY,
            0x00a5_bca0,
            crate::nimain::object_net::add_extra_data_unnamed(
                e,
                crate::word_as(model),
                crate::word_as(extra)
            )
        );
    }
    e.get(tile, Tile::spModel)
}

// Typed from 00a20980
pub fn update_nif(e: &mut Engine, this: Ptr<Tile3D>) {
    let tile = this.cast::<Tile>();
    let name = typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_11f0,
        crate::dispatch::tile::get_string(e, crate::word_as(this), crate::word_as(TRAIT_FILENAME))
    )
    .addr();
    if name == 0 {
        return;
    }
    let file = this.byte_add(0x48);
    if (engine_core::typed_call!(
        crate::crt::FAMILY,
        0x00ec_7750,
        crate::crt::unplaced_b_g5::strstr(e, crate::word_as(name), crate::word_as(DATA_FOLDER))
    ))
    .addr()
        != 0
    {
        e.call(BS_STRING_FORMAT, &args![file, FORMAT_ONE, name]);
    } else {
        let folder = typed_call!(crate::interface::FAMILY, 0x0070_7860, crate::interface::interface_cpp_p2::fn_00707860(e); words name);

        e.call(BS_STRING_FORMAT, &args![file, FORMAT_TWO, folder, name]);
    }
    let model = e.with_stack(4, |e, from_file| {
        e.mem.set_u8(from_file.addr(), 0);
        let path = e.get(this, Tile3D::strFilename);
        let model = typed_call!(
            crate::interface::FAMILY,
            0x0070_7660,
            crate::interface::interface_cpp_p2::interface_load_model_file(
                e,
                crate::word_as(path),
                crate::word_as(from_file)
            )
        );
        (model, e.mem.u8(from_file.addr()) != 0)
    });
    let (mut model, from_file) = model;
    if model == 0 {
        typed_call!(
            crate::scene::FAMILY,
            0x0066_b0d0,
            crate::scene::helpers::pointer_assign(
                e,
                crate::word_as(this.byte_add(0x2c)),
                Ptr::new(0)
            )
        );
        return;
    }
    let flags = e.get(tile, Tile::uiFlags);
    if from_file {
        e.set(tile, Tile::uiFlags, flags | FLAG_MODEL_FILE);
    } else {
        e.set(tile, Tile::uiFlags, flags & !FLAG_MODEL_FILE);
    }

    if e.mem.u32(model + 0x18) != 0 {
        model = typed_call!(
            crate::interface::FAMILY,
            0x0070_7870,
            crate::interface::interface_cpp_p2::interface_copy_or_deep_copy_node(
                e,
                crate::word_as(model)
            )
        );
    }
    typed_call!(FAMILY, 0x00a2_0c80, find_manager(e, this, Ptr::new(model)));
    let node = e.get(tile, Tile::spModel);
    typed_call!(
        crate::garbage::FAMILY,
        0x004d_ffa0,
        crate::garbage::collector::ni_t_array_ni_pointer_bs_temp_effect_remove_all(
            e,
            crate::word_as(node.addr() + 0x9c)
        )
    );
    typed_call!(
        FAMILY,
        0x00a2_0ba0,
        remove_properties(e, this, Ptr::new(model))
    );
    typed_call!(FAMILY, 0x00a2_1340, setup_shaders(e, this, Ptr::new(model)));
    let node = e.get(tile, Tile::spModel);
    e.vcall(node.addr(), NODE_ATTACH_CHILD_SLOT, &args![model, 1u32]);
    typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_12d0,
        crate::dispatch::tile::set_float(
            e,
            crate::word_as(this),
            crate::word_as(TRAIT_LOCUS),
            crate::word_as(1.0f32),
            crate::word_as(1u32)
        );
        words this, TRAIT_LOCUS, 1.0f32, 1u32
    );
    show_or_hide(e, this);
    let node = e.get(tile, Tile::spModel);
    typed_call!(
        crate::scene::FAMILY,
        0x00a5_a040,
        crate::scene::properties::update_properties(e, crate::word_as(node))
    );
    let flags = e.get(tile, Tile::uiFlags);
    if flags & UPDATE_NIF_FILE != 0 {
        e.set(tile, Tile::uiFlags, flags ^ UPDATE_NIF_FILE);
    }
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_7530,
        crate::dispatch::tile_graph::add_needs_update(e, crate::word_as(this), 9)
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
    typed_call!(
        crate::interface::FAMILY,
        0x0070_7820,
        crate::interface::interface_cpp_p2::interface_clear_temp_model(e)
    );
}

// Typed from 00a20ba0
pub fn remove_properties(e: &mut Engine, this: Ptr<Tile3D>, node: Ptr) {
    typed_call!(
        crate::nimain::FAMILY,
        0x00a5_b230,
        crate::nimain::av_object::remove_property_discard(
            e,
            crate::word_as(node),
            crate::word_as(2u32)
        )
    );
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_fc80,
        crate::cell_refs::biped_anim::fn_004afc80(e, crate::word_as(node.addr() + 0x9c))
    );
    typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_fe50,
        crate::cell_refs::reference_streams::bipedanim_update_ni_pointer_differs(
            e,
            crate::word_as(node.addr() + 0x9c)
        )
    );
    let mut i = 0u32;
    while i < u32::from(e.mem.u16(node.addr() + 0xa8)) {
        let child = child_at(e, node.addr(), i);
        if child != 0 {
            typed_call!(
                crate::nimain::FAMILY,
                0x00a5_b230,
                crate::nimain::av_object::remove_property_discard(
                    e,
                    crate::word_as(child),
                    crate::word_as(2u32)
                )
            );
            let sub = e.vcall(child, IS_NODE_SLOT, &args![]).u32();
            if sub != 0 {
                typed_call!(
                    FAMILY,
                    0x00a2_0ba0,
                    remove_properties(e, this, Ptr::new(sub))
                );
            }
        }
        i += 1;
    }
}

// Typed from 00a20c50
pub fn post_parse(
    e: &mut Engine,
    this: Ptr<Tile3D>,
    trait_id: i32,
    _unused_2: u32,
    _unused_3: u32,
) -> u32 {
    if trait_id == TRAIT_STRING {
        typed_call!(
            crate::magic::FAMILY,
            0x0040_37f0,
            crate::magic::effect_processing::bs_string_set(
                e,
                crate::word_as(this.byte_add(0x40)),
                crate::word_as(EMPTY_STRING),
                0
            )
        );
    }
    0
}

// Typed from 00a20c80
pub fn find_manager(e: &mut Engine, this: Ptr<Tile3D>, node: Ptr) -> bool {
    let manager = typed_call!(
        crate::scene::FAMILY,
        0x00a5_c570,
        crate::scene::passes::get_controller(
            e,
            crate::word_as(node),
            crate::word_as(NI_CONTROLLER_MANAGER_RTTI)
        )
    )
    .cast();
    if manager.is_null() {
        false
    } else {
        e.set(this, Tile3D::pAniManager, manager);
        true
    }
}

// Typed from 00a20cc0
pub fn play(e: &mut Engine, this: Ptr<Tile3D>, name: Ptr) -> bool {
    let model = e.get(this.cast::<Tile>(), Tile::spModel);
    if model.is_null() || e.get(this, Tile3D::pAniManager).is_null() || name.is_null() {
        return false;
    }
    let handle = if name.is_null() {
        e.global::<u32>(NI_FIXED_STRING_EMPTY)
    } else {
        e.call(NI_FIXED_STRING_CREATE, &args![name]).u32()
    };
    let sequence = e.with_stack(4, |e, found| {
        let manager = e.get(this, Tile3D::pAniManager);
        let ok = (typed_call!(
            crate::dispatch::FAMILY,
            0x0085_3130,
            crate::dispatch::refs::map_lookup(
                e,
                crate::word_as(manager.addr() + 0x50),
                crate::word_as(handle),
                crate::word_as(found)
            )
        ) != 0);
        if ok {
            e.mem.u32(found.addr())
        } else {
            0
        }
    });
    if handle != e.global::<u32>(NI_FIXED_STRING_EMPTY) {
        e.call(INTERLOCKED_DECREMENT, &args![handle.wrapping_sub(8)]);
    }
    if sequence == 0 {
        return false;
    }
    let mut started = false;
    let current = e.get(this, Tile3D::pCurrentSequence);
    if !current.is_null() {
        if e.mem.u32(current.addr() + 0x44) == 1 {
            typed_call!(FAMILY, 0x00a2_0ed0, update_sequence(e, this, 1.0, true));
        }
        let current = e.get(this, Tile3D::pCurrentSequence);
        e.vcall(
            current.addr(),
            SEQUENCE_DEACTIVATE_SLOT,
            &args![0.0f32, 0u32],
        );
    }
    if !started {
        if e.mem.u32(sequence + 0x44) != 0 {
            e.vcall(sequence, SEQUENCE_DEACTIVATE_SLOT, &args![0.0f32, 0u32]);
        }
        started = e
            .call(
                SEQUENCE_ACTIVATE,
                &args![sequence, 0u32, 0u32, 1.0f32, 0.0f32, 0u32, 0u32],
            )
            .bool();
    }
    if started {
        set_manager_active(e, this, std::hint::black_box(true));
        e.set(this, Tile3D::pCurrentSequence, Ptr::new(sequence));
        return true;
    }
    false
}

// Typed from 00a20ed0
pub fn update_sequence(e: &mut Engine, this: Ptr<Tile3D>, time: f32, force: bool) -> bool {
    let tile = this.cast::<Tile>();
    let animation = typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_11f0,
        crate::dispatch::tile::get_string(e, crate::word_as(this), crate::word_as(TRAIT_ANIMATION))
    )
    .addr();
    let current_name = this.byte_add(0x40);
    if e.get(this, Tile3D::strCurrentName) != 0 || animation != 0 {
        let differs = u32::from_ne_bytes(
            typed_call!(
                crate::magic::FAMILY,
                0x0040_8a80,
                crate::magic::effect_setting::str_cmp(
                    e,
                    crate::word_as(current_name),
                    crate::word_as(animation),
                    crate::word_as(1u32)
                );
                words current_name, animation, 1u32
            )
            .to_ne_bytes(),
        ) != 0;
        if differs {
            typed_call!(
                crate::magic::FAMILY,
                0x0040_37f0,
                crate::magic::effect_processing::bs_string_set(
                    e,
                    crate::word_as(current_name),
                    crate::word_as(animation),
                    0
                )
            );
            let length = if e.get(this, Tile3D::strCurrentNameLength) == 0xffff {
                let text = e.get(this, Tile3D::strCurrentName);
                typed_call!(
                    crate::crt::FAMILY,
                    0x00ec_6130,
                    crate::crt::string::strlen(e, crate::word_as(text))
                )
            } else {
                u32::from(e.get(this, Tile3D::strCurrentNameLength))
            };
            if length != 0 {
                let text = Ptr::new(e.get(this, Tile3D::strCurrentName));
                if !typed_call!(FAMILY, 0x00a2_0cc0, play(e, this, text)) {
                    typed_call!(
                        crate::magic::FAMILY,
                        0x0040_37f0,
                        crate::magic::effect_processing::bs_string_set(
                            e,
                            crate::word_as(current_name),
                            Ptr::new(0),
                            0
                        )
                    );
                }
            }
        }
    }
    if e.get(tile, Tile::spModel).is_null()
        || e.get(this, Tile3D::pAniManager).is_null()
        || !typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_1230,
            crate::dispatch::tile::is_true(e, crate::word_as(this), crate::word_as(TRAIT_VISIBLE))
        )
    {
        return false;
    }
    if !typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_1230,
        crate::dispatch::tile::is_true(e, crate::word_as(this), crate::word_as(TRAIT_VISIBLE))
    ) {
        let model = e.get(tile, Tile::spModel);
        let flags = e.mem.u32(model.addr() + 0x30);
        if std::hint::black_box(true) {
            e.mem.set_u32(model.addr() + 0x30, flags | 1);
        } else {
            e.mem.set_u32(model.addr() + 0x30, flags & !1);
        }
    }
    let current = e.get(this, Tile3D::pCurrentSequence);
    if current.is_null() {
        return false;
    }

    let last = x87_quiet_bits(e.mem.u32(current.addr() + 0x34));
    let never_run = -x87_load32(e.global::<u32>(FLOAT_MAX));
    if x87_load32(last) == never_run {
        update_model(e, this, 0.0f32.to_bits());
    } else if x87_load32(time.to_bits()) == e.global::<f64>(MINUS_ONE) {
        let current = e.get(this, Tile3D::pCurrentSequence);
        let last = x87_quiet_bits(e.mem.u32(current.addr() + 0x34));
        let step = x87_quiet_bits(e.global::<u32>(TIME_STEP));
        let mut wrapped = x87_store32(x87_add(x87_load32(last), x87_m32(step)));
        let current = e.get(this, Tile3D::pCurrentSequence);
        let end = x87_quiet_bits(e.mem.u32(current.addr() + 0x30));
        while x87_load32(end) < x87_load32(wrapped) {
            wrapped = x87_store32(x87_sub(x87_load32(wrapped), x87_m32(end)));
        }
        let now = e.call(GET_TICK_COUNT, &args![]).u32();
        e.call(BS_TIMER_TICK, &args![TIMER, now]);
        update_model(e, this, x87_quiet_bits(wrapped));
        let current = e.get(this, Tile3D::pCurrentSequence);
        if typed_call!(
            crate::interface::FAMILY,
            0x0070_7970,
            crate::interface::interface_cpp_p2::fn_00707970(e, crate::word_as(current))
        ) {
            let current = e.get(this, Tile3D::pCurrentSequence);
            e.vcall(
                current.addr(),
                SEQUENCE_DEACTIVATE_SLOT,
                &args![0.0f32, 0u32],
            );
            e.set(this, Tile3D::pCurrentSequence, Ptr::NULL);
            set_manager_active(e, this, std::hint::black_box(false));
        }
    } else if force || x87_load32(time.to_bits()) > e.global::<f64>(ONE) {
        let current = e.get(this, Tile3D::pCurrentSequence);
        let end = x87_quiet_bits(e.mem.u32(current.addr() + 0x30));
        let scaled = x87_store32(x87_mul(x87_load32(time.to_bits()), x87_m32(end)));
        let clamped = if x87_load32(scaled) < 0.0 {
            0.0f32.to_bits()
        } else {
            x87_quiet_bits(scaled)
        };
        let result = if x87_load32(clamped) > x87_load32(end) {
            x87_quiet_bits(end)
        } else {
            x87_quiet_bits(clamped)
        };
        update_model(e, this, x87_quiet_bits(result));
    } else {
        update_model(e, this, x87_quiet_bits(time.to_bits()));
    }
    true
}

// Typed from 00a21340
pub fn setup_shaders(e: &mut Engine, this: Ptr<Tile3D>, node: Ptr) {
    if node.is_null() {
        return;
    }
    let mut i = 0u32;
    while i < u32::from(e.mem.u16(node.addr() + 0xa8)) {
        let child = child_at(e, node.addr(), i);
        if child != 0 {
            let child = child_at(e, node.addr(), i);
            let geometry = e.vcall(child, IS_GEOMETRY_SLOT, &args![]).u32();
            if geometry != 0 {
                let property = typed_call!(
                    crate::cell_refs::FAMILY,
                    0x00a5_9d30,
                    crate::cell_refs::scenegraph::get_property(
                        e,
                        crate::word_as(geometry),
                        crate::word_as(SHADE_PROPERTY)
                    )
                );
                if property != 0 {
                    let is_tile_shader = if property == 0 {
                        false
                    } else {
                        e.mem.u32(property + 0x1c) == TILE_SHADER_TYPE
                    };
                    if !is_tile_shader {
                        let block = typed_call!(
                            crate::crt::FAMILY,
                            0x00aa_13e0,
                            crate::crt::ni_file::allocate(e, 0xb0)
                        );
                        let tile_property = if block == 0 {
                            0
                        } else {
                            engine_core::typed_call!(crate::shader::FAMILY, 0x00bb_7c30, crate::shader::tile_property::construct(e, crate::word_as(block), crate::word_as(0u32)); words block, 0u32).addr()
                        };
                        typed_call!(
                            crate::nimain::FAMILY,
                            0x00a5_b230,
                            crate::nimain::av_object::remove_property_discard(
                                e,
                                crate::word_as(geometry),
                                crate::word_as(SHADE_PROPERTY)
                            )
                        );
                        typed_call!(
                            crate::cell_refs::FAMILY,
                            0x0043_9410,
                            crate::cell_refs::reference_lifecycle::ni_av_object_attach_property(
                                e,
                                crate::word_as(geometry),
                                crate::word_as(tile_property)
                            )
                        );
                        let texturing = typed_call!(
                            crate::cell_refs::FAMILY,
                            0x00a5_9d30,
                            crate::cell_refs::scenegraph::get_property(
                                e,
                                crate::word_as(geometry),
                                crate::word_as(TEXTURING_PROPERTY)
                            )
                        );
                        if texturing != 0 {
                            let maps = e.mem.u32(texturing + 0x20);
                            let map = e.mem.u32(maps);
                            let texture = if map != 0 { e.mem.u32(map + 8) } else { 0 };
                            engine_core::typed_call!(
                                crate::shader::FAMILY,
                                0x00bb_7a10,
                                crate::shader::tile_property::set_texture(
                                    e,
                                    crate::word_as(tile_property),
                                    crate::word_as(texture)
                                )
                            );
                        }
                        let shader = engine_core::typed_call!(
                            crate::shader::FAMILY,
                            0x00b5_5560,
                            crate::shader::manager::get_shader(e, 0x20)
                        )
                        .addr();
                        e.mem.set_u32(geometry + 0xc0, shader);
                    }
                }
            }
            let child = child_at(e, node.addr(), i);
            let sub = e.vcall(child, IS_NODE_SLOT, &args![]).u32();
            if sub != 0 {
                typed_call!(FAMILY, 0x00a2_1340, setup_shaders(e, this, Ptr::new(sub)));
            }
        }
        i += 1;
    }
}

// Typed from 00a21570
pub fn set_color(e: &mut Engine, this: Ptr<Tile3D>, node: Ptr, alpha: f32, color: Ptr) {
    if node.is_null() {
        return;
    }
    let mut i = 0u32;
    while i < u32::from(e.mem.u16(node.addr() + 0xa6)) {
        let child = child_at(e, node.addr(), i);
        if child != 0 {
            let sub = e.vcall(child, IS_NODE_SLOT, &args![]).u32();
            e.vcall(
                this.addr(),
                SET_ALPHA_AND_COLOR_SLOT,
                &args![sub, x87_quiet_bits(alpha.to_bits()), color],
            );
            let geometry = e.vcall(child, IS_GEOMETRY_SLOT, &args![]).u32();
            if geometry != 0 {
                let property = typed_call!(
                    crate::cell_refs::FAMILY,
                    0x00a5_9d30,
                    crate::cell_refs::scenegraph::get_property(
                        e,
                        crate::word_as(geometry),
                        crate::word_as(SHADE_PROPERTY)
                    )
                );
                e.mem
                    .set_u32(property.wrapping_add(0x78), x87_quiet_bits(alpha.to_bits()));
                for k in 0..4 {
                    let word = e.mem.u32(color.addr() + 4 * k);
                    e.mem.set_u32(property.wrapping_add(0x68 + 4 * k), word);
                }
            }
        }
        i += 1;
    }
}
