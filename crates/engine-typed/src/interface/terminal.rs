//! Model, camera and screen setup for the rendered terminal.
use super::{
    components::{component_assign_pointer as assign, component_pointer as held},
    framed::component_setting_float_bits as setting,
    FAMILY,
};
use crate::{
    cell_refs, crt, culling, dispatch, extra_data, forms, game_update, magic, multibound, nimain,
    scene, scene_node, scripts, sky,
};
use engine_core::{
    extend::Hook,
    prelude::*,
    typed::leaf,
    x87::{x87_div, x87_load32, x87_m32, x87_mul, x87_quiet_bits as quiet, x87_store32},
};
const MODEL: u32 = 0x011d_b63c;
const WIDE: u32 = 0x011f_9426;

fn terminal_model(e: &mut Engine) -> Ptr {
    // SetTerminalModel can release the cached node and change the path to load.
    let replacement = if e.hook_users(Hook::SetTerminalModel) != 0 {
        e.site(0x007f_ef0b, &[])
    } else {
        None
    };
    if replacement.unwrap_or_else(|| held(e, MODEL)) != 0 {
        return Ptr::new(held(e, MODEL));
    }
    let path = e.global::<u32>(0x011a_0bb0);
    let loader = Ptr::new(e.global::<u32>(0x011c_3b3c));
    let model = typed_call!(
        cell_refs::FAMILY,
        0x0044_7080,
        cell_refs::model_requests::model_loader_load_file(
            e, loader, path, 0u32, 1u8, 0u32, 0u8, 0u8
        )
    );
    assign(e, MODEL, model.addr());
    typed_call!(
        forms::FAMILY,
        0x004b_7660,
        forms::impact_records::swap_platform_language_textures(e, model)
    );
    model
}

fn find_node(e: &mut Engine, model: Ptr, name: u32, local: Ptr) -> u32 {
    let key = typed_call!(
        cell_refs::FAMILY,
        0x0043_8170,
        cell_refs::methods::fixed_string_construct(e, local, name)
    );
    let node = e.vcall(model.addr(), 0x9c, &args![key]).u32();
    typed_call!(
        cell_refs::FAMILY,
        0x0043_81b0,
        cell_refs::operations::fixed_string_destruct(e, local)
    );
    node
}
fn first_child(e: &mut Engine, object: u32) -> u32 {
    let node = e.vcall(object, 0xc, &[]).u32();
    typed_call!(
        dispatch::FAMILY,
        0x0043_b4a0,
        dispatch::scene::child(e, Ptr::new(node), 0u32)
    )
    .addr()
}
fn update(e: &mut Engine, node: Ptr, data: u32) {
    typed_call!(
        game_update::FAMILY,
        0x0043_d410,
        game_update::frame::update_data_new(e, data, 0.0f32, 0u8, 0u8)
    );
    typed_call!(
        scene::FAMILY,
        0x00a5_9c60,
        scene::walk::update(e, node, data)
    );
}
fn rotate(e: &mut Engine, node: Ptr, matrix: Ptr) {
    typed_call!(
        cell_refs::FAMILY,
        0x0043_fa80,
        cell_refs::reference_lifecycle::modelloader_initialize_count(e, node, matrix)
    );
}
fn position_model(e: &mut Engine, model: Ptr, top: u32) {
    let turn = top - 0x58;
    let tilt = top - 0xf8;
    for matrix in [turn, tilt] {
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, matrix));
    }
    let angle = quiet(e.global::<u32>(0x0105_59cc));
    typed_call!(
        cell_refs::FAMILY,
        0x0043_f850,
        cell_refs::model_requests::ni_matrix3_make_y_rotation(
            e,
            Ptr::new(turn),
            f32::from_bits(angle)
        )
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
    let rotation = typed_call!(
        dispatch::FAMILY,
        0x0043_f8d0,
        dispatch::math::multiply(e, Ptr::new(tilt), Ptr::new(top - 0x128), Ptr::new(turn))
    );
    rotate(e, model, rotation.cast());
    let mut x = setting(e, 0x011d_b65c);
    if typed_call!(FAMILY, 0x0070_7b50, super::interface_cpp_p2::fn_00707b50(e)) == 0
        && e.mem.u8(WIDE) == 0
    {
        x = x87_store32(x87_mul(x87_load32(x), e.global::<f64>(0x0101_de30)));
    }
    let z = setting(e, 0x011d_b62c);
    let y = setting(e, 0x011d_b614);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004b_c1f0,
        crate::forms::run_004baf10::fn_004bc1f0(
            e,
            crate::word_as(model),
            crate::word_as(quiet(x)),
            crate::word_as(y),
            crate::word_as(z)
        )
    );
    update(e, model, top - 0x24);
}
fn projection(e: &mut Engine, camera: Ptr, frustum: u32) {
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
    let far = e.vcall(world, 0x100, &[]).f64();
    e.mem.set_u32(frustum + 20, x87_store32(far));
    let near = setting(e, 0x0120_3144);
    e.mem.set_u32(frustum + 16, near);
    let ratio = x87_store32(x87_div(x87_load32(e.mem.u32(frustum + 20)), x87_m32(near)));
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x0050_7700,
        crate::forms::unplaced_a_004::set_float_fc(
            e,
            crate::word_as(camera),
            crate::word_as(quiet(ratio))
        )
    );
    let height = if e.mem.u8(WIDE) != 0 {
        e.global::<i32>(0x011f_9434)
    } else {
        typed_call!(
            cell_refs::FAMILY,
            0x004d_c200,
            cell_refs::fields::renderer_read_render_height(e)
        )
    };
    let width = typed_call!(
        cell_refs::FAMILY,
        0x004d_c1f0,
        cell_refs::fields::renderer_read_render_width(e)
    );
    let aspect = x87_store32(x87_div(f64::from(height), f64::from(width)));
    let scale = quiet(e.global::<u32>(0x0101_6264));
    let degrees = setting(e, 0x0120_3150);
    let radians = x87_mul(x87_load32(degrees), e.global::<f64>(0x0102_3128));
    let factor = setting(e, 0x011d_b5ec);
    let angle = quiet(x87_store32(x87_mul(x87_load32(factor), radians)));
    // Each edge samples the function separately, in left, right, bottom, top order.
    for offset in [0, 4, 12, 8] {
        let side = typed_call!(
        forms::FAMILY,0x0057_dd70,
        forms::fallout_shared::sqrt_estimate(e,crate::word_as(angle)); registers angle
        )
        .f64();
        let signed = if offset == 0 || offset == 12 {
            -side
        } else {
            side
        };
        let size = if offset >= 8 {
            x87_mul(signed, x87_m32(aspect))
        } else {
            signed
        };
        e.mem
            .set_u32(frustum + offset, x87_store32(x87_mul(size, x87_m32(scale))));
    }
    e.mem.set_u8(frustum + 24, 0);
    typed_call!(
        culling::FAMILY,
        0x00a6_faf0,
        culling::camera::set_view_frustum(e, camera, Ptr::new(frustum))
    );
}
fn allocate(e: &mut Engine, bytes: u32) -> Ptr {
    Ptr::new(typed_call!(
        crt::FAMILY,
        0x00aa_13e0,
        crt::ni_file::allocate(e, bytes)
    ))
}
pub(super) fn make_camera(e: &mut Engine, viewport: u32, axes: u32) -> Ptr {
    let memory = allocate(e, 0x114);
    let camera = if memory.is_null() {
        Ptr::NULL
    } else {
        typed_call!(
            culling::FAMILY,
            0x00a7_12f0,
            culling::camera::camera_new(e, memory)
        )
    };
    typed_call!(
        extra_data::FAMILY,
        0x0041_4430,
        extra_data::records::color_new(e, viewport, 0.0f32, 1.0f32, 1.0f32, 0.0f32)
    );
    typed_call!(
        scene::FAMILY,
        0x0071_2e60,
        scene::frame::set_viewport(e, camera, Ptr::new(viewport))
    );
    let rows = Ptr::new(axes);
    typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, rows));
    for (index, x, y, z) in [
        (0u32, 0.0, 0.0, 1.0),
        (1, 1.0, 0.0, 0.0),
        (2, 0.0, 1.0, 0.0),
    ] {
        typed_call!(
            FAMILY,
            0x0071_33b0,
            super::components::interfacemanager_initialize_stride(e, rows, index, x, y, z)
        );
    }
    rotate(e, camera, Ptr::new(0x011a_9448));
    typed_call!(
        FAMILY,
        0x0073_3fd0,
        super::blackjack_menu::fn_00733fd0(e, camera, 1.0f32)
    );
    camera
}
fn camera(e: &mut Engine, top: u32) -> Ptr {
    let camera = make_camera(e, top - 0x34, top - 0xa4);
    projection(e, camera, top - 0xc4);
    update(e, camera, top - 0x18);
    camera
}
fn prepare_screen(e: &mut Engine, menu: Ptr, model: Ptr, geometry: u32, camera: Ptr) {
    typed_call!(
        FAMILY,
        0x007f_c2d0,
        super::control::fo_rendered_menu_prepare_geometry(e, menu, geometry)
    );
    typed_call!(
        dispatch::FAMILY,
        0x007f_9010,
        dispatch::forward::ni_pointer_forward_to_member_pointer_assign(e, menu, geometry)
    );
    typed_call!(
        scene::FAMILY,
        0x004d_c540,
        scene::frame::assign_at_8(e, menu, model)
    );
    let kind = typed_call!(magic::FAMILY, 0x0040_df90, magic::fields::return_zero_1(e));
    typed_call!(
        nimain::FAMILY,
        0x00a5_b230,
        nimain::av_object::remove_property_discard(e, Ptr::new(geometry), crate::word_as(kind))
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
    typed_call!(
        cell_refs::FAMILY,
        0x0043_9410,
        cell_refs::reference_lifecycle::ni_av_object_attach_property(
            e,
            Ptr::new(geometry),
            property
        )
    );
    typed_call!(
        FAMILY,
        0x007f_d620,
        super::components::forenderedmenuracesex_invoke_offset(e, menu, camera.addr())
    );
    typed_call!(FAMILY, 0x007f_c150, super::rendered::initialize(e, menu));
}
fn root(e: &mut Engine, menu: Ptr) -> u32 {
    typed_call!(
        sky::FAMILY,
        0x0063_d040,
        sky::state::word_at_14(e, menu.addr())
    )
}
fn position_root(e: &mut Engine, menu: Ptr) {
    let node = Ptr::new(root(e, menu));
    let position = typed_call!(
        cell_refs::FAMILY,
        0x0043_c490,
        cell_refs::fields::modelloader_member_address_at_58(e, node)
    );
    for offset in [0, 4, 8] {
        let word = e.mem.u32(position.addr() + offset);
        e.mem.set_u32(menu.addr() + 0xd8 + offset, word);
    }
    let x = quiet(e.global::<u32>(0x0107_8bb0));
    let node = root(e, menu);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004b_c1f0,
        crate::forms::run_004baf10::fn_004bc1f0(
            e,
            crate::word_as(node),
            crate::word_as(x),
            crate::word_as(0u32),
            crate::word_as(0u32)
        )
    );
}
fn finish_screen(e: &mut Engine, menu: Ptr, model: Ptr, color: u32) {
    let bound = typed_call!(leaf::FAMILY, 0x0043_d450, leaf::world_bound(e, model));
    let radius = typed_call!(
        scripts::FAMILY,
        0x0084_d030,
        scripts::run::float_at_c(e, Ptr::new(bound))
    );
    let reach = x87_store32(x87_mul(radius, e.global::<f64>(0x0102_1928)));
    let scene = typed_call!(
        multibound::FAMILY,
        0x0045_0b80,
        multibound::getters::shadow_scene_node(e, 1u32)
    );
    let count = typed_call!(
        scene_node::FAMILY,
        0x00b5_ca70,
        scene_node::lists::add_all_lights_from_node(
            e,
            Ptr::new(scene),
            model.addr(),
            f32::from_bits(quiet(reach))
        )
    );
    if count == 0 {
        typed_call!(
            FAMILY,
            0x007f_f960,
            super::menu_lighting::terminal_light(e, menu)
        );
    }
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
    let fade = Ptr::new(held(e, MODEL));
    typed_call!(
        culling::FAMILY,
        0x00b4_dec0,
        culling::fade::set_lod_type(e, fade, 8u32)
    );
    apply_system_color(e, menu, color);
}
pub(super) fn apply_system_color(e: &mut Engine, menu: Ptr, color: u32) {
    typed_call!(
        extra_data::FAMILY,
        0x0041_4430,
        extra_data::records::color_new(e, color, 0.0f32, 0.0f32, 0.0f32, 0.0f32)
    );
    let manager = typed_call!(
        FAMILY,
        0x0071_8b60,
        super::operations::system_color_manager_get_instance(e)
    );
    if typed_call!(
        FAMILY,
        0x0071_9060,
        super::operations::system_color_manager_get_color(e, manager, 3u32, Ptr::new(color))
    ) {
        typed_call!(
            FAMILY,
            0x007f_7fb0,
            super::menu_navigation::fopipboymanager_initialize_tint_color(e, menu, color)
        );
    }
}

// Typed from 007feeb0
pub fn initialize(e: &mut Engine, menu: Ptr) {
    let value = setting(e, 0x011d_b674);
    typed_call!(
        FAMILY,
        0x007f_9050,
        super::methods::fopipboymanager_initialize_b_do_scanlines(e, menu, 1u8, value)
    );
    e.with_stack(0x180, |e, frame| {
        let top = frame.addr() + 0x180;
        let model = terminal_model(e);
        let screen = find_node(e, model, 0x0107_8bc0, Ptr::new(top - 0x100));
        let mut geometry = e.vcall(screen, 0x18, &[]).u32();
        if geometry == 0 {
            let child = first_child(e, screen);
            geometry = e.vcall(child, 0x18, &[]).u32();
        }
        let button = find_node(e, model, 0x0107_8bb4, Ptr::new(top - 0x104));
        let exit = if e.vcall(button, 0x18, &[]).u32() != 0 {
            button
        } else {
            first_child(e, button)
        };
        assign(e, menu.addr() + 0xe4, exit);
        position_model(e, model, top);
        let view = camera(e, top);
        prepare_screen(e, menu, model, geometry, view);
        position_root(e, menu);
        finish_screen(e, menu, model, top - 0x80);
    });
    e.mem.set_f32(menu.addr() + 0xe8, 1.0);
}
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![entry!(0x007f_eeb0, initialize(Ptr))]
}
