//! Fixed answers and access to individual fields and globals.

use engine_core::{entry, AbiFn, Engine, Ptr};

// Typed from 00401290
pub fn detailedactorpathhandler_return_true(_e: &mut Engine, _this: u32, _unused_1: u32) -> bool {
    true
}

// Typed from 00402b00
pub fn missileprojectile_return_constant_1(_e: &mut Engine, _this: Ptr) -> u32 {
    const RESULT: u32 = 0x14;
    RESULT
}

// Typed from 00407800
pub fn middle_high_process_set_saved_acquire_object(e: &mut Engine, this: Ptr, value: Ptr) {
    const FIELD: u32 = 0x68;
    e.mem.set_u32(this.addr().wrapping_add(FIELD), value.addr());
}

// Typed from 00460ff0
pub fn middle_high_process_get_furniture_marker(_e: &mut Engine, this: Ptr) -> u32 {
    const OFFSET: u32 = 0x148;
    this.addr().wrapping_add(OFFSET)
}

// Typed from 00471840
pub fn explosion_return_constant(_e: &mut Engine, _this: Ptr) -> u32 {
    const RESULT: u32 = 0x18;
    RESULT
}

// Typed from 00505e50
pub fn middle_high_process_set_last_idle_played(e: &mut Engine, this: Ptr, value: Ptr) {
    const FIELD: u32 = 0x10c;
    e.mem.set_u32(this.addr().wrapping_add(FIELD), value.addr());
}

// Typed from 005075f0
pub fn low_process_set_death_time(e: &mut Engine, this: Ptr, value: f32) {
    const FIELD: u32 = 0xa8;
    e.mem.set_f32(
        this.addr().wrapping_add(FIELD),
        engine_core::x87::x87_quiet(value),
    );
}

// Typed from 0051f510
pub fn high_process_get_dialog_target(e: &mut Engine, this: Ptr) -> Ptr {
    const FIELD: u32 = 0x370;
    Ptr::new(e.mem.u32(this.addr().wrapping_add(FIELD)))
}

// Typed from 0051f530
pub fn highprocess_write_u32_at_370(e: &mut Engine, this: Ptr, value: Ptr) {
    const FIELD: u32 = 0x370;
    e.mem.set_u32(this.addr().wrapping_add(FIELD), value.addr());
}

// Typed from 0051f550
pub fn middle_high_process_get_head_node(e: &mut Engine, this: Ptr) -> Ptr {
    const FIELD: u32 = 0x218;
    Ptr::new(e.mem.u32(this.addr().wrapping_add(FIELD)))
}

// Typed from 00521630
pub fn middle_high_process_get_last_hit_data(e: &mut Engine, this: Ptr) -> Ptr {
    const FIELD: u32 = 0x240;
    Ptr::new(e.mem.u32(this.addr().wrapping_add(FIELD)))
}

// Typed from 00521650
pub fn highprocess_write_u32_at_228(e: &mut Engine, this: Ptr, value: u32) {
    const FIELD: u32 = 0x228;
    e.mem.set_u32(this.addr().wrapping_add(FIELD), value);
}

// Typed from 00521670
pub fn highprocess_write_u32_at_22c(e: &mut Engine, this: Ptr, value: u32) {
    const FIELD: u32 = 0x22c;
    e.mem.set_u32(this.addr().wrapping_add(FIELD), value);
}

// Typed from 00521690
pub fn highprocess_write_u32_at_230(e: &mut Engine, this: Ptr, value: Ptr) {
    const FIELD: u32 = 0x230;
    e.mem.set_u32(this.addr().wrapping_add(FIELD), value.addr());
}

// Typed from 005216b0
pub fn highprocess_write_u32_at_234(e: &mut Engine, this: Ptr, value: u32) {
    const FIELD: u32 = 0x234;
    e.mem.set_u32(this.addr().wrapping_add(FIELD), value);
}

// Typed from 005216d0
pub fn highprocess_write_u32_at_238(e: &mut Engine, this: Ptr, value: u32) {
    const FIELD: u32 = 0x238;
    e.mem.set_u32(this.addr().wrapping_add(FIELD), value);
}

// Typed from 005216f0
pub fn highprocess_write_u32_at_23c(e: &mut Engine, this: Ptr, value: u32) {
    const FIELD: u32 = 0x23c;
    e.mem.set_u32(this.addr().wrapping_add(FIELD), value);
}

// Typed from 00521710
pub fn middle_high_process_set_head_anims(e: &mut Engine, this: Ptr, value: Ptr) {
    const FIELD: u32 = 0x250;
    e.mem.set_u32(this.addr().wrapping_add(FIELD), value.addr());
}

// Typed from 005224a0
pub fn middle_high_process_get_face_node(e: &mut Engine, this: Ptr) -> Ptr {
    const FIELD: u32 = 0x248;
    Ptr::new(e.mem.u32(this.addr().wrapping_add(FIELD)))
}

// Typed from 005a29b0
pub fn middle_high_process_get_last_idle_played(e: &mut Engine, this: Ptr) -> Ptr {
    const FIELD: u32 = 0x10c;
    Ptr::new(e.mem.u32(this.addr().wrapping_add(FIELD)))
}

// Typed from 005c8a30
pub fn middle_high_process_set_bs_bound(e: &mut Engine, this: Ptr, value: Ptr) {
    const FIELD: u32 = 0x224;
    e.mem.set_u32(this.addr().wrapping_add(FIELD), value.addr());
}

// Typed from 005f7590
pub fn middle_high_process_get_current_ammo(e: &mut Engine, this: Ptr) -> Ptr {
    const FIELD: u32 = 0x118;
    Ptr::new(e.mem.u32(this.addr().wrapping_add(FIELD)))
}

// Typed from 005f8bd0
pub fn middle_high_process_set_commanding_actor(e: &mut Engine, this: Ptr, value: Ptr) {
    const FIELD: u32 = 0x158;
    e.mem.set_u32(this.addr().wrapping_add(FIELD), value.addr());
}

// Typed from 005f9b50
pub fn middle_high_process_get_commanding_actor(e: &mut Engine, this: Ptr) -> Ptr {
    const FIELD: u32 = 0x158;
    Ptr::new(e.mem.u32(this.addr().wrapping_add(FIELD)))
}

// Typed from 006214b0
pub fn high_process_get_current_process_idle(e: &mut Engine, this: Ptr) -> Ptr {
    const FIELD: u32 = 0x350;
    Ptr::new(e.mem.u32(this.addr().wrapping_add(FIELD)))
}

// Typed from 00645c40
pub fn middle_high_process_get_script_refraction_power(e: &mut Engine, this: Ptr) -> f32 {
    const FIELD: u32 = 0x174;
    e.mem.f32(this.addr().wrapping_add(FIELD))
}

// Typed from 00649b80
pub fn middle_high_process_get_is_summoned_creature(e: &mut Engine, this: Ptr) -> u8 {
    const FIELD: u32 = 0x18b;
    e.mem.u8(this.addr().wrapping_add(FIELD))
}

// Typed from 006546c0
pub fn middle_high_process_set_idle_done_once(e: &mut Engine, this: Ptr, value: u8) {
    const FIELD: u32 = 0xe0;
    e.mem.set_u8(this.addr().wrapping_add(FIELD), value);
}

// Typed from 00673400
pub fn low_process_set_second_generic_location(e: &mut Engine, this: Ptr, value: Ptr) {
    const FIELD: u32 = 0x48;
    e.mem.set_u32(this.addr().wrapping_add(FIELD), value.addr());
}

// Typed from 006ecd40
/// Stores `value` at +4, for every class with a word there (a guard's state, for one).
pub fn combatprocedureattackmelee_write_u32_at_4(e: &mut Engine, this: Ptr, value: u32) {
    const FIELD: u32 = 4;
    e.mem.set_u32(this.addr().wrapping_add(FIELD), value);
}

// Typed from 007ac9d0
pub fn middle_high_process_set_weapon_enchantment_visuals(e: &mut Engine, this: Ptr, value: Ptr) {
    const FIELD: u32 = 0x16c;
    e.mem.set_u32(this.addr().wrapping_add(FIELD), value.addr());
}

// Typed from 00812870
pub fn low_process_get_essential_down_timer(e: &mut Engine, this: Ptr) -> f32 {
    const FIELD: u32 = 0xa4;
    e.mem.f32(this.addr().wrapping_add(FIELD))
}

// Typed from 0081b6c0
pub fn combatprocedureevade_return_constant(_e: &mut Engine, _this: Ptr) -> u32 {
    const RESULT: u32 = 4;
    RESULT
}

// Typed from 0087d630
pub fn write_u8_at_144(e: &mut Engine, this: Ptr, value: u8) {
    const FIELD: u32 = 0x144;
    e.mem.set_u8(this.addr().wrapping_add(FIELD), value);
}

// Typed from 0087d650
pub fn read_u8_at_144(e: &mut Engine, this: Ptr) -> u8 {
    const FIELD: u32 = 0x144;
    e.mem.u8(this.addr().wrapping_add(FIELD))
}

// Typed from 0087d690
pub fn return_constant_2(_e: &mut Engine, _this: Ptr) -> u32 {
    const RESULT: u32 = 0x4d;
    RESULT
}

// Typed from 0087d7f0
pub fn read_u32_at_1a8(e: &mut Engine, this: Ptr) -> u32 {
    const FIELD: u32 = 0x1a8;
    e.mem.u32(this.addr().wrapping_add(FIELD))
}

// Typed from 0087d810
pub fn write_u32_at_1a8(e: &mut Engine, this: Ptr, value: u32) {
    const FIELD: u32 = 0x1a8;
    e.mem.set_u32(this.addr().wrapping_add(FIELD), value);
}

// Typed from 008c8bb0
pub fn aitaskmanager_write_u8_at_5f8(e: &mut Engine, this: Ptr, value: u8) {
    const FIELD: u32 = 0x5f8;
    e.mem.set_u8(this.addr().wrapping_add(FIELD), value);
}

// Typed from 008ca3c0
pub fn ai_task_message_pool_base_destructor(e: &mut Engine, this: Ptr) {
    const VTABLE: u32 = 0x0108_583c;
    e.mem.set_u32(this.addr(), VTABLE);
}

// Typed from 008ca520
pub fn message_queue_base_destructor(e: &mut Engine, this: Ptr) {
    const VTABLE: u32 = 0x0108_5884;
    e.mem.set_u32(this.addr(), VTABLE);
}

// Typed from 008ca7a0
pub fn message_queue_base_constructor(e: &mut Engine, this: Ptr) -> Ptr {
    const VTABLE_MESSAGE_QUEUE_BASE: u32 = 0x0108_5884;
    e.mem.set_u32(this.addr(), VTABLE_MESSAGE_QUEUE_BASE);
    this
}

// Typed from 008d1610
pub fn bs_player_distance_check_controller_get_rtti(_e: &mut Engine, _this: Ptr) -> u32 {
    const RTTI: u32 = 0x011d_feac;
    RTTI
}

// Typed from 008d4490
pub fn creature_write_u8_at_1b4(e: &mut Engine, this: Ptr, value: u8) {
    const FIELD: u32 = 0x1b4;
    e.mem.set_u8(this.addr().wrapping_add(FIELD), value);
}

// Typed from 008d44b0
pub fn creature_read_u8_at_1b4(e: &mut Engine, this: Ptr) -> u8 {
    const FIELD: u32 = 0x1b4;
    e.mem.u8(this.addr().wrapping_add(FIELD))
}

// Typed from 008d4ca0
pub fn creature_read_global_u32_1(e: &mut Engine) -> u32 {
    const GLOBAL: u32 = 0x011c_6250;
    e.mem.u32(GLOBAL)
}

// Typed from 008d4cb0
pub fn creature_read_global_u32_2(e: &mut Engine) -> u32 {
    const GLOBAL: u32 = 0x011c_6258;
    e.mem.u32(GLOBAL)
}

// Typed from 008d81c0
pub fn middle_high_process_set_should_check_magic_node(e: &mut Engine, this: Ptr, value: u8) {
    const FIELD: u32 = 0x168;
    e.mem.set_u8(this.addr().wrapping_add(FIELD), value);
}

// Typed from 008d8200
pub fn middle_high_process_is_current_weapon_thrown(e: &mut Engine, this: Ptr) -> u8 {
    const FIELD: u32 = 0x126;
    e.mem.u8(this.addr().wrapping_add(FIELD))
}

// Typed from 008d8220
pub fn middle_high_process_is_current_weapon_grenade(e: &mut Engine, this: Ptr) -> u8 {
    const FIELD: u32 = 0x124;
    e.mem.u8(this.addr().wrapping_add(FIELD))
}

// Typed from 008d8270
pub fn middle_high_process_is_heavy_body_armor_worn(e: &mut Engine, this: Ptr) -> u8 {
    const FIELD: u32 = 0x127;
    e.mem.u8(this.addr().wrapping_add(FIELD))
}

// Typed from 008d82b0
pub fn middle_high_process_is_power_armor_helmet_worn(e: &mut Engine, this: Ptr) -> u8 {
    const FIELD: u32 = 0x129;
    e.mem.u8(this.addr().wrapping_add(FIELD))
}

// Typed from 008d8330
pub fn middle_high_process_get_aim_looking(e: &mut Engine, this: Ptr) -> f32 {
    const FIELD: u32 = 0x1d0;
    e.mem.f32(this.addr().wrapping_add(FIELD))
}

// Typed from 008d8380
pub fn middle_high_process_set_shots_to_fire(e: &mut Engine, this: Ptr, value: u8) {
    const FIELD: u32 = 0x1d8;
    e.mem.set_u8(this.addr().wrapping_add(FIELD), value);
}

// Typed from 008d83a0
pub fn middle_high_process_get_shots_to_fire(e: &mut Engine, this: Ptr) -> u8 {
    const FIELD: u32 = 0x1d8;
    e.mem.u8(this.addr().wrapping_add(FIELD))
}

// Typed from 008d8500
pub fn middle_high_process_set_acquire_object(e: &mut Engine, this: Ptr, value: Ptr) {
    const FIELD: u32 = 0x64;
    e.mem.set_u32(this.addr().wrapping_add(FIELD), value.addr());
}

// Typed from 008d8560
pub fn middle_high_process_set_knock_state(e: &mut Engine, this: Ptr, value: u8) {
    const FIELD: u32 = 0x13c;
    e.mem.set_u8(this.addr().wrapping_add(FIELD), value);
}

// Typed from 008d8580
pub fn middle_high_process_get_current_package_spell(e: &mut Engine, this: Ptr) -> Ptr {
    const FIELD: u32 = 0x164;
    Ptr::new(e.mem.u32(this.addr().wrapping_add(FIELD)))
}

// Typed from 008d85a0
pub fn middle_high_process_set_current_package_spell(e: &mut Engine, this: Ptr, value: Ptr) {
    const FIELD: u32 = 0x164;
    e.mem.set_u32(this.addr().wrapping_add(FIELD), value.addr());
}

// Typed from 008d85c0
pub fn middle_high_process_set_last_bound_weapon(e: &mut Engine, this: Ptr, value: Ptr) {
    const FIELD: u32 = 0x15c;
    e.mem.set_u32(this.addr().wrapping_add(FIELD), value.addr());
}

// Typed from 008d8600
pub fn middle_high_process_get_should_refresh_magic_shaders_effects(
    e: &mut Engine,
    this: Ptr,
) -> u8 {
    const FIELD: u32 = 0x17c;
    e.mem.u8(this.addr().wrapping_add(FIELD))
}

// Typed from 008d8620
pub fn middle_high_process_set_alpha_mult(e: &mut Engine, this: Ptr, value: f32) {
    const FIELD: u32 = 0x170;
    e.mem.set_f32(
        this.addr().wrapping_add(FIELD),
        engine_core::x87::x87_quiet(value),
    );
}

// Typed from 008d8640
pub fn middle_high_process_set_script_refraction_power(e: &mut Engine, this: Ptr, value: f32) {
    const FIELD: u32 = 0x174;
    e.mem.set_f32(
        this.addr().wrapping_add(FIELD),
        engine_core::x87::x87_quiet(value),
    );
}

// Typed from 008d8660
pub fn middle_high_process_get_idle_done_once(e: &mut Engine, this: Ptr) -> u8 {
    const FIELD: u32 = 0xe0;
    e.mem.u8(this.addr().wrapping_add(FIELD))
}

// Typed from 008d8680
pub fn middle_high_process_clear_face_animation_data(e: &mut Engine, this: Ptr) {
    const FIELD: u32 = 0x178;
    e.mem.set_u32(this.addr().wrapping_add(FIELD), 0);
}

// Typed from 008d86a0
pub fn middle_high_process_set_refresh_flare_flags(e: &mut Engine, this: Ptr) {
    const FIELD: u32 = 0x180;
    e.mem.set_u8(this.addr().wrapping_add(FIELD), 1);
}

// Typed from 008d86c0
pub fn middle_high_process_get_pickpocketed(e: &mut Engine, this: Ptr) -> u8 {
    const FIELD: u32 = 0x188;
    e.mem.u8(this.addr().wrapping_add(FIELD))
}

// Typed from 008d86e0
pub fn middle_high_process_set_pickpocketed(e: &mut Engine, this: Ptr, value: u8) {
    const FIELD: u32 = 0x188;
    e.mem.set_u8(this.addr().wrapping_add(FIELD), value);
}

// Typed from 008d8700
pub fn middle_high_process_set_force_next_update(e: &mut Engine, this: Ptr, value: u8) {
    const FIELD: u32 = 0x18d;
    e.mem.set_u8(this.addr().wrapping_add(FIELD), value);
}

// Typed from 008d8720
pub fn middle_high_process_set_is_summoned_creature(e: &mut Engine, this: Ptr, value: u8) {
    const FIELD: u32 = 0x18b;
    e.mem.set_u8(this.addr().wrapping_add(FIELD), value);
}

// Typed from 008d8820
pub fn middle_high_process_set_iron_sights(e: &mut Engine, this: Ptr, value: u8) {
    const FIELD: u32 = 0x228;
    e.mem.set_u8(this.addr().wrapping_add(FIELD), value);
}

// Typed from 008d8840
pub fn middle_high_process_get_iron_sights(e: &mut Engine, this: Ptr) -> u8 {
    const FIELD: u32 = 0x228;
    e.mem.u8(this.addr().wrapping_add(FIELD))
}

// Typed from 008d8860
pub fn middle_high_process_is_sustained_fire(e: &mut Engine, this: Ptr) -> u8 {
    const FIELD: u32 = 0x1d9;
    e.mem.u8(this.addr().wrapping_add(FIELD))
}

// Typed from 008d8880
pub fn middle_high_process_set_sustained_fire(e: &mut Engine, this: Ptr, value: u8) {
    const FIELD: u32 = 0x1d9;
    e.mem.set_u8(this.addr().wrapping_add(FIELD), value);
}

// Typed from 008d88a0
pub fn middle_high_process_set_begin_idles_played(e: &mut Engine, this: Ptr, value: u8) {
    const FIELD: u32 = 0x19c;
    e.mem.set_u8(this.addr().wrapping_add(FIELD), value);
}

// Typed from 008d88c0
pub fn middle_high_process_get_begin_idles_played(e: &mut Engine, this: Ptr) -> u8 {
    const FIELD: u32 = 0x19c;
    e.mem.u8(this.addr().wrapping_add(FIELD))
}

// Typed from 008d88e0
pub fn middle_high_process_set_end_idles_played(e: &mut Engine, this: Ptr, value: u8) {
    const FIELD: u32 = 0x19d;
    e.mem.set_u8(this.addr().wrapping_add(FIELD), value);
}

// Typed from 008d8900
pub fn middle_high_process_get_end_idles_played(e: &mut Engine, this: Ptr) -> u8 {
    const FIELD: u32 = 0x19d;
    e.mem.u8(this.addr().wrapping_add(FIELD))
}

// Typed from 008d89c0
pub fn middle_high_process_get_radiation_magic_delta(e: &mut Engine, this: Ptr) -> f32 {
    const FIELD: u32 = 0x238;
    e.mem.f32(this.addr().wrapping_add(FIELD))
}

// Typed from 008d89e0
pub fn middle_high_process_set_radiation_water_delta(e: &mut Engine, this: Ptr, value: f32) {
    const FIELD: u32 = 0x23c;
    e.mem.set_f32(
        this.addr().wrapping_add(FIELD),
        engine_core::x87::x87_quiet(value),
    );
}

// Typed from 008d8a00
pub fn middle_high_process_get_radiation_water_delta(e: &mut Engine, this: Ptr) -> f32 {
    const FIELD: u32 = 0x23c;
    e.mem.f32(this.addr().wrapping_add(FIELD))
}

// Typed from 008d8a20
pub fn middle_high_process_set_radiation_delta(e: &mut Engine, this: Ptr, value: f32) {
    const FIELD: u32 = 0x234;
    e.mem.set_f32(
        this.addr().wrapping_add(FIELD),
        engine_core::x87::x87_quiet(value),
    );
}

// Typed from 008d8a40
pub fn middle_high_process_get_last_attack_hit_data(e: &mut Engine, this: Ptr) -> Ptr {
    const FIELD: u32 = 0x254;
    Ptr::new(e.mem.u32(this.addr().wrapping_add(FIELD)))
}

// Typed from 008d8aa0
pub fn middle_high_process_set_face_node(e: &mut Engine, this: Ptr, value: Ptr) {
    const FIELD: u32 = 0x248;
    e.mem.set_u32(this.addr().wrapping_add(FIELD), value.addr());
}

// Typed from 008d8ac0
pub fn middle_high_process_get_face_skinned_node(e: &mut Engine, this: Ptr) -> Ptr {
    const FIELD: u32 = 0x24c;
    Ptr::new(e.mem.u32(this.addr().wrapping_add(FIELD)))
}

// Typed from 008d8ae0
pub fn middle_high_process_set_face_skinned_node(e: &mut Engine, this: Ptr, value: Ptr) {
    const FIELD: u32 = 0x24c;
    e.mem.set_u32(this.addr().wrapping_add(FIELD), value.addr());
}

// Typed from 008d8b00
pub fn middle_high_process_get_head_anims(e: &mut Engine, this: Ptr) -> Ptr {
    const FIELD: u32 = 0x250;
    Ptr::new(e.mem.u32(this.addr().wrapping_add(FIELD)))
}

// Typed from 008d8b80
pub fn middle_high_process_get_current_furniture(e: &mut Engine, this: Ptr) -> Ptr {
    const FIELD: u32 = 0x140;
    Ptr::new(e.mem.u32(this.addr().wrapping_add(FIELD)))
}

// Typed from 008d8be0
pub fn middle_high_process_get_current_furniture_index(e: &mut Engine, this: Ptr) -> u8 {
    const FIELD: u32 = 0x144;
    e.mem.u8(this.addr().wrapping_add(FIELD))
}

// Typed from 008d8c20
pub fn middle_high_process_get_torso_node(e: &mut Engine, this: Ptr) -> Ptr {
    const FIELD: u32 = 0x21c;
    Ptr::new(e.mem.u32(this.addr().wrapping_add(FIELD)))
}

// Typed from 008d8d60
pub fn high_process_get_weapon_last_pos(_e: &mut Engine, this: Ptr) -> Ptr {
    const OFFSET: u32 = 0x300;
    Ptr::new(this.addr().wrapping_add(OFFSET))
}

// Typed from 008d8da0
pub fn high_process_is_doing_say_to(e: &mut Engine, this: Ptr) -> u8 {
    const FIELD: u32 = 0x459;
    e.mem.u8(this.addr().wrapping_add(FIELD))
}

// Typed from 008d8dc0
pub fn high_process_set_doing_say_to(e: &mut Engine, this: Ptr, value: u8) {
    const FIELD: u32 = 0x459;
    e.mem.set_u8(this.addr().wrapping_add(FIELD), value);
}

// Typed from 008d8de0
pub fn high_process_get_last_speaking_emotion(e: &mut Engine, this: Ptr) -> u32 {
    const FIELD: u32 = 0x36c;
    e.mem.u32(this.addr().wrapping_add(FIELD))
}

// Typed from 008d8e00
pub fn high_process_set_last_speaking_emotion(e: &mut Engine, this: Ptr, value: u32) {
    const FIELD: u32 = 0x36c;
    e.mem.set_u32(this.addr().wrapping_add(FIELD), value);
}

// Typed from 008d8e20
pub fn high_process_get_last_greeted(e: &mut Engine, this: Ptr) -> Ptr {
    const FIELD: u32 = 0x30c;
    Ptr::new(e.mem.u32(this.addr().wrapping_add(FIELD)))
}

// Typed from 008d8e40
pub fn high_process_set_last_greeted(e: &mut Engine, this: Ptr, value: Ptr) {
    const FIELD: u32 = 0x30c;
    e.mem.set_u32(this.addr().wrapping_add(FIELD), value.addr());
}

// Typed from 008d8f10
pub fn high_process_get_greeting_flag(e: &mut Engine, this: Ptr) -> u8 {
    const FIELD: u32 = 0x32c;
    e.mem.u8(this.addr().wrapping_add(FIELD))
}

// Typed from 008d8f30
pub fn high_process_set_greeting_flag(e: &mut Engine, this: Ptr, value: u8) {
    const FIELD: u32 = 0x32c;
    e.mem.set_u8(this.addr().wrapping_add(FIELD), value);
}

// Typed from 008d8f50
pub fn high_process_get_sound_delay(e: &mut Engine, this: Ptr) -> f32 {
    const FIELD: u32 = 0x310;
    e.mem.f32(this.addr().wrapping_add(FIELD))
}

// Typed from 008d8f70
pub fn high_process_set_sound_delay(e: &mut Engine, this: Ptr, value: f32) {
    const FIELD: u32 = 0x310;
    e.mem.set_f32(
        this.addr().wrapping_add(FIELD),
        engine_core::x87::x87_quiet(value),
    );
}

// Typed from 008d8f90
pub fn high_process_get_greeting_timer(e: &mut Engine, this: Ptr) -> f32 {
    const FIELD: u32 = 0x330;
    e.mem.f32(this.addr().wrapping_add(FIELD))
}

// Typed from 008d8fb0
pub fn high_process_set_greeting_timer(e: &mut Engine, this: Ptr, value: f32) {
    const FIELD: u32 = 0x330;
    e.mem.set_f32(
        this.addr().wrapping_add(FIELD),
        engine_core::x87::x87_quiet(value),
    );
}

// Typed from 008d8fd0
pub fn high_process_get_detect_alert(e: &mut Engine, this: Ptr) -> u8 {
    const FIELD: u32 = 0x349;
    e.mem.u8(this.addr().wrapping_add(FIELD))
}

// Typed from 008d8ff0
pub fn high_process_set_detect_alert(e: &mut Engine, this: Ptr, value: u8) {
    const FIELD: u32 = 0x349;
    e.mem.set_u8(this.addr().wrapping_add(FIELD), value);
}

// Typed from 008d9010
pub fn high_process_get_idle_timer(e: &mut Engine, this: Ptr) -> f32 {
    const FIELD: u32 = 0x334;
    e.mem.f32(this.addr().wrapping_add(FIELD))
}

// Typed from 008d9030
pub fn high_process_set_idle_timer(e: &mut Engine, this: Ptr, value: f32) {
    const FIELD: u32 = 0x334;
    e.mem.set_f32(
        this.addr().wrapping_add(FIELD),
        engine_core::x87::x87_quiet(value),
    );
}

// Typed from 008d9050
pub fn high_process_continuing_packagefor_pc(e: &mut Engine, this: Ptr) -> u8 {
    const FIELD: u32 = 0x374;
    e.mem.u8(this.addr().wrapping_add(FIELD))
}

// Typed from 008d9070
pub fn high_process_set_continuing_package(e: &mut Engine, this: Ptr, value: u8) {
    const FIELD: u32 = 0x374;
    e.mem.set_u8(this.addr().wrapping_add(FIELD), value);
}

// Typed from 008d9090
pub fn high_process_get_aware_player_timer(e: &mut Engine, this: Ptr) -> f32 {
    const FIELD: u32 = 0x34c;
    e.mem.f32(this.addr().wrapping_add(FIELD))
}

// Typed from 008d90e0
pub fn high_process_set_breath_timer(e: &mut Engine, this: Ptr, value: f32) {
    const FIELD: u32 = 0x33c;
    e.mem.set_f32(
        this.addr().wrapping_add(FIELD),
        engine_core::x87::x87_quiet(value),
    );
}

// Typed from 008d9100
pub fn high_process_get_breath_timer(e: &mut Engine, this: Ptr) -> f32 {
    const FIELD: u32 = 0x33c;
    e.mem.f32(this.addr().wrapping_add(FIELD))
}

// Typed from 008d9120
pub fn high_process_set_package_end_timer_value(e: &mut Engine, this: Ptr, value: f32) {
    const FIELD: u32 = 0x378;
    e.mem.set_f32(
        this.addr().wrapping_add(FIELD),
        engine_core::x87::x87_quiet(value),
    );
}

// Typed from 008d9140
pub fn high_process_get_package_end_timer_value(e: &mut Engine, this: Ptr) -> f32 {
    const FIELD: u32 = 0x378;
    e.mem.f32(this.addr().wrapping_add(FIELD))
}

// Typed from 008d9160
pub fn high_process_set_animation_active_flag(e: &mut Engine, this: Ptr, value: u8) {
    const FIELD: u32 = 0x375;
    e.mem.set_u8(this.addr().wrapping_add(FIELD), value);
}

// Typed from 008d9180
pub fn high_process_get_movement_stoped(e: &mut Engine, this: Ptr) -> u8 {
    const FIELD: u32 = 0x3a0;
    e.mem.u8(this.addr().wrapping_add(FIELD))
}

// Typed from 008d91a0
pub fn high_process_clear_movement_stoped(e: &mut Engine, this: Ptr) {
    const FIELD: u32 = 0x3a0;
    e.mem.set_u8(this.addr().wrapping_add(FIELD), 0);
}

// Typed from 008d91c0
pub fn high_process_set_currently_reanimating(e: &mut Engine, this: Ptr, value: u8) {
    const FIELD: u32 = 0x3b9;
    e.mem.set_u8(this.addr().wrapping_add(FIELD), value);
}

// Typed from 008d9200
pub fn high_process_get_waitingfor_lip_file(e: &mut Engine, this: Ptr) -> u8 {
    const FIELD: u32 = 0x3d0;
    e.mem.u8(this.addr().wrapping_add(FIELD))
}

// Typed from 008d9220
pub fn high_process_set_waitingfor_lip_file(e: &mut Engine, this: Ptr, value: u8) {
    const FIELD: u32 = 0x3d0;
    e.mem.set_u8(this.addr().wrapping_add(FIELD), value);
}

// Typed from 008d9240
pub fn high_process_get_lip_anim(e: &mut Engine, this: Ptr) -> Ptr {
    const FIELD: u32 = 0x3cc;
    Ptr::new(e.mem.u32(this.addr().wrapping_add(FIELD)))
}

// Typed from 008d9260
pub fn high_process_set_lip_anim(e: &mut Engine, this: Ptr, value: u32) {
    const FIELD: u32 = 0x3cc;
    e.mem.set_u32(this.addr().wrapping_add(FIELD), value);
}

// Typed from 008d9280
pub fn high_process_set_lip_file_failed(e: &mut Engine, this: Ptr, value: u8) {
    const FIELD: u32 = 0x3d1;
    e.mem.set_u8(this.addr().wrapping_add(FIELD), value);
}

// Typed from 008d92a0
pub fn high_process_get_lip_file_failed(e: &mut Engine, this: Ptr) -> u8 {
    const FIELD: u32 = 0x3d1;
    e.mem.u8(this.addr().wrapping_add(FIELD))
}

// Typed from 008d92c0
pub fn high_process_get_lip_quequed(e: &mut Engine, this: Ptr) -> u8 {
    const FIELD: u32 = 0x348;
    e.mem.u8(this.addr().wrapping_add(FIELD))
}

// Typed from 008d92e0
pub fn high_process_set_lip_quequed(e: &mut Engine, this: Ptr, value: u8) {
    const FIELD: u32 = 0x348;
    e.mem.set_u8(this.addr().wrapping_add(FIELD), value);
}

// Typed from 008d9320
pub fn high_process_get_social_talk_timer(e: &mut Engine, this: Ptr) -> f32 {
    const FIELD: u32 = 0x2c8;
    e.mem.f32(this.addr().wrapping_add(FIELD))
}

// Typed from 008d9340
pub fn high_process_set_social_talk_timer(e: &mut Engine, this: Ptr, value: f32) {
    const FIELD: u32 = 0x2c8;
    e.mem.set_f32(
        this.addr().wrapping_add(FIELD),
        engine_core::x87::x87_quiet(value),
    );
}

// Typed from 008d9390
pub fn high_process_get_actors_detection_event(e: &mut Engine, this: Ptr, _unused_1: u32) -> Ptr {
    const FIELD: u32 = 0x3dc;
    Ptr::new(e.mem.u32(this.addr().wrapping_add(FIELD)))
}

// Typed from 008d93b0
pub fn high_process_get_aggro_radius_actor_list(_e: &mut Engine, this: Ptr) -> Ptr {
    const OFFSET: u32 = 0x38c;
    Ptr::new(this.addr().wrapping_add(OFFSET))
}

// Typed from 008d93d0
pub fn high_process_get_avoid_actor_list(_e: &mut Engine, this: Ptr) -> Ptr {
    const OFFSET: u32 = 0x394;
    Ptr::new(this.addr().wrapping_add(OFFSET))
}

// Typed from 008d93f0
pub fn high_process_get_detection_timer(e: &mut Engine, this: Ptr) -> f32 {
    const FIELD: u32 = 0x2f8;
    e.mem.f32(this.addr().wrapping_add(FIELD))
}

// Typed from 008d9410
pub fn high_process_set_current_process_idle(e: &mut Engine, this: Ptr, value: u32) {
    const FIELD: u32 = 0x350;
    e.mem.set_u32(this.addr().wrapping_add(FIELD), value);
}

// Typed from 008d9430
pub fn high_process_get_finishing_combat_package(e: &mut Engine, this: Ptr) -> u8 {
    const FIELD: u32 = 0x3e0;
    e.mem.u8(this.addr().wrapping_add(FIELD))
}

// Typed from 008d9450
pub fn high_process_set_finishing_combat_package(e: &mut Engine, this: Ptr, value: u8) {
    const FIELD: u32 = 0x3e0;
    e.mem.set_u8(this.addr().wrapping_add(FIELD), value);
}

// Typed from 008d9490
pub fn high_process_set_detection_timer(e: &mut Engine, this: Ptr, value: f32) {
    const FIELD: u32 = 0x2f8;
    e.mem.set_f32(
        this.addr().wrapping_add(FIELD),
        engine_core::x87::x87_quiet(value),
    );
}

// Typed from 008d94b0
pub fn high_process_get_actor_light_level(e: &mut Engine, this: Ptr) -> f32 {
    const FIELD: u32 = 0x3c4;
    e.mem.f32(this.addr().wrapping_add(FIELD))
}

// Typed from 008d9530
pub fn high_process_get_talkingto_pc(e: &mut Engine, this: Ptr) -> u8 {
    const FIELD: u32 = 0x364;
    e.mem.u8(this.addr().wrapping_add(FIELD))
}

// Typed from 008d9550
pub fn high_process_set_talkingto_pc(e: &mut Engine, this: Ptr, value: u8) {
    const FIELD: u32 = 0x364;
    e.mem.set_u8(this.addr().wrapping_add(FIELD), value);
}

// Typed from 008d9590
pub fn high_process_get_detection_modifier(e: &mut Engine, this: Ptr) -> f32 {
    const FIELD: u32 = 0x3bc;
    e.mem.f32(this.addr().wrapping_add(FIELD))
}

// Typed from 008d95b0
pub fn high_process_get_detection_modifier_timer(e: &mut Engine, this: Ptr) -> f32 {
    const FIELD: u32 = 0x3c0;
    e.mem.f32(this.addr().wrapping_add(FIELD))
}

// Typed from 008d9630
pub fn high_process_set_need_talk_player(e: &mut Engine, this: Ptr, value: u8) {
    const FIELD: u32 = 0x445;
    e.mem.set_u8(this.addr().wrapping_add(FIELD), value);
}

// Typed from 008d9650
pub fn high_process_get_need_talk_player(e: &mut Engine, this: Ptr) -> u8 {
    const FIELD: u32 = 0x445;
    e.mem.u8(this.addr().wrapping_add(FIELD))
}

// Typed from 008d9670
pub fn high_process_get_subtitle_item(e: &mut Engine, this: Ptr) -> Ptr {
    const FIELD: u32 = 0x454;
    Ptr::new(e.mem.u32(this.addr().wrapping_add(FIELD)))
}

// Typed from 008d9690
pub fn high_process_set_subtitle_item(e: &mut Engine, this: Ptr, value: u32) {
    const FIELD: u32 = 0x454;
    e.mem.set_u32(this.addr().wrapping_add(FIELD), value);
}

// Typed from 008d9700
pub fn high_process_set_planted_explosive(e: &mut Engine, this: Ptr, value: u8) {
    const FIELD: u32 = 0x444;
    e.mem.set_u8(this.addr().wrapping_add(FIELD), value);
}

// Typed from 008d9720
pub fn high_process_get_planted_explosive(e: &mut Engine, this: Ptr) -> u8 {
    const FIELD: u32 = 0x444;
    e.mem.u8(this.addr().wrapping_add(FIELD))
}

// Typed from 008d9740
pub fn high_process_get_head_track_change_timer(e: &mut Engine, this: Ptr) -> f32 {
    const FIELD: u32 = 0x418;
    e.mem.f32(this.addr().wrapping_add(FIELD))
}

// Typed from 008d9760
pub fn high_process_set_head_track_change_timer(e: &mut Engine, this: Ptr, value: f32) {
    const FIELD: u32 = 0x418;
    e.mem.set_f32(
        this.addr().wrapping_add(FIELD),
        engine_core::x87::x87_quiet(value),
    );
}

// Typed from 008dade0
pub fn highprocess_test_bit_24_at_1c(e: &mut Engine, this: Ptr) -> bool {
    const FIELD: u32 = 0x1c;
    const MASK: u32 = 0x0100_0000;
    e.mem.u32(this.addr().wrapping_add(FIELD)) & MASK != 0
}

// Typed from 008dbd80
pub fn highprocess_write_f32_at_d8(e: &mut Engine, this: Ptr, value: f32) {
    const FIELD: u32 = 0xd8;
    e.mem.set_f32(
        this.addr().wrapping_add(FIELD),
        engine_core::x87::x87_quiet(value),
    );
}

// Typed from 008dd880
pub fn player_character_write_u8_at_6cc(e: &mut Engine, this: Ptr) {
    const FIELD: u32 = 0x6cc;
    e.mem.set_u8(this.addr().wrapping_add(FIELD), 1);
}

// Typed from 008defe0
pub fn highprocess_read_u8_at_6cc(e: &mut Engine, this: Ptr) -> u8 {
    const FIELD: u32 = 0x6cc;
    e.mem.u8(this.addr().wrapping_add(FIELD))
}

// Typed from 008df020
pub fn highprocess_read_u8_at_94(e: &mut Engine, this: Ptr) -> u8 {
    const FIELD: u32 = 0x94;
    e.mem.u8(this.addr().wrapping_add(FIELD))
}

// Typed from 008df040
pub fn highprocess_read_u8_at_80(e: &mut Engine, this: Ptr) -> u8 {
    const FIELD: u32 = 0x80;
    e.mem.u8(this.addr().wrapping_add(FIELD))
}

// Typed from 008df1c0
pub fn highprocess_write_u8_at_a1(e: &mut Engine, this: Ptr, value: u8) {
    const FIELD: u32 = 0xa1;
    e.mem.set_u8(this.addr().wrapping_add(FIELD), value);
}

// Typed from 008e0ab0
pub fn highprocess_write_u8_at_9f(e: &mut Engine, this: Ptr, value: u8) {
    const FIELD: u32 = 0x9f;
    e.mem.set_u8(this.addr().wrapping_add(FIELD), value);
}

// Typed from 008e30e0
pub fn highprocess_test_bit_8_at_24(e: &mut Engine, this: Ptr) -> bool {
    const FIELD: u32 = 0x24;
    const MASK: u16 = 0x100;
    e.mem.u16(this.addr().wrapping_add(FIELD)) & MASK != 0
}

// Typed from 008e3100
pub fn highprocess_test_bit_9_at_24(e: &mut Engine, this: Ptr) -> bool {
    const FIELD: u32 = 0x24;
    const MASK: u16 = 0x200;
    e.mem.u16(this.addr().wrapping_add(FIELD)) & MASK != 0
}

// Typed from 008e3120
pub fn highprocess_test_bit_10_at_24(e: &mut Engine, this: Ptr) -> bool {
    const FIELD: u32 = 0x24;
    const MASK: u16 = 0x400;
    e.mem.u16(this.addr().wrapping_add(FIELD)) & MASK != 0
}

// Typed from 008e3e90
pub fn highprocess_return_false_1(_e: &mut Engine) -> bool {
    false
}

// Typed from 008e7c50
pub fn pathing_request_write_u8_at_9c(e: &mut Engine, this: Ptr, value: u8) {
    const FIELD: u32 = 0x9c;
    e.mem.set_u8(this.addr().wrapping_add(FIELD), value);
}

// Typed from 008e95a0
pub fn highprocess_read_u8_at_bd(e: &mut Engine, this: Ptr) -> u8 {
    const FIELD: u32 = 0xbd;
    e.mem.u8(this.addr().wrapping_add(FIELD))
}

// Typed from 008e95c0
pub fn highprocess_read_u8_at_bf(e: &mut Engine, this: Ptr) -> u8 {
    const FIELD: u32 = 0xbf;
    e.mem.u8(this.addr().wrapping_add(FIELD))
}

// Typed from 008e95e0
pub fn highprocess_read_u8_at_c0(e: &mut Engine, this: Ptr) -> u8 {
    const FIELD: u32 = 0xc0;
    e.mem.u8(this.addr().wrapping_add(FIELD))
}

// Typed from 008e9600
pub fn highprocess_write_u8_at_c2(e: &mut Engine, this: Ptr, value: u8) {
    const FIELD: u32 = 0xc2;
    e.mem.set_u8(this.addr().wrapping_add(FIELD), value);
}

// Typed from 008e9620
pub fn highprocess_read_u8_at_c2(e: &mut Engine, this: Ptr) -> u8 {
    const FIELD: u32 = 0xc2;
    e.mem.u8(this.addr().wrapping_add(FIELD))
}

// Typed from 008eea80
pub fn highprocess_test_bit_0_at_24(e: &mut Engine, this: Ptr) -> bool {
    const FIELD: u32 = 0x24;
    const MASK: u16 = 1;
    e.mem.u16(this.addr().wrapping_add(FIELD)) & MASK != 0
}

// Typed from 008f21c0
pub fn highprocess_read_global_u8(e: &mut Engine) -> u8 {
    const GLOBAL: u32 = 0x011d_c034;
    e.mem.u8(GLOBAL)
}

// Typed from 008f21d0
pub fn highprocess_read_u16_at_12(e: &mut Engine, this: Ptr) -> u16 {
    const FIELD: u32 = 0x12;
    e.mem.u16(this.addr().wrapping_add(FIELD))
}

// Typed from 008f6630
pub fn highprocess_write_u8_at_c5(e: &mut Engine, this: Ptr, value: u8) {
    const FIELD: u32 = 0xc5;
    e.mem.set_u8(this.addr().wrapping_add(FIELD), value);
}

// Typed from 008f7710
pub fn middle_high_process_get_alpha_mult(e: &mut Engine, this: Ptr) -> f32 {
    const FIELD: u32 = 0x170;
    e.mem.f32(this.addr().wrapping_add(FIELD))
}

// Typed from 008f9100
pub fn tes_package_read_u8_at_e(e: &mut Engine, this: Ptr) -> u8 {
    const FIELD: u32 = 0xe;
    e.mem.u8(this.addr().wrapping_add(FIELD))
}

// Typed from 008f9120
pub fn highprocess_read_u8_at_f(e: &mut Engine, this: Ptr) -> u8 {
    const FIELD: u32 = 0xf;
    e.mem.u8(this.addr().wrapping_add(FIELD))
}

// Typed from 008f9140
pub fn highprocess_read_u16_at_14(e: &mut Engine, this: Ptr) -> u16 {
    const FIELD: u32 = 0x14;
    e.mem.u16(this.addr().wrapping_add(FIELD))
}

// Typed from 008f9160
pub fn highprocess_read_u16_at_16(e: &mut Engine, this: Ptr) -> u16 {
    const FIELD: u32 = 0x16;
    e.mem.u16(this.addr().wrapping_add(FIELD))
}

// Typed from 00900000
pub fn highprocess_return_false_2(
    _e: &mut Engine,
    _this: Ptr,
    _unused_0: u32,
    _unused_1: u32,
    _unused_2: u32,
) -> bool {
    false
}

// Typed from 00900e40
pub fn high_process_set_has_healing_spells(e: &mut Engine, this: Ptr, value: u32) {
    const FIELD: u32 = 0x3ac;
    e.mem.set_u32(this.addr().wrapping_add(FIELD), value);
}

// Typed from 00900e60
pub fn high_process_get_has_healing_spells(e: &mut Engine, this: Ptr) -> u32 {
    const FIELD: u32 = 0x3ac;
    e.mem.u32(this.addr().wrapping_add(FIELD))
}

// Typed from 00900e80
pub fn high_process_set_has_healing_potions(e: &mut Engine, this: Ptr, value: u32) {
    const FIELD: u32 = 0x3b0;
    e.mem.set_u32(this.addr().wrapping_add(FIELD), value);
}

// Typed from 00900ea0
pub fn high_process_get_has_healing_potions(e: &mut Engine, this: Ptr) -> u32 {
    const FIELD: u32 = 0x3b0;
    e.mem.u32(this.addr().wrapping_add(FIELD))
}

// Typed from 009014a0
pub fn high_process_can_set_combat_head_track_target(e: &mut Engine, this: Ptr) -> bool {
    const FIELD: u32 = 0x414;
    e.mem.u8(this.addr().wrapping_add(FIELD)) == 0
}

// Typed from 00901c50
/// Whether the package's bit 2 at +0x24 is clear.
pub fn highprocess_test_bit_2_at_24(e: &mut Engine, this: Ptr) -> bool {
    const FIELD: u32 = 0x24;
    const MASK: u16 = 4;
    e.mem.u16(this.addr().wrapping_add(FIELD)) & MASK == 0
}

// Typed from 009026a0
pub fn highprocess_write_u32_at_c(e: &mut Engine, this: Ptr) {
    const FIELD: u32 = 0xc;
    e.mem.set_u32(this.addr().wrapping_add(FIELD), 0);
}

// Typed from 00905230
pub fn highprocess_read_i32_at_1fc(e: &mut Engine, this: Ptr) -> i32 {
    const FIELD: u32 = 0x1fc;
    e.mem.i32(this.addr().wrapping_add(FIELD))
}

// Typed from 00905670
pub fn highprocess_write_queue_base_vtable_1(e: &mut Engine, this: Ptr) -> Ptr {
    const QUEUE_BASE_VTABLE: u32 = 0x0108_8438;
    e.mem.set_u32(this.addr(), QUEUE_BASE_VTABLE);
    this
}

// Typed from 009059f0
pub fn highprocess_write_queue_base_vtable_2(e: &mut Engine, this: Ptr) -> Ptr {
    const QUEUE_BASE_VTABLE: u32 = 0x0108_8438;
    e.mem.set_u32(this.addr(), QUEUE_BASE_VTABLE);
    this
}

// Typed from 00906110
pub fn lipsyncbackgroundmanager_write_lip_task_map_iterator_vtable(e: &mut Engine, this: Ptr) {
    const LIP_TASK_MAP_ITERATOR_VTABLE: u32 = 0x0108_8640;
    e.mem.set_u32(this.addr(), LIP_TASK_MAP_ITERATOR_VTABLE);
}

// Typed from 00915d20
pub fn middle_high_process_set_want_weapon_drawn(e: &mut Engine, this: Ptr, want: u8) {
    const FIELD: u32 = 0x134;
    e.mem.set_u8(this.addr().wrapping_add(FIELD), want);
}

// Typed from 00920b60
pub fn middlehighprocess_read_knock_node_name_first(e: &mut Engine) -> u32 {
    const KNOCK_NODE_NAME_FIRST: u32 = 0x011c_61b0;
    e.mem.u32(KNOCK_NODE_NAME_FIRST)
}

// Typed from 00920b70
pub fn middlehighprocess_read_knock_node_name_second(e: &mut Engine) -> u32 {
    const KNOCK_NODE_NAME_SECOND: u32 = 0x011c_61b8;
    e.mem.u32(KNOCK_NODE_NAME_SECOND)
}

// Typed from 00920fb0
pub fn middlehighprocess_write_u32_at_1ac(e: &mut Engine, this: u32, value: u32) {
    const FIELD: u32 = 0x1ac;
    e.mem.set_u32(this.wrapping_add(FIELD), value);
}

// Typed from 00922b40
pub fn middle_high_process_has_been_attacked(e: &mut Engine, this: Ptr) -> u8 {
    const FIELD: u32 = 0x1da;
    e.mem.u8(this.addr().wrapping_add(FIELD))
}

// Typed from 00922b60
pub fn middle_high_process_set_been_attacked(e: &mut Engine, this: Ptr, attacked: u8) {
    const FIELD: u32 = 0x1da;
    e.mem.set_u8(this.addr().wrapping_add(FIELD), attacked);
}

// Typed from 00929220
pub fn middlehighprocess_write_u32_at_6a4(e: &mut Engine, this: u32, value: u32) {
    const FIELD: u32 = 0x6a4;
    e.mem.set_u32(this.wrapping_add(FIELD), value);
}

// Typed from 00929240
pub fn middlehighprocess_write_f32_at_34(e: &mut Engine, this: u32, value: f32) {
    const FIELD: u32 = 0x34;
    e.mem
        .set_f32(this.wrapping_add(FIELD), engine_core::x87::x87_quiet(value));
}

// Typed from 00929d20
pub fn middlehighprocess_test_bit_2_at_4(e: &mut Engine, this: u32) -> bool {
    const FIELD: u32 = 4;
    const MASK: u8 = 4;
    e.mem.u8(this.wrapping_add(FIELD)) & MASK != 0
}

// Typed from 009396c0
#[allow(clippy::too_many_arguments)]
pub fn playercharacter_return_false(
    _e: &mut Engine,
    _this: Ptr,
    _unused_1: u32,
    _unused_2: u32,
    _unused_3: u32,
    _unused_4: u32,
    _unused_5: u32,
    _unused_6: u32,
    _unused_7: u32,
) -> bool {
    false
}

// Typed from 00939860
pub fn playercharacter_write_u32_at_604(e: &mut Engine, this: Ptr, value: u32) {
    const FIELD: u32 = 0x604;
    e.mem.set_u32(this.addr().wrapping_add(FIELD), value);
}

// Typed from 0093c1e0
pub fn playercharacter_test_bit_1_at_66d(e: &mut Engine, this: Ptr) -> bool {
    const FIELD: u32 = 0x66d;
    const MASK: u8 = 2;
    e.mem.u8(this.addr().wrapping_add(FIELD)) & MASK != 0
}

// Typed from 0093ccd0
pub fn playercharacter_read_global_u32_1(e: &mut Engine) -> u32 {
    const RETURNED_GLOBAL: u32 = 0x011c_358c;
    e.mem.u32(RETURNED_GLOBAL)
}

// Typed from 0093db40
pub fn playercharacter_test_bit_0_at_66d(e: &mut Engine, this: Ptr) -> bool {
    const FIELD: u32 = 0x66d;
    const MASK: u8 = 1;
    e.mem.u8(this.addr().wrapping_add(FIELD)) & MASK != 0
}

// Typed from 0093e4f0
pub fn playercharacter_read_u32_at_634(e: &mut Engine, this: Ptr) -> u32 {
    const FIELD: u32 = 0x634;
    e.mem.u32(this.addr().wrapping_add(FIELD))
}

// Typed from 009442c0
pub fn playercharacter_test_bit_12_at_12c(e: &mut Engine, this: Ptr) -> bool {
    const FIELD: u32 = 0x12c;
    const MASK: u32 = 0x1000;
    e.mem.u32(this.addr().wrapping_add(FIELD)) & MASK != 0
}

// Typed from 009443f0
pub fn playercharacter_read_global_f32(e: &mut Engine) -> f32 {
    const GLOBAL: u32 = 0x011a_c3a4;
    e.mem.f32(GLOBAL)
}

// Typed from 0094db80
pub fn playercharacter_write_u8_at_1a(e: &mut Engine, this: Ptr, value: u8) {
    const FIELD: u32 = 0x1a;
    e.mem.set_u8(this.addr().wrapping_add(FIELD), value);
}

// Typed from 0094dba0
pub fn playercharacter_read_skip_water_height_flag(e: &mut Engine) -> u8 {
    const SKIP_WATER_HEIGHT_FLAG: u32 = 0x011c_7a5a;
    e.mem.u8(SKIP_WATER_HEIGHT_FLAG)
}

// Typed from 0094eac0
pub fn playercharacter_read_node_name_eac0(e: &mut Engine) -> u32 {
    const NODE_NAME_EAC0: u32 = 0x011c_61a8;
    e.mem.u32(NODE_NAME_EAC0)
}

// Typed from 0094ead0
pub fn playercharacter_read_node_name_ead0(e: &mut Engine) -> u32 {
    const NODE_NAME_EAD0: u32 = 0x011c_6264;
    e.mem.u32(NODE_NAME_EAD0)
}

// Typed from 0094eae0
pub fn playercharacter_read_node_name_eae0(e: &mut Engine) -> u32 {
    const NODE_NAME_EAE0: u32 = 0x011c_626c;
    e.mem.u32(NODE_NAME_EAE0)
}

// Typed from 0094eb30
pub fn playercharacter_read_node_name_eb30(e: &mut Engine) -> u32 {
    const NODE_NAME_EB30: u32 = 0x011c_6270;
    e.mem.u32(NODE_NAME_EB30)
}

// Typed from 00950090
pub fn playercharacter_read_vanity_active(e: &mut Engine, _this: Ptr) -> u8 {
    const VANITY_ACTIVE: u32 = 0x011e_07b8;
    e.mem.u8(VANITY_ACTIVE)
}

// Typed from 00951900
pub fn playercharacter_read_inventory_clone_flag(e: &mut Engine) -> u8 {
    const INVENTORY_CLONE_FLAG: u32 = 0x011f_a00c;
    e.mem.u8(INVENTORY_CLONE_FLAG)
}

// Typed from 00951910
pub fn playercharacter_write_inventory_clone_flag(e: &mut Engine, value: u8) {
    const INVENTORY_CLONE_FLAG: u32 = 0x011f_a00c;
    e.mem.set_u8(INVENTORY_CLONE_FLAG, value);
}

// Typed from 00951920
pub fn playercharacter_read_node_name_1(e: &mut Engine) -> u32 {
    const NODE_NAME: u32 = 0x011c_623c;
    e.mem.u32(NODE_NAME)
}

// Typed from 00951930
pub fn playercharacter_read_node_name_2(e: &mut Engine) -> u32 {
    const NODE_NAME: u32 = 0x011c_6274;
    e.mem.u32(NODE_NAME)
}

// Typed from 009526a0
pub fn player_character_set_god_mode(e: &mut Engine, value: u8) {
    const GOD_MODE_BYTE: u32 = 0x011e_07ba;
    e.mem.set_u8(GOD_MODE_BYTE, value);
}

// Typed from 009526e0
pub fn player_character_set_demigod_mode(e: &mut Engine, value: u8) {
    const DEMIGOD_MODE_BYTE: u32 = 0x011e_07bb;
    e.mem.set_u8(DEMIGOD_MODE_BYTE, value);
}

// Typed from 00953f60
pub fn playercharacter_read_u8_at_6d8(e: &mut Engine, this: Ptr) -> bool {
    const FIELD: u32 = 0x6d8;
    e.mem.u8(this.addr().wrapping_add(FIELD)) != 0
}

// Typed from 00953fb0
pub fn playercharacter_read_u8_at_6e8(e: &mut Engine, this: Ptr) -> u8 {
    const FIELD: u32 = 0x6e8;
    e.mem.u8(this.addr().wrapping_add(FIELD))
}

// Typed from 00953fd0
pub fn playercharacter_write_u8_at_6e8(e: &mut Engine, this: Ptr, value: u8) {
    const FIELD: u32 = 0x6e8;
    e.mem.set_u8(this.addr().wrapping_add(FIELD), value);
}

// Typed from 009590d0
pub fn playercharacter_write_u8_at_e39(e: &mut Engine, this: Ptr, value: u8) {
    const FIELD: u32 = 0xe39;
    e.mem.set_u8(this.addr().wrapping_add(FIELD), value);
}

// Typed from 009604f0
pub fn playercharacter_member_address_at_ac(_e: &mut Engine, this: Ptr) -> Ptr {
    const OFFSET: u32 = 0xac;
    Ptr::new(this.addr().wrapping_add(OFFSET))
}

// Typed from 00960510
pub fn playercharacter_read_global_u32_2(e: &mut Engine) -> u32 {
    const GLOBAL: u32 = 0x011c_c5ec;
    e.mem.u32(GLOBAL)
}

// Typed from 00961260
pub fn playercharacter_read_u32_at_608(e: &mut Engine, this: Ptr) -> u32 {
    const FIELD: u32 = 0x608;
    e.mem.u32(this.addr().wrapping_add(FIELD))
}

// Typed from 00961f30
pub fn playercharacter_write_u8_at_54(e: &mut Engine, this: Ptr, value: u8) {
    const FIELD: u32 = 0x54;
    e.mem.set_u8(this.addr().wrapping_add(FIELD), value);
}

// Typed from 00961f50
pub fn playercharacter_write_u8_at_7(e: &mut Engine, this: Ptr, value: u8) {
    const FIELD: u32 = 7;
    e.mem.set_u8(this.addr().wrapping_add(FIELD), value);
}

// Typed from 00961f70
pub fn playercharacter_write_u8_at_6(e: &mut Engine, this: Ptr, value: u8) {
    const FIELD: u32 = 6;
    e.mem.set_u8(this.addr().wrapping_add(FIELD), value);
}

// Typed from 00978f30
pub fn return_1(_e: &mut Engine, _this: Ptr) -> u32 {
    1
}

// Typed from 00979260
pub fn read_f32_at_d4(e: &mut Engine, this: Ptr) -> f32 {
    const FIELD: u32 = 0xd4;
    engine_core::x87::x87_quiet(e.mem.f32(this.addr().wrapping_add(FIELD)))
}

// Typed from 0097ae90
pub fn combatactions_read_u32_at_bc(e: &mut Engine, this: Ptr) -> u32 {
    const FIELD: u32 = 0xbc;
    e.mem.u32(this.addr().wrapping_add(FIELD))
}

// Typed from 0097b050
pub fn combatactions_read_u32_at_e4(e: &mut Engine, this: Ptr) -> u32 {
    const FIELD: u32 = 0xe4;
    e.mem.u32(this.addr().wrapping_add(FIELD))
}

// Typed from 0097b960
pub fn combatactions_read_u8_at_76(e: &mut Engine, this: Ptr) -> u8 {
    const FIELD: u32 = 0x76;
    e.mem.u8(this.addr().wrapping_add(FIELD))
}

// Typed from 0097cd10
pub fn combatactions_write_u8_at_72(e: &mut Engine, this: Ptr, value: u8) {
    const FIELD: u32 = 0x72;
    e.mem.set_u8(this.addr().wrapping_add(FIELD), value);
}

// Typed from 0097f2f0
pub fn read_u8_at_70(e: &mut Engine, this: Ptr) -> u8 {
    const FIELD: u32 = 0x70;
    e.mem.u8(this.addr().wrapping_add(FIELD))
}

// Typed from 0097f450
pub fn combatcontroller_write_u8_at_77(e: &mut Engine, this: Ptr, value: u8) {
    const FIELD: u32 = 0x77;
    e.mem.set_u8(this.addr().wrapping_add(FIELD), value);
}

// Typed from 0097fb20
pub fn combatcontroller_read_u8_at_71(e: &mut Engine, this: Ptr) -> u8 {
    const FIELD: u32 = 0x71;
    e.mem.u8(this.addr().wrapping_add(FIELD))
}

// Typed from 0097fb60
pub fn combatcontroller_read_u32_at_e8(e: &mut Engine, this: Ptr) -> u32 {
    const FIELD: u32 = 0xe8;
    e.mem.u32(this.addr().wrapping_add(FIELD))
}

// Typed from 00980070
pub fn combatcontroller_read_u32_at_f4(e: &mut Engine, this: Ptr) -> u32 {
    const FIELD: u32 = 0xf4;
    e.mem.u32(this.addr().wrapping_add(FIELD))
}

// Typed from 00981300
pub fn combatcontroller_test_bit_25_at_1c(e: &mut Engine, this: Ptr) -> bool {
    const FIELD: u32 = 0x1c;
    const MASK: u32 = 0x0200_0000;
    e.mem.u32(this.addr().wrapping_add(FIELD)) & MASK != 0
}

// Typed from 00981320
pub fn combatcontroller_test_bit_2_at_24(e: &mut Engine, this: Ptr) -> bool {
    const FIELD: u32 = 0x24;
    const MASK: u16 = 4;
    e.mem.u16(this.addr().wrapping_add(FIELD)) & MASK != 0
}

// Typed from 00982bc0
pub fn read_u8_at_15(e: &mut Engine, this: Ptr) -> u8 {
    const FIELD: u32 = 0x15;
    e.mem.u8(this.addr().wrapping_add(FIELD))
}

// Typed from 00983400
pub fn combatcovermap_write_u8_at_16(e: &mut Engine, this: Ptr, value: u8) {
    const FIELD: u32 = 0x16;
    e.mem.set_u8(this.addr().wrapping_add(FIELD), value);
}

// Typed from 00984230
pub fn run_member_address_at_b0(_e: &mut Engine, this: Ptr) -> Ptr {
    const OFFSET: u32 = 0xb0;
    Ptr::new(this.addr().wrapping_add(OFFSET))
}

// Typed from 00984250
pub fn run_member_address_at_b8(_e: &mut Engine, this: Ptr) -> Ptr {
    const OFFSET: u32 = 0xb8;
    Ptr::new(this.addr().wrapping_add(OFFSET))
}

// Typed from 00984270
pub fn combatdialoguemanager_read_u8_at_608(e: &mut Engine, this: Ptr) -> u8 {
    const FIELD: u32 = 0x608;
    e.mem.u8(this.addr().wrapping_add(FIELD))
}

// Typed from 00984f60
pub fn write_u32_at_18(e: &mut Engine, this: u32, value: u32) {
    const FIELD: u32 = 0x18;
    e.mem.set_u32(this.wrapping_add(FIELD), value);
}

// Typed from 0098adb0
pub fn combatgroup_write_f32_at_48(e: &mut Engine, this: Ptr, value: f32) {
    const FIELD: u32 = 0x48;
    e.mem.set_f32(
        this.addr().wrapping_add(FIELD),
        engine_core::x87::x87_quiet(value),
    );
}

// Typed from 00994ef0
pub fn write_u32_at_a4(e: &mut Engine, this: Ptr, value: u32) {
    const FIELD: u32 = 0xa4;
    e.mem.set_u32(this.addr().wrapping_add(FIELD), value);
}

// Typed from 00995760
/// Sets the word at `this` to -1 and answers `this`.
pub fn combatplanner_install_vtable(e: &mut Engine, this: Ptr) -> Ptr {
    const MINUS_ONE: u32 = 0xffff_ffff;
    e.mem.set_u32(this.addr(), MINUS_ONE);
    this
}

// Typed from 00995db0
pub fn combatplanner_member_address_at_205c(_e: &mut Engine, this: Ptr) -> u32 {
    const OFFSET: u32 = 0x205c;
    this.addr().wrapping_add(OFFSET)
}

// Typed from 009962d0
pub fn combatplanner_read_u32_at_2050(e: &mut Engine, this: Ptr) -> u32 {
    const FIELD: u32 = 0x2050;
    e.mem.u32(this.addr().wrapping_add(FIELD))
}

// Typed from 009989f0
pub fn combatstate_read_u8_at_c7(e: &mut Engine, this: u32) -> u8 {
    const FIELD: u32 = 0xc7;
    e.mem.u8(this.wrapping_add(FIELD))
}

// Typed from 00998a10
pub fn combatstate_read_u8_at_c5(e: &mut Engine, this: u32) -> u8 {
    const FIELD: u32 = 0xc5;
    e.mem.u8(this.wrapping_add(FIELD))
}

// Typed from 00998a30
pub fn combatstate_read_u8_at_d4(e: &mut Engine, this: u32) -> u8 {
    const FIELD: u32 = 0xd4;
    e.mem.u8(this.wrapping_add(FIELD))
}

// Typed from 0099c1f0
pub fn combatstate_read_u8_at_4c(e: &mut Engine, this: u32) -> u8 {
    const FIELD: u32 = 0x4c;
    e.mem.u8(this.wrapping_add(FIELD))
}

// Typed from 0099e040
pub fn combatstate_read_f32_at_bc(e: &mut Engine, this: Ptr) -> f32 {
    const FIELD: u32 = 0xbc;
    engine_core::x87::x87_quiet(e.mem.f32(this.addr().wrapping_add(FIELD)))
}

// Typed from 009a1260
pub fn combatstate_read_f32_at_c8(e: &mut Engine, this: Ptr) -> f32 {
    const FIELD: u32 = 0xc8;
    engine_core::x87::x87_quiet(e.mem.f32(this.addr().wrapping_add(FIELD)))
}

// Typed from 009aad40
pub fn combatworldstate_read_u8_at_73(e: &mut Engine, this: Ptr) -> bool {
    const FIELD: u32 = 0x73;
    e.mem.u8(this.addr().wrapping_add(FIELD)) != 0
}

// Typed from 009acce0
pub fn explosion_read_u32_at_c8(e: &mut Engine, this: Ptr) -> Ptr {
    const FIELD: u32 = 0xc8;
    Ptr::new(e.mem.u32(this.addr().wrapping_add(FIELD)))
}

// Typed from 009b0900
pub fn explosion_read_u32_at_e0(e: &mut Engine, this: Ptr) -> Ptr {
    const FIELD: u32 = 0xe0;
    Ptr::new(e.mem.u32(this.addr().wrapping_add(FIELD)))
}

// Typed from 009b0bd0
pub fn explosion_read_f32_at_74(e: &mut Engine, this: Ptr) -> f32 {
    const FIELD: u32 = 0x74;
    e.mem.f32(this.addr().wrapping_add(FIELD))
}

// Typed from 009b6600
pub fn middle_high_process_get_weapon_enchantment_visuals(e: &mut Engine, this: Ptr) -> Ptr {
    const FIELD: u32 = 0x16c;
    Ptr::new(e.mem.u32(this.addr().wrapping_add(FIELD)))
}

// Typed from 009b73b0
pub fn hitdata_read_u8_at_1c8(e: &mut Engine, this: Ptr) -> u8 {
    const FIELD: u32 = 0x1c8;
    e.mem.u8(this.addr().wrapping_add(FIELD))
}

// Typed from 009b88a0
pub fn low_process_get_death_time(e: &mut Engine, this: Ptr) -> f32 {
    const FIELD: u32 = 0xa8;
    e.mem.f32(this.addr().wrapping_add(FIELD))
}

// Typed from 009b88c0
pub fn low_process_get_tracked_damage(e: &mut Engine, this: Ptr) -> f32 {
    const FIELD: u32 = 0xac;
    e.mem.f32(this.addr().wrapping_add(FIELD))
}

// Typed from 009ba4d0
pub fn missileprojectile_return_constant_2(_e: &mut Engine, _this: Ptr) -> u32 {
    const RESULT: u32 = 0x0126_818c;
    RESULT
}

// Typed from 009ba510
pub fn missileprojectile_return_constant_3(_e: &mut Engine, _this: Ptr) -> u32 {
    const RESULT: u32 = 0x0126_8438;
    RESULT
}

// Typed from 009c7190
pub fn vats_write_mode_two_flag(e: &mut Engine, flag: u8) {
    const MODE_TWO_FLAG: u32 = 0x011f_9424;
    e.mem.set_u8(MODE_TWO_FLAG, flag);
}

// Typed from 009c8600
pub fn vats_test_bit_3_at_44(e: &mut Engine, this: Ptr) -> bool {
    const FIELD: u32 = 0x44;
    const MASK: u32 = 8;
    e.mem.u32(this.addr().wrapping_add(FIELD)) & MASK != 0
}

// Typed from 009c8620
pub fn vats_test_bit_4_at_44(e: &mut Engine, this: Ptr) -> bool {
    const FIELD: u32 = 0x44;
    const MASK: u32 = 0x10;
    e.mem.u32(this.addr().wrapping_add(FIELD)) & MASK != 0
}

// Typed from 009c86a0
pub fn vats_write_playing_back_flag(e: &mut Engine, flag: u8) {
    const PLAYING_BACK_FLAG: u32 = 0x0126_77cc;
    e.mem.set_u8(PLAYING_BACK_FLAG, flag);
}

// Typed from 009c9900
pub fn vats_write_u8_at_76(e: &mut Engine, this: Ptr, flag: u8) {
    const FIELD: u32 = 0x76;
    e.mem.set_u8(this.addr().wrapping_add(FIELD), flag);
}

// Typed from 009ca6c0
pub fn combat_procedure_write_procedure_vtable(e: &mut Engine, this: Ptr) {
    const PROCEDURE_VTABLE: u32 = 0x0109_0874;
    e.mem.set_u32(this.addr(), PROCEDURE_VTABLE);
}

// Typed from 009caae0
pub fn combatprocedureactivateobject_write_u32_at_8(e: &mut Engine, this: Ptr) {
    const FIELD: u32 = 8;
    const INITIAL: u32 = 2;
    e.mem.set_u32(this.addr().wrapping_add(FIELD), INITIAL);
}

// Typed from 009cb440
pub fn combatprocedureattackgrenade_write_u8_at_73(e: &mut Engine, this: Ptr, value: u8) {
    const FIELD: u32 = 0x73;
    e.mem.set_u8(this.addr().wrapping_add(FIELD), value);
}

// Typed from 009cdac0
pub fn combatprocedureattackmelee_read_f32_at_60(e: &mut Engine, this: Ptr) -> f32 {
    const FIELD: u32 = 0x60;
    engine_core::x87::x87_quiet(e.mem.f32(this.addr().wrapping_add(FIELD)))
}

// Typed from 009cdae0
pub fn combatprocedureattackmelee_read_f32_at_64(e: &mut Engine, this: Ptr) -> f32 {
    const FIELD: u32 = 0x64;
    engine_core::x87::x87_quiet(e.mem.f32(this.addr().wrapping_add(FIELD)))
}

// Typed from 009cefb0
pub fn combatprocedureattackmelee_read_u8_at_f9(e: &mut Engine, this: u32) -> bool {
    const FIELD: u32 = 0xf9;
    e.mem.u8(this.wrapping_add(FIELD)) != 0
}

// Typed from 009d09f0
pub fn combatprocedureattackranged_write_u8_at_c6(e: &mut Engine, this: u32, value: u8) {
    const FIELD: u32 = 0xc6;
    e.mem.set_u8(this.wrapping_add(FIELD), value);
}

// Typed from 009d0a10
pub fn combatprocedureattackranged_write_u8_at_142(e: &mut Engine, this: u32, value: u8) {
    const FIELD: u32 = 0x142;
    e.mem.set_u8(this.wrapping_add(FIELD), value);
}

// Typed from 009d2510
pub fn combatprocedurebeincover_return_constant(_e: &mut Engine, _this: Ptr) -> u32 {
    const RESULT: u32 = 7;
    RESULT
}

// Typed from 009d4f30
pub fn combatprocedureengagetarget_write_u8_at_188(e: &mut Engine, this: u32) {
    const FIELD: u32 = 0x188;
    const INITIAL: u8 = 0xff;
    e.mem.set_u8(this.wrapping_add(FIELD), INITIAL);
}

// Typed from 009d60e0
pub fn get_type(_e: &mut Engine, _this: Ptr) -> u32 {
    const RESULT: u32 = 9;
    RESULT
}

// Typed from 009d6b60
pub fn combatproceduremove_get_type(_e: &mut Engine, _this: Ptr) -> u32 {
    const RESULT: u32 = 6;
    RESULT
}

// Typed from 009d7c60
pub fn read_u8_at_e1(e: &mut Engine, this: Ptr) -> u8 {
    const FIELD: u32 = 0xe1;
    e.mem.u8(this.addr().wrapping_add(FIELD))
}

// Typed from 009d8c00
pub fn combat_procedure_search_return_constant(_e: &mut Engine, _this: Ptr) -> u32 {
    const RESULT: u32 = 0xa;
    RESULT
}

// Typed from 009d8d00
pub fn combatproceduresearch_write_u32_at_ec(e: &mut Engine, this: Ptr, value: u32) {
    const FIELD: u32 = 0xec;
    e.mem.set_u32(this.addr().wrapping_add(FIELD), value);
}

// Typed from 009d8d20
pub fn combatproceduresearch_read_u32_at_ec(e: &mut Engine, this: Ptr) -> u32 {
    const FIELD: u32 = 0xec;
    e.mem.u32(this.addr().wrapping_add(FIELD))
}

// Typed from 009da760
pub fn combatprocedureswitchweapon_return_constant(_e: &mut Engine, _this: Ptr) -> u32 {
    const RESULT: u32 = 5;
    RESULT
}

// Typed from 009daa50
pub fn combat_procedure_use_combat_item_get_type(_e: &mut Engine, _this: Ptr) -> u32 {
    const RESULT: u32 = 0xb;
    RESULT
}

// Typed from 009dfdf0
pub fn actor_path_handler_no_path_update(_e: &mut Engine, _this: Ptr, _unused_1: u32) -> u32 {
    const RESULT: u32 = 5;
    RESULT
}

// Typed from 009e16c0
pub fn detailedactorpathhandler_write_u8_at_a0(e: &mut Engine, request: Ptr) {
    const FIELD: u32 = 0xa0;
    e.mem.set_u8(request.addr().wrapping_add(FIELD), 0);
}

// Typed from 009e20a0
pub fn detailedactorpathhandler_read_u8_at_9f(e: &mut Engine, request: Ptr) -> u8 {
    const FIELD: u32 = 0x9f;
    e.mem.u8(request.addr().wrapping_add(FIELD))
}

// Typed from 009e32d0
pub fn detailedactorpathhandler_read_u32_at_38(e: &mut Engine, object: Ptr) -> u32 {
    const FIELD: u32 = 0x38;
    e.mem.u32(object.addr().wrapping_add(FIELD))
}

// Typed from 009e8670
pub fn detailedactorpathhandler_read_u8_at_9c(e: &mut Engine, request: Ptr) -> u8 {
    const FIELD: u32 = 0x9c;
    e.mem.u8(request.addr().wrapping_add(FIELD))
}

// Typed from 009ee020
pub fn middle_high_process_get_bs_bound(e: &mut Engine, this: Ptr) -> Ptr {
    const FIELD: u32 = 0x224;
    Ptr::new(e.mem.u32(this.addr().wrapping_add(FIELD)))
}

// Typed from 009f27f0
pub fn guard_actor_package_data_get_package_type(_e: &mut Engine, _this: Ptr) -> u32 {
    const RESULT: u32 = 0xe;
    RESULT
}

// Typed from 009f2a30
pub fn return_constant_3(_e: &mut Engine, _this: Ptr) -> u32 {
    const RESULT: u32 = 0xd;
    RESULT
}

// Typed from 009f3a30
pub fn return_constant_4(_e: &mut Engine, _this: Ptr) -> u32 {
    const RESULT: u32 = 0xc;
    RESULT
}

pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0040_1290, detailedactorpathhandler_return_true(u32, u32) -> bool),
        entry!(0x0040_2b00, missileprojectile_return_constant_1(Ptr) -> u32),
        entry!(
            0x0040_7800,
            middle_high_process_set_saved_acquire_object(Ptr, Ptr)
        ),
        entry!(0x0046_0ff0, middle_high_process_get_furniture_marker(Ptr) -> u32),
        entry!(0x0047_1840, explosion_return_constant(Ptr) -> u32),
        entry!(
            0x0050_5e50,
            middle_high_process_set_last_idle_played(Ptr, Ptr)
        ),
        entry!(0x0050_75f0, low_process_set_death_time(Ptr, f32)),
        entry!(0x0051_f510, high_process_get_dialog_target(Ptr) -> Ptr),
        entry!(0x0051_f530, highprocess_write_u32_at_370(Ptr, Ptr)),
        entry!(0x0051_f550, middle_high_process_get_head_node(Ptr) -> Ptr),
        entry!(0x0052_1630, middle_high_process_get_last_hit_data(Ptr) -> Ptr),
        entry!(0x0052_1650, highprocess_write_u32_at_228(Ptr, u32)),
        entry!(0x0052_1670, highprocess_write_u32_at_22c(Ptr, u32)),
        entry!(0x0052_1690, highprocess_write_u32_at_230(Ptr, Ptr)),
        entry!(0x0052_16b0, highprocess_write_u32_at_234(Ptr, u32)),
        entry!(0x0052_16d0, highprocess_write_u32_at_238(Ptr, u32)),
        entry!(0x0052_16f0, highprocess_write_u32_at_23c(Ptr, u32)),
        entry!(0x0052_1710, middle_high_process_set_head_anims(Ptr, Ptr)),
        entry!(0x0052_24a0, middle_high_process_get_face_node(Ptr) -> Ptr),
        entry!(0x005a_29b0, middle_high_process_get_last_idle_played(Ptr) -> Ptr),
        entry!(0x005c_8a30, middle_high_process_set_bs_bound(Ptr, Ptr)),
        entry!(0x005f_7590, middle_high_process_get_current_ammo(Ptr) -> Ptr),
        entry!(
            0x005f_8bd0,
            middle_high_process_set_commanding_actor(Ptr, Ptr)
        ),
        entry!(0x005f_9b50, middle_high_process_get_commanding_actor(Ptr) -> Ptr),
        entry!(0x0062_14b0, high_process_get_current_process_idle(Ptr) -> Ptr),
        entry!(0x0064_5c40, middle_high_process_get_script_refraction_power(Ptr) -> f32),
        entry!(0x0064_9b80, middle_high_process_get_is_summoned_creature(Ptr) -> u8),
        entry!(0x0065_46c0, middle_high_process_set_idle_done_once(Ptr, u8)),
        entry!(
            0x0067_3400,
            low_process_set_second_generic_location(Ptr, Ptr)
        ),
        entry!(
            0x006e_cd40,
            combatprocedureattackmelee_write_u32_at_4(Ptr, u32)
        ),
        entry!(
            0x007a_c9d0,
            middle_high_process_set_weapon_enchantment_visuals(Ptr, Ptr)
        ),
        entry!(0x0081_2870, low_process_get_essential_down_timer(Ptr) -> f32),
        entry!(0x0081_b6c0, combatprocedureevade_return_constant(Ptr) -> u32),
        entry!(0x0087_d630, write_u8_at_144(Ptr, u8)),
        entry!(0x0087_d650, read_u8_at_144(Ptr) -> u8),
        entry!(0x0087_d690, return_constant_2(Ptr) -> u32),
        entry!(0x0087_d7f0, read_u32_at_1a8(Ptr) -> u32),
        entry!(0x0087_d810, write_u32_at_1a8(Ptr, u32)),
        entry!(0x008c_8bb0, aitaskmanager_write_u8_at_5f8(Ptr, u8)),
        entry!(0x008c_a3c0, ai_task_message_pool_base_destructor(Ptr)),
        entry!(0x008c_a520, message_queue_base_destructor(Ptr)),
        entry!(0x008c_a7a0, message_queue_base_constructor(Ptr) -> Ptr),
        entry!(0x008d_1610, bs_player_distance_check_controller_get_rtti(Ptr) -> u32),
        entry!(0x008d_4490, creature_write_u8_at_1b4(Ptr, u8)),
        entry!(0x008d_44b0, creature_read_u8_at_1b4(Ptr) -> u8),
        entry!(0x008d_4ca0, creature_read_global_u32_1() -> u32),
        entry!(0x008d_4cb0, creature_read_global_u32_2() -> u32),
        entry!(
            0x008d_81c0,
            middle_high_process_set_should_check_magic_node(Ptr, u8)
        ),
        entry!(0x008d_8200, middle_high_process_is_current_weapon_thrown(Ptr) -> u8),
        entry!(0x008d_8220, middle_high_process_is_current_weapon_grenade(Ptr) -> u8),
        entry!(0x008d_8270, middle_high_process_is_heavy_body_armor_worn(Ptr) -> u8),
        entry!(0x008d_82b0, middle_high_process_is_power_armor_helmet_worn(Ptr) -> u8),
        entry!(0x008d_8330, middle_high_process_get_aim_looking(Ptr) -> f32),
        entry!(0x008d_8380, middle_high_process_set_shots_to_fire(Ptr, u8)),
        entry!(0x008d_83a0, middle_high_process_get_shots_to_fire(Ptr) -> u8),
        entry!(
            0x008d_8500,
            middle_high_process_set_acquire_object(Ptr, Ptr)
        ),
        entry!(0x008d_8560, middle_high_process_set_knock_state(Ptr, u8)),
        entry!(0x008d_8580, middle_high_process_get_current_package_spell(Ptr) -> Ptr),
        entry!(
            0x008d_85a0,
            middle_high_process_set_current_package_spell(Ptr, Ptr)
        ),
        entry!(
            0x008d_85c0,
            middle_high_process_set_last_bound_weapon(Ptr, Ptr)
        ),
        entry!(0x008d_8600, middle_high_process_get_should_refresh_magic_shaders_effects(Ptr) -> u8),
        entry!(0x008d_8620, middle_high_process_set_alpha_mult(Ptr, f32)),
        entry!(
            0x008d_8640,
            middle_high_process_set_script_refraction_power(Ptr, f32)
        ),
        entry!(0x008d_8660, middle_high_process_get_idle_done_once(Ptr) -> u8),
        entry!(
            0x008d_8680,
            middle_high_process_clear_face_animation_data(Ptr)
        ),
        entry!(
            0x008d_86a0,
            middle_high_process_set_refresh_flare_flags(Ptr)
        ),
        entry!(0x008d_86c0, middle_high_process_get_pickpocketed(Ptr) -> u8),
        entry!(0x008d_86e0, middle_high_process_set_pickpocketed(Ptr, u8)),
        entry!(
            0x008d_8700,
            middle_high_process_set_force_next_update(Ptr, u8)
        ),
        entry!(
            0x008d_8720,
            middle_high_process_set_is_summoned_creature(Ptr, u8)
        ),
        entry!(0x008d_8820, middle_high_process_set_iron_sights(Ptr, u8)),
        entry!(0x008d_8840, middle_high_process_get_iron_sights(Ptr) -> u8),
        entry!(0x008d_8860, middle_high_process_is_sustained_fire(Ptr) -> u8),
        entry!(0x008d_8880, middle_high_process_set_sustained_fire(Ptr, u8)),
        entry!(
            0x008d_88a0,
            middle_high_process_set_begin_idles_played(Ptr, u8)
        ),
        entry!(0x008d_88c0, middle_high_process_get_begin_idles_played(Ptr) -> u8),
        entry!(
            0x008d_88e0,
            middle_high_process_set_end_idles_played(Ptr, u8)
        ),
        entry!(0x008d_8900, middle_high_process_get_end_idles_played(Ptr) -> u8),
        entry!(0x008d_89c0, middle_high_process_get_radiation_magic_delta(Ptr) -> f32),
        entry!(
            0x008d_89e0,
            middle_high_process_set_radiation_water_delta(Ptr, f32)
        ),
        entry!(0x008d_8a00, middle_high_process_get_radiation_water_delta(Ptr) -> f32),
        entry!(
            0x008d_8a20,
            middle_high_process_set_radiation_delta(Ptr, f32)
        ),
        entry!(0x008d_8a40, middle_high_process_get_last_attack_hit_data(Ptr) -> Ptr),
        entry!(0x008d_8aa0, middle_high_process_set_face_node(Ptr, Ptr)),
        entry!(0x008d_8ac0, middle_high_process_get_face_skinned_node(Ptr) -> Ptr),
        entry!(
            0x008d_8ae0,
            middle_high_process_set_face_skinned_node(Ptr, Ptr)
        ),
        entry!(0x008d_8b00, middle_high_process_get_head_anims(Ptr) -> Ptr),
        entry!(0x008d_8b80, middle_high_process_get_current_furniture(Ptr) -> Ptr),
        entry!(0x008d_8be0, middle_high_process_get_current_furniture_index(Ptr) -> u8),
        entry!(0x008d_8c20, middle_high_process_get_torso_node(Ptr) -> Ptr),
        entry!(0x008d_8d60, high_process_get_weapon_last_pos(Ptr) -> Ptr),
        entry!(0x008d_8da0, high_process_is_doing_say_to(Ptr) -> u8),
        entry!(0x008d_8dc0, high_process_set_doing_say_to(Ptr, u8)),
        entry!(0x008d_8de0, high_process_get_last_speaking_emotion(Ptr) -> u32),
        entry!(
            0x008d_8e00,
            high_process_set_last_speaking_emotion(Ptr, u32)
        ),
        entry!(0x008d_8e20, high_process_get_last_greeted(Ptr) -> Ptr),
        entry!(0x008d_8e40, high_process_set_last_greeted(Ptr, Ptr)),
        entry!(0x008d_8f10, high_process_get_greeting_flag(Ptr) -> u8),
        entry!(0x008d_8f30, high_process_set_greeting_flag(Ptr, u8)),
        entry!(0x008d_8f50, high_process_get_sound_delay(Ptr) -> f32),
        entry!(0x008d_8f70, high_process_set_sound_delay(Ptr, f32)),
        entry!(0x008d_8f90, high_process_get_greeting_timer(Ptr) -> f32),
        entry!(0x008d_8fb0, high_process_set_greeting_timer(Ptr, f32)),
        entry!(0x008d_8fd0, high_process_get_detect_alert(Ptr) -> u8),
        entry!(0x008d_8ff0, high_process_set_detect_alert(Ptr, u8)),
        entry!(0x008d_9010, high_process_get_idle_timer(Ptr) -> f32),
        entry!(0x008d_9030, high_process_set_idle_timer(Ptr, f32)),
        entry!(0x008d_9050, high_process_continuing_packagefor_pc(Ptr) -> u8),
        entry!(0x008d_9070, high_process_set_continuing_package(Ptr, u8)),
        entry!(0x008d_9090, high_process_get_aware_player_timer(Ptr) -> f32),
        entry!(0x008d_90e0, high_process_set_breath_timer(Ptr, f32)),
        entry!(0x008d_9100, high_process_get_breath_timer(Ptr) -> f32),
        entry!(
            0x008d_9120,
            high_process_set_package_end_timer_value(Ptr, f32)
        ),
        entry!(0x008d_9140, high_process_get_package_end_timer_value(Ptr) -> f32),
        entry!(0x008d_9160, high_process_set_animation_active_flag(Ptr, u8)),
        entry!(0x008d_9180, high_process_get_movement_stoped(Ptr) -> u8),
        entry!(0x008d_91a0, high_process_clear_movement_stoped(Ptr)),
        entry!(0x008d_91c0, high_process_set_currently_reanimating(Ptr, u8)),
        entry!(0x008d_9200, high_process_get_waitingfor_lip_file(Ptr) -> u8),
        entry!(0x008d_9220, high_process_set_waitingfor_lip_file(Ptr, u8)),
        entry!(0x008d_9240, high_process_get_lip_anim(Ptr) -> Ptr),
        entry!(0x008d_9260, high_process_set_lip_anim(Ptr, u32)),
        entry!(0x008d_9280, high_process_set_lip_file_failed(Ptr, u8)),
        entry!(0x008d_92a0, high_process_get_lip_file_failed(Ptr) -> u8),
        entry!(0x008d_92c0, high_process_get_lip_quequed(Ptr) -> u8),
        entry!(0x008d_92e0, high_process_set_lip_quequed(Ptr, u8)),
        entry!(0x008d_9320, high_process_get_social_talk_timer(Ptr) -> f32),
        entry!(0x008d_9340, high_process_set_social_talk_timer(Ptr, f32)),
        entry!(0x008d_9390, high_process_get_actors_detection_event(Ptr, u32) -> Ptr),
        entry!(0x008d_93b0, high_process_get_aggro_radius_actor_list(Ptr) -> Ptr),
        entry!(0x008d_93d0, high_process_get_avoid_actor_list(Ptr) -> Ptr),
        entry!(0x008d_93f0, high_process_get_detection_timer(Ptr) -> f32),
        entry!(0x008d_9410, high_process_set_current_process_idle(Ptr, u32)),
        entry!(0x008d_9430, high_process_get_finishing_combat_package(Ptr) -> u8),
        entry!(
            0x008d_9450,
            high_process_set_finishing_combat_package(Ptr, u8)
        ),
        entry!(0x008d_9490, high_process_set_detection_timer(Ptr, f32)),
        entry!(0x008d_94b0, high_process_get_actor_light_level(Ptr) -> f32),
        entry!(0x008d_9530, high_process_get_talkingto_pc(Ptr) -> u8),
        entry!(0x008d_9550, high_process_set_talkingto_pc(Ptr, u8)),
        entry!(0x008d_9590, high_process_get_detection_modifier(Ptr) -> f32),
        entry!(0x008d_95b0, high_process_get_detection_modifier_timer(Ptr) -> f32),
        entry!(0x008d_9630, high_process_set_need_talk_player(Ptr, u8)),
        entry!(0x008d_9650, high_process_get_need_talk_player(Ptr) -> u8),
        entry!(0x008d_9670, high_process_get_subtitle_item(Ptr) -> Ptr),
        entry!(0x008d_9690, high_process_set_subtitle_item(Ptr, u32)),
        entry!(0x008d_9700, high_process_set_planted_explosive(Ptr, u8)),
        entry!(0x008d_9720, high_process_get_planted_explosive(Ptr) -> u8),
        entry!(0x008d_9740, high_process_get_head_track_change_timer(Ptr) -> f32),
        entry!(
            0x008d_9760,
            high_process_set_head_track_change_timer(Ptr, f32)
        ),
        entry!(0x008d_ade0, highprocess_test_bit_24_at_1c(Ptr) -> bool),
        entry!(0x008d_bd80, highprocess_write_f32_at_d8(Ptr, f32)),
        entry!(0x008d_d880, player_character_write_u8_at_6cc(Ptr)),
        entry!(0x008d_efe0, highprocess_read_u8_at_6cc(Ptr) -> u8),
        entry!(0x008d_f020, highprocess_read_u8_at_94(Ptr) -> u8),
        entry!(0x008d_f040, highprocess_read_u8_at_80(Ptr) -> u8),
        entry!(0x008d_f1c0, highprocess_write_u8_at_a1(Ptr, u8)),
        entry!(0x008e_0ab0, highprocess_write_u8_at_9f(Ptr, u8)),
        entry!(0x008e_30e0, highprocess_test_bit_8_at_24(Ptr) -> bool),
        entry!(0x008e_3100, highprocess_test_bit_9_at_24(Ptr) -> bool),
        entry!(0x008e_3120, highprocess_test_bit_10_at_24(Ptr) -> bool),
        entry!(0x008e_3e90, highprocess_return_false_1() -> bool),
        entry!(0x008e_7c50, pathing_request_write_u8_at_9c(Ptr, u8)),
        entry!(0x008e_95a0, highprocess_read_u8_at_bd(Ptr) -> u8),
        entry!(0x008e_95c0, highprocess_read_u8_at_bf(Ptr) -> u8),
        entry!(0x008e_95e0, highprocess_read_u8_at_c0(Ptr) -> u8),
        entry!(0x008e_9600, highprocess_write_u8_at_c2(Ptr, u8)),
        entry!(0x008e_9620, highprocess_read_u8_at_c2(Ptr) -> u8),
        entry!(0x008e_ea80, highprocess_test_bit_0_at_24(Ptr) -> bool),
        entry!(0x008f_21c0, highprocess_read_global_u8() -> u8),
        entry!(0x008f_21d0, highprocess_read_u16_at_12(Ptr) -> u16),
        entry!(0x008f_6630, highprocess_write_u8_at_c5(Ptr, u8)),
        entry!(0x008f_7710, middle_high_process_get_alpha_mult(Ptr) -> f32),
        entry!(0x008f_9100, tes_package_read_u8_at_e(Ptr) -> u8),
        entry!(0x008f_9120, highprocess_read_u8_at_f(Ptr) -> u8),
        entry!(0x008f_9140, highprocess_read_u16_at_14(Ptr) -> u16),
        entry!(0x008f_9160, highprocess_read_u16_at_16(Ptr) -> u16),
        entry!(0x0090_0000, highprocess_return_false_2(Ptr, u32, u32, u32) -> bool),
        entry!(0x0090_0e40, high_process_set_has_healing_spells(Ptr, u32)),
        entry!(0x0090_0e60, high_process_get_has_healing_spells(Ptr) -> u32),
        entry!(0x0090_0e80, high_process_set_has_healing_potions(Ptr, u32)),
        entry!(0x0090_0ea0, high_process_get_has_healing_potions(Ptr) -> u32),
        entry!(0x0090_14a0, high_process_can_set_combat_head_track_target(Ptr) -> bool),
        entry!(0x0090_1c50, highprocess_test_bit_2_at_24(Ptr) -> bool),
        entry!(0x0090_26a0, highprocess_write_u32_at_c(Ptr)),
        entry!(0x0090_5230, highprocess_read_i32_at_1fc(Ptr) -> i32),
        entry!(0x0090_5670, highprocess_write_queue_base_vtable_1(Ptr) -> Ptr),
        entry!(0x0090_59f0, highprocess_write_queue_base_vtable_2(Ptr) -> Ptr),
        entry!(
            0x0090_6110,
            lipsyncbackgroundmanager_write_lip_task_map_iterator_vtable(Ptr)
        ),
        entry!(
            0x0091_5d20,
            middle_high_process_set_want_weapon_drawn(Ptr, u8)
        ),
        entry!(0x0092_0b60, middlehighprocess_read_knock_node_name_first() -> u32),
        entry!(0x0092_0b70, middlehighprocess_read_knock_node_name_second() -> u32),
        entry!(0x0092_0fb0, middlehighprocess_write_u32_at_1ac(u32, u32)),
        entry!(0x0092_2b40, middle_high_process_has_been_attacked(Ptr) -> u8),
        entry!(0x0092_2b60, middle_high_process_set_been_attacked(Ptr, u8)),
        entry!(0x0092_9220, middlehighprocess_write_u32_at_6a4(u32, u32)),
        entry!(0x0092_9240, middlehighprocess_write_f32_at_34(u32, f32)),
        entry!(0x0092_9d20, middlehighprocess_test_bit_2_at_4(u32) -> bool),
        entry!(0x0093_96c0, playercharacter_return_false(Ptr, u32, u32, u32, u32, u32, u32, u32) -> bool),
        entry!(0x0093_9860, playercharacter_write_u32_at_604(Ptr, u32)),
        entry!(0x0093_c1e0, playercharacter_test_bit_1_at_66d(Ptr) -> bool),
        entry!(0x0093_ccd0, playercharacter_read_global_u32_1() -> u32),
        entry!(0x0093_db40, playercharacter_test_bit_0_at_66d(Ptr) -> bool),
        entry!(0x0093_e4f0, playercharacter_read_u32_at_634(Ptr) -> u32),
        entry!(0x0094_42c0, playercharacter_test_bit_12_at_12c(Ptr) -> bool),
        entry!(0x0094_43f0, playercharacter_read_global_f32() -> f32),
        entry!(0x0094_db80, playercharacter_write_u8_at_1a(Ptr, u8)),
        entry!(0x0094_dba0, playercharacter_read_skip_water_height_flag() -> u8),
        entry!(0x0094_eac0, playercharacter_read_node_name_eac0() -> u32),
        entry!(0x0094_ead0, playercharacter_read_node_name_ead0() -> u32),
        entry!(0x0094_eae0, playercharacter_read_node_name_eae0() -> u32),
        entry!(0x0094_eb30, playercharacter_read_node_name_eb30() -> u32),
        entry!(0x0095_0090, playercharacter_read_vanity_active(Ptr) -> u8),
        entry!(0x0095_1900, playercharacter_read_inventory_clone_flag() -> u8),
        entry!(0x0095_1910, playercharacter_write_inventory_clone_flag(u8)),
        entry!(0x0095_1920, playercharacter_read_node_name_1() -> u32),
        entry!(0x0095_1930, playercharacter_read_node_name_2() -> u32),
        entry!(0x0095_26a0, player_character_set_god_mode(u8)),
        entry!(0x0095_26e0, player_character_set_demigod_mode(u8)),
        entry!(0x0095_3f60, playercharacter_read_u8_at_6d8(Ptr) -> bool),
        entry!(0x0095_3fb0, playercharacter_read_u8_at_6e8(Ptr) -> u8),
        entry!(0x0095_3fd0, playercharacter_write_u8_at_6e8(Ptr, u8)),
        entry!(0x0095_90d0, playercharacter_write_u8_at_e39(Ptr, u8)),
        entry!(0x0096_04f0, playercharacter_member_address_at_ac(Ptr) -> Ptr),
        entry!(0x0096_0510, playercharacter_read_global_u32_2() -> u32),
        entry!(0x0096_1260, playercharacter_read_u32_at_608(Ptr) -> u32),
        entry!(0x0096_1f30, playercharacter_write_u8_at_54(Ptr, u8)),
        entry!(0x0096_1f50, playercharacter_write_u8_at_7(Ptr, u8)),
        entry!(0x0096_1f70, playercharacter_write_u8_at_6(Ptr, u8)),
        entry!(0x0097_8f30, return_1(Ptr) -> u32),
        entry!(0x0097_9260, read_f32_at_d4(Ptr) -> f32),
        entry!(0x0097_ae90, combatactions_read_u32_at_bc(Ptr) -> u32),
        entry!(0x0097_b050, combatactions_read_u32_at_e4(Ptr) -> u32),
        entry!(0x0097_b960, combatactions_read_u8_at_76(Ptr) -> u8),
        entry!(0x0097_cd10, combatactions_write_u8_at_72(Ptr, u8)),
        entry!(0x0097_f2f0, read_u8_at_70(Ptr) -> u8),
        entry!(0x0097_f450, combatcontroller_write_u8_at_77(Ptr, u8)),
        entry!(0x0097_fb20, combatcontroller_read_u8_at_71(Ptr) -> u8),
        entry!(0x0097_fb60, combatcontroller_read_u32_at_e8(Ptr) -> u32),
        entry!(0x0098_0070, combatcontroller_read_u32_at_f4(Ptr) -> u32),
        entry!(0x0098_1300, combatcontroller_test_bit_25_at_1c(Ptr) -> bool),
        entry!(0x0098_1320, combatcontroller_test_bit_2_at_24(Ptr) -> bool),
        entry!(0x0098_2bc0, read_u8_at_15(Ptr) -> u8),
        entry!(0x0098_3400, combatcovermap_write_u8_at_16(Ptr, u8)),
        entry!(0x0098_4230, run_member_address_at_b0(Ptr) -> Ptr),
        entry!(0x0098_4250, run_member_address_at_b8(Ptr) -> Ptr),
        entry!(0x0098_4270, combatdialoguemanager_read_u8_at_608(Ptr) -> u8),
        entry!(0x0098_4f60, write_u32_at_18(u32, u32)),
        entry!(0x0098_adb0, combatgroup_write_f32_at_48(Ptr, f32)),
        entry!(0x0099_4ef0, write_u32_at_a4(Ptr, u32)),
        entry!(0x0099_5760, combatplanner_install_vtable(Ptr) -> Ptr),
        entry!(0x0099_5db0, combatplanner_member_address_at_205c(Ptr) -> u32),
        entry!(0x0099_62d0, combatplanner_read_u32_at_2050(Ptr) -> u32),
        entry!(0x0099_89f0, combatstate_read_u8_at_c7(u32) -> u8),
        entry!(0x0099_8a10, combatstate_read_u8_at_c5(u32) -> u8),
        entry!(0x0099_8a30, combatstate_read_u8_at_d4(u32) -> u8),
        entry!(0x0099_c1f0, combatstate_read_u8_at_4c(u32) -> u8),
        entry!(0x0099_e040, combatstate_read_f32_at_bc(Ptr) -> f32),
        entry!(0x009a_1260, combatstate_read_f32_at_c8(Ptr) -> f32),
        entry!(0x009a_ad40, combatworldstate_read_u8_at_73(Ptr) -> bool),
        entry!(0x009a_cce0, explosion_read_u32_at_c8(Ptr) -> Ptr),
        entry!(0x009b_0900, explosion_read_u32_at_e0(Ptr) -> Ptr),
        entry!(0x009b_0bd0, explosion_read_f32_at_74(Ptr) -> f32),
        entry!(0x009b_6600, middle_high_process_get_weapon_enchantment_visuals(Ptr) -> Ptr),
        entry!(0x009b_73b0, hitdata_read_u8_at_1c8(Ptr) -> u8),
        entry!(0x009b_88a0, low_process_get_death_time(Ptr) -> f32),
        entry!(0x009b_88c0, low_process_get_tracked_damage(Ptr) -> f32),
        entry!(0x009b_a4d0, missileprojectile_return_constant_2(Ptr) -> u32),
        entry!(0x009b_a510, missileprojectile_return_constant_3(Ptr) -> u32),
        entry!(0x009c_7190, vats_write_mode_two_flag(u8)),
        entry!(0x009c_8600, vats_test_bit_3_at_44(Ptr) -> bool),
        entry!(0x009c_8620, vats_test_bit_4_at_44(Ptr) -> bool),
        entry!(0x009c_86a0, vats_write_playing_back_flag(u8)),
        entry!(0x009c_9900, vats_write_u8_at_76(Ptr, u8)),
        entry!(0x009c_a6c0, combat_procedure_write_procedure_vtable(Ptr)),
        entry!(
            0x009c_aae0,
            combatprocedureactivateobject_write_u32_at_8(Ptr)
        ),
        entry!(
            0x009c_b440,
            combatprocedureattackgrenade_write_u8_at_73(Ptr, u8)
        ),
        entry!(0x009c_dac0, combatprocedureattackmelee_read_f32_at_60(Ptr) -> f32),
        entry!(0x009c_dae0, combatprocedureattackmelee_read_f32_at_64(Ptr) -> f32),
        entry!(0x009c_efb0, combatprocedureattackmelee_read_u8_at_f9(u32) -> bool),
        entry!(
            0x009d_09f0,
            combatprocedureattackranged_write_u8_at_c6(u32, u8)
        ),
        entry!(
            0x009d_0a10,
            combatprocedureattackranged_write_u8_at_142(u32, u8)
        ),
        entry!(0x009d_2510, combatprocedurebeincover_return_constant(Ptr) -> u32),
        entry!(
            0x009d_4f30,
            combatprocedureengagetarget_write_u8_at_188(u32)
        ),
        entry!(0x009d_60e0, get_type(Ptr) -> u32),
        entry!(0x009d_6b60, combatproceduremove_get_type(Ptr) -> u32),
        entry!(0x009d_7c60, read_u8_at_e1(Ptr) -> u8),
        entry!(0x009d_8c00, combat_procedure_search_return_constant(Ptr) -> u32),
        entry!(0x009d_8d00, combatproceduresearch_write_u32_at_ec(Ptr, u32)),
        entry!(0x009d_8d20, combatproceduresearch_read_u32_at_ec(Ptr) -> u32),
        entry!(0x009d_a760, combatprocedureswitchweapon_return_constant(Ptr) -> u32),
        entry!(0x009d_aa50, combat_procedure_use_combat_item_get_type(Ptr) -> u32),
        entry!(0x009d_fdf0, actor_path_handler_no_path_update(Ptr, u32) -> u32),
        entry!(0x009e_16c0, detailedactorpathhandler_write_u8_at_a0(Ptr)),
        entry!(0x009e_20a0, detailedactorpathhandler_read_u8_at_9f(Ptr) -> u8),
        entry!(0x009e_32d0, detailedactorpathhandler_read_u32_at_38(Ptr) -> u32),
        entry!(0x009e_8670, detailedactorpathhandler_read_u8_at_9c(Ptr) -> u8),
        entry!(0x009e_e020, middle_high_process_get_bs_bound(Ptr) -> Ptr),
        entry!(0x009f_27f0, guard_actor_package_data_get_package_type(Ptr) -> u32),
        entry!(0x009f_2a30, return_constant_3(Ptr) -> u32),
        entry!(0x009f_3a30, return_constant_4(Ptr) -> u32),
    ]
}
