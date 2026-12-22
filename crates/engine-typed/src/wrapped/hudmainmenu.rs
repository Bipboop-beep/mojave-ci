use engine_core::prelude::*;
use engine_core::x87::{x87_quiet, x87_step, X87Step};

#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

layout! {
    /// `HUDMainMenu` (Xbox PDB), 0x278 bytes. The offsets used here are
    /// confirmed by the PC instructions in this unit.
    pub struct HUDMainMenu: 0x278 {
        0x028 pTiles: u32,
        0x184 pActive: Ptr,
        0x188 fSeenLevel: f32,
        0x194 uiMessageStartTime: u32,
        0x1a8 pCurrSubtitle: Ptr,
        0x1b8 pLastObject: Ptr,
        0x1bc iHUDVisibilityMenuModeFlags: i32,
        0x1c0 iHUDVisibilityUserSettings: i32,
        0x1c4 eMenuMode: i32,
        0x1fc bScopeVisible: bool,
        0x204 bXPMeterFinishedMoving: bool,
        0x205 bForceObjectiveReminders: bool,
        0x208 uiKillRegionDisplay: u32,
        0x20c pQuestList: Ptr,
        0x210 iCompassImageWidth: i32,
        0x214 iCompassDisplayWidth: i32,
        0x218 iCompassHalfAngle: i32,
        0x21c pCurrentEnemy: Ptr,
        0x220 bWasSneaking: bool,
        0x244 iEnemyHealthTimer: u32,
        0x248 uiQuestReminderTimer: u32,
        0x24c uiDDTdisplayTimer: i32,
        0x250 uiEnemyDDTdisplayTimer: i32,
        0x254 bKillQuestUpdates: bool,
        0x260 bQuestNameShowing: bool,
        0x261 bObjectiveNameShowing: bool,
        0x274 fShake: f32,
    }
}

fn current_hud(e: &Engine) -> u32 {
    e.mem.u32(0x011d_96c0)
}

fn current_player(e: &Engine) -> u32 {
    e.mem.u32(0x011d_ea3c)
}

fn hud_field(e: &Engine, offset: u32) -> u32 {
    e.mem.u32(current_hud(e) + offset)
}

fn set_hud_field(e: &mut Engine, offset: u32, value: u32) {
    let menu = current_hud(e);
    e.mem.set_u32(menu + offset, value);
}

/// The menu `HUDMainMenu::Create` lays out.
#[derive(Clone, Copy)]
struct HudLayout {
    menu: u32,
}

fn create_brightness(e: &mut Engine, offset: u32, level: u32) {
    let current_tile = hud_field(e, offset);
    typed_call!(crate::interface::FAMILY, 0x0077_4800, crate::interface::control::hud_main_menu_set_brightness(e, crate::word_as(Ptr::<()>::new(current_tile)), crate::word_as(level)); inline);
}

fn create_trait(e: &mut Engine, offset: u32, trait_id: u32, value: u32) {
    let current_tile = hud_field(e, offset);
    hud_trait(e, current_tile, trait_id, value);
}

fn create_float(e: &mut Engine, offset: u32, trait_id: u32, value: f32) {
    let current_tile = hud_field(e, offset);
    hud_set_float(e, current_tile, trait_id, value);
}

fn create_get_float(e: &mut Engine, offset: u32, trait_id: u32) -> X87Step {
    let current_tile = hud_field(e, offset);
    x87_step(
        typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_11b0,
            crate::dispatch::tile::get_float(
                e,
                crate::word_as(current_tile),
                crate::word_as(trait_id)
            )
        )
        .into_ret()
        .f64(),
    )
}

#[derive(Clone, Copy)]
struct HudDimensions {
    screen_width: i32,
    screen_height: i32,
    bracket_width: i32,
    bracket_height: i32,
    original_x: u32,
    total_width: u32,
    image_width: u32,
}

fn create_action_points(e: &mut Engine, hud: HudLayout, d: HudDimensions) {
    hud.lookup(e, 0x114, 0x0106_7858);
    let left = x87_step(f64::from(
        d.screen_width.wrapping_sub(d.bracket_width.wrapping_mul(2)),
    ));
    let inner = left - create_get_float(e, 0x114, 0xfb1);
    let x = (inner + e.global::<f64>(0x0101_db88)).single();
    create_float(e, 0x114, 0xfa1, x);
    let y = (x87_step(f64::from(
        d.screen_height
            .wrapping_sub(d.bracket_height.wrapping_mul(2)),
    )) - create_get_float(e, 0x114, 0xfb0))
    .single();
    create_float(e, 0x114, 0xfa2, y);
    create_trait(e, 0x114, 0xfa8, 1);
    hud.render(e, 0xd4, 0x114, 0x0107_3400);
    create_brightness(e, 0xd4, 2);
    create_trait(e, 0xd4, 0xfa1, (-0x25_i32) as u32);
    hud.render(e, 0x44, 0x114, 0x0107_33f0);
    create_trait(e, 0x44, d.original_x, 0x146);
    let meter_height: f32 = e.global(0x0107_33ec);
    create_float(e, 0x44, 0xfa2, meter_height);
    create_brightness(e, 0x44, 3);
    hud.render(e, 0x48, 0x114, 0x0107_33d0);
    create_trait(e, 0x48, 0xfa1, 0x13b);
    create_trait(e, 0x48, 0xfa2, 8);
    create_brightness(e, 0x48, 0);
    hud.render(e, 0x58, 0x114, 0x0107_33d0);
    create_trait(e, 0x58, 0xfa1, 0x13b);
    create_trait(e, 0x58, 0xfa2, 0x50);
    create_trait(e, 0x58, 0xfb9, 7);
    create_brightness(e, 0x58, 0);
    hud.render(e, 0x4c, 0x114, 0x0107_33d0);
    create_trait(e, 0x4c, 0xfa1, 0x50);
    let y = create_get_float(e, 0x58, 0xfa2).single();
    create_float(e, 0x4c, 0xfa2, y);
    create_trait(e, 0x4c, 0xfb9, 7);
    let label = typed_call!(
        crate::game_update::FAMILY,
        0x0040_3df0,
        crate::game_update::readers::setting_string(e, crate::word_as(0x011d_4da4_u32))
    )
    .into_ret()
    .u32();
    let current_tile = hud_field(e, 0x4c);
    hud_set_text(e, current_tile, label);
    create_brightness(e, 0x4c, 0);
    hud.render(e, 0x50, 0x114, 0x0107_33f0);
    create_trait(e, 0x50, d.original_x, 0x5a);
    let y = (create_get_float(e, 0x58, 0xfa2) + e.global::<f64>(0x0102_1928)).single();
    create_float(e, 0x50, 0xfa2, y);
    let current_tile = hud_field(e, 0x50);
    typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_1350,
        crate::dispatch::tile::set_string(
            e,
            crate::word_as(current_tile),
            crate::word_as(0xfcc_u32),
            crate::word_as(0x0107_33b4_u32),
            crate::word_as(1_u32)
        )
    );
    create_trait(e, 0x50, d.total_width, 0x3c);
    create_trait(e, 0x50, d.image_width, 1);
    create_trait(e, 0x50, 0xfb8, 200);
    create_brightness(e, 0x50, 3);
    hud.render(e, 0x54, 0x114, 0x0107_3398);
    let y = (create_get_float(e, 0x58, 0xfa2) + e.global::<f64>(0x0102_1928)).single();
    create_float(e, 0x54, 0xfa2, y);
    create_brightness(e, 0x54, 4);
    hud.lookup(e, 0x180, 0x0106_ed0c);
    let first = create_get_float(e, 0x114, 0xfa1);
    let second = create_get_float(e, 0x4c, 0xfa1);
    let third = create_get_float(e, 0x50, 0xfa1);
    let fourth = create_get_float(e, 0x54, 0xfb1);
    let x = (first
        + second
        + third
        + fourth * e.global::<f64>(0x0101_de30)
        + e.global::<f64>(0x0102_40b0))
    .single();
    create_float(e, 0x180, 0xfa1, x);
    let y = (create_get_float(e, 0x114, 0xfa2) + create_get_float(e, 0x50, 0xfa2)).single();
    create_float(e, 0x180, 0xfa2, y);
    let height = create_get_float(e, 0x54, 0xfb0).single();
    create_float(e, 0x180, 0xfb0, height);
    create_trait(e, 0x180, 0xfa3, 0);
}

fn create_hit_points(e: &mut Engine, hud: HudLayout, d: HudDimensions) {
    hud.lookup(e, 0x118, 0x0107_338c);
    create_trait(
        e,
        0x118,
        0xfa1,
        d.bracket_width.wrapping_mul(2).wrapping_add(10) as u32,
    );
    let y = (x87_step(f64::from(
        d.screen_height
            .wrapping_sub(d.bracket_height.wrapping_mul(2)),
    )) - create_get_float(e, 0x118, 0xfb0))
    .single();
    create_float(e, 0x118, 0xfa2, y);
    create_trait(e, 0x118, 0xfa8, 1);
    hud.render(e, 0xd0, 0x118, 0x0107_3374);
    create_brightness(e, 0xd0, 2);
    hud.render(e, 0x2c, 0x118, 0x0107_33f0);
    create_trait(e, 0x2c, d.original_x, 0x14);
    let meter_height: f32 = e.global(0x0107_33ec);
    create_float(e, 0x2c, 0xfa2, meter_height);
    create_brightness(e, 0x2c, 3);
    hud.render(e, 0x30, 0x118, 0x0107_33d0);
    create_trait(e, 0x30, 0xfa1, 0x35);
    create_trait(e, 0x30, 0xfa2, 8);
    create_brightness(e, 0x30, 0);
    hud.render(e, 0x40, 0x118, 0x0107_335c);
    hud.render(e, 0x34, 0x40, 0x0107_3340);
    create_trait(e, 0x34, 0xfa2, 0x1e);
    create_trait(e, 0x34, 0xfad, 4);
    hud.render(e, 0x38, 0x40, 0x0107_3340);
    create_trait(e, 0x38, 0xfa2, 0x1e);
    create_trait(e, 0x38, 0xfad, 3);
    hud.render(e, 0x3c, 0x40, 0x0107_3340);
    create_trait(e, 0x3c, 0xfa2, 10);
    create_trait(e, 0x3c, 0xfad, 2);
    let mut index = 0_i32;
    loop {
        let setting = typed_call!(
            crate::multibound::FAMILY,
            0x0043_d4d0,
            crate::multibound::getters::setting_value(e, crate::word_as(0x011d_32d0_u32))
        )
        .into_ret()
        .u32();
        if index >= e.mem.i32(setting) {
            break;
        }
        hud.render_template(e, 0x3c, 0x0107_332c);
        index = index.wrapping_add(1);
    }
    for _ in 0..10 {
        hud.render_template(e, 0x38, 0x0107_3310);
    }
    hud.render_template(e, 0x38, 0x0107_32f0);
    for _ in 0..10 {
        hud.render_template(e, 0x34, 0x0107_32d0);
    }
}

fn create_radiation_enemy_quest(e: &mut Engine, hud: HudLayout, d: HudDimensions) {
    hud.lookup(e, 0x11c, 0x0107_32c0);
    let x = (x87_step(f64::from(
        d.screen_width.wrapping_sub(d.bracket_width.wrapping_mul(2)),
    )) - create_get_float(e, 0x11c, 0xfb1)
        - e.global::<f64>(0x0102_fc70))
    .single();
    create_float(e, 0x11c, 0xfa1, x);
    create_trait(e, 0x11c, 0xfa2, d.bracket_height.wrapping_mul(2) as u32);
    hud.child(e, 0x6c, 0x11c, 0x0107_32ac);
    hud.child(e, 0x70, 0x11c, 0x0107_3298);
    hud.child(e, 0x78, 0x11c, 0x0107_3288);
    hud.child(e, 0x74, 0x11c, 0x0107_3270);
    let current_tile = hud_field(e, 0x74);
    hud_set_text(e, current_tile, 0x0107_326c);
    let text = typed_call!(
        crate::game_update::FAMILY,
        0x0040_3df0,
        crate::game_update::readers::setting_string(e, crate::word_as(0x011d_21d8_u32))
    )
    .into_ret()
    .u32();
    let current_tile = hud_field(e, 0x78);
    hud_set_text(e, current_tile, text);

    hud.lookup(e, 0x120, 0x0107_3260);
    let half_screen = d.screen_width / 2;
    let enemy_width = create_get_float(e, 0x120, 0xfb1);
    let half: f64 = e.global(0x0101_1590);
    let x = (x87_step(f64::from(half_screen)) - enemy_width / half).single();
    create_float(e, 0x120, 0xfa1, x);
    let y = (create_get_float(e, 0x118, 0xfa2) + e.global::<f64>(0x0103_5810)).single();
    create_float(e, 0x120, 0xfa2, y);
    create_trait(e, 0x120, 0xfa8, 1);
    create_trait(e, 0x120, 0xff4, 2);
    hud.render(e, 0x7c, 0x120, 0x0107_3240);
    create_brightness(e, 0x7c, 1);
    create_trait(e, 0x7c, 0xfa3, 1);
    hud.render(e, 0x80, 0x120, 0x0107_33f0);
    create_trait(e, 0x80, d.original_x, 0xab);
    create_trait(e, 0x80, d.total_width, 0xf0);
    create_trait(e, 0x80, 0xfa2, 3);
    create_brightness(e, 0x80, 3);
    create_trait(e, 0x80, 0xfa3, 1);
    hud.render(e, 0x84, 0x120, 0x0107_3220);
    create_trait(e, 0x84, 0xfa1, 0xaa);
    create_trait(e, 0x84, 0xfa2, 0x23);
    create_trait(e, 0x84, 0xfba, 0x15e);
    create_brightness(e, 0x84, 0);

    let quest_y = d.bracket_height.wrapping_mul(2).wrapping_add(0xaa);
    hud.lookup(e, 0x124, 0x0107_3210);
    create_trait(
        e,
        0x124,
        0xfa1,
        d.bracket_width.wrapping_mul(2).wrapping_add(0xf) as u32,
    );
    create_trait(e, 0x124, 0xfa2, quest_y as u32);
    hud.child(e, 0x5c, 0x124, 0x0107_3204);
    hud.child(e, 0x60, 0x124, 0x0107_31f8);
    for _ in 0..0x40 {
        hud.render_template(e, 0x60, 0x0107_31dc);
    }
    for _ in 0..0x20 {
        hud.render_template(e, 0x5c, 0x0107_31c0);
    }
    for _ in 0..0x20 {
        hud.render_template(e, 0x5c, 0x0107_31dc);
    }
}

/// The height of one line of a text tile's font. `copied`: read where the callee answers, else from the local it fills.
fn create_text_height(e: &mut Engine, text_offset: u32, copied: bool) -> f32 {
    let font_size = create_get_float(e, text_offset, 0xfba).single();
    let font_raw = create_get_float(e, text_offset, 0xfb9);
    let font = x87_to_int(e, font_raw.value());
    e.with_stack(12, |e, dimensions| {
        let manager = typed_call!(
            crate::scripts::FAMILY,
            0x005b_d5b0,
            crate::scripts::fields::tesscriptfunctions_read_debug_line_array(e)
        )
        .into_ret()
        .u32();
        let measured = typed_call!(
            crate::dispatch::FAMILY,
            0x00a1_b020,
            crate::dispatch::text_layout::manager_calculate_string_dimensions(
                e,
                crate::word_as(manager),
                crate::word_as(dimensions),
                crate::word_as(0x0107_3198_u32),
                crate::word_as(font),
                crate::word_as(font_size),
                crate::word_as(0_u32)
            )
        )
        .addr();
        let from = if copied { measured } else { dimensions.addr() };
        e.mem.f32(from + 4)
    })
}

fn create_region_reticle_sneak_messages(e: &mut Engine, hud: HudLayout, d: HudDimensions) {
    hud.lookup(e, 0x128, 0x0107_31b0);
    create_trait(
        e,
        0x128,
        0xfa1,
        d.bracket_width.wrapping_mul(2).wrapping_add(0xf) as u32,
    );
    let y = (create_get_float(e, 0x118, 0xfa2) - e.global::<f64>(0x0107_31a8)).single();
    create_float(e, 0x128, 0xfa2, y);
    hud.render(e, 0x64, 0x128, 0x0107_31dc);
    create_brightness(e, 0x64, 0);
    create_trait(e, 0x64, 0xfa3, 1);
    let text_height = create_text_height(e, 0x64, false);
    create_float(e, 0x64, 0xfa2, x87_quiet(text_height));
    hud.render(e, 0x68, 0x128, 0x0107_31dc);
    create_brightness(e, 0x68, 0);
    create_trait(e, 0x68, 0xfa3, 1);
    create_float(e, 0x68, 0xfa2, x87_quiet(text_height));

    hud.lookup(e, 0x12c, 0x0107_3188);
    let center_width = create_get_float(e, 0x12c, 0xfb1);
    let half: f64 = e.global(0x0101_1590);
    let x = (x87_step(f64::from(d.screen_width / 2))
        - center_width / half
        - e.global::<f64>(0x0102_1928))
    .single();
    create_float(e, 0x12c, 0xfa1, x);
    let center_height = create_get_float(e, 0x12c, 0xfb0);
    let half: f64 = e.global(0x0101_1590);
    let y = (x87_step(f64::from(d.screen_height / 2))
        - center_height / half
        - e.global::<f64>(0x0102_1928))
    .single();
    create_float(e, 0x12c, 0xfa2, y);
    create_trait(e, 0x12c, 0xfa8, 1);
    create_trait(e, 0x12c, 0xfa3, 1);
    hud.render(e, 0xf4, 0x12c, 0x0107_3170);
    create_trait(e, 0xf4, 0xff4, 1);
    create_trait(e, 0xf4, 0xfa3, 1);

    hud.lookup(e, 0x130, 0x0107_3164);
    create_trait(e, 0x130, 0xfa1, (d.screen_width / 2) as u32);
    create_trait(e, 0x130, 0xfa2, d.bracket_height.wrapping_mul(2) as u32);
    create_trait(e, 0x130, 0xfa8, 1);
    create_trait(e, 0x130, 0xfa3, 0);
    hud.child(e, 0x88, 0x130, 0x0107_3158);
    create_trait(e, 0x88, 0xfa9, 0);

    hud.lookup(e, 0x134, 0x0107_314c);
    create_trait(
        e,
        0x134,
        0xfa1,
        d.bracket_width.wrapping_mul(2).wrapping_sub(5) as u32,
    );
    create_trait(
        e,
        0x134,
        0xfa2,
        d.bracket_height.wrapping_mul(2).wrapping_add(0x19) as u32,
    );
    create_trait(e, 0x134, 0xfa8, 1);
    hud.render(e, 0x8c, 0x134, 0x0107_3134);
    create_brightness(e, 0x8c, 6);
    hud.render(e, 0x90, 0x134, 0x0107_31dc);
    create_brightness(e, 0x90, 0);
    for (trait_id, value) in [
        (0xfa1, 0x82),
        (0xfa2, 5),
        (0xfba, 0x140),
        (0xfad, 2),
        (0xfa9, 0),
        (0xfa3, 1),
    ] {
        create_trait(e, 0x90, trait_id, value);
    }
    hud.render(e, 0x94, 0x134, 0x0107_3118);
    create_brightness(e, 0x94, 1);
}

fn create_centered_text(e: &mut Engine, hud: HudLayout, offset: u32, y: u32, label: Option<u32>) {
    hud.render(e, offset, 0x138, 0x0107_3220);
    create_brightness(e, offset, 0);
    let width = create_get_float(e, 0x138, 0xfb1);
    let half: f64 = e.global(0x0101_1590);
    create_float(e, offset, 0xfa1, (width / half).single());
    let width = create_get_float(e, 0x138, 0xfb1).single();
    create_float(e, offset, 0xfba, width);
    create_trait(e, offset, 0xfa2, y);
    if let Some(label_setting) = label {
        create_trait(e, offset, 0xfa9, 0);
        let label = typed_call!(
            crate::game_update::FAMILY,
            0x0040_3df0,
            crate::game_update::readers::setting_string(e, crate::word_as(label_setting))
        )
        .into_ret()
        .u32();
        let current_tile = hud_field(e, offset);
        hud_set_text(e, current_tile, label);
        create_trait(e, offset, 0xfa3, 0);
    }
}

fn create_info_subtitles(e: &mut Engine, hud: HudLayout, d: HudDimensions) {
    hud.lookup(e, 0x138, 0x0107_3110);
    let center_width = create_get_float(e, 0x138, 0xfb1);
    let half: f64 = e.global(0x0101_1590);
    let x = (x87_step(f64::from(d.screen_width / 2)) - center_width / half).single();
    create_float(e, 0x138, 0xfa1, x);
    let top = x87_step(f64::from(
        d.screen_height
            .wrapping_sub(d.bracket_height.wrapping_mul(2)),
    ));
    let inner = top - create_get_float(e, 0x138, 0xfb0);
    let y = (inner - e.global::<f64>(0x0101_db88)).single();
    create_float(e, 0x138, 0xfa2, y);
    create_trait(e, 0x138, 0xfa8, 1);
    hud.child(e, 0x9c, 0x138, 0x0107_30f8);
    hud.child(e, 0xa0, 0x9c, 0x0106_f46c);
    hud.child(e, 0xa4, 0x9c, 0x0106_f47c);
    create_brightness(e, 0x9c, 0);
    let width = create_get_float(e, 0x138, 0xfb1);
    let half: f64 = e.global(0x0101_1590);
    let half_width = (width / half).single();
    let trait_id = typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_1860,
        crate::dispatch::text_traits::lookup(e, crate::word_as(0x0106_ec90_u32))
    )
    .into_ret()
    .u32();
    create_float(e, 0x9c, trait_id, half_width);

    create_centered_text(e, hud, 0xa8, 0, None);
    let height = create_text_height(e, 0xa8, true);
    create_float(e, 0xa8, 0x100c, x87_quiet(height));
    create_centered_text(e, hud, 0xac, 0x41, Some(0x011d_2454));
    create_centered_text(e, hud, 0xb0, 0x41, Some(0x011d_1f68));
    hud.render(e, 0xb4, 0x138, 0x0107_33d0);
    create_brightness(e, 0xb4, 0);
    let width = create_get_float(e, 0x138, 0xfb1);
    let half: f64 = e.global(0x0101_1590);
    create_float(e, 0xb4, 0xfa1, (width / half - 25.0).single());
    create_trait(e, 0xb4, 0xfa2, 0x3c);
    let alpha = x87_quiet(e.mem.f32(0x011d_979c));
    create_float(e, 0xb4, 0xfa9, alpha);
    hud.render(e, 0xb8, 0x138, 0x0107_31dc);
    create_brightness(e, 0xb8, 0);
    create_trait(e, 0xb8, 0xfa1, 10);
    create_trait(e, 0xb8, 0xfa2, 0x3c);
    hud.render(e, 0xbc, 0x138, 0x0107_33d0);
    create_brightness(e, 0xbc, 0);
    let width = create_get_float(e, 0x138, 0xfb1);
    create_float(e, 0xbc, 0xfa1, (width - 30.0).single());
    create_trait(e, 0xbc, 0xfa2, 0x3c);
    let alpha = x87_quiet(e.mem.f32(0x011d_979c));
    create_float(e, 0xbc, 0xfa9, alpha);
    hud.render(e, 0xc0, 0x138, 0x0107_31dc);
    create_brightness(e, 0xc0, 0);
    let width = create_get_float(e, 0x138, 0xfb1);
    let half: f64 = e.global(0x0101_1590);
    create_float(e, 0xc0, 0xfa1, (width / half + 5.0).single());
    create_trait(e, 0xc0, 0xfa2, 0x3c);
    hud.render(e, 0xc4, 0x138, 0x0107_30e0);
    create_brightness(e, 0xc4, 2);

    hud.lookup(e, 0x13c, 0x0107_30d4);
    let width = create_get_float(e, 0x13c, 0xfb1);
    let half: f64 = e.global(0x0101_1590);
    create_float(
        e,
        0x13c,
        0xfa1,
        (x87_step(f64::from(d.screen_width / 2)) - width / half).single(),
    );
    // 0076dfad: the y read is the info box's (hud+0x138); the height and the
    // write are the subtitle tile's (hud+0x13c).
    let top = create_get_float(e, 0x138, 0xfa2);
    let height = create_get_float(e, 0x13c, 0xfb0);
    create_float(
        e,
        0x13c,
        0xfa2,
        (top - height - e.global::<f64>(0x0101_e2c0)).single(),
    );
    create_trait(e, 0x13c, 0xfa8, 1);
    hud.render(e, 0x98, 0x13c, 0x0107_3220);
    create_brightness(e, 0x98, 0);
    let width = create_get_float(e, 0x13c, 0xfb1);
    let half: f64 = e.global(0x0101_1590);
    create_float(e, 0x98, 0xfa1, (width / half).single());
    let width = create_get_float(e, 0x13c, 0xfb1).single();
    create_float(e, 0x98, 0xfba, width);
}

fn create_hotkeys_xp_breath_explosives(e: &mut Engine, hud: HudLayout, d: HudDimensions) {
    hud.lookup(e, 0x140, 0x0107_30cc);
    let x = (create_get_float(e, 0x114, 0xfa1) + e.global::<f64>(0x0101_5a38)).single();
    create_float(e, 0x140, 0xfa1, x);
    let y = (x87_step(f64::from(
        d.screen_height
            .wrapping_sub(d.bracket_height.wrapping_mul(2)),
    )) - create_get_float(e, 0x118, 0xfb0)
        - create_get_float(e, 0x140, 0xfb0)
        - e.global::<f64>(0x0102_fc70))
    .single();
    create_float(e, 0x140, 0xfa2, y);
    create_trait(e, 0x140, 0xfa8, 1);
    hud.render(e, 0xc8, 0x140, 0x0107_30b0);
    let current_menu = current_hud(e);
    let selector = hud_field(e, 0xc8);
    typed_call!(
        crate::interface::FAMILY,
        0x0070_1610,
        crate::interface::hotkeys_wheel::hotkeys_wheel_initialize(
            e,
            crate::word_as(current_menu + 0x1c8),
            crate::word_as(selector)
        )
    );
    hud.render(e, 0xcc, 0x140, 0x0107_3220);
    let width = create_get_float(e, 0x140, 0xfb1);
    let half: f64 = e.global(0x0101_1590);
    create_float(e, 0xcc, 0xfa1, (width / half).single());
    create_trait(e, 0xcc, 0xfa2, (-0x32_i32) as u32);
    create_trait(e, 0xcc, 0xfa3, 0);

    hud.lookup(e, 0x144, 0x0107_30a8);
    let left = d
        .screen_width
        .wrapping_sub(d.bracket_width.wrapping_mul(2))
        .wrapping_sub(0x186);
    let top = d
        .screen_height
        .wrapping_sub(d.bracket_height.wrapping_mul(2))
        .wrapping_sub(0x118);
    create_trait(e, 0x144, 0xfa1, left as u32);
    create_trait(e, 0x144, 0xfa2, top as u32);
    create_trait(e, 0x144, 0x1007, top as u32);
    for (offset, name) in [
        (0xdc, 0x0107_309c),
        (0xe0, 0x0107_3094),
        (0xe4, 0x0107_3088),
        (0xd8, 0x0107_307c),
        (0xe8, 0x0107_3070),
        (0xec, 0x0107_3064),
        (0xf0, 0x0107_3058),
    ] {
        hud.child(e, offset, 0x144, name);
    }

    hud.lookup(e, 0x148, 0x0107_304c);
    create_trait(e, 0x148, 0xfa1, (d.screen_width / 2) as u32);
    let y = (create_get_float(e, 0x130, 0xfa2) + e.global::<f64>(0x0107_2310)).single();
    create_float(e, 0x148, 0xfa2, y);
    hud.lookup(e, 0x14c, 0x0107_3030);
    create_trait(e, 0x14c, 0xfa1, (d.screen_width / 2) as u32);
    create_trait(e, 0x14c, 0xfa2, (d.screen_height / 2) as u32);
    for _ in 0..6 {
        hud.render_template(e, 0x14c, 0x0107_3010);
    }
}

fn cripple_scale(e: &Engine, size: f32, numerator: u32) -> X87Step {
    x87_step(f64::from(size)) * e.global::<f64>(numerator) / e.global::<f64>(0x0101_7a40)
}

fn create_crippled_part(
    e: &mut Engine,
    hud: HudLayout,
    offset: u32,
    name: u32,
    size: f32,
    width: u32,
    height: u32,
) {
    hud.child(e, offset, 0x150, name);
    create_float(e, offset, 0xfb8, x87_quiet(size));
    let scaled_width = cripple_scale(e, size, width).single();
    create_float(e, offset, 0xfb1, scaled_width);
    let scaled_height = cripple_scale(e, size, height).single();
    create_float(e, offset, 0xfb0, scaled_height);
}

fn create_crippled_limbs(e: &mut Engine, hud: HudLayout, d: HudDimensions) -> f32 {
    hud.lookup(e, 0x150, 0x0107_2ff8);
    let size: f32 = x87_quiet(e.global(0x0102_f0f8));
    create_trait(
        e,
        0x150,
        0xfa1,
        d.screen_width
            .wrapping_sub(d.bracket_width.wrapping_mul(2))
            .wrapping_sub(200) as u32,
    );
    create_trait(
        e,
        0x150,
        0xfa2,
        d.bracket_height.wrapping_mul(2).wrapping_add(100) as u32,
    );

    create_crippled_part(e, hud, 0xfc, 0x0101_f604, size, 0x0107_2ff0, 0x0107_2fe8);
    create_trait(e, 0xfc, 0xfa1, 0);
    create_trait(e, 0xfc, 0xfa2, 0x28);
    create_crippled_part(e, hud, 0xf8, 0x0105_c2c8, size, 0x0107_2fe0, 0x0102_40c0);
    let head_x = create_get_float(e, 0xfc, 0xfa1);
    let head_width = create_get_float(e, 0xfc, 0xfb1);
    let torso_width = create_get_float(e, 0xf8, 0xfb1);
    let half: f64 = e.global(0x0101_1590);
    create_float(
        e,
        0xf8,
        0xfa1,
        (head_x + (head_width - torso_width) / half).single(),
    );
    let head_y = create_get_float(e, 0xfc, 0xfa2);
    let head_height = create_get_float(e, 0xfc, 0xfb0);
    let torso_height = create_get_float(e, 0xf8, 0xfb0);
    let half: f64 = e.global(0x0101_1590);
    let offset = cripple_scale(e, size, 0x0102_40b8);
    create_float(
        e,
        0xf8,
        0xfa2,
        (head_y + (head_height - torso_height) / half + offset).single(),
    );

    create_crippled_part(e, hud, 0x100, 0x0107_2fd8, size, 0x0107_04e8, 0x0102_e430);
    let x = create_get_float(e, 0xfc, 0xfa1);
    let shift = cripple_scale(e, size, 0x0107_2fd0);
    create_float(e, 0x100, 0xfa1, (x + shift).single());
    let y = create_get_float(e, 0xfc, 0xfa2);
    let shift = cripple_scale(e, size, 0x0107_2fc8);
    create_float(e, 0x100, 0xfa2, (y + shift).single());

    create_crippled_part(e, hud, 0x104, 0x0107_2fb8, size, 0x0101_7a40, 0x0107_2fb0);
    let x = create_get_float(e, 0x100, 0xfa1);
    let shift = cripple_scale(e, size, 0x0106_6808);
    create_float(e, 0x104, 0xfa1, (x + shift).single());
    let y = create_get_float(e, 0x100, 0xfa2).single();
    create_float(e, 0x104, 0xfa2, y);

    create_crippled_part(e, hud, 0x108, 0x0107_2fa0, size, 0x0107_2f98, 0x0107_2f90);
    let x = create_get_float(e, 0x100, 0xfa1);
    let shift = cripple_scale(e, size, 0x0107_2f88);
    create_float(e, 0x108, 0xfa1, (x + shift).single());
    let y = create_get_float(e, 0x100, 0xfa2);
    let shift = cripple_scale(e, size, 0x0107_2f80);
    create_float(e, 0x108, 0xfa2, (y + shift).single());

    create_crippled_part(e, hud, 0x10c, 0x0107_2f70, size, 0x0107_2f68, 0x0106_ebd0);
    let x = create_get_float(e, 0x100, 0xfa1);
    let shift = cripple_scale(e, size, 0x0103_57a8);
    create_float(e, 0x10c, 0xfa1, (x + shift).single());
    let y = create_get_float(e, 0x100, 0xfa2);
    let shift = cripple_scale(e, size, 0x0107_2fc8);
    create_float(e, 0x10c, 0xfa2, (y + shift).single());

    create_crippled_part(e, hud, 0x110, 0x0107_2f58, size, 0x0107_2f50, 0x0106_ebd0);
    let x = create_get_float(e, 0x100, 0xfa1);
    let shift = cripple_scale(e, size, 0x0107_2f48);
    create_float(e, 0x110, 0xfa1, (x + shift).single());
    let y = create_get_float(e, 0x100, 0xfa2);
    let shift = cripple_scale(e, size, 0x0107_2f40);
    create_float(e, 0x110, 0xfa2, (y + shift).single());
    size
}

fn create_ddt_and_hardcore(e: &mut Engine, hud: HudLayout, icon_size: f32) {
    for (offset, name, visible) in [
        (0x154, 0x0107_2f38, 0_u32),
        (0x158, 0x0107_2f28, 1),
        (0x170, 0x0107_2f38, 1),
        (0x174, 0x0107_2f18, 1),
    ] {
        hud.lookup(e, offset, name);
        if matches!(offset, 0x154 | 0x170) {
            let first_x = create_get_float(e, 0x118, 0xfa1);
            let second_x = create_get_float(e, 0x118, 0xfb1);
            let shift: f64 = e.global(0x0102_0998);
            create_float(e, offset, 0xfa1, (first_x + second_x + shift).single());
            let first_y = create_get_float(e, 0x114, 0xfa2);
            let second_y = create_get_float(e, 0x40, 0xfa2);
            let shift: f64 = e.global(0x0102_40b8);
            create_float(e, offset, 0xfa2, (first_y + second_y - shift).single());
        } else {
            let first_x = create_get_float(e, 0x120, 0xfa1);
            let second_x = create_get_float(e, 0x80, 0xfa1);
            let shift: f64 = e.global(0x0102_f070);
            create_float(e, offset, 0xfa1, (first_x + second_x - shift).single());
            let first_y = create_get_float(e, 0x120, 0xfa2);
            let second_y = create_get_float(e, 0x80, 0xfa2);
            create_float(e, offset, 0xfa2, (first_y + second_y).single());
        }
        create_brightness(e, offset, 0);
        create_trait(e, offset, 0xfa3, visible);
        if matches!(offset, 0x158 | 0x174) {
            create_trait(e, offset, 0xff4, 2);
        }
    }
    hud.lookup(e, 0x15c, 0x0107_2f08);
    let first_x = create_get_float(e, 0x114, 0xfa1);
    let second_x = create_get_float(e, 0x58, 0xfa1);
    let shift: f64 = e.global(0x0107_2f00);
    create_float(e, 0x15c, 0xfa1, (first_x + second_x - shift).single());
    let first_y = create_get_float(e, 0x114, 0xfa2);
    let second_y = create_get_float(e, 0x58, 0xfa2);
    create_float(e, 0x15c, 0xfa2, (first_y + second_y).single());
    create_brightness(e, 0x15c, 0);
    create_trait(e, 0x15c, 0xfa3, 1);

    hud.lookup(e, 0x160, 0x0107_2eec);
    let x = (create_get_float(e, 0x118, 0xfa1) + e.global::<f64>(0x0106_c948)).single();
    create_float(e, 0x160, 0xfa1, x);
    let y = create_get_float(e, 0x118, 0xfa2).single();
    create_float(e, 0x160, 0xfa2, y);
    create_brightness(e, 0x160, 0);
    create_trait(e, 0x160, 0xfa3, 1);
    create_trait(e, 0x160, 0xfa8, 1);
    hud.child(e, 0x164, 0x160, 0x0106_75c0);
    create_trait(e, 0x164, 0xfa1, 0);
    create_trait(e, 0x164, 0xfa2, 0);
    // UI Organizer's short jumps (0076f688 here, then one per tile below) skip the zooms.
    if !uio_skips_zoom(e, 0x0076_f688, 0x164) {
        create_float(e, 0x164, 0xfb8, x87_quiet(icon_size));
    }
    create_trait(e, 0x164, 0xfa9, 0);
    let first = (0x16c, 0x0106_75b8);
    hardcore_text(e, hud, 0x0076_f742, first, &[0x164], icon_size);
    let second = (0x168, 0x0106_37d4);
    hardcore_text(e, hud, 0x0076_f824, second, &[0x16c, 0x164], icon_size);
    let third = (0x178, 0x0105_afd0);
    let before = [0x16c, 0x164, 0x168];
    hardcore_text(e, hud, 0x0076_f92d, third, &before, icon_size);
    let fourth = (0x17c, 0x0107_2ee4);
    let before = [0x16c, 0x164, 0x168, 0x178];
    hardcore_text(e, hud, 0x0076_fa5e, fourth, &before, icon_size);
}

/// One of the hardcore texts, right of those in `predecessors`.
fn hardcore_text(
    e: &mut Engine,
    hud: HudLayout,
    site: u32,
    (offset, name): (u32, u32),
    predecessors: &[u32],
    icon_size: f32,
) {
    hud.child(e, offset, 0x160, name);
    let mut x = x87_step(0.0);
    for &previous in predecessors {
        x = x + create_get_float(e, previous, 0xfb1) + e.global::<f64>(0x0102_0758);
    }
    create_float(e, offset, 0xfa1, x.single());
    create_trait(e, offset, 0xfa2, 0);
    if !uio_skips_zoom(e, site, offset) {
        create_float(e, offset, 0xfb8, x87_quiet(icon_size));
    }
    create_trait(e, offset, 0xfa9, 0);
}

/// Whether UI Organizer's jump at `site` skips the zoom of the hardcore text at the menu's `offset`.
fn uio_skips_zoom(e: &mut Engine, site: u32, offset: u32) -> bool {
    e.uio() && e.site(site, &[offset]).is_some()
}

fn create_scene(e: &mut Engine, menu: u32) {
    // The PC body at 0076fbd3-0076ff9a builds the compass texture,
    // camera, and optional forward animation after the XML tiles exist.
    e.with_stack(0x380, |e, storage| {
        let cancellation = storage.addr();
        let texture_name = storage.addr() + 0x80;
        let matrix_x = storage.addr() + 0x100;
        let matrix_y = storage.addr() + 0x160;
        let matrix_product = storage.addr() + 0x1c0;
        let vector = storage.addr() + 0x200;
        let second_vector = storage.addr() + 0x220;
        let controller_name = storage.addr() + 0x240;

        typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_4200,
            crate::dispatch::tile_graph::update_all(e, crate::word_as(0_u32))
        );
        typed_call!(
            crate::animation::FAMILY,
            0x0063_3c90,
            crate::animation::queued::pointer_init(
                e,
                crate::word_as(cancellation),
                crate::word_as(0_u32)
            )
        );
        let name = typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_8170,
            crate::cell_refs::methods::fixed_string_construct(
                e,
                crate::word_as(texture_name),
                crate::word_as(0x0107_2e40_u32)
            )
        )
        .addr();
        let texture = typed_call!(
            crate::nimain::FAMILY,
            0x00a5_fd70,
            crate::nimain::source_texture::create(
                e,
                crate::word_as(name),
                crate::word_as(0x011a_9598_u32),
                crate::word_as(1_u32),
                crate::word_as(0_u32)
            )
        )
        .addr();
        typed_call!(
            crate::scene::FAMILY,
            0x0066_b0d0,
            crate::scene::helpers::pointer_assign(
                e,
                crate::word_as(cancellation),
                crate::word_as(texture)
            )
        );
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_81b0,
            crate::cell_refs::operations::fixed_string_destruct(e, crate::word_as(texture_name))
        );

        let image = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, cancellation));
        let tile = hud_field(e, 0x40);
        let object = e.vcall(tile, 0x20, &args![]).u32();
        typed_call!(
            crate::dispatch::FAMILY,
            0x0077_00b0,
            crate::dispatch::forward::ni_pointer_forward_to_member(
                e,
                crate::word_as(Ptr::<()>::new(object)),
                crate::word_as(Ptr::<()>::new(image))
            )
        );
        let tile = hud_field(e, 0x40);
        let object = e.vcall(tile, 0x20, &args![]).u32();
        typed_call!(
            crate::interface::FAMILY,
            0x0077_00d0,
            crate::interface::fields::hudmainmenu_write_u8_at_91(
                e,
                crate::word_as(Ptr::<()>::new(object)),
                crate::word_as(1u8)
            )
        );

        let allocation = typed_call!(
            crate::crt::FAMILY,
            0x00aa_13e0,
            crate::crt::ni_file::allocate(e, crate::word_as(0xac_u32))
        )
        .into_ret()
        .u32();
        let attachment = if allocation == 0 {
            0
        } else {
            typed_call!(
                crate::scene::FAMILY,
                0x00a5_ecb0,
                crate::scene::node::node_new(e, crate::word_as(allocation), crate::word_as(0_u32))
            )
            .addr()
        };
        typed_call!(
            crate::scene::FAMILY,
            0x0066_b0d0,
            crate::scene::helpers::pointer_assign(
                e,
                crate::word_as(0x011d_9770_u32),
                crate::word_as(attachment)
            )
        );
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, matrix_x));
        typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, matrix_y));
        let rotation = x87_quiet(e.global(0x0101_ff38));
        typed_call!(
            crate::forms::FAMILY,
            0x0052_4ac0,
            crate::forms::impact_records::nimatrix3_make_x_rotation(
                e,
                crate::word_as(matrix_x),
                crate::word_as(rotation)
            )
        );
        let rotation = x87_quiet(e.global(0x0101_ff38));
        typed_call!(
            crate::cell_refs::FAMILY,
            0x004a_0c90,
            crate::cell_refs::bgsdecalmanager::fn_004a0c90(
                e,
                crate::word_as(matrix_y),
                crate::word_as(rotation)
            )
        );
        let product = typed_call!(
            crate::dispatch::FAMILY,
            0x0043_f8d0,
            crate::dispatch::math::multiply(
                e,
                crate::word_as(matrix_x),
                crate::word_as(matrix_product),
                crate::word_as(matrix_y)
            )
        )
        .addr();
        let scene = typed_call!(
            leaf::FAMILY,
            0x0055_9450,
            leaf::word_at_0(e, 0x011d_9770_u32)
        );
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_fa80,
            crate::cell_refs::reference_lifecycle::modelloader_initialize_count(
                e,
                crate::word_as(scene),
                crate::word_as(product)
            )
        );
        let distance = x87_quiet(e.global(0x0101_e2bc));
        let scene = typed_call!(
            leaf::FAMILY,
            0x0055_9450,
            leaf::word_at_0(e, 0x011d_9770_u32)
        );
        typed_call!(
            crate::animation::FAMILY,
            0x0044_0490,
            crate::animation::bone::set_scale(e, crate::word_as(scene), crate::word_as(distance))
        );
        let field_of_view = x87_quiet(e.global(0x0107_2e3c));
        let scene = typed_call!(
            leaf::FAMILY,
            0x0055_9450,
            leaf::word_at_0(e, 0x011d_9770_u32)
        );
        typed_call!(
            crate::forms::FAMILY,
            0x004b_c1f0,
            crate::forms::run_004baf10::fn_004bc1f0(
                e,
                crate::word_as(scene),
                crate::word_as(field_of_view),
                crate::word_as(0.0_f32),
                crate::word_as(0.0_f32)
            )
        );
        typed_call!(
            crate::game_update::FAMILY,
            0x0043_d410,
            crate::game_update::frame::update_data_new(
                e,
                crate::word_as(vector),
                crate::word_as(0.0_f32),
                crate::word_as(0_u32),
                crate::word_as(0_u32)
            )
        );
        let scene = typed_call!(
            leaf::FAMILY,
            0x0055_9450,
            leaf::word_at_0(e, 0x011d_9770_u32)
        );
        typed_call!(
            crate::scene::FAMILY,
            0x00a5_9c60,
            crate::scene::walk::update(e, crate::word_as(scene), crate::word_as(vector))
        );

        let current_menu = current_hud(e);
        let camera = typed_call!(
            crate::interface::FAMILY,
            0x0077_ee50,
            crate::interface::hud_main_menu::hud_main_menu_create_3d_camera(
                e,
                crate::word_as(current_menu)
            )
        )
        .addr();
        typed_call!(
            crate::scene::FAMILY,
            0x0066_b0d0,
            crate::scene::helpers::pointer_assign(
                e,
                crate::word_as(0x011d_975c_u32),
                crate::word_as(camera)
            )
        );
        let heap_object = typed_call!(
            crate::crt::FAMILY,
            0x0040_1000,
            crate::crt::crt_a::operator_new(e, crate::word_as(1_u32))
        )
        .into_ret()
        .u32();
        e.mem.set_u32(0x011d_96bc, heap_object);
        let audio = typed_call!(
            crate::multibound::FAMILY,
            0x0045_0b80,
            crate::multibound::getters::shadow_scene_node(e, crate::word_as(1_u32))
        )
        .into_ret()
        .u32();
        let scene = typed_call!(
            leaf::FAMILY,
            0x0055_9450,
            leaf::word_at_0(e, 0x011d_9770_u32)
        );
        e.vcall(audio, 0xdc, &args![scene, 1_u32]);
        let scene = typed_call!(
            leaf::FAMILY,
            0x0055_9450,
            leaf::word_at_0(e, 0x011d_9770_u32)
        );
        let bound = typed_call!(leaf::FAMILY, 0x0043_d450, leaf::world_bound(e, scene));
        let distance = typed_call!(
            crate::scripts::FAMILY,
            0x0084_d030,
            crate::scripts::run::float_at_c(e, crate::word_as(bound))
        )
        .into_ret()
        .f64();
        let shadow_distance = (x87_step(distance) * e.global::<f64>(0x0102_1928)).single();
        let scene = typed_call!(
            leaf::FAMILY,
            0x0055_9450,
            leaf::word_at_0(e, 0x011d_9770_u32)
        );
        let audio = typed_call!(
            crate::multibound::FAMILY,
            0x0045_0b80,
            crate::multibound::getters::shadow_scene_node(e, crate::word_as(1_u32))
        )
        .into_ret()
        .u32();
        typed_call!(
            crate::scene_node::FAMILY,
            0x00b5_ca70,
            crate::scene_node::lists::add_all_lights_from_node(
                e,
                crate::word_as(audio),
                crate::word_as(scene),
                crate::word_as(shadow_distance)
            )
        );

        let tile = hud_field(e, 0x148);
        let node = typed_call!(
            crate::scene::FAMILY,
            0x0056_c7f0,
            crate::scene::helpers::held_at_2c(e, crate::word_as(tile))
        )
        .into_ret()
        .u32();
        let object = typed_call!(
            crate::dispatch::FAMILY,
            0x0043_b4a0,
            crate::dispatch::scene::child(e, crate::word_as(node), crate::word_as(0_u32))
        )
        .addr();
        let controller = typed_call!(
            crate::scene::FAMILY,
            0x00a5_c570,
            crate::scene::passes::get_controller(
                e,
                crate::word_as(object),
                crate::word_as(0x011f_36ac_u32)
            )
        )
        .addr();
        let left = x87_quiet(e.global(0x0101_6b78));
        typed_call!(
            crate::sky::FAMILY,
            0x0064_04b0,
            crate::sky::runs::extra_data_floats(
                e,
                crate::word_as(node),
                crate::word_as(left),
                crate::word_as(1.0_f32),
                crate::word_as(0.0_f32),
                crate::word_as(0.0_f32)
            )
        );
        typed_call!(
            crate::game_update::FAMILY,
            0x0043_d410,
            crate::game_update::frame::update_data_new(
                e,
                crate::word_as(second_vector),
                crate::word_as(0.0_f32),
                crate::word_as(1_u32),
                crate::word_as(0_u32)
            )
        );
        let object = typed_call!(
            crate::dispatch::FAMILY,
            0x0043_b4a0,
            crate::dispatch::scene::child(e, crate::word_as(node), crate::word_as(0_u32))
        )
        .addr();
        typed_call!(
            crate::scene::FAMILY,
            0x00a5_9c60,
            crate::scene::walk::update(e, crate::word_as(object), crate::word_as(second_vector))
        );
        if controller != 0 {
            let name = typed_call!(
                crate::cell_refs::FAMILY,
                0x0043_8170,
                crate::cell_refs::methods::fixed_string_construct(
                    e,
                    crate::word_as(controller_name),
                    crate::word_as(0x0104_8458_u32)
                )
            )
            .addr();
            let forward = typed_call!(
                crate::forms::FAMILY,
                0x0047_a520,
                crate::forms::bgsopencloseform::fn_0047a520(
                    e,
                    crate::word_as(controller),
                    crate::word_as(name)
                )
            )
            .into_ret()
            .u32();
            set_hud_field(e, 0x200, forward);
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0043_81b0,
                crate::cell_refs::operations::fixed_string_destruct(
                    e,
                    crate::word_as(controller_name)
                )
            );
            typed_call!(
                crate::animation::FAMILY,
                0x0048_fef0,
                crate::animation::anim_object::deactivate_all(
                    e,
                    crate::word_as(controller),
                    crate::word_as(0.0_f32)
                )
            );
            if hud_field(e, 0x200) != 0 {
                let forward = hud_field(e, 0x200);
                typed_call!(
                    crate::forms::FAMILY,
                    0x0047_aab0,
                    crate::forms::components::bgsopencloseform_invoke_sequence_activate(
                        e,
                        crate::word_as(controller),
                        crate::word_as(forward),
                        crate::word_as(0_u32),
                        crate::word_as(1_u32),
                        crate::word_as(1.0_f32),
                        crate::word_as(0.0_f32),
                        crate::word_as(0_u32)
                    )
                );
            }
        }
        typed_call!(
            crate::dispatch::FAMILY,
            0x00a1_dc20,
            crate::dispatch::menu_archive::prepare_visibility(
                e,
                crate::word_as(menu),
                crate::word_as(1_u32)
            )
        );
        let setting = typed_call!(
            crate::game_update::FAMILY,
            0x0040_3e20,
            crate::game_update::readers::setting_float(e, crate::word_as(0x011d_9774_u32))
        )
        .into_ret()
        .u32();
        let alpha = x87_quiet(e.mem.f32(setting));
        typed_call!(
            crate::interface::FAMILY,
            0x0077_e430,
            crate::interface::hud_main_menu::fn_0077e430(e, crate::word_as(alpha))
        );
        typed_call!(
            crate::interface::FAMILY,
            0x0077_1700,
            crate::interface::hud_main_menu::hud_main_menu_set_menu_mode(e, crate::word_as(5i32))
        );
        let critical = typed_call!(
            crate::interface::FAMILY,
            0x0071_3d70,
            crate::interface::fields::interfacemanager_return_constant(e)
        )
        .into_ret()
        .u32();
        typed_call!(
            crate::game_update::FAMILY,
            0x0045_38c0,
            crate::game_update::tes_helpers::leave_lock(e, crate::word_as(critical))
        );
        typed_call!(
            crate::dispatch::FAMILY,
            0x0045_cec0,
            crate::dispatch::refs::release_held(e, crate::word_as(cancellation))
        );
    });
}

// Typed from 0076bfe0
/// `HUDMainMenu::Create`: loads the menu, finds its tiles, lays them out and builds the compass.
pub fn hud_main_menu_create(e: &mut Engine) -> Ptr {
    if typed_call!(
        crate::game_update::FAMILY,
        0x004b_7210,
        crate::game_update::readers::platform_swap_word(e)
    )
    .into_ret()
    .u32()
        == 0
    {
        return Ptr::NULL;
    }
    let menu_class = typed_call!(
        crate::interface::FAMILY,
        0x0070_6f20,
        crate::interface::interface_cpp_p2::fn_00706f20(e)
    )
    .into_ret()
    .u32();
    let previous = typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_9030,
        crate::dispatch::tile_graph::get_menu_by_class(e, crate::word_as(menu_class))
    )
    .into_ret()
    .u32();
    if previous != 0 {
        e.vcall(previous, 0, &args![1_u32]);
    }
    let resource = typed_call!(
        crate::game_update::FAMILY,
        0x004b_7210,
        crate::game_update::readers::platform_swap_word(e)
    )
    .into_ret()
    .u32();
    let maximum_depth = crate::native::to_float(
        typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_1530,
            crate::dispatch::tile_graph::get_maximum_depth(e)
        )
        .into_ret()
        .f64(),
    );
    let critical = typed_call!(
        crate::interface::FAMILY,
        0x0071_3d70,
        crate::interface::fields::interfacemanager_return_constant(e)
    )
    .into_ret()
    .u32();
    typed_call!(
        crate::game_update::FAMILY,
        0x0045_38a0,
        crate::game_update::tes_helpers::enter_lock(
            e,
            crate::word_as(critical),
            crate::word_as(0_u32)
        )
    );
    // 0076c092: the pushed path is Tile::ReadFile's word; 00586150 (RET, no word) gives its `this`.
    let tiles = typed_call!(
        crate::cell_refs::FAMILY,
        0x0058_6150,
        crate::cell_refs::records::get_tes_world_space_p_music_type(e, crate::word_as(resource))
    )
    .addr();
    let xml = typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_1b00,
        crate::dispatch::tile_graph::read_file(
            e,
            crate::word_as(tiles),
            crate::word_as(0x0107_343c_u32)
        )
    )
    .addr();
    let menu = typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_3c90,
        crate::dispatch::tile_graph::get_menu(e, crate::word_as(xml))
    )
    .addr();
    let valid_menu = if menu == 0 {
        false
    } else {
        let class = e.vcall(menu, 0x34, &args![]).u32();
        let expected = typed_call!(
            crate::interface::FAMILY,
            0x0070_6f20,
            crate::interface::interface_cpp_p2::fn_00706f20(e)
        )
        .into_ret()
        .u32();
        class == expected
    };
    if !valid_menu {
        if menu != 0 && typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, menu)) != 0 {
            e.vcall(menu, 0, &args![1_u32]);
        }
        return unlock_failed_hud(e);
    }
    typed_call!(
        crate::dispatch::FAMILY,
        0x00a1_dc70,
        crate::dispatch::menu_archive::set_tile(
            e,
            crate::word_as(menu),
            crate::word_as(xml),
            crate::word_as(0_u32)
        )
    );
    e.mem.set_u32(0x011d_96c0, menu);
    let screen_width = typed_call!(
        crate::interface::FAMILY,
        0x0071_5d40,
        crate::interface::interface_manager::interface_manager_get_screen_width(e)
    )
    .into_ret()
    .f64();
    let screen_width = x87_to_int(e, screen_width);
    let screen_height = typed_call!(
        crate::interface::FAMILY,
        0x0071_5da0,
        crate::interface::interface_manager::fn_00715da0(e)
    )
    .into_ret()
    .f64();
    let screen_height = x87_to_int(e, screen_height);
    let bracket_width = typed_call!(
        crate::interface::FAMILY,
        0x0071_77c0,
        crate::interface::interface_manager_p2::fn_007177c0(e)
    )
    .into_ret()
    .f64();
    let bracket_width = x87_to_int(e, bracket_width);
    let bracket_height = typed_call!(
        crate::interface::FAMILY,
        0x0071_7820,
        crate::interface::control::interfacemanager_query_record(e)
    )
    .into_ret()
    .f64();
    let bracket_height = x87_to_int(e, bracket_height);
    let original_x = typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_0940,
        crate::dispatch::tile_graph::add_user_trait(
            e,
            crate::word_as(0x0107_3430_u32),
            crate::word_as(u32::MAX)
        )
    )
    .into_ret()
    .u32();
    let total_width = typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_0940,
        crate::dispatch::tile_graph::add_user_trait(
            e,
            crate::word_as(0x0107_3424_u32),
            crate::word_as(u32::MAX)
        )
    )
    .into_ret()
    .u32();
    let image_width = typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_0940,
        crate::dispatch::tile_graph::add_user_trait(
            e,
            crate::word_as(0x0107_3418_u32),
            crate::word_as(u32::MAX)
        )
    )
    .into_ret()
    .u32();
    let dimensions = HudDimensions {
        screen_width,
        screen_height,
        bracket_width,
        bracket_height,
        original_x,
        total_width,
        image_width,
    };
    let hud = HudLayout { menu };
    hud.populate(e, dimensions);

    let current_menu = current_hud(e);
    if !typed_call!(
        crate::interface::FAMILY,
        0x0077_0070,
        crate::interface::hud_main_menu::fn_00770070(
            e,
            crate::word_as(Ptr::<()>::new(current_menu))
        )
    )
    .into_ret()
    .bool()
    {
        typed_call!(leaf::FAMILY, 0x0040_fbe0, leaf::nothing(e); words 0x0107_2e70_u32);
        typed_call!(
            crate::interface::FAMILY,
            0x0070_37e0,
            crate::interface::interface_cpp::interface_emergency_close_all_menus_and_break_stuff(e)
        );
    }
    create_maximum_depth(e, xml, maximum_depth);
    for (tile_offset, setting) in [
        (0x58, 0x011d_4918),
        (0x48, 0x011d_3e8c),
        (0x30, 0x011d_300c),
    ] {
        let text = typed_call!(
            crate::game_update::FAMILY,
            0x0040_3df0,
            crate::game_update::readers::setting_string(e, crate::word_as(setting))
        )
        .into_ret()
        .u32();
        let current_tile = hud_field(e, tile_offset);
        hud_set_text(e, current_tile, text);
    }
    set_hud_field(e, 0x210, 0x358);
    let compass = create_get_float(e, 0x40, 0xfb1);
    let display_width =
        x87_to_int(e, (compass / e.global::<f64>(0x0101_1590)).value()).wrapping_sub(0x23);
    set_hud_field(e, 0x214, display_width as u32);
    set_hud_field(e, 0x218, 0x46);
    hud_trait(e, xml, 0xfa3, 1);
    let current_menu = current_hud(e);
    typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, current_menu));
    create_scene(e, menu);
    Ptr::new(xml)
}

fn unlock_failed_hud(e: &mut Engine) -> Ptr {
    let critical = typed_call!(
        crate::interface::FAMILY,
        0x0071_3d70,
        crate::interface::fields::interfacemanager_return_constant(e)
    )
    .into_ret()
    .u32();
    typed_call!(
        crate::game_update::FAMILY,
        0x0045_38c0,
        crate::game_update::tes_helpers::leave_lock(e, crate::word_as(critical))
    );
    Ptr::NULL
}

/// PC 0076fabb–0076fb00: the root XML tile gets the maximum depth (0xfad) when
/// its 0xfa7 value equals either constant. Each getter and the setter take
/// The object is the tile `Tile::ReadFile` (00a01b00) returned, not the
/// HUD's 0x40 tile.
fn create_maximum_depth(e: &mut Engine, xml: u32, maximum_depth: f32) {
    let kind = typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_11b0,
        crate::dispatch::tile::get_float(e, crate::word_as(xml), crate::word_as(0xfa7_u32))
    )
    .into_ret()
    .f64();
    let first: f64 = e.global(0x0107_04f0);
    let second_match = if kind == first {
        false
    } else {
        typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_11b0,
            crate::dispatch::tile::get_float(e, crate::word_as(xml), crate::word_as(0xfa7_u32))
        )
        .into_ret()
        .f64()
            == e.global::<f64>(0x0107_04e8)
    };
    if kind == first || second_match {
        hud_set_float(e, xml, 0xfad, x87_quiet(maximum_depth));
    }
}

fn hud_tile(e: &Engine, id: u32) -> u32 {
    e.mem.u32(e.mem.u32(0x011d_96c0) + 0x28 + id * 4)
}

fn hud_trait(e: &mut Engine, hud_tile: u32, trait_id: u32, value: u32) {
    typed_call!(
        crate::dispatch::FAMILY,
        0x0070_0320,
        crate::dispatch::tile::set_int(
            e,
            crate::word_as(hud_tile),
            crate::word_as(trait_id),
            crate::word_as(value)
        )
    );
}

fn hud_set_float(e: &mut Engine, hud_tile: u32, trait_id: u32, value: f32) {
    typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_12d0,
        crate::dispatch::tile::set_float(
            e,
            crate::word_as(hud_tile),
            crate::word_as(trait_id),
            crate::word_as(value),
            crate::word_as(1_u32)
        )
    );
}

fn hud_set_text(e: &mut Engine, hud_tile: u32, text: u32) {
    typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_1350,
        crate::dispatch::tile::set_string(
            e,
            crate::word_as(hud_tile),
            crate::word_as(0xfc4_u32),
            crate::word_as(text),
            crate::word_as(1_u32)
        )
    );
}

fn x87_to_int(e: &mut Engine, value: f64) -> i32 {
    typed_call!(
        crate::crt::FAMILY,
        0x00ec_62c0,
        crate::crt::math::ftol2_sse(e, value)
    )
    .into_ret()
    .i32()
}

// Typed from 00772d10
/// `HUDMainMenu::SetTargetType`: shows or hides the target's health and name for the actor under the crosshair.
pub fn hud_main_menu_set_target_type(e: &mut Engine, target: Ptr, enabled: bool) {
    let mut perceived = false;
    let mut actor_blocked = true;
    let blocked = if target.is_null() || e.mem.u32(0x011d_96c0) == 0 {
        true
    } else {
        target_blocked_by_settings(e, enabled)
    };
    if blocked {
        let icon = hud_tile(e, 0x3e);
        let one: f64 = e.global(0x0101_2070);
        if typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_11b0,
            crate::dispatch::tile::get_float(e, crate::word_as(icon), crate::word_as(0xff4_u32))
        )
        .into_ret()
        .f64()
            == one
        {
            for id in [0x15_u32, 0x16, 0x17] {
                let item = hud_tile(e, id);
                hud_trait(e, item, 0xfa3, 0);
            }
        }
    } else {
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0057_9280,
            crate::cell_refs::refr_queries::tes_object_refr_get_target_type(
                e,
                crate::word_as(target)
            )
        );
        let actor = if e.vcall(target.addr(), 0x100, &args![]).bool() {
            target.addr()
        } else {
            0
        };
        actor_blocked = actor != 0 && e.vcall(actor, 0x22c, &args![0_u32]).bool();
        if actor != 0 {
            let player = e.mem.u32(0x011d_ea3c);
            let observation = typed_call!(
                crate::ai::FAMILY,
                0x0096_7090,
                crate::ai::playercharacter_p3::player_character_is_actor_perceived(
                    e,
                    crate::word_as(player),
                    crate::word_as(actor)
                )
            )
            .addr();
            if observation != 0 {
                let player = e.mem.u32(0x011d_ea3c);
                let observation = typed_call!(
                    crate::ai::FAMILY,
                    0x0096_7090,
                    crate::ai::playercharacter_p3::player_character_is_actor_perceived(
                        e,
                        crate::word_as(player),
                        crate::word_as(actor)
                    )
                )
                .addr();
                if e.mem.u8(observation + 4) != 0 {
                    perceived = true;
                }
            }
            if !perceived {
                let player = e.mem.u32(0x011d_ea3c);
                perceived = typed_call!(
                    crate::ai::FAMILY,
                    0x008b_c700,
                    crate::ai::actor_p6b::in_combat_with_actor(
                        e,
                        crate::word_as(actor),
                        crate::word_as(player)
                    )
                )
                .into_ret()
                .bool();
            }
        }
        let mut show = false;
        if actor != 0 && !actor_blocked && !e.vcall(actor, 0x22c, &args![0_u32]).bool() {
            let current = e.vcall(actor + 0xa4, 8, &args![0x10_u32]).i32();
            let maximum = e.vcall(actor + 0xa4, 0, &args![0x10_u32]).i32();
            if current < maximum {
                let meter = hud_tile(e, 0x20);
                show = !typed_call!(
                    crate::dispatch::FAMILY,
                    0x00a0_1230,
                    crate::dispatch::tile::is_true(
                        e,
                        crate::word_as(meter),
                        crate::word_as(0xfa3_u32)
                    )
                )
                .into_ret()
                .bool();
            }
        }
        if show {
            typed_call!(
                crate::interface::FAMILY,
                0x0077_3190,
                crate::interface::hud_main_menu::hud_main_menu_set_enemy_actor(
                    e,
                    crate::word_as(Ptr::<()>::new(actor))
                )
            );
            for id in [0x15_u32, 0x16, 0x17, 0x17] {
                let item = hud_tile(e, id);
                hud_trait(e, item, 0xfa3, 1);
            }
            let indicator = hud_tile(e, 0x3e);
            hud_trait(e, indicator, 0xff4, u32::from(perceived) + 1);
            for id in [0x15_u32, 0x16, 0x17, 0x17] {
                let item = hud_tile(e, id);
                typed_call!(
                    crate::dispatch::FAMILY,
                    0x00a0_7530,
                    crate::dispatch::tile_graph::add_needs_update(
                        e,
                        crate::word_as(item),
                        crate::word_as(8_u32)
                    )
                );
            }
            let menu = e.mem.u32(0x011d_96c0);
            typed_call!(
                crate::interface::FAMILY,
                0x0077_01e0,
                crate::interface::hud_main_menu::hud_main_menu_update_enemy_health(
                    e,
                    crate::word_as(Ptr::<()>::new(menu)),
                    crate::word_as(Ptr::<()>::new(actor))
                )
            );
        }
    }
    e.mem
        .set_u8(0x011d_96ba, u8::from(!actor_blocked && perceived));
    e.mem.set_u8(0x011d_96b9, u8::from(enabled));
}

// Typed from 0077a480
/// `HUDMainMenu::ShowQuestName`: queues the quest's name, and changes the active quest when this one ended.
pub fn hud_main_menu_show_quest_name(e: &mut Engine, quest: Ptr) {
    typed_call!(
        crate::game_update::FAMILY,
        0x0045_38a0,
        crate::game_update::tes_helpers::enter_lock(
            e,
            crate::word_as(0x011d_96cc_u32),
            crate::word_as(0_u32)
        )
    );
    if !quest.is_null() && current_hud(e) != 0 {
        let now = typed_call!(
            crate::scene::FAMILY,
            0x0082_5c00,
            crate::scene::frame::word_at_14(e, crate::word_as(0x011f_6394_u32))
        )
        .into_ret()
        .u32();
        e.mem.set_u32(0x011d_96ac, now);
        let entry = typed_call!(
            crate::crt::FAMILY,
            0x0040_1000,
            crate::crt::crt_a::operator_new(e, crate::word_as(0x324_u32))
        )
        .into_ret()
        .u32();
        e.mem.set_u32(entry, quest.addr());
        let failed = typed_call!(
            crate::interface::FAMILY,
            0x0077_a590,
            crate::interface::methods::hudmainmenu_test_mask(e, crate::word_as(quest))
        )
        .into_ret()
        .bool();
        let completed = if failed {
            false
        } else {
            typed_call!(
                crate::scripts::FAMILY,
                0x0059_e400,
                crate::scripts::conditions::fn_0059e400(e, crate::word_as(quest))
            )
            .into_ret()
            .bool()
        };
        let state = if failed {
            2
        } else if completed {
            1
        } else {
            0
        };
        e.mem.set_u32(entry + 4, state);
        let player = current_player(e);
        let active = typed_call!(
            crate::scripts::FAMILY,
            0x005c_bb50,
            crate::scripts::commands::c::fn_005cbb50(e, crate::word_as(player))
        )
        .into_ret()
        .u32();
        if (failed || completed) && active == quest.addr() {
            let player = current_player(e);
            typed_call!(
                crate::ai::FAMILY,
                0x0095_29d0,
                crate::ai::methods::player_character_set_active_quest(
                    e,
                    crate::word_as(player),
                    crate::word_as(0_u32)
                )
            );
        } else if !failed && !completed && active == 0 {
            let player = current_player(e);
            typed_call!(
                crate::ai::FAMILY,
                0x0095_29d0,
                crate::ai::methods::player_character_set_active_quest(
                    e,
                    crate::word_as(player),
                    crate::word_as(quest)
                )
            );
        }
        typed_call!(
            crate::dispatch::FAMILY,
            0x0076_bad0,
            crate::dispatch::unplaced_a_011::hud_list_insert_and_sort(e, crate::word_as(entry))
        );
        typed_call!(
            crate::game_update::FAMILY,
            0x0045_38c0,
            crate::game_update::tes_helpers::leave_lock(e, crate::word_as(0x011d_96cc_u32))
        );
    }
}

// Typed from 0077a5b0
/// `HUDMainMenu::ShowQuestObjective`: queues an objective's text and its two flags.
pub fn hud_main_menu_show_quest_objective(e: &mut Engine, text: Ptr, first: u8, second: u8) {
    let hud = current_hud(e);
    if hud == 0 || text.is_null() {
        return;
    }
    typed_call!(
        crate::game_update::FAMILY,
        0x0045_38a0,
        crate::game_update::tes_helpers::enter_lock(
            e,
            crate::word_as(0x011d_9730_u32),
            crate::word_as(0_u32)
        )
    );
    let now = typed_call!(
        crate::scene::FAMILY,
        0x0082_5c00,
        crate::scene::frame::word_at_14(e, crate::word_as(0x011f_6394_u32))
    )
    .into_ret()
    .u32();
    e.mem.set_u32(0x011d_96ac, now);
    let entry = typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, crate::word_as(0x106_u32))
    )
    .into_ret()
    .u32();
    typed_call!(
        crate::crt::FAMILY,
        0x0040_6d30,
        crate::crt::game_wrappers::strcpy_s(
            e,
            crate::word_as(entry),
            crate::word_as(0x104_u32),
            crate::word_as(text)
        )
    );
    e.mem.set_u8(entry + 0x104, first);
    e.mem.set_u8(entry + 0x105, second);
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), entry);
        let hud = current_hud(e);
        typed_call!(
            crate::forms::FAMILY,
            0x005a_e3d0,
            crate::forms::unplaced_a_005::creature_notes_misc::simple_list_prepend(
                e,
                crate::word_as(hud + 0x258),
                crate::word_as(slot)
            )
        );
    });
    typed_call!(
        crate::game_update::FAMILY,
        0x0045_38c0,
        crate::game_update::tes_helpers::leave_lock(e, crate::word_as(0x011d_9730_u32))
    );
}

/// `HUDMainMenu::SetTargetType`'s settings test from `0x772D36` (with a target and the HUD): the
/// exe blocks on the setting `011d8a0c`'s byte (`00408d60`) or `enabled` false, then on iron sights
/// (`011d898c`) while the player aims.
fn target_blocked_by_settings(e: &mut Engine, enabled: bool) -> bool {
    let first = {
        let blocked_ptr = typed_call!(
            crate::game_update::FAMILY,
            0x0040_8d60,
            crate::game_update::readers::setting_byte(e, crate::word_as(0x011d_8a0c_u32))
        )
        .into_ret()
        .u32();
        e.mem.u8(blocked_ptr) != 0
    };
    if first || !enabled {
        return true;
    }
    let iron_ptr = typed_call!(
        crate::game_update::FAMILY,
        0x0040_8d60,
        crate::game_update::readers::setting_byte(e, crate::word_as(0x011d_898c_u32))
    )
    .into_ret()
    .u32();
    if e.mem.u8(iron_ptr) != 0 {
        let player = e.mem.u32(0x011d_ea3c);
        typed_call!(
            crate::ai::FAMILY,
            0x008b_bc10,
            crate::ai::actor_p6::iron_sights(e, crate::word_as(player))
        )
        .into_ret()
        .bool()
    } else {
        false
    }
}

impl HudLayout {
    fn lookup(self, e: &mut Engine, offset: u32, name: u32) {
        let parent = typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_9030,
            crate::dispatch::tile_graph::get_menu_by_class(e, crate::word_as(0x3ec_u32))
        )
        .into_ret()
        .u32();
        let found = typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_8b20,
            crate::dispatch::tile::find_by_path(e, crate::word_as(parent), crate::word_as(name))
        )
        .addr();
        set_hud_field(e, offset, found);
    }

    fn child(self, e: &mut Engine, offset: u32, parent_offset: u32, name: u32) {
        let parent = hud_field(e, parent_offset);
        let found = typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_8b20,
            crate::dispatch::tile::find_by_path(e, crate::word_as(parent), crate::word_as(name))
        )
        .addr();
        set_hud_field(e, offset, found);
    }

    fn render(self, e: &mut Engine, offset: u32, parent_offset: u32, name: u32) {
        let rendered = self.render_template(e, parent_offset, name);
        set_hud_field(e, offset, rendered);
    }

    fn render_template(self, e: &mut Engine, parent_offset: u32, name: u32) -> u32 {
        let parent = hud_field(e, parent_offset);
        typed_call!(
            crate::dispatch::FAMILY,
            0x00a1_ddb0,
            crate::dispatch::menu_archive::render_template(
                e,
                crate::word_as(self.menu),
                crate::word_as(parent),
                crate::word_as(name),
                crate::word_as(0_u32)
            )
        )
        .addr()
    }

    fn populate(self, e: &mut Engine, d: HudDimensions) {
        create_action_points(e, self, d);
        create_hit_points(e, self, d);
        create_radiation_enemy_quest(e, self, d);
        create_region_reticle_sneak_messages(e, self, d);
        create_info_subtitles(e, self, d);
        create_hotkeys_xp_breath_explosives(e, self, d);
        let icon_size = create_crippled_limbs(e, self, d);
        create_ddt_and_hardcore(e, self, icon_size)
    }
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0076_bfe0, hud_main_menu_create() -> Ptr),
        entry!(0x0077_2d10, hud_main_menu_set_target_type(Ptr, bool)),
        entry!(0x0077_a480, hud_main_menu_show_quest_name(Ptr)),
        entry!(0x0077_a5b0, hud_main_menu_show_quest_objective(Ptr, u8, u8)),
    ]
}
