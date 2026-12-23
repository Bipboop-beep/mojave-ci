//! Lighting shared by the Pip-Boy, character preview and terminal menus.
use super::{framed::component_setting_float_bits as setting, methods, rendered, FAMILY};
use crate::{ai, dispatch, forms, game_update, multibound, pathing, scene};
use engine_core::{prelude::*, typed::leaf};

fn menu_light(e: &mut Engine, menu: Ptr) -> Option<Ptr> {
    let graph = typed_call!(
        multibound::FAMILY,
        0x0045_0b80,
        multibound::getters::shadow_scene_node(e, 1u32)
    );
    if !typed_call!(
        FAMILY,
        0x007f_c400,
        rendered::create_menu_light(e, menu, 0x0107_8210u32, Ptr::new(graph))
    ) {
        e.call(0x005b_5e40, &args![0x0107_8a68u32]);
        return None;
    }
    let light = typed_call!(
        dispatch::FAMILY,
        0x0068_38b0,
        dispatch::scene::collision_word(e, menu)
    );
    (light != 0).then_some(Ptr::new(light))
}

pub(super) fn clear_ambient(e: &mut Engine, light: Ptr, first: u32) {
    let ambient = typed_call!(
        leaf::FAMILY,
        0x0041_6870,
        leaf::point3_new(e, first, 0.0f32, 0.0f32, 0.0f32)
    );
    typed_call!(
        game_update::FAMILY,
        0x004b_c2e0,
        game_update::cell_frame::light_set_color(e, light.addr(), ambient)
    );
}
pub(super) fn reset_light(e: &mut Engine, light: Ptr, second: u32) {
    let diffuse = typed_call!(
        leaf::FAMILY,
        0x0041_6870,
        leaf::point3_new(e, second, 0.0f32, 0.0f32, 0.0f32)
    );
    typed_call!(
        forms::FAMILY,
        0x004b_c280,
        forms::record_values::update_offset(e, light, Ptr::new(diffuse))
    );
    typed_call!(
        forms::FAMILY,
        0x0050_c630,
        forms::components::update_argument(e, light, 0.0f32)
    );
    typed_call!(
        forms::FAMILY,
        0x0050_c660,
        forms::components::update_argument_2(e, light, 0.0f32)
    );
    typed_call!(
        forms::FAMILY,
        0x0050_c690,
        forms::components::update_argument_3(e, light, 0.0f32)
    );
    typed_call!(
        forms::FAMILY,
        0x0050_dd20,
        forms::methods::update_after_change(e, light, 1.0f32)
    );
}
pub(super) fn set_range(e: &mut Engine, light: Ptr, attenuation: u32, range: u32) {
    let at = typed_call!(
        leaf::FAMILY,
        0x0041_6870,
        leaf::point3_new(e, attenuation, range, 0.0f32, 0.0f32)
    );
    typed_call!(
        forms::FAMILY,
        0x0050_dd50,
        forms::file_records::update_after_change(e, light, Ptr::new(at))
    );
}
pub(super) fn set_intensity(e: &mut Engine, menu: Ptr, value: f32) {
    typed_call!(
        ai::FAMILY,
        0x0096_5580,
        ai::playercharacter_p3::fn_00965580(e, menu, value)
    );
    typed_call!(
        FAMILY,
        0x007f_99b0,
        methods::fopipboymanager_set_f_screen_light_flicker_intensity(e, menu, 1.0f32.to_bits())
    );
}
fn refresh(e: &mut Engine, light: Ptr, data: u32) {
    typed_call!(
        game_update::FAMILY,
        0x0043_d410,
        game_update::frame::update_data_new(e, data, 0.0f32, 0u8, 0u8)
    );
    typed_call!(
        scene::FAMILY,
        0x00a5_9c60,
        scene::walk::update(e, light, data)
    );
}
fn screen_color(e: &mut Engine, color: u32, [red, green, blue]: [u32; 3]) -> u32 {
    typed_call!(
        leaf::FAMILY,
        0x0041_6870,
        leaf::point3_new(e, color, red, green, blue)
    )
}
// Typed from 007fe560
pub fn preview_light(e: &mut Engine, menu: Ptr) {
    e.with_stack(0x44, |e, frame| {
        let Some(light) = menu_light(e, menu) else {
            return;
        };
        let base = frame.addr();
        clear_ambient(e, light, base + 0x1c);
        reset_light(e, light, base + 0x10);
        let level = e.global::<u32>(0x0101_7b78);
        set_range(e, light, base + 4, level);
        let white = screen_color(e, base + 0x28, [1.0f32.to_bits(); 3]);
        typed_call!(
            pathing::FAMILY,
            0x006b_0570,
            pathing::smoother_pov::set_node_point(e, menu, Ptr::new(white))
        );
        set_intensity(e, menu, 1.0);
        refresh(e, light, base + 0x34);
    });
}
// Typed from 007ff960
pub fn terminal_light(e: &mut Engine, menu: Ptr) {
    let Some(light) = menu_light(e, menu) else {
        return;
    };
    e.with_stack(0x30, |e, frame| {
        let base = frame.addr();
        reset_light(e, light, base);
        let range = setting(e, 0x011d_b644);
        set_range(e, light, base + 0xc, range);
        let blue = setting(e, 0x011d_b5f8);
        let green = setting(e, 0x011d_b668);
        let red = setting(e, 0x011d_b608);
        let color = base + 0x18;
        screen_color(e, color, [red, green, blue]);
        typed_call!(
            pathing::FAMILY,
            0x006b_0570,
            pathing::smoother_pov::set_node_point(e, menu, Ptr::new(color))
        );
        let intensity = setting(e, 0x011d_b650);
        set_intensity(e, menu, f32::from_bits(intensity));
        refresh(e, light, base + 0x24);
    });
}
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x007f_e560, preview_light(Ptr)),
        entry!(0x007f_f960, terminal_light(Ptr)),
    ]
}
