//! VATS effect manager construction and target-to-texture rendering.

use crate::{
    animation, cell_refs, crt, draw, extra_data, game_update, multibound, scene, scripts, shader,
};
use engine_core::{
    args, entry,
    typed::leaf,
    typed_call,
    x87::{x87_add, x87_load32, x87_quiet_bits, x87_store32},
    AbiFn, Engine, Ptr,
};

const VECTOR_CONSTRUCTOR_ITERATOR: u32 = 0x00ec_782f;
const TARGET_DESTRUCTOR: u32 = 0x0080_0190;
const DISTORT_DURATION_SETTING: u32 = 0x011d_b6bc;
const DISTORT_INTERVAL_SETTING: u32 = 0x011d_b75c;
const SCANLINES_TEXTURE_SETTING: u32 = 0x011d_b744;
const TIME_GLOBALS: u32 = 0x011f_6394;

const DRAWING_VATS_TARGET: u32 = 0x0120_0bf6;
const DRAWING_VATS_TARGET_MIRROR: u32 = 0x011f_d86c;
const PLAYER: u32 = 0x011d_ea3c;
const HANDLE_ENTRY_POINT: u32 = 0x005e_58f0;
const ZERO_DOUBLE: u32 = 0x0101_2060;
const PRINT_MESSAGE: u32 = 0x005b_5e40;
const NO_PARTIAL_QUERY_TEXT: u32 = 0x0107_8ee8;
const NO_ENTIRE_QUERY_TEXT: u32 = 0x0107_8e90;

// Typed from 007ffec0
pub fn construct(e: &mut Engine, this: Ptr) -> Ptr {
    let t = this.addr();
    typed_call!(
        super::FAMILY,
        0x0080_0170,
        super::lifecycle::fovatseffectmanager_construct(e, this.byte_add(4))
    );
    e.call(
        VECTOR_CONSTRUCTOR_ITERATOR,
        &args![t + 0x14, 8u32, 0x20u32, 0x0080_0170u32, TARGET_DESTRUCTOR],
    );
    for offset in [0x114u32, 0x2c4, 0x2cc] {
        typed_call!(
            animation::FAMILY,
            0x0063_3c90,
            animation::queued::pointer_init(e, Ptr::new(t + offset), Ptr::NULL)
        );
    }
    e.mem.set_u8(t + 0x118, 0);
    e.mem.set_u8(t + 0x129, 1);
    e.mem.set_f32(t + 0x28c, 0.0);
    let duration = typed_call!(
        game_update::FAMILY,
        0x0040_3e20,
        game_update::readers::setting_float(e, DISTORT_DURATION_SETTING)
    );
    let duration = x87_quiet_bits(e.mem.u32(duration));
    e.mem.set_u32(t + 0x290, duration);
    e.mem.set_u8(t + 0x298, 0);
    e.mem.set_u8(t + 0x284, 0);
    e.mem.set_f32(t + 0x2ac, 0.0);
    e.mem.set_f32(t + 0x2b0, 0.0);
    e.mem.set_f32(t + 0x2c0, 0.0);
    let now = typed_call!(
        scene::FAMILY,
        0x0082_5c00,
        scene::frame::word_at_14(e, Ptr::new(TIME_GLOBALS))
    );
    let now = f64::from(now);
    let random = typed_call!(crt::FAMILY, 0x00ec_adb8, crt::math::rand(e));
    let interval = typed_call!(
        multibound::FAMILY,
        0x0043_d4d0,
        multibound::getters::setting_value(e, Ptr::new(DISTORT_INTERVAL_SETTING))
    );
    let part = random % e.mem.i32(interval);
    e.mem
        .set_u32(t + 0x294, x87_store32(x87_add(f64::from(part), now)));
    e.mem.set_u8(t + 0x2b4, 0);
    e.mem.set_u8(t + 0x2b5, 0);
    e.mem.set_u32(t + 0x240, 0);
    e.mem.set_u32(t + 4, 0);
    typed_call!(
        scene::FAMILY,
        0x0066_b0d0,
        scene::helpers::pointer_assign(e, Ptr::new(t + 8), Ptr::NULL)
    );
    let name = typed_call!(
        game_update::FAMILY,
        0x0040_3df0,
        game_update::readers::setting_string(e, SCANLINES_TEXTURE_SETTING)
    );
    typed_call!(
        shader::FAMILY,
        0x00b5_5840,
        shader::manager::get_texture(e, Ptr::new(name), true, Ptr::new(t + 0x2c4), false, false)
    );
    e.mem.set_u32(t, 0);
    e.mem.set_u32(t + 0x0c, 0);
    e.mem.set_i32(t + 0x10, -1);
    let block = typed_call!(crt::FAMILY, 0x00aa_13e0, crt::ni_file::allocate(e, 0x280));
    let accumulator = if block == 0 {
        0
    } else {
        typed_call!(
            shader::FAMILY,
            0x00b6_60d0,
            shader::accumulator_passes::construct(e, Ptr::new(block), 0x65, 1, 0x2f7)
        )
        .addr()
    };
    typed_call!(
        scene::FAMILY,
        0x0066_b0d0,
        scene::helpers::pointer_assign(e, Ptr::new(t + 0x2cc), Ptr::new(accumulator))
    );
    let accumulator = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, t + 0x2cc));
    typed_call!(
        scripts::FAMILY,
        0x005d_b4c0,
        scripts::fields::tesscriptfunctions_write_u8_at_16c(e, Ptr::new(accumulator), 0)
    );
    e.mem.set_u32(t + 0x2c8, 1);
    for i in 0..0x10u32 {
        e.mem.set_u8(t + i + 0x119, 0);
        e.mem.set_u32(t + i * 4 + 0x16c, 0);
        e.mem.set_u32(t + i * 4 + 0x12c, 0);
        e.mem.set_u8(t + i + 0x1ac, 0);
    }
    this
}

const PARTIAL_QUERIES: u32 = 0x12c;
const ENTIRE_QUERIES: u32 = 0x16c;

// The two query arrays are indexed by the current limb. Callbacks can change
// that index or replace a query, so resolve the slot again after every call.
fn query_slot(e: &Engine, base: u32, table: u32) -> u32 {
    let limb = e.mem.u32(base + 0x23c);
    base.wrapping_add(table).wrapping_add(limb.wrapping_mul(4))
}
fn start_query(e: &mut Engine, base: u32, table: u32) {
    let old = e.mem.u32(query_slot(e, base, table));
    if old != 0 {
        typed_call!(
            cell_refs::FAMILY,
            0x004a_4410,
            cell_refs::destroy::scalar_deleting_destructor_9(e, Ptr::new(old), 1)
        );
    }
    let block = typed_call!(crt::FAMILY, 0x0040_1000, crt::crt_a::operator_new(e, 4));
    let query = if !block.is_null() {
        typed_call!(
            multibound::FAMILY,
            0x00c4_ecf0,
            multibound::portals::new_query(e, block)
        )
        .addr()
    } else {
        0
    };
    let slot = query_slot(e, base, table);
    e.mem.set_u32(slot, query);

    let query = e.mem.u32(query_slot(e, base, table));
    typed_call!(
        multibound::FAMILY,
        0x00c4_ed70,
        multibound::portals::begin_query(e, Ptr::new(query))
    );
}
fn finish_query(e: &mut Engine, base: u32, table: u32) {
    let query = e.mem.u32(query_slot(e, base, table));
    if query == 0 {
        let message = if table == PARTIAL_QUERIES {
            NO_PARTIAL_QUERY_TEXT
        } else {
            NO_ENTIRE_QUERY_TEXT
        };
        e.call(PRINT_MESSAGE, &args![message]);
        return;
    }
    typed_call!(
        multibound::FAMILY,
        0x00c4_edb0,
        multibound::portals::end_query(e, Ptr::new(query))
    );
    if table == PARTIAL_QUERIES {
        let limb = e.mem.u32(base + 0x23c);
        e.mem.set_u8(base.wrapping_add(0x119).wrapping_add(limb), 1);
    }
}
fn suspend_refraction(e: &mut Engine, base: u32, value: u32) -> Option<(u32, u32)> {
    let target = e.mem.u32(base + 4);
    let actor = if e.vcall(target, 0x100, &args![]).bool() {
        e.mem.u32(base + 4)
    } else {
        0
    };
    let _alpha = if actor != 0 {
        x87_store32(e.vcall(actor, 0x420, &args![]).f64())
    } else {
        x87_store32(1.0)
    };
    let mut extra = 0;
    e.mem.set_u32(value, x87_store32(0.0));
    let player = e.global::<u32>(PLAYER);
    e.call(HANDLE_ENTRY_POINT, &args![0x45u32, player, value]);
    if actor != 0
        && typed_call!(
            scripts::FAMILY,
            0x005d_43c0,
            scripts::fields::tesscriptfunctions_member_address_at_44(e, actor)
        ) != 0
        && x87_load32(e.mem.u32(value)) > e.global::<f64>(ZERO_DOUBLE)
    {
        let list = typed_call!(
            scripts::FAMILY,
            0x005d_43c0,
            scripts::fields::tesscriptfunctions_member_address_at_44(e, actor)
        );
        extra = typed_call!(
            extra_data::FAMILY,
            0x0042_2820,
            extra_data::followers::refraction_property_extra(e, list)
        );
    }

    if extra == 0 || actor == 0 {
        return None;
    }
    let saved = x87_quiet_bits(e.mem.u32(extra + 0xc));
    e.vcall(actor, 0x384, &args![0u32, x87_store32(0.0)]);
    Some((actor, saved))
}

// Typed from 00800f30
#[allow(clippy::too_many_arguments)]
pub fn draw_target_to_texture(
    e: &mut Engine,
    this: Ptr,
    texture: u32,
    mode: i32,
    flag: u8,
    word: u32,
    stop_word: u32,
    finish: u8,
) {
    let target = e.mem.u32(this.addr() + 4);
    if e.vcall(target, 0x22c, &args![0u32]).bool() {
        return;
    }
    engine_core::native_draw::pass(e, engine_core::native_draw::Pass::ImageSpace, |e| {
        draw_target_in(e, this, texture, mode, flag, word, stop_word, finish)
    });
}

#[allow(clippy::too_many_arguments)]
fn draw_target_in(
    e: &mut Engine,
    this: Ptr,
    texture: u32,
    mode: i32,
    flag: u8,
    word: u32,
    stop_word: u32,
    finish: u8,
) {
    let base = this.addr();
    let renderer = typed_call!(
        cell_refs::FAMILY,
        0x0043_c4b0,
        cell_refs::fields::model_loader_renderer(e)
    );
    e.with_stack(0x28, |e, frame| {
        let zero_color = frame.addr();
        let saved_color = frame.addr() + 0x10;
        let value = frame.addr() + 0x24;
        let zero = f32::from_bits(x87_store32(0.0));
        typed_call!(
            extra_data::FAMILY,
            0x0041_4430,
            extra_data::records::color_new(e, saved_color, zero, zero, zero, zero)
        );
        e.vcall(renderer, 0xb4, &args![saved_color]);
        let color = typed_call!(
            extra_data::FAMILY,
            0x0041_4430,
            extra_data::records::color_new(e, zero_color, zero, zero, zero, zero)
        );
        e.vcall(renderer, 0xac, &args![color]);
        if typed_call!(
            cell_refs::FAMILY,
            0x004e_9510,
            cell_refs::methods::teswater_test_render_global_object(e)
        ) {
            let stopped = typed_call!(
                scene::FAMILY,
                0x00b6_b260,
                scene::frame::render_target_group(e, Ptr::new(texture))
            );
            typed_call!(
                shader::FAMILY,
                0x00b6_b8d0,
                shader::render_targets::begin_default(e, stop_word, stopped)
            );
        }
        e.set_global(DRAWING_VATS_TARGET, 1u8);
        e.set_global(DRAWING_VATS_TARGET_MIRROR, 1u8);
        let occluding = e.mem.u8(base + 0x118);
        let refraction = suspend_refraction(e, base, value);
        let query_table = match (occluding != 0, mode) {
            (true, 2) => Some(PARTIAL_QUERIES),
            (true, 1) => Some(ENTIRE_QUERIES),
            _ => None,
        };
        if let Some(table) = query_table {
            start_query(e, base, table);
        }
        let accumulator = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, base + 0x2cc));
        typed_call!(
            cell_refs::FAMILY,
            0x004a_1040,
            cell_refs::fields::bgsdecalmanager_write_u32_at_19c(e, Ptr::new(accumulator), 8)
        );
        typed_call!(
            draw::FAMILY,
            0x00b4_f450,
            draw::own::select_shader_mode(e, 8)
        );
        typed_call!(
            super::FAMILY,
            0x0080_1420,
            super::methods::fovatseffectmanager_invoke_draw(e, this, flag, word)
        );
        typed_call!(
            draw::FAMILY,
            0x00b4_f450,
            draw::own::select_shader_mode(e, 0)
        );
        let accumulator = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, base + 0x2cc));
        typed_call!(
            cell_refs::FAMILY,
            0x004a_1040,
            cell_refs::fields::bgsdecalmanager_write_u32_at_19c(e, Ptr::new(accumulator), 0)
        );
        if let Some(table) = query_table {
            finish_query(e, base, table);
        }
        if finish != 0 {
            typed_call!(
                shader::FAMILY,
                0x00b6_b790,
                shader::render_targets::leave_mode(e)
            );
        }
        if let Some((actor, saved)) = refraction {
            e.vcall(actor, 0x384, &args![1u32, saved]);
        }
        e.set_global(DRAWING_VATS_TARGET, 0u8);
        e.set_global(DRAWING_VATS_TARGET_MIRROR, 0u8);
        e.vcall(renderer, 0xac, &args![saved_color]);
    });
}

pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x007f_fec0, construct(Ptr) -> Ptr),
        entry!(
            0x0080_0f30,
            draw_target_to_texture(Ptr, u32, i32, u8, u32, u32, u8)
        ),
    ]
}
