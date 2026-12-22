//! Render a menu to a supplied texture or a temporary texture from the pool.
use super::{
    components::{component_assign_pointer, component_pointer},
    rendered, FAMILY,
};
use crate::{
    ai, ai_queries, animation, cell_refs, culling, dispatch, draw, extra_data, forms, game_update,
    multibound, scene, shader,
};
use engine_core::{prelude::*, typed::leaf, x87::x87_quiet_bits};

fn cull(e: &mut Engine, node: u32, hidden: u8) {
    typed_call!(
        scene::FAMILY,
        0x0045_0f90,
        scene::trees::set_app_culled(e, Ptr::new(node), hidden)
    );
}

fn hidden(e: &mut Engine, node: u32) -> u8 {
    typed_call!(
        forms::FAMILY,
        0x0045_6610,
        forms::unplaced_members::flag_bit_0(e, node); registers node
    )
    .u8()
}

fn menu_node(e: &mut Engine, menu: u32) -> u32 {
    typed_call!(
        scene::FAMILY,
        0x0056_c7f0,
        scene::helpers::held_at_2c(e, Ptr::new(menu))
    )
}

fn tile_node(e: &mut Engine, owner: u32) -> u32 {
    let tile = typed_call!(
        dispatch::FAMILY,
        0x00a0_3d40,
        dispatch::tile_graph::get_menu_tile(e, Ptr::new(owner))
    );
    menu_node(e, tile.addr())
}

fn toggle_interface(e: &mut Engine, interface: Ptr, hidden: u8) {
    if typed_call!(
        forms::FAMILY,
        0x0064_4640,
        forms::fields::combatformulas_read_i8_at_7c(e, interface)
    ) != 0
    {
        let node = typed_call!(
            forms::FAMILY,
            0x005e_3fc0,
            forms::run_005e::impact_set_id(e, interface)
        );
        cull(e, node, hidden);
    }
}

fn toggle_root(e: &mut Engine, menu: Ptr, hidden: u8) {
    let pipboy = typed_call!(
        FAMILY,
        0x0070_5990,
        super::interface_cpp::interface_get_pipboy(e)
    );
    if menu.addr() != pipboy {
        let root = component_pointer(e, menu.addr() + 0x14);
        cull(e, root, hidden);
    }
}

struct Visibility {
    menu: u32,
    menu_hidden: u8,
    debug: u32,
    debug_hidden: u8,
    owner: u32,
    tile_hidden: u8,
}

impl Visibility {
    fn hide(e: &mut Engine, interface: Ptr) -> Self {
        let menu = typed_call!(leaf::FAMILY, 0x0045_cd60, leaf::word_at_28(e, interface));
        let menu_hidden = if menu == 0 {
            0
        } else {
            let node = menu_node(e, menu);
            let saved = hidden(e, node);
            let node = menu_node(e, menu);
            cull(e, node, 1);
            saved
        };
        let debug = typed_call!(
            FAMILY,
            0x0070_6d10,
            super::interface_cpp_p2::interface_get_debug_text_root(e)
        );
        let debug_hidden = if debug == 0 {
            0
        } else {
            let saved = hidden(e, debug);
            cull(e, debug, 1);
            saved
        };
        let list = e.global::<u32>(0x011d_96c0);
        let owner = typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, list));
        let node = tile_node(e, owner);
        let tile_hidden = hidden(e, node);
        let node = tile_node(e, owner);
        cull(e, node, 1);
        Self {
            menu,
            menu_hidden,
            debug,
            debug_hidden,
            owner,
            tile_hidden,
        }
    }

    fn restore(self, e: &mut Engine) {
        let node = tile_node(e, self.owner);
        cull(e, node, self.tile_hidden);
        if self.menu != 0 {
            let node = menu_node(e, self.menu);
            cull(e, node, self.menu_hidden);
        }
        if self.debug != 0 {
            cull(e, self.debug, self.debug_hidden);
        }
    }
}

fn camera(e: &mut Engine, scene: Ptr) -> u32 {
    typed_call!(
        multibound::FAMILY,
        0x0066_29f0,
        multibound::getters::multibound_of(e, scene)
    )
}

fn render_scene(e: &mut Engine, menu: Ptr, scene: Ptr, culler: Ptr) {
    toggle_root(e, menu, 0);
    typed_call!(FAMILY, 0x007f_c790, rendered::hide_overlays(e, menu); inline);
    engine_core::typed_call!(
        crate::culling::FAMILY,
        0x00c4_f270,
        crate::culling::bscullingprocess::fn_00c4f270(
            e,
            crate::word_as(culler),
            crate::word_as(1u32)
        )
    );
    let root = component_pointer(e, menu.addr() + 0x14);
    let view = camera(e, scene);
    typed_call!(
        shader::FAMILY,
        0x00b6_bee0,
        shader::shader_util::accumulate_scene(e, view, root, culler)
    );
    let held = component_pointer(e, menu.addr() + 0xd4);
    let view = camera(e, scene);
    typed_call!(
        draw::FAMILY,
        0x00b6_c0d0,
        draw::drivers::scene_draw(e, view, Ptr::new(held)); words view, held; unused 0u32
    );
    engine_core::typed_call!(
        crate::culling::FAMILY,
        0x00c4_f2d0,
        crate::culling::bscullingprocess::fn_00c4f2d0(e, crate::word_as(culler))
    );
    typed_call!(FAMILY, 0x007f_c8d0, rendered::restore_overlays(e, menu); inline);
    typed_call!(
        scene::FAMILY,
        0x004a_0fd0,
        scene::frame::set_accumulator(e, culler, Ptr::NULL)
    );
    toggle_root(e, menu, 1);
}

pub(super) fn renderer(e: &mut Engine) -> u32 {
    typed_call!(
        cell_refs::FAMILY,
        0x0043_c4b0,
        cell_refs::fields::model_loader_renderer(e)
    )
}

pub(super) fn texture_pool(e: &mut Engine) -> Ptr {
    Ptr::new(typed_call!(
        cell_refs::FAMILY,
        0x004a_0ea0,
        cell_refs::fields::bgsdecalmanager_read_texture_manager(e)
    ))
}

fn set_target(e: &mut Engine, target: Ptr, texture: u32, view: u32, flags: u32, clear: u32) {
    typed_call!(
        animation::FAMILY,
        0x0063_3c90,
        animation::queued::pointer_init(e, target, Ptr::NULL)
    );
    let texture = if texture == 0 {
        let renderer = renderer(e);
        let pool = texture_pool(e);
        typed_call!(
            shader::FAMILY,
            0x00b6_e110,
            shader::texture_lists::by_kind(e, pool, renderer, 0x31u32, 0u32, 0u32, 0u32)
        )
    } else {
        texture
    };
    component_assign_pointer(e, target.addr(), texture);
    if typed_call!(
        cell_refs::FAMILY,
        0x004e_9510,
        cell_refs::methods::teswater_test_render_global_object(e)
    ) {
        let rendered = Ptr::new(component_pointer(e, target.addr()));
        let group = typed_call!(
            scene::FAMILY,
            0x00b6_b260,
            scene::frame::render_target_group(e, rendered)
        );
        typed_call!(
            shader::FAMILY,
            0x00b6_b8d0,
            shader::render_targets::begin_default(e, flags, group)
        );
        typed_call!(
            extra_data::FAMILY,
            0x0041_4430,
            extra_data::records::color_new(e, clear, 0.0f32, 1.0f32, 1.0f32, 0.0f32)
        );
        typed_call!(
            scene::FAMILY,
            0x0071_2e60,
            scene::frame::set_viewport(e, Ptr::new(view), Ptr::new(clear))
        );
    }
}

fn set_frustum(e: &mut Engine, view: u32, frustum: u32) {
    typed_call!(
        culling::FAMILY,
        0x00a6_faf0,
        culling::camera::set_view_frustum(e, Ptr::new(view), Ptr::new(frustum))
    );
}

fn orthographic(e: &mut Engine, view: u32, working: u32, saved: u32) {
    let current = typed_call!(
        draw::FAMILY,
        0x0045_bbe0,
        draw::packet::camera_port(e, view)
    );
    for (from, to) in [(current, working), (working, saved)] {
        for offset in (0..28).step_by(4) {
            let word = e.mem.u32(from + offset);
            e.mem.set_u32(to + offset, word);
        }
    }
    // Preserve the padding bytes in the last word of the original frustum.
    e.mem.set_u8(working + 0x18, 1);
    e.mem.set_u32(working, 0);
    for (offset, global) in [(4, 0x0106_ec38), (8, 0x0106_f2dc)] {
        let limit = x87_quiet_bits(e.global::<u32>(global));
        e.mem.set_u32(working + offset, limit);
    }
    e.mem.set_u32(working + 0xc, 0);
    e.mem.set_u32(working + 0x10, 0);
    let far = x87_quiet_bits(e.global::<u32>(0x0102_2958));
    e.mem.set_u32(working + 0x14, far);
    set_frustum(e, view, working);
}

// Typed from 007fba00
pub fn draw_menu(e: &mut Engine, menu: Ptr, first: u32, second: u32, texture: u32) {
    if e.mem.u8(menu.addr() + 0x28) == 0 || component_pointer(e, menu.addr() + 0x14) == 0 {
        return;
    }
    engine_core::native_draw::pass(e, engine_core::native_draw::Pass::Menu, |e| {
        e.with_stack(0xa0, |e, frame| {
            let saved_color = frame.addr() + 0x20;
            let target = Ptr::new(frame.addr() + 0x30);
            let saved_frustum = frame.addr() + 0x34;
            let renderer = renderer(e);
            let interface = Ptr::new(typed_call!(
                game_update::FAMILY,
                0x004b_7210,
                game_update::readers::interface_manager_singleton(e)
            ));
            toggle_interface(e, interface, 1);
            let scene = Ptr::new(typed_call!(
                ai_queries::FAMILY,
                0x007f_a950,
                ai_queries::queries::held_package(e, interface.addr())
            ));
            let culler = typed_call!(
                ai::FAMILY,
                0x008d_80e0,
                ai::operations::dialogue_package_get_target_of_conversation(e, scene)
            );
            let accumulator = Ptr::new(component_pointer(e, menu.addr() + 0xd4));
            typed_call!(
                scene::FAMILY,
                0x004a_0fd0,
                scene::frame::set_accumulator(e, culler, accumulator)
            );
            typed_call!(
                extra_data::FAMILY,
                0x0041_4430,
                extra_data::records::color_new(e, saved_color, 0.0f32, 0.0f32, 0.0f32, 0.0f32)
            );
            e.vcall(renderer, 0xb4, &args![saved_color]);
            e.vcall(renderer, 0xac, &args![menu.addr() + 0xa8]);
            let view = camera(e, scene);
            set_target(e, target, texture, view, second, frame.addr() + 0x10);
            orthographic(e, view, frame.addr() + 0x78, saved_frustum);
            typed_call!(
                draw::FAMILY,
                0x004e_9bb0,
                draw::packet::hand_camera(e, renderer, view)
            );
            let visibility = Visibility::hide(e, interface);
            render_scene(e, menu, scene, culler);
            visibility.restore(e);
            typed_call!(
                shader::FAMILY,
                0x00b6_b790,
                shader::render_targets::leave_mode(e)
            );
            let rendered = component_pointer(e, target.addr());
            e.vcall(menu.addr(), 0x50, &args![rendered, first, second]);
            if texture == 0 {
                let rendered = Ptr::new(component_pointer(e, target.addr()));
                let pool = texture_pool(e);
                typed_call!(
                    shader::FAMILY,
                    0x00b6_da10,
                    shader::texture_pool::give_back(e, pool, rendered)
                );
            }
            e.vcall(renderer, 0xac, &args![saved_color]);
            set_frustum(e, view, saved_frustum);
            if e.mem.u8(menu.addr() + 0x2a) != 0 {
                let object = typed_call!(
                    game_update::FAMILY,
                    0x004e_3270,
                    game_update::image_space::image_space_manager(e)
                );
                typed_call!(
                    FAMILY,
                    0x007f_beb0,
                    super::lifecycle::ni_pointer_update_pointer_set(e, object, 0u8, 0u32)
                );
            }
            e.vcall(menu.addr(), 0x10, &[]);
            toggle_interface(e, interface, 0);
            typed_call!(
                dispatch::FAMILY,
                0x0045_cec0,
                dispatch::refs::release_held(e, target)
            );
        });
    });
}

pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![entry!(0x007f_ba00, draw_menu(Ptr, u32, u32, u32))]
}
