//! Pip-Boy controls and feedback.
use super::components::{component_assign_pointer as store_node, component_pointer as pointer};
use crate::{ai, ai_queries, cell_refs, collision, crt, multibound, nimain, scripts};
use crate::{dispatch, extra_data, game_update, scene, sky};
use engine_core::prelude::*;
use engine_core::typed::leaf;
use engine_core::x87::{
    x87_add, x87_load32, x87_m32, x87_mul, x87_quiet_bits, x87_store32, x87_sub,
};

const LAST_KNOB_TIME: u32 = 0x011d_b370;
const KNOBS: u32 = 0x100;
const POSITIONS: u32 = 0x10c;
const TARGETS: u32 = 0x118;
const RATES: u32 = 0x124;

fn play_named_sound(e: &mut Engine, name: u32) {
    e.with_stack(0x18, |e, frame| {
        let sound = frame.addr();
        let temporary = sound + 0xc;
        typed_call!(
            extra_data::FAMILY,
            0x0041_a250,
            extra_data::access::sound_handle_init(e, crate::word_as(sound))
        );
        let audio = typed_call!(
            game_update::FAMILY,
            0x0045_3a70,
            game_update::readers::audio(e)
        );
        let found = e
            .call(0x00ad_7550, &args![audio, temporary, name, 0x121u32])
            .u32();
        typed_call!(
            extra_data::FAMILY,
            0x0041_8900,
            extra_data::access::sound_handle_copy(e, crate::word_as(sound), crate::word_as(found))
        );
        typed_call!(
            dispatch::FAMILY,
            0x0048_3710,
            dispatch::refs::nothing_1(e, crate::word_as(temporary))
        );
        engine_core::typed_call!(
            crate::bs_audio::FAMILY,
            0x00ad_8830,
            crate::bs_audio::handle::play(e, crate::word_as(sound), crate::word_as(0u32))
        );
        typed_call!(
            dispatch::FAMILY,
            0x0048_3710,
            dispatch::refs::nothing_1(e, crate::word_as(sound))
        );
    });
}

// Typed from 007f8610
pub fn move_knob(e: &mut Engine, manager: Ptr, index: u32, delta: f32, rate: f32, sound: u8) {
    if sound != 0 && index == 0 {
        play_named_sound(e, 0x0107_1e30);
    }
    let slot = manager.addr().wrapping_add(index.wrapping_mul(4));
    let target = slot.wrapping_add(TARGETS);
    let next = x87_add(x87_load32(e.mem.u32(target)), x87_m32(delta.to_bits()));
    e.mem.set_u32(target, x87_store32(next));
    e.mem
        .set_u32(slot.wrapping_add(RATES), x87_quiet_bits(rate.to_bits()));
}

fn advance(e: &mut Engine, slot: u32, elapsed: u32) -> bool {
    let position = slot + POSITIONS;
    let target = slot + TARGETS;
    let mut moved = false;
    for direction in [std::cmp::Ordering::Less, std::cmp::Ordering::Greater] {
        let order = || x87_load32(e.mem.u32(position)).partial_cmp(&x87_load32(e.mem.u32(target)));
        if order() != Some(direction) {
            continue;
        }
        let step = x87_mul(x87_load32(e.mem.u32(slot + RATES)), x87_m32(elapsed));
        let current = x87_m32(e.mem.u32(position));
        let next = if direction.is_lt() {
            x87_add(step, current)
        } else {
            x87_sub(current, step)
        };
        e.mem.set_u32(position, x87_store32(next));
        if order() == Some(direction.reverse()) {
            e.mem.set_u32(position, x87_quiet_bits(e.mem.u32(target)));
        }
        moved = true;
    }
    moved
}

// Typed from 007f8320
pub fn update_knobs(e: &mut Engine, manager: Ptr, now: f32) {
    let elapsed = x87_store32(x87_sub(
        x87_load32(now.to_bits()),
        x87_m32(e.global::<u32>(LAST_KNOB_TIME)),
    ));
    // All three positions are committed before a scene callback can observe them.
    let slots = [manager.addr(), manager.addr() + 4, manager.addr() + 8];
    let moved = slots.map(|slot| advance(e, slot, elapsed));
    for (slot, changed) in slots.into_iter().zip(moved) {
        if pointer(e, slot + KNOBS) == 0 || !changed {
            continue;
        }
        let angle = x87_quiet_bits(e.mem.u32(slot + POSITIONS));
        let knob = Ptr::new(pointer(e, slot + KNOBS));
        let one = 1.0f32.to_bits();
        let (x, z) = if slot == manager.addr() {
            (one, 0u32)
        } else {
            (0u32, one)
        };
        typed_call!(
            sky::FAMILY,
            0x0064_04b0,
            sky::runs::extra_data_floats(e, knob, angle, x, 0u32, z)
        );
        e.with_stack(0xc, |e, data| {
            typed_call!(
                game_update::FAMILY,
                0x0043_d410,
                game_update::frame::update_data_new(e, data.addr(), 0.0f32, 0u8, 0u8)
            );
            let node = Ptr::new(pointer(e, slot + KNOBS));
            typed_call!(
                scene::FAMILY,
                0x00a5_9c60,
                scene::walk::update(e, node, data.addr())
            );
        });
    }
    e.set_global(LAST_KNOB_TIME, x87_quiet_bits(now.to_bits()));
}

pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x007f_8320, update_knobs(Ptr, f32)),
        entry!(0x007f_8610, move_knob(Ptr, u32, f32, f32, u8)),
        entry!(0x007f_8720,pick_screen(Ptr,u8,u8,u32,u32,u32)->u8),
        entry!(0x007f_8ba0, initialize(Ptr)),
        entry!(0x007f_9070, init_buttons(Ptr)),
        entry!(0x007f_9840, init_light(Ptr)),
        entry!(0x007f_99d0, init_knobs(Ptr)),
        entry!(0x007f_a0f0, set_tab_knob_position(Ptr, u32, u8)),
        entry!(0x007f_a310, show_light(Ptr, u8, u8, u8)),
        entry!(0x007f_a540, update_light(Ptr, f32)),
        entry!(0x007f_a810, fade_light(Ptr, f32)),
    ]
}

// Typed from 007fa0f0
pub fn set_tab_knob_position(e: &mut Engine, manager: Ptr, index: u32, sound: u8) {
    let tab = manager
        .addr()
        .wrapping_add(0x130)
        .wrapping_add(index.wrapping_mul(4));
    let position = e.mem.u32(tab);
    let target = manager.addr() + TARGETS + 8;
    if x87_load32(position) == x87_load32(e.mem.u32(target)) {
        return;
    }
    e.mem.set_u32(target, x87_quiet_bits(position));
    let rate = super::framed::component_setting_float_bits(e, 0x011d_b288);
    e.mem.set_u32(manager.addr() + RATES + 8, rate);
    if e.global::<u8>(0x011d_b378) != 0 && sound != 0 {
        play_named_sound(e, 0x0107_8260);
    }
}

fn screen(e: &mut Engine, manager: Ptr) -> u32 {
    typed_call!(
        ai_queries::FAMILY,
        0x007f_a950,
        ai_queries::queries::held_package(e, manager.addr())
    )
}

fn active_camera(e: &mut Engine) -> Ptr {
    let owner = typed_call!(
        game_update::FAMILY,
        0x0045_c670,
        game_update::readers::world_root(e)
    );
    Ptr::new(typed_call!(
        multibound::FAMILY,
        0x0066_29f0,
        multibound::getters::multibound_of(e, Ptr::new(owner))
    ))
}

pub(super) struct CursorPick {
    pick: Ptr,
    origin: Ptr,
    direction: Ptr,
    interface: Ptr,
}

impl CursorPick {
    pub(super) fn new(e: &mut Engine, interface: Ptr, pick: u32) -> Self {
        let ray = Self {
            pick: Ptr::new(pick),
            origin: Ptr::new(pick - 12),
            direction: Ptr::new(pick - 24),
            interface,
        };
        typed_call!(
            leaf::FAMILY,
            0x0068_15c0,
            leaf::same_word(e, ray.origin.addr())
        );
        typed_call!(
            leaf::FAMILY,
            0x0068_15c0,
            leaf::same_word(e, ray.direction.addr())
        );
        typed_call!(
            collision::FAMILY,
            0x00e9_8f20,
            collision::pick_results::pick_construct(e, ray.pick, 0u32, 8u32)
        );
        typed_call!(
            cell_refs::FAMILY,
            0x0045_8b30,
            cell_refs::tes_p2::fn_00458b30(e, ray.pick, 1u8)
        );

        ray
    }
    pub(super) fn release(self, e: &mut Engine) {
        typed_call!(
            collision::FAMILY,
            0x00e9_8fa0,
            collision::pick_results::pick_destruct(e, self.pick)
        );
    }

    pub(super) fn configure(&self, e: &mut Engine, screen_mode: u8) {
        typed_call!(
            ai::FAMILY,
            0x006e_cd40,
            ai::fields::write_u32_at_4(e, self.pick, 0u32)
        );
        typed_call!(
            super::FAMILY,
            0x0079_2780,
            super::fields::lovetestermenu_write_u8_at_30(e, self.pick, screen_mode)
        );
    }

    pub(super) fn target(&self, e: &mut Engine, object: u32) {
        typed_call!(
            super::FAMILY,
            0x0070_5fc0,
            super::interface_ranges::fn_00705fc0(e, self.pick, object)
        );
    }

    fn first_hit(&self, e: &mut Engine, camera: Option<Ptr>) -> Ptr {
        self.first_hit_with(e, |e| camera.unwrap_or_else(|| active_camera(e)))
    }

    pub(super) fn first_hit_with(
        &self,
        e: &mut Engine,
        camera: impl FnOnce(&mut Engine) -> Ptr,
    ) -> Ptr {
        // Button picks resolve the camera after sampling the cursor, screen picks before.
        let x = typed_call!(
            super::FAMILY,
            0x0079_2760,
            super::control::lovetestermenu_run(e, self.interface)
        );
        let x = typed_call!(crt::FAMILY,0x00ec_62c0,crt::math::ftol2_sse(e,x); registers x).u32();
        let y = typed_call!(
            ai::FAMILY,
            0x009a_9350,
            ai::combat_utilities::sectors::float_at_38(e, self.interface); registers self.interface
        )
        .f64();
        let y = typed_call!(crt::FAMILY,0x00ec_62c0,crt::math::ftol2_sse(e,y); registers y).u32();
        let camera = camera(e);
        typed_call!(
            nimain::FAMILY,
            0x00a7_1080,
            nimain::camera::window_point_to_ray(
                e,
                camera,
                y,
                x,
                self.origin,
                self.direction,
                Ptr::NULL
            )
        );
        if !typed_call!(
            collision::FAMILY,
            0x00e9_8e20,
            collision::pick_results::pick_objects(
                e,
                self.pick,
                self.origin.addr(),
                self.direction.addr(),
                false
            )
        ) {
            return Ptr::NULL;
        }
        let results = typed_call!(
            scripts::FAMILY,
            0x0050_0940,
            scripts::run::plus_18(e, self.pick)
        );
        Ptr::new(typed_call!(
            dispatch::FAMILY,
            0x0096_8670,
            dispatch::refs::array_item(e, Ptr::new(results), 0u32)
        ))
    }

    fn pick_buttons(&self, e: &mut Engine, manager: Ptr, press: bool, release: bool, output: u32) {
        const PRESSED: u32 = 0x011a_0ba0;
        self.configure(e, 0);
        let mut released = u32::MAX;
        for button in 0..3 {
            let object = pointer(e, manager.addr() + 0xe8 + button * 4);
            self.target(e, object);
            if !self.first_hit(e, None).is_null() {
                if press {
                    e.set_global(PRESSED, button);
                } else {
                    released = button;
                }
            }
        }
        if release && released == e.global::<u32>(PRESSED) {
            e.mem.set_u32(output, released.wrapping_add(1));
            e.set_global(PRESSED, u32::MAX);
        }
    }
}

fn write_screen_uv(e: &mut Engine, result: Ptr, out_u: u32, out_v: u32) {
    let uv = typed_call!(
        scene::FAMILY,
        0x0089_1170,
        scene::frame::member_at_20(e, result)
    );
    let u = e.mem.u32(uv);
    let v = e.mem.u32(uv.wrapping_add(4));
    let height =
        typed_call!(super::FAMILY,0x0070_6e20,super::interface_cpp_p2::fn_00706e20(e); registers)
            .f64();
    let height = x87_store32(height);
    let width = x87_store32(x87_mul(x87_load32(height), e.global::<f64>(0x0107_8128)));
    e.mem
        .set_u32(out_u, x87_store32(x87_mul(x87_load32(u), x87_m32(width))));
    e.mem
        .set_u32(out_v, x87_store32(x87_mul(x87_load32(v), x87_m32(height))));
}

// Typed from 007f8720
pub fn pick_screen(
    e: &mut Engine,
    manager: Ptr,
    press: u8,
    release: u8,
    out_u: u32,
    out_v: u32,
    out_button: u32,
) -> u8 {
    let interface = Ptr::new(typed_call!(
        game_update::FAMILY,
        0x004b_7210,
        game_update::readers::interface_manager_singleton(e)
    ));
    if screen(e, manager) == 0
        || (0..3).any(|i| pointer(e, manager.addr() + 0xe8 + 4 * i) == 0)
        || !engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0071_78a0,
            crate::interface::interface_manager_p2::interface_manager_is_in_pipboy_menu(e)
        )
        || !engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0071_7920,
            crate::interface::interface_manager_p2::interface_manager_is_pipboy_menu_topmost(e)
        )
        || pointer(e, manager.addr() + 0xd8) == 0
    {
        return 0;
    }
    e.with_stack(0x80, |e, frame| {
        let ray = CursorPick::new(e, interface, frame.addr() + 0x34);
        let object = screen(e, manager);
        ray.target(e, object);
        ray.configure(e, 1);
        let camera = active_camera(e);
        let result = ray.first_hit(e, Some(camera));
        let hit = !result.is_null()
            && typed_call!(
                cell_refs::FAMILY,
                0x0045_8b50,
                cell_refs::tes_p2::fn_00458b50(e, result)
            ) == screen(e, manager);
        if hit {
            write_screen_uv(e, result, out_u, out_v);
        }
        if press != 0 || release != 0 {
            ray.pick_buttons(e, manager, press != 0, release != 0, out_button);
        }
        ray.release(e);
        u8::from(hit)
    })
}

fn fade_value(e: &mut Engine, manager: Ptr, now: f32, setting: u32) -> f32 {
    use crate::draw_f;
    let start = e.mem.u32(manager.addr() + 0x164);
    let elapsed = x87_store32(x87_sub(x87_load32(now.to_bits()), x87_m32(start)));
    let duration = typed_call!(
        game_update::FAMILY,
        0x0040_3e20,
        game_update::readers::setting_float(e, setting)
    );
    let ratio = engine_core::x87::x87_div(x87_load32(elapsed), x87_m32(e.mem.u32(duration)));
    let ratio = f32::from_bits(x87_quiet_bits(x87_store32(ratio)));
    let upper = typed_call!(
        draw_f::FAMILY,
        0x0040_ebd0,
        draw_f::helpers::float_min(e, ratio, 1.0f32)
    );
    let value = typed_call!(
        draw_f::FAMILY,
        0x0040_4010,
        draw_f::helpers::float_max(e, 0.0f32, upper)
    );
    if x87_load32(e.mem.u32(manager.addr() + 0x168)) == e.global::<f64>(0x0101_2060) {
        f32::from_bits(x87_store32(x87_sub(1.0, x87_load32(value.to_bits()))))
    } else {
        value
    }
}

// Typed from 007fa810
pub fn fade_light(e: &mut Engine, manager: Ptr, now: f32) {
    let value = fade_value(e, manager, now, 0x011d_b308);
    let player = Ptr::new(e.global::<u32>(0x011d_ea3c));
    let light = typed_call!(
        crate::refr_3d::FAMILY,
        0x0057_2750,
        crate::refr_3d::queries::tes_object_refr_get_spell_effect_light(e, player)
    );
    if light != 0 && pointer(e, light) != 0 {
        let object = Ptr::new(pointer(e, light));
        typed_call!(
            crate::forms::FAMILY,
            0x0050_dd20,
            crate::forms::methods::update_after_change(e, object, value)
        );
    }
}

// Keep the temporary NiFixedString alive through the cast or assignment.
fn with_named<R>(e: &mut Engine, name: u32, visit: impl FnOnce(&mut Engine, u32) -> R) -> R {
    let player = e.global::<u32>(0x011d_ea3c);
    let root = player_root(e, player);
    with_named_under(e, root, name, visit)
}

fn with_named_under<R>(
    e: &mut Engine,
    root: u32,
    name: u32,
    visit: impl FnOnce(&mut Engine, u32) -> R,
) -> R {
    e.with_stack(4, |e, text| {
        let key = typed_call!(
            cell_refs::FAMILY,
            0x0043_8170,
            cell_refs::methods::fixed_string_construct(e, text, name)
        );
        let found = e.vcall(root, 0x9c, &args![key]).u32();
        let result = visit(e, found);
        typed_call!(
            cell_refs::FAMILY,
            0x0043_81b0,
            cell_refs::operations::fixed_string_destruct(e, text)
        );
        result
    })
}

fn named(e: &mut Engine, names: [u32; 2]) -> u32 {
    let first = with_named(e, names[0], |_, node| node);
    if first == 0 {
        with_named(e, names[1], |_, node| node)
    } else {
        first
    }
}

fn assign_named(e: &mut Engine, slot: u32, names: [u32; 2]) {
    let assign = |e: &mut Engine, node| store_node(e, slot, node);
    with_named(e, names[0], assign);
    if pointer(e, slot) == 0 {
        with_named(e, names[1], assign);
    }
}

// Typed from 007f9070
pub fn init_buttons(e: &mut Engine, manager: Ptr) {
    const BUTTONS: [[u32; 2]; 3] = [
        [0x0107_81f4, 0x0107_81e0],
        [0x0107_81d0, 0x0107_81bc],
        [0x0107_81ac, 0x0107_8198],
    ];
    const GLOWS: [[u32; 2]; 3] = [
        [0x0107_818c, 0x0107_8180],
        [0x0107_8174, 0x0107_8168],
        [0x0107_815c, 0x0107_8150],
    ];
    if named(e, BUTTONS[0]) != 0 {
        for (offset, names) in [0xe8, 0xec, 0xf0].into_iter().zip(BUTTONS) {
            let cast = |e: &mut Engine, node: u32| {
                typed_call!(
                    dispatch::FAMILY,
                    0x0065_3270,
                    dispatch::scene::cast_if(e, 0x011f_4428u32, node)
                )
            };
            let mut node = with_named(e, names[0], cast);
            if node == 0 {
                node = with_named(e, names[1], cast);
            }
            let child = typed_call!(
                multibound::FAMILY,
                0x0045_bc00,
                multibound::getters::node_child(e, Ptr::new(node), 0u32)
            );
            store_node(e, manager.addr() + offset, child);
        }
    }
    if named(e, GLOWS[0]) == 0 {
        return;
    }
    for (offset, names) in [0xf4, 0xf8, 0xfc].into_iter().zip(GLOWS) {
        assign_named(e, manager.addr() + offset, names);
    }
    typed_call!(super::FAMILY,0x007f_a010,super::framed::fopipboymanager_invoke_pipboy_state(e,manager,0u32); inline);
}

fn init_tab_positions(e: &mut Engine, base: u32) {
    let tabs = base + 0x130;
    let first = super::framed::component_setting_float_bits(e, 0x011d_b33c);
    e.mem.set_u32(tabs, first);
    let last = super::framed::component_setting_float_bits(e, 0x011d_b34c);
    e.mem.set_u32(tabs + 16, last);
    let span = x87_sub(x87_m32(last), x87_m32(e.mem.u32(tabs)));
    let step = x87_store32(engine_core::x87::x87_div(
        span,
        e.global::<f64>(0x0101_db80),
    ));
    // Each tab starts from the previous rounded position.
    for offset in [4, 8, 12] {
        let previous = x87_m32(e.mem.u32(tabs + offset - 4));
        e.mem
            .set_u32(tabs + offset, x87_store32(x87_add(previous, x87_m32(step))));
    }
    let initial = x87_quiet_bits(e.mem.u32(tabs));
    e.mem.set_u32(base + POSITIONS + 8, initial);
    e.mem.set_u32(base + TARGETS + 8, initial);
    e.mem.set_u32(base + RATES + 8, 0);
}

fn wheel_position(e: &mut Engine) -> u32 {
    let player = e.global::<u32>(0x011d_ea3c);
    if player == 0 {
        return 0;
    }
    let value = e
        .vcall(player.wrapping_add(0xa4), 0xc, &args![0x36u32])
        .f64();
    let divisor =
        typed_call!(super::FAMILY,0x007d_def0,super::stats_menu::fn_007ddef0(e); registers).f64();
    let ratio = engine_core::x87::x87_div(value, divisor);
    let scaled = x87_mul(ratio, e.global::<f64>(0x0101_ff40));
    x87_store32(x87_sub(e.global::<f64>(0x0106_4f50), scaled))
}

fn knob_parent(e: &mut Engine, slot: u32) -> Ptr {
    let knob = pointer(e, slot);
    Ptr::new(parent_node(e, knob))
}

fn copy_rotation(e: &mut Engine, node: Ptr, destination: u32) {
    let source = typed_call!(
        crate::pathing::FAMILY,
        0x006a_9540,
        crate::pathing::search::at_34(e, node)
    );
    let bytes = e.mem.bytes(source, 0x24);
    e.mem.write(destination, &bytes);
}

fn bake_knob_rotation(e: &mut Engine, base: u32) {
    let slot = base + KNOBS;
    e.with_stack(0x6c, |e, frame| {
        let own = frame.addr();
        let parent = own + 0x24;
        let product = own + 0x48;
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, own));
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, parent));
        if pointer(e, slot) == 0 {
            return;
        }
        let knob = Ptr::new(pointer(e, slot));
        copy_rotation(e, knob, own);
        let up = knob_parent(e, slot);
        copy_rotation(e, up, parent);
        let rotation = typed_call!(
            dispatch::FAMILY,
            0x0043_f8d0,
            dispatch::math::multiply(e, Ptr::new(parent), Ptr::new(product), Ptr::new(own))
        );
        let up = knob_parent(e, slot);
        typed_call!(
            cell_refs::FAMILY,
            0x0043_fa80,
            cell_refs::reference_lifecycle::modelloader_initialize_count(
                e,
                up,
                Ptr::new(rotation.addr())
            )
        );
        let angle = x87_quiet_bits(e.mem.u32(base + POSITIONS));
        let knob = Ptr::new(pointer(e, slot));
        typed_call!(
            sky::FAMILY,
            0x0064_04b0,
            sky::runs::extra_data_floats(e, knob, angle, 1.0f32.to_bits(), 0u32, 0u32)
        );
    });
}

// Typed from 007f99d0
pub fn init_knobs(e: &mut Engine, manager: Ptr) {
    let base = manager.addr();
    let tab = named(e, [0x0107_8254, 0x0107_8244]);
    if tab != 0 && e.vcall(tab, 0xc, &[]).u32() != 0 {
        let geometry = e.vcall(tab, 0xc, &[]).u32();
        let child = typed_call!(
            dispatch::FAMILY,
            0x0043_b4a0,
            dispatch::scene::child(e, Ptr::new(geometry), 0u32)
        );
        store_node(e, base + KNOBS, child.addr());
    }
    assign_named(e, base + KNOBS + 4, [0x0107_8238, 0x0107_822c]);
    assign_named(e, base + KNOBS + 8, [0x0107_8224, 0x0107_8218]);
    init_tab_positions(e, base);
    let wheel = wheel_position(e);
    e.mem.set_u32(base + TARGETS + 4, wheel);
    e.mem.set_u32(base + POSITIONS + 4, x87_quiet_bits(wheel));
    e.mem.set_u32(base + RATES + 4, 0);
    bake_knob_rotation(e, base);
    for offset in [4, 8] {
        let slot = base + KNOBS + offset;
        if pointer(e, slot) != 0 {
            let angle = x87_quiet_bits(e.mem.u32(base + POSITIONS + offset));
            let knob = Ptr::new(pointer(e, slot));
            typed_call!(
                sky::FAMILY,
                0x0064_04b0,
                sky::runs::extra_data_floats(e, knob, angle, 0u32, 0u32, 1.0f32.to_bits())
            );
        }
    }
}

fn light_node(e: &mut Engine, root: u32) -> u32 {
    let first = with_named_under(e, root, 0x0107_778c, |_, found| found);
    if first == 0 {
        with_named_under(e, root, 0x0107_826c, |_, found| found)
    } else {
        first
    }
}

fn set_light_alpha(e: &mut Engine, node: u32, alpha: f32) {
    let geometry = e.vcall(node, 0xc, &[]).u32();
    if geometry == 0
        || typed_call!(
            dispatch::FAMILY,
            0x0045_3470,
            dispatch::scene::esize_of_children(e, Ptr::new(geometry))
        ) == 0
    {
        return;
    }
    let entry = typed_call!(
        dispatch::FAMILY,
        0x0043_b4a0,
        dispatch::scene::child(e, Ptr::new(geometry), 0u32)
    );
    let object = e.vcall(entry.addr(), 0x18, &[]).u32();
    if object == 0 {
        return;
    }
    let kind = typed_call!(
        cell_refs::FAMILY,
        0x004a_f350,
        cell_refs::fields::bipedanim_return_constant_2(e)
    );
    let property = typed_call!(
        cell_refs::FAMILY,
        0x00a5_9d30,
        cell_refs::scenegraph::get_property(e, object, crate::word_as(kind))
    );
    if property != 0 {
        typed_call!(
            crate::magic::FAMILY,
            0x0068_c9f0,
            crate::magic::lifecycle::bstempeffectsimpledecal_update_mark_changed(
                e,
                Ptr::new(property),
                alpha
            )
        );
    } else {
        let kind = typed_call!(
            cell_refs::FAMILY,
            0x0043_8220,
            cell_refs::fields::extradataobjects_return_constant(e)
        );
        let shader = typed_call!(
            cell_refs::FAMILY,
            0x00a5_9d30,
            cell_refs::scenegraph::get_property(e, object, crate::word_as(kind))
        );
        typed_call!(
            crate::shader::FAMILY,
            0x00ba_8ab0,
            crate::shader::accumulator::set_alpha(e, Ptr::new(shader), alpha)
        );
    }
    typed_call!(
        scene::FAMILY,
        0x00a5_a040,
        scene::properties::update_properties(e, Ptr::new(object))
    );
}

// Typed from 007fa310
pub fn show_light(e: &mut Engine, manager: Ptr, third_person: u8, on: u8, store: u8) {
    // The third-person root updates the first-person state byte and vice versa.
    let (slot, state) = if third_person != 0 {
        (0xdc, 0x160)
    } else {
        (0xd8, 0x161)
    };
    let root = pointer(e, manager.addr() + slot);
    let node = if root == 0 {
        0
    } else {
        let node = light_node(e, root);
        if node == 0 {
            return;
        }
        typed_call!(
            scene::FAMILY,
            0x0045_0f90,
            scene::trees::set_app_culled(e, Ptr::new(node), u8::from(on == 0))
        );
        node
    };
    if store != 0 {
        e.mem.set_u8(manager.addr() + state, on);
        if node != 0 && third_person == 0 {
            set_light_alpha(e, node, f32::from(on));
        }
    }
}

// Typed from 007fa540
pub fn update_light(e: &mut Engine, manager: Ptr, now: f32) {
    let base = manager.addr();
    if e.mem.u8(base + 0x162) == 0 {
        return;
    }
    let time = f32::from_bits(x87_quiet_bits(now.to_bits()));
    typed_call!(super::FAMILY,0x007f_a810,fade_light(e,manager,time); inline);
    typed_call!(super::FAMILY,0x007f_a310,show_light(e,manager,0u8,1u8,0u8); inline);
    let root = pointer(e, base + 0xd8);
    let value = fade_value(e, manager, now, 0x011d_b2bc);
    let node = light_node(e, root);
    if node != 0 {
        set_light_alpha(e, node, value);
    }
    let end = x87_load32(e.mem.u32(base + 0x168));
    if end == x87_load32(value.to_bits()) {
        e.mem.set_u8(base + 0x162, 0);
        if end == e.global::<f64>(0x0101_2060) {
            typed_call!(super::FAMILY,0x007f_a310,show_light(e,manager,0u8,0u8,0u8); inline);
        }
    }
}

// Typed from 007f9840
pub fn init_light(e: &mut Engine, manager: Ptr) {
    use crate::pathing;
    if !typed_call!(
        super::FAMILY,
        0x007f_c400,
        super::rendered::create_menu_light(e, manager, 0x0107_8210u32, Ptr::NULL)
    ) {
        typed_call!(
            super::FAMILY,
            0x007f_c400,
            super::rendered::create_menu_light(e, manager, 0x0107_8204u32, Ptr::NULL)
        );
    }
    let light = Ptr::new(typed_call!(
        dispatch::FAMILY,
        0x0068_38b0,
        dispatch::scene::collision_word(e, manager)
    ));
    if light.is_null() {
        return;
    }
    e.with_stack(0x40, |e, frame| {
        let first = frame.addr();
        let second = first + 0xc;
        let attenuation = first + 0x18;
        let color = first + 0x24;
        let point = first + 0x34;
        super::menu_lighting::clear_ambient(e, light, first);
        super::menu_lighting::reset_light(e, light, second);
        let range = super::framed::component_setting_float_bits(e, 0x011d_b514);
        super::menu_lighting::set_range(e, light, attenuation, range);
        typed_call!(
            extra_data::FAMILY,
            0x0041_4430,
            extra_data::records::color_new(e, color, 0.0f32, 0.0f32, 0.0f32, 0.0f32)
        );
        let colors = typed_call!(
            super::FAMILY,
            0x0071_8b60,
            super::operations::system_color_manager_get_instance(e)
        );
        typed_call!(
            super::FAMILY,
            0x0071_9060,
            super::operations::system_color_manager_get_color(e, colors, 4u32, Ptr::new(color))
        );
        let [red, green, blue] = [0, 4, 8].map(|offset| x87_quiet_bits(e.mem.u32(color + offset)));
        typed_call!(
            leaf::FAMILY,
            0x0041_6870,
            leaf::point3_new(e, point, red, green, blue)
        );
        typed_call!(
            pathing::FAMILY,
            0x006b_0570,
            pathing::smoother_pov::set_node_point(e, manager, Ptr::new(point))
        );
    });
    super::menu_lighting::set_intensity(e, manager, 1.0);
}

fn player_root(e: &mut Engine, player: u32) -> u32 {
    typed_call!(
        ai::FAMILY,
        0x0095_0bb0,
        ai::actor_update::player_3d(e, Ptr::new(player), 1u8)
    )
}

fn named_cast(e: &mut Engine, name: u32, rtti: u32) -> u32 {
    with_named(e, name, |e, node| {
        typed_call!(
            dispatch::FAMILY,
            0x0065_3270,
            dispatch::scene::cast_if(e, rtti, node)
        )
    })
}

fn first_child(e: &mut Engine, node: u32) -> u32 {
    typed_call!(
        multibound::FAMILY,
        0x0045_bc00,
        multibound::getters::node_child(e, Ptr::new(node), 0u32)
    )
}

fn parent_node(e: &mut Engine, node: u32) -> u32 {
    typed_call!(
        ai::FAMILY,
        0x0096_11e0,
        ai::actor_frame::word_at_18(e, Ptr::new(node))
    )
}

fn bind_screens(e: &mut Engine, manager: Ptr) {
    const NODE: u32 = 0x011f_4428;
    const GEOMETRY: u32 = 0x011f_4acc;
    let base = manager.addr();
    let mut pipboy = named_cast(e, 0x0107_8140, NODE);
    if pipboy == 0 {
        pipboy = named_cast(e, 0x0107_8130, NODE);
    }
    typed_call!(
        super::FAMILY,
        0x007f_c150,
        super::rendered::initialize(e, manager)
    );
    let interface = typed_call!(
        game_update::FAMILY,
        0x004b_7210,
        game_update::readers::interface_manager_singleton(e)
    );
    let object = screen(e, Ptr::new(interface));
    typed_call!(
        super::FAMILY,
        0x0070_5fc0,
        super::interface_ranges::fn_00705fc0(e, manager, object)
    );
    let first = if pipboy != 0 {
        first_child(e, pipboy)
    } else {
        named_cast(e, 0x0107_8130, GEOMETRY)
    };
    let owner = if pipboy != 0 { pipboy } else { first };
    if owner != 0 {
        let parent = parent_node(e, owner);
        store_node(e, base + 0xd8, parent);
    }
    let player = e.global::<u32>(0x011d_ea3c);
    let root = player_root(e, player);
    typed_call!(
        scene::FAMILY,
        0x004d_c540,
        scene::frame::assign_at_8(e, manager, Ptr::new(root))
    );
    if owner == 0 {
        return;
    }
    let third = if pipboy != 0 {
        let child = first_child(e, pipboy);
        typed_call!(
            dispatch::FAMILY,
            0x0065_3270,
            dispatch::scene::cast_if(e, GEOMETRY, child)
        )
    } else {
        first
    };
    let parent = parent_node(e, owner);
    store_node(e, base + 0xdc, parent);
    store_node(e, base + 0xe0, third);
    if first != 0 && third != 0 {
        for geometry in [first, third] {
            typed_call!(
                super::FAMILY,
                0x007f_c2d0,
                super::control::fo_rendered_menu_prepare_geometry(e, manager, geometry)
            );
        }
        typed_call!(
            dispatch::FAMILY,
            0x007f_9010,
            dispatch::forward::ni_pointer_forward_to_member_pointer_assign(e, manager, first)
        );
    }
}

fn init_screen_settings(e: &mut Engine, manager: Ptr) {
    e.with_stack(0x10,|e,color|{
        typed_call!(extra_data::FAMILY,0x0041_4430,extra_data::records::color_new(e,color.addr(),0.0f32,0.0f32,0.0f32,0.0f32));
        let colors=typed_call!(super::FAMILY,0x0071_8b60,super::operations::system_color_manager_get_instance(e));
        if typed_call!(super::FAMILY,0x0071_9060,super::operations::system_color_manager_get_color(e,colors,4u32,color)){
            typed_call!(super::FAMILY,0x007f_7fe0,super::menu_navigation::fopipboymanager_initialize_background_color(e,manager,color.addr()); inline);
            typed_call!(super::FAMILY,0x007f_7fb0,super::menu_navigation::fopipboymanager_initialize_tint_color(e,manager,color.addr()); inline);
        }
    });
    let blur = super::framed::component_setting_float_bits(e, 0x011d_b2dc);
    typed_call!(
        super::FAMILY,
        0x007f_9030,
        super::methods::fopipboymanager_set_f_blur_intensity(e, manager, blur)
    );
    let distance = super::framed::component_setting_float_bits(e, 0x011d_b328);
    typed_call!(
        cell_refs::FAMILY,
        0x0044_4020,
        cell_refs::methods::modelloader_set_mf_overridden_visual_distance(
            e,
            manager,
            f32::from_bits(distance)
        )
    );
    let scale = super::framed::component_setting_float_bits(e, 0x011d_b274);
    typed_call!(
        super::FAMILY,
        0x007f_9050,
        super::methods::fopipboymanager_initialize_b_do_scanlines(e, manager, 1u8, scale)
    );
    typed_call!(
        crate::magic::FAMILY,
        0x0081_0530,
        crate::magic::magic_ball_projectile::fn_00810530(e, manager, 1u8)
    );
}

// Typed from 007f8ba0
pub fn initialize(e: &mut Engine, manager: Ptr) {
    let enabled = typed_call!(
        game_update::FAMILY,
        0x0040_8d60,
        game_update::readers::setting_byte(e, 0x011d_b2ccu32)
    );
    if e.mem.u8(enabled) == 0
        || typed_call!(
            ai::FAMILY,
            0x0097_4d90,
            ai::movement::byte_at_28(e, manager)
        ) != 0
    {
        return;
    }
    let player = e.global::<u32>(0x011d_ea3c);
    if player == 0 || player_root(e, player) == 0 {
        return;
    }
    bind_screens(e, manager);
    typed_call!(super::FAMILY,0x007f_9070,init_buttons(e,manager); inline);
    typed_call!(super::FAMILY,0x007f_99d0,init_knobs(e,manager); inline);
    typed_call!(super::FAMILY,0x007f_9840,init_light(e,manager); inline);
    for offset in [0xd8, 0xdc] {
        let slot = manager.addr() + offset;
        if pointer(e, slot) != 0 {
            e.with_stack(0xc, |e, data| {
                typed_call!(
                    game_update::FAMILY,
                    0x0043_d410,
                    game_update::frame::update_data_new(e, data.addr(), 0.0f32, 0u8, 0u8)
                );
                let node = Ptr::new(pointer(e, slot));
                typed_call!(
                    scene::FAMILY,
                    0x00a5_9c60,
                    scene::walk::update(e, node, data.addr())
                );
                let node = Ptr::new(pointer(e, slot));
                typed_call!(
                    scene::FAMILY,
                    0x00a5_a040,
                    scene::properties::update_properties(e, node)
                );
            });
        }
    }
    init_screen_settings(e, manager);
    for third_person in [0u8, 1] {
        typed_call!(super::FAMILY,0x007f_a310,show_light(e,manager,third_person,0u8,1u8); inline);
    }
}
