//! Per-frame effects shared by the rendered menus.
use crate::{crt, game_update, multibound, scene};
use engine_core::prelude::*;
use engine_core::x87::x87_step;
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
        game_update::readers::interface_manager_singleton(e)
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
        entry!(0x007f_b5a0, update_screen_light(Ptr<RenderedMenu>, f32)),
        entry!(0x007f_b730, add_color(Ptr,Ptr,Ptr)->Ptr),
        entry!(0x007f_c150, initialize(Ptr)),
        entry!(0x007f_c400,create_menu_light(Ptr,u32,Ptr)->bool),
        entry!(0x007f_c790, hide_overlays(Ptr)),
        entry!(0x007f_c8d0, restore_overlays(Ptr)),
        entry!(0x007f_d660, scale_player(Ptr, f32)),
        entry!(0x007f_f8e0, has_flag_4000(Ptr)->bool),
        entry!(0x007f_fe40, play_shutdown_sound()),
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
    let value = super::narrow(
        (x87_step(f64::from(radius)) * e.global::<f64>(0x0102_1928) * f64::from(scale)).value(),
    );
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

// Message, quantity and tutorial menus are looked up before any visibility changes.
fn overlays(e: &mut Engine) -> [(Ptr, u32); 3] {
    [(0x3e9i32, 0xd2), (0x3f8, 0xd0), (0x423, 0xd1)].map(|(class, flag)| {
        let menu = typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_9030,
            crate::dispatch::tile_graph::get_menu_by_class(e, class)
        );
        (Ptr::new(menu), flag)
    })
}

fn set_overlay_culling(e: &mut Engine, owner: Ptr, menus: [(Ptr, u32); 3], culled: u8) {
    for (menu, flag) in menus {
        if e.mem.u8(owner.addr() + flag) != 0 {
            let node = typed_call!(
                scene::FAMILY,
                0x0056_c7f0,
                scene::helpers::held_at_2c(e, menu)
            );
            typed_call!(
                scene::FAMILY,
                0x0045_0f90,
                scene::trees::set_app_culled(e, Ptr::new(node), culled)
            );
        }
    }
}

// Typed from 007fc790
pub fn hide_overlays(e: &mut Engine, owner: Ptr) {
    let menus = overlays(e);
    for (menu, flag) in menus {
        let visible = !menu.is_null() && {
            let node = typed_call!(
                scene::FAMILY,
                0x0056_c7f0,
                scene::helpers::held_at_2c(e, menu)
            );
            !typed_call!(
                crate::forms::FAMILY,
                0x0045_6610,
                crate::forms::unplaced_members::flag_bit_0(e, node)
            )
        };
        e.mem.set_u8(owner.addr() + flag, u8::from(visible));
    }
    set_overlay_culling(e, owner, menus, 1);
}

// Typed from 007fc8d0
pub fn restore_overlays(e: &mut Engine, owner: Ptr) {
    let menus = overlays(e);
    set_overlay_culling(e, owner, menus, 0);
}

// Typed from 007ff8e0
pub fn has_flag_4000(e: &mut Engine, object: Ptr) -> bool {
    use engine_core::typed::leaf;
    typed_call!(
        leaf::FAMILY,
        0x0045_6630,
        leaf::flags_at_30_any(e, object, 0x4000u32)
    )
}

// Typed from 007ffe40
pub fn play_shutdown_sound(e: &mut Engine) {
    e.with_stack(0x24, |e, frame| {
        let cookie = e.global::<u32>(0x011c_16bc) ^ (frame.addr() + 0x24);
        e.mem.set_u32(frame.addr(), cookie);
        let handle = frame.addr() + 0xc;
        let manager = typed_call!(
            crate::audio::FAMILY,
            0x00ad_9060,
            crate::audio::bsaudiomanager::bs_audio_manager_q_instance(e)
        )
        .addr();
        let sound = e
            .call(
                0x00ae_5680,
                &args![manager, handle, 0x0107_8bc8u32, 0x121u32],
            )
            .u32();
        engine_core::typed_call!(
            crate::bs_audio::FAMILY,
            0x00ad_8830,
            crate::bs_audio::handle::play(e, crate::word_as(sound), crate::word_as(0u32))
        );
        typed_call!(
            crate::dispatch::FAMILY,
            0x0048_3710,
            crate::dispatch::refs::nothing_1(e, handle)
        );
    });
}

// Typed from 007fc150
pub fn initialize(e: &mut Engine, menu: Ptr) {
    use crate::{animation, cell_refs, dispatch, shader};
    let block = typed_call!(
        crt::FAMILY,
        0x00aa_13e0,
        crt::ni_file::allocate(e, 0x280u32)
    );
    let accumulator = if block == 0 {
        0
    } else {
        typed_call!(
            shader::FAMILY,
            0x00b6_60d0,
            shader::accumulator_passes::construct(e, Ptr::new(block), 100u32, 1u32, 0x2f7u32)
        )
        .addr()
    };
    let slot = menu.addr() + 0xd4;
    super::components::component_assign_pointer(e, slot, accumulator);
    let held = super::components::component_pointer(e, slot);
    typed_call!(
        cell_refs::FAMILY,
        0x004a_1040,
        cell_refs::fields::bgsdecalmanager_write_u32_at_19c(e, Ptr::new(held), 10u32)
    );
    e.with_stack(0x10, |e, temp| {
        typed_call!(
            animation::FAMILY,
            0x0063_3c90,
            animation::queued::pointer_init(e, temp, Ptr::NULL)
        );
        typed_call!(
            shader::FAMILY,
            0x00b5_5840,
            shader::manager::get_texture(e, Ptr::new(0x0107_8534), true, temp, true, false)
        );
        let texture = super::components::component_pointer(e, temp.addr());
        if texture == 0 {
            e.call(0x005b_5e40, &args![0x0107_84e8u32]);
        }
        typed_call!(
            dispatch::FAMILY,
            0x007f_c2b0,
            dispatch::forward::forenderedmenu_forward_to_member_pointer_set(e, menu, texture)
        );
        for (offset, setting) in [(0x40, 0x011d_b44c), (0x44, 0x011d_b470)] {
            let value = super::framed::component_setting_float_bits(e, setting);
            e.mem.set_u32(menu.addr() + offset, value);
        }
        let path = typed_call!(
            game_update::FAMILY,
            0x0040_3df0,
            game_update::readers::setting_string(e, 0x011d_b3d8u32)
        );
        let scanlines = Ptr::new(menu.addr() + 0xbc);
        typed_call!(
            shader::FAMILY,
            0x00b5_5840,
            shader::manager::get_texture(e, Ptr::new(path), true, scanlines, false, false)
        );
        e.mem.set_u8(menu.addr() + 0x28, 1);
        typed_call!(
            dispatch::FAMILY,
            0x0045_cec0,
            dispatch::refs::release_held(e, temp)
        );
    });
}

const LIGHT_NAME: u32 = 0x0107_85c4;

pub(super) fn root(e: &mut Engine, menu: Ptr) -> u32 {
    typed_call!(scene::FAMILY, 0x0055_85e0, scene::frame::held_at_8(e, menu))
}

fn find_node(e: &mut Engine, menu: Ptr, storage: Ptr, name: u32) -> u32 {
    use crate::cell_refs;
    let root = root(e, menu);
    let key = typed_call!(
        cell_refs::FAMILY,
        0x0043_8170,
        cell_refs::methods::fixed_string_construct(e, storage, name)
    );
    let found = e.vcall(root, 0x9c, &args![key]).u32();
    typed_call!(
        cell_refs::FAMILY,
        0x0043_81b0,
        cell_refs::operations::fixed_string_destruct(e, storage)
    );
    found
}

fn attach_light(e: &mut Engine, menu: Ptr, source: Ptr, shadow: Ptr, frame: u32) {
    use super::components::{component_assign_pointer, component_pointer};
    use crate::{ai, animation, cell_refs, geometry, nimain, scene_node};
    // JIP H03 can extend the point light, but only after its patches are installed.
    let size = if e.jip_patches() & engine_core::extend::jip_patches::INSTALLED != 0 {
        e.site(0x007f_c4da, &[]).unwrap_or(0xfc)
    } else {
        0xfc
    };
    let block = typed_call!(crt::FAMILY, 0x00aa_13e0, crt::ni_file::allocate(e, size));
    let light = if block == 0 {
        0
    } else {
        typed_call!(
            geometry::FAMILY,
            0x00a7_d670,
            geometry::nimain_objects::point_light_construct(e, Ptr::new(block))
        )
        .addr()
    };
    let slot = menu.addr() + 0x1c;
    component_assign_pointer(e, slot, light);
    let position = typed_call!(
        cell_refs::FAMILY,
        0x0043_c490,
        cell_refs::fields::modelloader_member_address_at_58(e, source)
    );
    let copy = frame + 0x4c;
    for offset in [0, 4, 8] {
        let word = e.mem.u32(position.addr() + offset);
        e.mem.set_u32(copy + offset, word);
    }
    let light = Ptr::new(component_pointer(e, slot));
    typed_call!(
        animation::FAMILY,
        0x0044_0460,
        animation::bone::set_translate(e, light, Ptr::new(copy))
    );
    let light = component_pointer(e, slot);
    typed_call!(
        scene_node::FAMILY,
        0x00b5_c940,
        scene_node::lists::add_light(e, shadow, light, 1u8)
    );
    e.mem.set_u32(menu.addr() + 0x20, shadow.addr());
    let parent = typed_call!(
        ai::FAMILY,
        0x0096_11e0,
        ai::actor_frame::word_at_18(e, source)
    );
    let light = component_pointer(e, slot);
    e.vcall(parent, 0xdc, &args![light, 1u32]);
    let update = frame + 0x58;
    typed_call!(
        game_update::FAMILY,
        0x0043_d410,
        game_update::frame::update_data_new(e, update, 0.0f32, 0u8, 0u8)
    );
    let geometry = Ptr::new(component_pointer(e, menu.addr() + 4));
    typed_call!(
        scene::FAMILY,
        0x00a5_9c60,
        scene::walk::update(e, geometry, update)
    );
    let light = Ptr::new(component_pointer(e, slot));
    typed_call!(
        scene::FAMILY,
        0x0045_0f90,
        scene::trees::set_app_culled(e, light, 1u8)
    );
    let storage = Ptr::new(frame + 0x38);
    let name = typed_call!(
        cell_refs::FAMILY,
        0x0043_8170,
        cell_refs::methods::fixed_string_construct(e, storage, LIGHT_NAME)
    );
    let light = Ptr::new(component_pointer(e, slot));
    typed_call!(
        nimain::FAMILY,
        0x00a5_b950,
        nimain::object_net::set_name(e, light, name)
    );
    typed_call!(
        cell_refs::FAMILY,
        0x0043_81b0,
        cell_refs::operations::fixed_string_destruct(e, storage)
    );
}

// Typed from 007fc400
pub fn create_menu_light(e: &mut Engine, menu: Ptr, name: u32, shadow: Ptr) -> bool {
    use crate::{dispatch, extra_data};
    let shadow = if shadow.is_null() {
        Ptr::new(typed_call!(
            multibound::FAMILY,
            0x0045_0b80,
            multibound::getters::shadow_scene_node(e, 0u32)
        ))
    } else {
        shadow
    };
    if root(e, menu) == 0 {
        return false;
    }
    typed_call!(
        super::FAMILY,
        0x007f_c6f0,
        super::methods::fo_rendered_menu_clear_menu_light(e, menu)
    );
    e.with_stack(0x80, |e, frame| {
        let node = find_node(e, menu, Ptr::new(frame.addr() + 0x44), name);
        let source = if node == 0 {
            0
        } else {
            e.vcall(node, 0xc, &[]).u32()
        };
        if source != 0 {
            attach_light(e, menu, Ptr::new(source), shadow, frame.addr());
            return true;
        }
        let existing = find_node(e, menu, Ptr::new(frame.addr() + 0x34), LIGHT_NAME);
        if existing != 0 {
            let light = typed_call!(
                dispatch::FAMILY,
                0x0065_3270,
                dispatch::scene::cast_if(e, 0x011f_4a98u32, existing)
            );
            let slot = menu.addr() + 0x1c;
            super::components::component_assign_pointer(e, slot, light);
            return super::components::component_pointer(e, slot) != 0;
        }
        let root = root(e, menu);
        let model = typed_call!(
            extra_data::FAMILY,
            0x0041_3f40,
            extra_data::records::plane_center(e, root)
        );
        let path = typed_call!(
            dispatch::FAMILY,
            0x0043_b1b0,
            dispatch::forward::modelloader_forward(e, Ptr::new(model))
        );
        e.call(0x005b_5e40, &args![0x0107_8558u32, name, path]);
        false
    })
}
fn light_setting(e: &mut Engine, setting: u32) -> f64 {
    let address = typed_call!(
        game_update::FAMILY,
        0x0040_3e20,
        game_update::readers::setting_float(e, setting)
    );
    x87_m32(e.mem.u32(address))
}

fn pulse_factor(e: &mut Engine, menu: Ptr<RenderedMenu>, time: f32) -> f32 {
    use engine_core::x87::x87_mul;
    let burst = if e.get(menu, RenderedMenu::burst_active) {
        let scale = light_setting(e, 0x011d_b430);
        x87_store32(x87_mul(x87_load32(e.mem.u32(menu.addr() + 0x5c)), scale))
    } else {
        0
    };
    let scale = light_setting(e, 0x011d_b4a4);
    let pulse = x87_store32(x87_mul(x87_load32(e.mem.u32(menu.addr() + 0x8c)), scale));
    let hold = if e.get(menu, RenderedMenu::vertical_hold) {
        let speed = light_setting(e, 0x011d_b3e8);
        let phase = x87_quiet_bits(x87_store32(x87_mul(x87_load32(time.to_bits()), speed)));
        let wave = typed_call!(
            crate::cell_refs::FAMILY,
            0x004e_44d0,
            crate::cell_refs::reference_updates::teswater_query_crt_sin(e, crate::word_as(phase)); registers phase
        )
        .f64();
        x87_store32(x87_add(wave, e.global::<f64>(0x0101_1588)))
    } else {
        1.0f32.to_bits()
    };
    let factor = x87_mul(x87_add(x87_load32(burst), x87_m32(pulse)), x87_m32(hold));
    f32::from_bits(x87_quiet_bits(x87_store32(factor)))
}

// Typed from 007fb5a0
pub fn update_screen_light(e: &mut Engine, menu: Ptr<RenderedMenu>, time: f32) {
    use super::components::component_pointer;
    use crate::sky;
    let base = menu.addr();
    if component_pointer(e, base + 0x1c) == 0 {
        return;
    }
    e.with_stack(0x70, |e, frame| {
        let color = frame.addr() + 0x64;
        for offset in [0, 4, 8] {
            let value = e.global::<u32>(0x011f_4998 + offset);
            e.mem.set_u32(color + offset, value);
        }
        let source = Ptr::new(base + 0x2c);
        if e.mem.u8(base + 0x94) != 0 {
            let factor = pulse_factor(e, menu, time);
            let flicker = f32::from_bits(x87_quiet_bits(e.mem.u32(base + 0x3c)));
            let scaled = typed_call!(
                sky::FAMILY,
                0x0063_3b40,
                sky::runs::scale_point(e, source, Ptr::new(frame.addr() + 0x30), factor)
            );
            let result = typed_call!(
                sky::FAMILY,
                0x0063_3b40,
                sky::runs::scale_point(e, scaled, Ptr::new(frame.addr() + 0x24), flicker)
            );
            for offset in [0, 4, 8] {
                let word = e.mem.u32(result.addr() + offset);
                e.mem.set_u32(color + offset, word);
            }
        }
        let intensity = f32::from_bits(x87_quiet_bits(e.mem.u32(base + 0x38)));
        let scaled = typed_call!(
            sky::FAMILY,
            0x0063_3b40,
            sky::runs::scale_point(e, source, Ptr::new(frame.addr() + 0x18), intensity)
        );
        let combined = Ptr::new(frame.addr() + 0x4c);
        typed_call!(
            super::FAMILY,
            0x007f_b730,
            add_color(e, scaled, combined, Ptr::new(color))
        );
        let light = component_pointer(e, base + 0x1c);
        typed_call!(
            game_update::FAMILY,
            0x004b_c2e0,
            game_update::cell_frame::light_set_color(e, light, combined.addr())
        );
        let update = frame.addr() + 0x58;
        typed_call!(
            game_update::FAMILY,
            0x0043_d410,
            game_update::frame::update_data_new(e, update, 0.0f32, 0u8, 0u8)
        );
        let light = Ptr::new(component_pointer(e, base + 0x1c));
        typed_call!(
            scene::FAMILY,
            0x00a5_9c60,
            scene::walk::update(e, light, update)
        );
    });
}
