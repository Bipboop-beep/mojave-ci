//! Character preview menu controls.
use super::{components::component_pointer as pointer, pipboy::CursorPick, FAMILY};
use crate::{ai, dispatch, game_update};
use engine_core::prelude::*;

fn report_button(e: &mut Engine, menu: Ptr, index: u32, handle: u32) {
    let audio = typed_call!(
        game_update::FAMILY,
        0x0045_3a70,
        game_update::readers::audio(e)
    );
    let sound = e
        .call(0x00ad_7550, &args![audio, handle, 0x0106_f060u32, 0x121u32])
        .u32();
    engine_core::typed_call!(
        crate::bs_audio::FAMILY,
        0x00ad_8830,
        crate::bs_audio::handle::play(e, crate::word_as(sound), crate::word_as(0u32))
    );
    typed_call!(
        dispatch::FAMILY,
        0x0048_3710,
        dispatch::refs::nothing_1(e, handle)
    );
    let owner = typed_call!(
        ai::FAMILY,
        0x0096_11e0,
        ai::actor_frame::word_at_18(e, menu)
    );
    let tile_menu = typed_call!(
        dispatch::FAMILY,
        0x00a0_3c90,
        dispatch::tile_graph::get_menu(e, Ptr::new(owner))
    );
    typed_call!(
        dispatch::FAMILY,
        0x007f_e910,
        dispatch::forward::forenderedmenuracesex_forward(e, tile_menu, index)
    );
}

fn pick_button(e: &mut Engine, menu: Ptr, interface: Ptr) -> bool {
    let button = |index: u32| menu.addr() + 0xd8 + 4 * index;
    if !(0..4).all(|i| pointer(e, button(i)) != 0 && pointer(e, button(i) + 0x10) != 0) {
        return false;
    }
    e.with_stack(0x8c, |e, frame| {
        let ray = CursorPick::new(e, interface, frame.addr() + 0x3c);
        ray.configure(e, 0);
        let found = (0..4).find(|&index| {
            let object = pointer(e, button(index));
            ray.target(e, object);
            !ray.first_hit_with(e, |e| {
                Ptr::new(typed_call!(
                    ai::FAMILY,
                    0x008b_6200,
                    ai::actor_limbs::part_path(e, menu)
                ))
            })
            .is_null()
        });
        if let Some(index) = found {
            report_button(e, menu, index, frame.addr() + 0x14);
        }
        ray.release(e);
        found.is_some()
    })
}

// Typed from 007fe6c0
pub fn click(e: &mut Engine, menu: Ptr, flag: u8, u: u32, v: u32) -> u8 {
    let interface = Ptr::new(typed_call!(
        game_update::FAMILY,
        0x004b_7210,
        game_update::readers::interface_manager_singleton(e)
    ));
    if flag != 0 && pick_button(e, menu, interface) {
        return 1;
    }
    let flag = u32::from(flag);
    typed_call!(
 FAMILY,0x007f_b790,
 super::menu_navigation::forenderedmenu_test_set_app_culled(e,menu,flag,u,v); registers menu,flag,u,v
 ).u8()
}
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x007f_e1f0, draw_preview(Ptr, u32, u32, u32)),
        entry!(0x007f_e6c0,click(Ptr,u8,u32,u32)->u8),
    ]
}

use super::{
    components::component_assign_pointer as assign,
    menu_draw::{renderer, texture_pool},
};
use crate::{animation, cell_refs, draw, extra_data, forms, multibound, scene, shader};

fn hold(e: &mut Engine, slot: Ptr, value: u32) {
    typed_call!(
        animation::FAMILY,
        0x0063_3c90,
        animation::queued::pointer_init(e, slot, Ptr::new(value))
    );
}
fn release(e: &mut Engine, slot: Ptr) {
    typed_call!(
        dispatch::FAMILY,
        0x0045_cec0,
        dispatch::refs::release_held(e, slot)
    );
}
fn clear_background(e: &mut Engine, menu: Ptr, device: u32, base: u32) {
    let saved = base + 0x18;
    let background = base + 0x28;
    for dest in [saved, background] {
        typed_call!(
            extra_data::FAMILY,
            0x0041_4430,
            extra_data::records::color_new(e, dest, 0.0f32, 0.0f32, 0.0f32, 0.0f32)
        );
    }
    let current = typed_call!(
        forms::FAMILY,
        0x0050_3650,
        forms::fields::tesammo_member_address_at_a8(e, menu)
    );
    let copy = |e: &mut Engine, src: u32| {
        for offset in [0, 4, 8, 12] {
            let word = e.mem.u32(src + offset);
            e.mem.set_u32(background + offset, word);
        }
    };
    copy(e, current.addr());
    e.mem.set_f32(background + 12, 1.0);
    // The preview always overrides the menu colour before changing the renderer.
    let [red, green, blue] = [0x0105_559c, 0x0107_8a60, 0x0107_8a64].map(|at| e.global::<f32>(at));
    let fixed = typed_call!(
        extra_data::FAMILY,
        0x0041_4430,
        extra_data::records::color_new(e, base + 8, red, green, blue, 1.0f32)
    );
    copy(e, fixed);
    e.vcall(device, 0xb4, &args![saved]);
    e.vcall(device, 0xac, &args![background]);
}
fn draw_player(e: &mut Engine, menu: Ptr, culler: Ptr, held: Ptr) {
    typed_call!(
        cell_refs::FAMILY,
        0x004a_0eb0,
        cell_refs::lifecycle::culling_process_construct(e, culler, 0u32)
    );
    let interface = typed_call!(
        game_update::FAMILY,
        0x004b_7210,
        game_update::readers::interface_manager_singleton(e)
    );
    let accumulator = typed_call!(
        FAMILY,
        0x007f_d640,
        super::operations::ni_pointer_get_offset(e, Ptr::new(interface))
    );
    hold(e, held, accumulator);
    let accumulator = Ptr::new(pointer(e, held.addr()));
    typed_call!(
        scene::FAMILY,
        0x004a_0fd0,
        scene::frame::set_accumulator(e, culler, accumulator)
    );
    engine_core::typed_call!(
        crate::culling::FAMILY,
        0x00c4_f270,
        crate::culling::bscullingprocess::fn_00c4f270(
            e,
            crate::word_as(culler),
            crate::word_as(1u32)
        )
    );
    let root = typed_call!(
        multibound::FAMILY,
        0x0045_0b80,
        multibound::getters::shadow_scene_node(e, 3u32)
    );
    let camera = pointer(e, menu.addr() + 0x104);
    typed_call!(
        shader::FAMILY,
        0x00b6_bee0,
        shader::shader_util::accumulate_scene(e, camera, root, culler)
    );
    let accumulator = pointer(e, held.addr());
    let camera = pointer(e, menu.addr() + 0x104);
    typed_call!(
     draw::FAMILY,0x00b6_c0d0,
     draw::drivers::scene_draw(e,camera,Ptr::new(accumulator)); words camera,accumulator; unused 0u32
    );
    engine_core::typed_call!(
        crate::culling::FAMILY,
        0x00c4_f2d0,
        crate::culling::bscullingprocess::fn_00c4f2d0(e, crate::word_as(culler))
    );
    typed_call!(
        scene::FAMILY,
        0x004a_0fd0,
        scene::frame::set_accumulator(e, culler, Ptr::NULL)
    );
    assign(e, held.addr(), 0);
    typed_call!(
        shader::FAMILY,
        0x00b6_b790,
        shader::render_targets::leave_mode(e)
    );
}

// Typed from 007fe1f0
pub fn draw_preview(e: &mut Engine, menu: Ptr, argument: u32, _unused_1: u32, _unused_2: u32) {
    engine_core::native_draw::pass(e, engine_core::native_draw::Pass::Menu, |e| {
        e.with_stack(0x120, |e, frame| {
            let device = renderer(e);
            let source = renderer(e);
            let pool = texture_pool(e);
            let target = typed_call!(
                shader::FAMILY,
                0x00b6_e110,
                shader::texture_lists::by_kind(e, pool, source, 0x30u32, 0u32, 0u32, 0u32)
            );
            let texture = Ptr::new(frame.addr() + 0x40);
            let culler = Ptr::new(frame.addr() + 0x44);
            let held = Ptr::new(frame.addr() + 0x38);
            hold(e, texture, target);
            clear_background(e, menu, device, frame.addr());
            let target = Ptr::new(pointer(e, texture.addr()));
            let group = typed_call!(
                scene::FAMILY,
                0x00b6_b260,
                scene::frame::render_target_group(e, target)
            );
            typed_call!(
                shader::FAMILY,
                0x00b6_b8d0,
                shader::render_targets::begin_default(e, 7u32, group)
            );
            draw_player(e, menu, culler, held);
            let target = pointer(e, texture.addr());
            typed_call!(
                FAMILY,
                0x007f_ba00,
                super::menu_draw::draw_menu(e, menu, argument, 0u32, target)
            );
            let target = Ptr::new(pointer(e, texture.addr()));
            let pool = texture_pool(e);
            typed_call!(
                shader::FAMILY,
                0x00b6_da10,
                shader::texture_pool::give_back(e, pool, target)
            );
            assign(e, texture.addr(), 0);
            release(e, held);
            typed_call!(
                scene::FAMILY,
                0x004a_0f60,
                scene::frame::culling_process_destruct(e, culler)
            );
            release(e, texture);
        });
    });
}
