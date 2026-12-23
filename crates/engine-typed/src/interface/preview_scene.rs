//! Prepare a separate scene and camera for the character preview.
use super::{
    components::{component_assign_pointer as assign, component_pointer as held},
    FAMILY,
};
use crate::native::to_float;
use crate::{
    ai, animation, cell_refs, crt, culling, dispatch, extra_data, forms, game_update, main_unit,
    multibound, nimain, pathing, scene, scene_node, scripts, sky,
};
use engine_core::x87::x87_step;
use engine_core::{
    prelude::*,
    typed::leaf,
    x87::{x87_div, x87_load32, x87_m32, x87_quiet_bits, x87_store32},
};

fn update_data(e: &mut Engine, data: u32) {
    typed_call!(
        game_update::FAMILY,
        0x0043_d410,
        game_update::frame::update_data_new(e, data, 0.0f32, 0u8, 0u8)
    );
}
fn update(e: &mut Engine, node: u32, data: u32) {
    typed_call!(
        scene::FAMILY,
        0x00a5_9c60,
        scene::walk::update(e, Ptr::new(node), data)
    );
}
fn graph(e: &mut Engine, index: u32) -> u32 {
    typed_call!(
        multibound::FAMILY,
        0x0045_0b80,
        multibound::getters::shadow_scene_node(e, index)
    )
}
fn show(e: &mut Engine, node: u32) {
    typed_call!(
        scene::FAMILY,
        0x0045_0f90,
        scene::trees::set_app_culled(e, Ptr::new(node), 0u8)
    );
}
fn parent(e: &mut Engine, node: Ptr) -> u32 {
    typed_call!(
        ai::FAMILY,
        0x0096_11e0,
        ai::actor_frame::word_at_18(e, node)
    )
}
fn open_menu(e: &mut Engine, menu: Ptr, data: u32) -> Ptr {
    let cell = super::rendered::root(e, menu);
    update_data(e, data);
    update(e, cell, data);
    let owner = parent(e, menu);
    let tile = typed_call!(
        dispatch::FAMILY,
        0x00a0_3c90,
        dispatch::tile_graph::get_menu(e, Ptr::new(owner))
    );
    let light = |e: &mut Engine| {
        typed_call!(
            dispatch::FAMILY,
            0x0068_38b0,
            dispatch::scene::collision_word(e, menu)
        )
    };
    if light(e) != 0 {
        let node = light(e);
        show(e, node);
    }
    typed_call!(
        FAMILY,
        0x007f_b040,
        super::methods::fo_rendered_menu_on_menu_open(e, menu)
    );
    let root = graph(e, 1);
    let cell = super::rendered::root(e, menu);
    e.vcall(root, 0xdc, &args![cell, 1u32]);
    let controls = typed_call!(FAMILY, 0x007f_df30, super::fields::controls_get_instance(e));
    engine_core::typed_call!(
        crate::bs_core::FAMILY,
        0x00a2_53d0,
        crate::bs_core::xcontrols::controls_clear_user_actions(e, crate::word_as(controls))
    );
    tile
}
fn prepare_player(e: &mut Engine) -> u32 {
    let manager = e.global::<u32>(0x011d_ea3c);
    let process = typed_call!(leaf::FAMILY, 0x008d_8520, leaf::word_at_68(e, manager));
    e.vcall(process, 0x458, &args![manager, 0u32]);
    typed_call!(
        ai::FAMILY,
        0x0088_4f80,
        ai::actor_p2_speed::clear_cached_speeds(e, Ptr::new(manager))
    );
    typed_call!(
        ai::FAMILY,
        0x008b_3a80,
        ai::actor_steps::mover_slot_8(e, Ptr::new(manager), 0x400u32)
    );
    let player_animation = |e: &mut Engine| {
        typed_call!(
            game_update::FAMILY,
            0x0095_0a60,
            game_update::player_steps::animation(e, manager, 0u8)
        )
    };
    let object = Ptr::new(player_animation(e));
    typed_call!(
        animation::FAMILY,
        0x0049_6080,
        animation::anim_object::clear_group(e, object, 0x14i32, 0.0f32)
    );
    let object = Ptr::new(player_animation(e));
    typed_call!(
        animation::FAMILY,
        0x008e_eaa0,
        animation::bs_group::animation_skip_update(e, object, 0x17u8)
    );
    let object = Ptr::new(player_animation(e));
    typed_call!(
        animation::FAMILY,
        0x0049_4740,
        animation::anim_object::play_group(e, object, 0u16, 1i32, -1i32, -1i32)
    );
    e.vcall(manager, 0x2f8, &args![0.0f32]);
    typed_call!(
        ai::FAMILY,
        0x0095_0bb0,
        ai::actor_update::player_3d(e, Ptr::new(manager), 0u8)
    )
}
fn translation(e: &mut Engine, object: u32) -> u32 {
    typed_call!(
        cell_refs::FAMILY,
        0x0043_c490,
        cell_refs::fields::modelloader_member_address_at_58(e, Ptr::new(object))
    )
    .addr()
}
fn save_pose(e: &mut Engine, base: u32, fixed: Ptr) {
    let copy = |e: &mut Engine, source: u32, offset: u32, words: u32| {
        for i in 0..words {
            let word = e.mem.u32(source + i * 4);
            e.mem.set_u32(base + offset + i * 4, word);
        }
    };
    let player = held(e, base + 0xfc);
    let position = translation(e, player);
    copy(e, position, 0x110, 3);
    let player = held(e, base + 0xfc);
    let matrix = typed_call!(
        pathing::FAMILY,
        0x006a_9540,
        pathing::search::at_34(e, Ptr::new(player))
    );
    copy(e, matrix, 0x11c, 9);
    let player = held(e, base + 0xfc);
    typed_call!(
        cell_refs::FAMILY,
        0x0043_8170,
        cell_refs::methods::fixed_string_construct(e, fixed, 0x0101_e460u32)
    );
    let bone = e.vcall(player, 0x9c, &args![fixed]).u32();
    let local = translation(e, bone);
    copy(e, local, 0x140, 3);
    typed_call!(
        cell_refs::FAMILY,
        0x0043_81b0,
        cell_refs::operations::fixed_string_destruct(e, fixed)
    );
    let player = held(e, base + 0xfc);
    let previous = parent(e, Ptr::new(player));
    assign(e, base + 0x10c, previous);
    let player = held(e, base + 0xfc);
    let culled = typed_call!(
     forms::FAMILY,0x0045_6610,
     forms::unplaced_members::flag_bit_0(e,player); registers player
    )
    .u8();
    e.mem.set_u8(base + 0x14c, culled);
}
fn allocate(e: &mut Engine, size: u32) -> Ptr {
    Ptr::new(typed_call!(
        crt::FAMILY,
        0x00aa_13e0,
        crt::ni_file::allocate(e, size)
    ))
}
fn build_parent(e: &mut Engine, base: u32) {
    let block = allocate(e, 0xac);
    let node = if block.is_null() {
        Ptr::NULL
    } else {
        typed_call!(
            scene::FAMILY,
            0x00a5_ecb0,
            scene::node::node_new(e, block, 0u32)
        )
    };
    assign(e, base + 0x100, node.addr());
    let root = graph(e, 3);
    let node = held(e, base + 0x100);
    e.vcall(root, 0xdc, &args![node, 1u32]);
    let loader = Ptr::new(e.global::<u32>(0x011c_3b3c));
    let lights = typed_call!(
        cell_refs::FAMILY,
        0x0044_7080,
        cell_refs::model_requests::model_loader_load_file(
            e,
            loader,
            0x0107_77a0u32,
            0u32,
            1u8,
            0u32,
            0u8,
            0u8
        )
    );
    assign(e, base + 0x108, lights.addr());
    for offset in [0xfc, 0x108] {
        let node = held(e, base + 0x100);
        let child = held(e, base + offset);
        e.vcall(node, 0xdc, &args![child, 1u32]);
    }
    let player = held(e, base + 0xfc);
    let radius = light_radius(e, player);
    let lights = held(e, base + 0x108);
    let light_node = e.vcall(lights, 0xc, &[]).u32();
    let root = graph(e, 3);
    let count = typed_call!(
        scene_node::FAMILY,
        0x00b5_ca70,
        scene_node::lists::add_all_lights_from_node(e, Ptr::new(root), light_node, radius)
    );
    engine_core::light_check::race_menu_light_check(
        e, base, lights, light_node, root, count, radius,
    );
}
fn pose(e: &mut Engine, base: u32, tile: Ptr, data: u32) {
    let node = Ptr::new(held(e, base + 0x100));
    let angle = e.global::<u32>(0x0102_b3c8);
    typed_call!(
        sky::FAMILY,
        0x0064_04b0,
        sky::runs::extra_data_floats(e, node, angle, 0u32, 0u32, 1.0f32.to_bits())
    );
    let player = held(e, base + 0xfc);
    let height = e.global::<f32>(0x0102_caf8);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004b_c1f0,
        crate::forms::run_004baf10::fn_004bc1f0(
            e,
            crate::word_as(player),
            crate::word_as(0.0f32),
            crate::word_as(height),
            crate::word_as(0.0f32)
        )
    );
    let player = Ptr::new(held(e, base + 0xfc));
    typed_call!(
        cell_refs::FAMILY,
        0x0043_fa80,
        cell_refs::reference_lifecycle::modelloader_initialize_count(
            e,
            player,
            Ptr::new(0x011a_9448)
        )
    );
    update_data(e, data);
    let node = held(e, base + 0x100);
    update(e, node, data);
    let node = held(e, base + 0x100);
    typed_call!(
        FAMILY,
        0x007f_df10,
        super::components::ni_pointer_invoke_offset(e, tile, node)
    );
}
fn light_radius(e: &mut Engine, player: u32) -> f32 {
    let bound = typed_call!(leaf::FAMILY, 0x0043_d450, leaf::world_bound(e, player));
    let radius = typed_call!(
        scripts::FAMILY, 0x0084_d030,
        scripts::run::float_at_c(e, crate::word_as(bound)); registers bound
    )
    .f32();
    (x87_step(f64::from(radius)) * e.global::<f64>(0x0102_1928)).single()
}
fn depth_ratio(e: &mut Engine, frustum: u32) -> u32 {
    typed_call!(
        culling::FAMILY,
        0x00a7_1b70,
        culling::camera::frustum_new(e, Ptr::new(frustum), 0u32)
    );
    let world = typed_call!(
        game_update::FAMILY,
        0x0045_c670,
        game_update::readers::world_root(e)
    );
    let far = x87_store32(e.vcall(world, 0x100, &[]).f64());
    e.mem.set_u32(frustum + 20, far);
    let near = super::framed::component_setting_float_bits(e, 0x0120_3144);
    e.mem.set_u32(frustum + 16, near);
    x87_quiet_bits(x87_store32(x87_div(x87_load32(far), x87_m32(near))))
}
fn field_of_view(e: &mut Engine) -> f32 {
    let degrees = setting(e, 0x0120_3150);
    let radians = (x87_step(f64::from(degrees)) * e.global::<f64>(0x0102_3128)).value();
    (x87_step(f64::from(setting(e, 0x011d_b5ec))) * radians).single()
}
fn edge(e: &mut Engine, angle: f32) -> f32 {
    let bits = angle.to_bits();
    typed_call!(
        forms::FAMILY, 0x0057_dd70,
        forms::fallout_shared::sqrt_estimate(e, crate::word_as(bits)); registers bits
    )
    .f32()
}
fn camera_projection(e: &mut Engine, slot: u32, frustum: u32) {
    let ratio = depth_ratio(e, frustum);
    let camera = held(e, slot);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0050_7700,
        crate::forms::unplaced_a_004::set_float_fc(
            e,
            crate::word_as(camera),
            crate::word_as(ratio)
        )
    );
    let angle = field_of_view(e);
    for offset in [0, 4, 12, 8] {
        let value = edge(e, angle);
        e.mem.set_f32(
            frustum + offset,
            if offset == 0 || offset == 12 {
                -value
            } else {
                value
            },
        );
    }
    e.mem.set_u8(frustum + 24, 0);
    let camera = Ptr::new(held(e, slot));
    typed_call!(
        culling::FAMILY,
        0x00a6_faf0,
        culling::camera::set_view_frustum(e, camera, Ptr::new(frustum))
    );
}
fn clone_camera(e: &mut Engine, slot: u32, frame: u32) {
    let block = allocate(e, 0x114);
    let camera = if block.is_null() {
        Ptr::NULL
    } else {
        typed_call!(
            culling::FAMILY,
            0x00a7_12f0,
            culling::camera::camera_new(e, block)
        )
    };
    assign(e, slot, camera.addr());
    let viewport = frame + 0xb0;
    typed_call!(
        extra_data::FAMILY,
        0x0041_4430,
        extra_data::records::color_new(e, viewport, 0.0f32, 1.0f32, 1.0f32, 0.0f32)
    );
    let camera = Ptr::new(held(e, slot));
    typed_call!(
        scene::FAMILY,
        0x0071_2e60,
        scene::frame::set_viewport(e, camera, Ptr::new(viewport))
    );
    let camera = Ptr::new(held(e, slot));
    typed_call!(
        FAMILY,
        0x0073_3fd0,
        super::blackjack_menu::fn_00733fd0(e, camera, 1.0f32)
    );
    let up = frame + 0xa4;
    typed_call!(
        leaf::FAMILY,
        0x0041_6870,
        leaf::point3_new(e, up, 0.0f32, 1.0f32, 0.0f32)
    );
    let forward = typed_call!(
        leaf::FAMILY,
        0x0041_6870,
        leaf::point3_new(e, frame + 0x4c, 0.0f32, 0.0f32, 1.0f32)
    );
    let camera = Ptr::new(held(e, slot));
    typed_call!(
        nimain::FAMILY,
        0x00a7_01b0,
        nimain::camera::look_at_world_point(e, camera, Ptr::new(up), Ptr::new(forward))
    );
    camera_projection(e, slot, frame + 0x84);
    let data = frame + 0xcc;
    update_data(e, data);
    let camera = held(e, slot);
    update(e, camera, data);
}

fn highlight_selection(e: &mut Engine, menu: Ptr, tile: Ptr) {
    let selected = typed_call!(FAMILY, 0x007d_cc00, super::stats_menu::fn_007dcc00(e, tile));
    typed_call!(
        FAMILY, 0x007f_e950,
        super::framed::forendered_menu_race_sex_light_button(e, menu, crate::word_as(selected)); inline
    );
}

// Typed from 007fd6c0
pub fn on_open(e: &mut Engine, menu: Ptr) {
    let base = menu.addr();
    e.with_stack(0xe4, |e, frame| {
        let frame = frame.addr();
        let background = Ptr::new(e.global::<u32>(0x011d_ea0c));
        typed_call!(
            main_unit::FAMILY,
            0x0087_1dc0,
            main_unit::main_p2::main_render_menu_background(e, background)
        );
        e.mem.set_u8(0x011a_d884, 0);
        if typed_call!(ai::FAMILY, 0x0097_4d90, ai::movement::byte_at_28(e, menu)) == 0 {
            return;
        }
        let tile = open_menu(e, menu, frame + 0xc0);
        let player = prepare_player(e);
        assign(e, base + 0xfc, player);
        save_pose(e, base, Ptr::new(frame + 0x68));
        build_parent(e, base);
        pose(e, base, tile, frame + 0x78);
        clone_camera(e, base + 0x104, frame);
        let player = held(e, base + 0xfc);
        show(e, player);
        let angle = e.global::<f32>(0x0107_8a5c);
        typed_call!(
            FAMILY,
            0x007b_1970,
            super::character_menus::race_sex_menu_rotate_player(e, tile.cast(), angle, 1u32)
        );
        typed_call!(
            FAMILY,
            0x007b_1b60,
            super::character_menus::race_sex_menu_zoom_player(e, tile.cast(), 0.0f32, 1u32)
        );
        highlight_selection(e, menu, tile);
    });
}
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x007f_c970, initialize(Ptr)),
        entry!(0x007f_d6c0, on_open(Ptr)),
    ]
}

use crate::{ai_queries, geometry, magic};

fn setting(e: &mut Engine, id: u32) -> f32 {
    let ptr = typed_call!(
        game_update::FAMILY,
        0x0040_3e20,
        game_update::readers::setting_float(e, id)
    );
    e.mem.f32(ptr)
}
fn distortion(e: &mut Engine, base: u32) {
    e.mem.set_u8(base + 0x158, 0);
    let ticks = typed_call!(
        scene::FAMILY,
        0x0082_5c00,
        scene::frame::word_at_14(e, Ptr::new(0x011f_6394))
    );
    let random = typed_call!(crt::FAMILY, 0x00ec_adb8, crt::math::rand(e));
    let interval = typed_call!(
        multibound::FAMILY,
        0x0043_d4d0,
        multibound::getters::setting_value(e, Ptr::new(0x011d_b4f8))
    );
    let remainder = random.wrapping_rem(e.mem.i32(interval));
    e.mem.set_f32(
        base + 0x168,
        to_float(f64::from(remainder) + f64::from(ticks)),
    );
    let duration = setting(e, 0x011d_b4d0);
    e.mem.set_f32(base + 0x164, duration);
}
fn preview_geometry(e: &mut Engine, menu: Ptr) -> Ptr {
    let slot = menu.addr() + 0xf8;
    let model = if held(e, slot) == 0 {
        let owner = parent(e, menu);
        let tile = typed_call!(
            dispatch::FAMILY,
            0x00a0_3c90,
            dispatch::tile_graph::get_menu(e, Ptr::new(owner))
        );
        let path = typed_call!(
            FAMILY,
            0x007f_d640,
            super::operations::ni_pointer_get_offset(e, tile)
        );
        let loader = Ptr::new(e.global::<u32>(0x011c_3b3c));
        let node = typed_call!(
            cell_refs::FAMILY,
            0x0044_7080,
            cell_refs::model_requests::model_loader_load_file(
                e, loader, path, 0u32, 1u8, 0u32, 0u8, 0u8
            )
        );
        assign(e, slot, node.addr());
        typed_call!(
            forms::FAMILY,
            0x004b_7660,
            forms::impact_records::swap_platform_language_textures(e, node)
        );
        node
    } else {
        Ptr::new(held(e, slot))
    };
    let scale = setting(e, 0x011d_b544);
    typed_call!(
        animation::FAMILY,
        0x0044_0490,
        animation::bone::set_scale(e, model, scale)
    );
    typed_call!(
        scene::FAMILY,
        0x004d_c540,
        scene::frame::assign_at_8(e, menu, model)
    );
    model
}
fn named(e: &mut Engine, node: Ptr, fixed: Ptr, name: u32, destination: Option<u32>) -> u32 {
    typed_call!(
        cell_refs::FAMILY,
        0x0043_8170,
        cell_refs::methods::fixed_string_construct(e, fixed, name)
    );
    let found = e.vcall(node.addr(), 0x9c, &args![fixed]).u32();
    if let Some(slot) = destination {
        assign(e, slot, found);
    }
    typed_call!(
        cell_refs::FAMILY,
        0x0043_81b0,
        cell_refs::operations::fixed_string_destruct(e, fixed)
    );
    found
}
fn buttons(e: &mut Engine, menu: Ptr, node: Ptr, frame: u32) -> u32 {
    let base = menu.addr();
    let body = named(e, node, Ptr::new(frame + 0x118), 0x0107_8a54, None);
    typed_call!(
        FAMILY,
        0x007f_ae70,
        super::methods::fo_rendered_menu_set_screen_texture(e, menu, 0u32)
    );
    typed_call!(
        magic::FAMILY,
        0x0081_0530,
        magic::magic_ball_projectile::fn_00810530(e, menu, 0u8)
    );
    assign(e, base + 0xfc, 0);
    assign(e, base + 0x104, 0);
    // Four buttons followed by their glows, each with a 12-byte name.
    for i in 0..8 {
        let key = Ptr::new(frame + 0x114 - 4 * i);
        named(
            e,
            node,
            key,
            0x0107_8a48 - 12 * i,
            Some(base + 0xd8 + i * 4),
        );
    }
    e.mem.set_f32(base + 0x150, 0.0);
    e.mem.set_f32(base + 0x154, 0.0);
    typed_call!(
        ai::FAMILY,
        0x008d_7f00,
        ai::records::low_process_set_essential_down_timer(e, menu, 0.0f32)
    );
    body
}
fn default_context(e: &mut Engine, menu: Ptr) -> bool {
    let context = |e: &mut Engine| {
        typed_call!(
            ai::FAMILY,
            0x009b_6600,
            ai::fields::middle_high_process_get_weapon_enchantment_visuals(e, menu)
        )
        .addr()
    };
    context(e) == 1 || context(e) == 0
}
fn place_geometry(e: &mut Engine, menu: Ptr, node: Ptr, frame: u32) {
    let turn = frame + 0x1c4;
    let tilt = frame + 0x130;
    for at in [turn, tilt] {
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, at));
    }
    let angle = e.global::<f32>(0x0105_59cc);
    typed_call!(
        cell_refs::FAMILY,
        0x0043_f850,
        cell_refs::model_requests::ni_matrix3_make_y_rotation(e, Ptr::new(turn), angle)
    );
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_0c90,
        crate::cell_refs::bgsdecalmanager::fn_004a0c90(
            e,
            crate::word_as(tilt),
            crate::word_as(angle)
        )
    );
    let matrix = typed_call!(
        dispatch::FAMILY,
        0x0043_f8d0,
        dispatch::math::multiply(e, Ptr::new(tilt), Ptr::new(frame + 0xd4), Ptr::new(turn))
    );
    typed_call!(
        cell_refs::FAMILY,
        0x0043_fa80,
        cell_refs::reference_lifecycle::modelloader_initialize_count(e, node, matrix.cast())
    );
    let mut depth = if default_context(e, menu) {
        e.global::<f32>(0x0101_e33c)
    } else {
        setting(e, 0x011d_b570)
    };
    if typed_call!(FAMILY, 0x0070_7b50, super::interface_cpp_p2::fn_00707b50(e)) == 0
        && e.mem.u8(0x011f_9426) == 0
    {
        depth = (x87_step(f64::from(depth)) * e.global::<f64>(0x0101_de30)).single();
    }
    let centered = default_context(e, menu);
    let z = setting(e, 0x011d_b5cc);
    let y = if centered {
        0.0
    } else {
        setting(e, 0x011d_b594)
    };
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004b_c1f0,
        crate::forms::run_004baf10::fn_004bc1f0(
            e,
            crate::word_as(node),
            crate::word_as(depth),
            crate::word_as(y),
            crate::word_as(z)
        )
    );
    update_data(e, frame + 0x1f8);
    update(e, node.addr(), frame + 0x1f8);
}
fn menu_camera(e: &mut Engine, menu: Ptr, frame: u32) {
    let camera = super::terminal::make_camera(e, frame + 0x1e8, frame + 0x180);
    let frustum = frame + 0x164;
    let ratio = depth_ratio(e, frustum);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0050_7700,
        crate::forms::unplaced_a_004::set_float_fc(
            e,
            crate::word_as(camera),
            crate::word_as(ratio)
        )
    );
    let width = if e.mem.u8(0x011f_9426) != 0 {
        e.global::<i32>(0x011f_9434)
    } else {
        typed_call!(
            cell_refs::FAMILY,
            0x004d_c200,
            cell_refs::fields::renderer_read_render_height(e)
        )
    };
    let height = typed_call!(
        cell_refs::FAMILY,
        0x004d_c1f0,
        cell_refs::fields::renderer_read_render_width(e)
    );
    let aspect = to_float(f64::from(width) / f64::from(height));
    let scale = e.global::<f32>(0x0101_6264);
    let angle = field_of_view(e);
    for offset in [0, 4, 12, 8] {
        let tangent = f64::from(edge(e, angle));
        let signed = if offset == 0 || offset == 12 {
            -tangent
        } else {
            tangent
        };
        let side = if offset >= 8 {
            (x87_step(signed) * f64::from(aspect)).value()
        } else {
            signed
        };
        e.mem.set_f32(
            frustum + offset,
            (x87_step(side) * f64::from(scale)).single(),
        );
    }
    e.mem.set_u8(frustum + 24, 0);
    typed_call!(
        culling::FAMILY,
        0x00a6_faf0,
        culling::camera::set_view_frustum(e, camera, Ptr::new(frustum))
    );
    let angle = setting(e, 0x011d_b5ec);
    typed_call!(
        FAMILY,
        0x0070_9d50,
        super::interface_cpp_p3::fn_00709d50(e, camera.addr(), angle)
    );
    update_data(e, frame + 0x204);
    update(e, camera.addr(), frame + 0x204);
    typed_call!(
        FAMILY,
        0x007f_d620,
        super::components::forenderedmenuracesex_invoke_offset(e, menu, camera.addr())
    );
}
fn body_property(e: &mut Engine, menu: Ptr, node: Ptr, body: u32) {
    let shape = if e.vcall(body, 0x18, &[]).u32() != 0 {
        Some(body)
    } else if e.vcall(body, 0xc, &[]).u32() != 0 {
        let parent = Ptr::new(e.vcall(body, 0xc, &[]).u32());
        Some(
            typed_call!(
                dispatch::FAMILY,
                0x0043_b4a0,
                dispatch::scene::child(e, parent, 0u32)
            )
            .addr(),
        )
    } else {
        None
    };
    if let Some(shape) = shape {
        let found = e.vcall(shape, 0x18, &[]).u32();
        typed_call!(
            dispatch::FAMILY,
            0x007f_9010,
            dispatch::forward::ni_pointer_forward_to_member_pointer_assign(e, menu, found)
        );
    }
    typed_call!(
        scene::FAMILY,
        0x004d_c540,
        scene::frame::assign_at_8(e, menu, node)
    );
    let value = typed_call!(magic::FAMILY, 0x0040_df90, magic::fields::return_zero_1(e));
    let holder = |e: &mut Engine| {
        typed_call!(
            ai_queries::FAMILY,
            0x007f_a950,
            ai_queries::queries::held_package(e, menu.addr())
        )
    };
    let current = Ptr::new(holder(e));
    typed_call!(
        nimain::FAMILY,
        0x00a5_b230,
        nimain::av_object::remove_property_discard(e, current, crate::word_as(value))
    );
    let block = allocate(e, 0x1c);
    let property = if block.is_null() {
        Ptr::NULL
    } else {
        typed_call!(
            cell_refs::FAMILY,
            0x0043_91c0,
            cell_refs::operations::ni_alpha_property_construct(e, block)
        )
    };
    let current = Ptr::new(holder(e));
    typed_call!(
        cell_refs::FAMILY,
        0x0043_9410,
        cell_refs::reference_lifecycle::ni_av_object_attach_property(e, current, property)
    );
}
fn add_preview_light(e: &mut Engine, menu: Ptr, node: Ptr, frame: u32) {
    let radius = light_radius(e, node.addr());
    let root = graph(e, 1);
    let existing = typed_call!(
        scene_node::FAMILY,
        0x00b5_ca70,
        scene_node::lists::add_all_lights_from_node(e, Ptr::new(root), node.addr(), radius)
    );
    if existing != 0 {
        return;
    }
    // JIP H03 extends the point light when the patch is installed.
    let size = if e.jip_patches() & engine_core::extend::jip_patches::INSTALLED != 0 {
        e.site(0x007f_d49f, &[]).unwrap_or(0xfc)
    } else {
        0xfc
    };
    let block = allocate(e, size);
    let light = if block.is_null() {
        Ptr::NULL
    } else {
        typed_call!(
            geometry::FAMILY,
            0x00a7_d670,
            geometry::nimain_objects::point_light_construct(e, block)
        )
    };
    e.vcall(node.addr(), 0xdc, &args![light, 1u32]);
    let green = e.global::<f32>(0x0104_f7c4);
    let ambient = typed_call!(
        leaf::FAMILY,
        0x0041_6870,
        leaf::point3_new(e, frame + 0xb0, 0.0f32, green, 0.0f32)
    );
    typed_call!(
        animation::FAMILY,
        0x0044_0460,
        animation::bone::set_translate(e, light, Ptr::new(ambient))
    );
    let k = e.global::<f32>(0x0101_6264);
    let diffuse = typed_call!(
        leaf::FAMILY,
        0x0041_6870,
        leaf::point3_new(e, frame + 0xa4, k, k, k)
    );
    typed_call!(
        game_update::FAMILY,
        0x004b_c2e0,
        game_update::cell_frame::light_set_color(e, light.addr(), diffuse)
    );
    let red = e.global::<f32>(0x0101_3974);
    let specular = typed_call!(
        leaf::FAMILY,
        0x0041_6870,
        leaf::point3_new(e, frame + 0x98, red, 0.0f32, 0.0f32)
    );
    typed_call!(
        forms::FAMILY,
        0x0050_dd50,
        forms::file_records::update_after_change(e, light, Ptr::new(specular))
    );
    typed_call!(
        forms::FAMILY,
        0x0050_dd20,
        forms::methods::update_after_change(e, light, 1.0f32)
    );
    update_data(e, frame + 0x11c);
    update(e, light.addr(), frame + 0x11c);
    let root = graph(e, 1);
    typed_call!(
        scene_node::FAMILY,
        0x00b5_c940,
        scene_node::lists::add_light(e, Ptr::new(root), light.addr(), 0u8)
    );
    typed_call!(
        FAMILY,
        0x007f_e560,
        super::menu_lighting::preview_light(e, menu)
    );
}

// Typed from 007fc970
pub fn initialize(e: &mut Engine, menu: Ptr) {
    e.with_stack(0x21c, |e, frame| {
        let frame = frame.addr();
        distortion(e, menu.addr());
        super::terminal::apply_system_color(e, menu, frame + 0x1a4);
        let node = preview_geometry(e, menu);
        let body = buttons(e, menu, node, frame);
        place_geometry(e, menu, node, frame);
        menu_camera(e, menu, frame);
        body_property(e, menu, node, body);
        add_preview_light(e, menu, node, frame);
        typed_call!(FAMILY, 0x007f_c150, super::rendered::initialize(e, menu));
    });
}
