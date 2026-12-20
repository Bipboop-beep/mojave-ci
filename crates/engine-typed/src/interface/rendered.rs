//! Per-frame effects shared by the rendered menus.
use crate::{crt, game_update, multibound, scene};
use engine_core::prelude::*;
use engine_core::x87::{
    x87_add, x87_div, x87_load32, x87_m32, x87_quiet_bits, x87_store32, x87_sub,
};

layout! {
    pub struct RenderedMenu: 0xd8 {
        0x4d burst_active: bool,
        0x60 vertical_hold: bool,
        0x74 shudder: bool,
        0x95 distort_active: bool,
        0x98 start: f32,
        0x9c position: f32,
        0xa0 duration: f32,
        0xa4 next: f32,
        0xb8 open: u8,
    }
}

// Typed from 007faf10
pub fn on_idle(e: &mut Engine, menu: Ptr<RenderedMenu>) -> bool {
    let ms = typed_call!(
        scene::FAMILY,
        0x0082_5c00,
        scene::frame::word_at_14(e, crate::word_as(0x011f_6394u32))
    );
    let now = x87_quiet_bits(x87_store32(f64::from(ms)));
    let previous = e.get(menu, RenderedMenu::open);
    let interface = typed_call!(
        game_update::FAMILY,
        0x004b_7210,
        game_update::readers::platform_swap_word(e)
    );
    let open = typed_call!(
        super::FAMILY,
        0x0070_79f0,
        super::interface_cpp_p2::fn_007079f0(e, interface); registers interface
    )
    .u8();
    e.set(menu, RenderedMenu::open, open);
    if previous == 0 && open == 0 {
        return false;
    }
    // An effect may enable the next one in this same frame.
    e.vcall(menu.addr(), 0x48, &args![now]);
    for (field, slot) in [
        (RenderedMenu::burst_active, 0x38),
        (RenderedMenu::vertical_hold, 0x3c),
        (RenderedMenu::shudder, 0x40),
    ] {
        if e.get(menu, field) {
            e.vcall(menu.addr(), slot, &args![now]);
        }
    }
    e.vcall(menu.addr(), 0x44, &args![now]);
    if e.get(menu, RenderedMenu::distort_active) {
        e.vcall(menu.addr(), 0x4c, &args![now]);
    } else if x87_load32(e.get(menu, RenderedMenu::next).to_bits()) < x87_load32(now) {
        typed_call!(
            super::FAMILY,
            0x007f_b100,
            super::control::forenderedmenu_update_b_distort_active(e, Ptr::new(menu.addr())); inline
        );
    }
    true
}

// Typed from 007fb310
pub fn update_distortion(e: &mut Engine, menu: Ptr<RenderedMenu>, time: f32) {
    let start = e.get(menu, RenderedMenu::start);
    let elapsed = x87_store32(x87_sub(
        x87_load32(time.to_bits()),
        x87_m32(start.to_bits()),
    ));
    let duration = e.get(menu, RenderedMenu::duration);
    let position = x87_store32(x87_div(x87_load32(elapsed), x87_m32(duration.to_bits())));
    e.set(menu, RenderedMenu::position, f32::from_bits(position));
    let length = typed_call!(
        game_update::FAMILY,
        0x0040_3e20,
        game_update::readers::setting_float(e, 0x011d_b520u32)
    );
    let limit = x87_add(x87_m32(e.mem.u32(length)), e.global::<f64>(0x0101_2070));
    if x87_load32(e.get(menu, RenderedMenu::position).to_bits()) > limit {
        e.set(menu, RenderedMenu::distort_active, false);
        let random = typed_call!(crt::FAMILY, 0x00ec_adb8, crt::math::rand(e));
        let interval = typed_call!(
            multibound::FAMILY,
            0x0043_d4d0,
            multibound::getters::setting_value(e, Ptr::new(0x011d_b4f8))
        );
        let wait = random.wrapping_rem(e.mem.i32(interval));
        let next = x87_store32(x87_add(f64::from(wait), x87_m32(time.to_bits())));
        e.set(menu, RenderedMenu::next, f32::from_bits(next));
    }
}

pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x007f_af10, on_idle(Ptr<RenderedMenu>) -> bool),
        entry!(0x007f_b310, update_distortion(Ptr<RenderedMenu>, f32)),
        entry!(0x007f_b730, add_color(Ptr,Ptr,Ptr)->Ptr),
        entry!(0x007f_d660, scale_player(Ptr, f32)),
    ]
}

// Typed from 007fb730
pub fn add_color(e: &mut Engine, color: Ptr, result: Ptr, other: Ptr) -> Ptr {
    // The destination may overlap either operand by a single channel.
    let channels = [0, 4, 8].map(|offset| {
        let a = x87_load32(e.mem.u32(color.addr() + offset));
        let b = x87_m32(e.mem.u32(other.addr() + offset));
        x87_store32(x87_add(a, b))
    });
    for (offset, channel) in [0, 4, 8].into_iter().zip(channels) {
        e.mem.set_u32(result.addr() + offset, channel);
    }
    result
}

// Typed from 007fd660
pub fn scale_player(e: &mut Engine, menu: Ptr, scale: f32) {
    use engine_core::typed::leaf;
    let player = typed_call!(
        leaf::FAMILY,
        0x0055_9450,
        leaf::word_at_0(e, menu.addr() + 0xfc)
    );
    let bound = typed_call!(leaf::FAMILY, 0x0043_d450, leaf::world_bound(e, player));
    let radius = typed_call!(
        crate::scripts::FAMILY,
        0x0084_d030,
        crate::scripts::run::float_at_c(e, Ptr::new(bound)); registers bound
    )
    .f32();
    let value = super::narrow(f64::from(radius) * e.global::<f64>(0x0102_1928) * f64::from(scale));
    let parent = typed_call!(
        leaf::FAMILY,
        0x0055_9450,
        leaf::word_at_0(e, menu.addr() + 0x100)
    );
    let graph = typed_call!(
        multibound::FAMILY,
        0x0045_0b80,
        multibound::getters::shadow_scene_node(e, 3u32)
    );
    typed_call!(
        crate::scene_node::FAMILY,
        0x00b5_ca70,
        crate::scene_node::lists::add_all_lights_from_node(e, Ptr::new(graph), parent, value)
    );
}
