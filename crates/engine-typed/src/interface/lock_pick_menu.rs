//! The lock picking menu unit (the Xbox PDB's `fallout/interface/menus/lockpickmenu` source):
//! its class, tile attaching, deleting destructor and destructor, the all-tiles check, the
//! closing state, the tutorial's message id, the constructor, `DoEnter` and `DoLeave`, the
//! pick model's turn and the lock's, the click's sweet-spot tuning and force button, and the
//! controls-pressed test. The translation is engine-fallout-interface's `lockpickmenu.rs`, which
//! these functions replace at the same addresses.
//!
//! **Native.** The open menu, the lock model, the player and the controls object are read and
//! written in place, and so is the root tile the interface manager holds at `+0x28`; the
//! constructor's `Menu` base and its two empty smart pointers are done in place too, and a float
//! setting's value is its address +4.
//!
//! **Floats.** The main thread's precision: plain `f32`; the constructor's one x87 product and
//! sum go through engine-core's helpers in the exe's order.

use super::interface_cpp::in_place;
use super::item_mod_menu::get_float;
use super::item_mod_menu::set_float;
use super::menu_manager::menu_base;
use crate::dispatch;
use engine_core::args;
use engine_core::prelude::*;
use engine_core::typed_call;

/// `LockPickMenu`'s class id (`GetClass`, `0078e080`).
const LOCK_PICK_MENU_CLASS: u32 = 0x3f6;
/// `LockPickMenu`'s vtable (RTTI `.?AVLockPickMenu@@`).
const LOCK_PICK_MENU_VTABLE: u32 = 0x0107_439c;
/// `LockPickMenu::pMe` (by its use): the open menu.
const LOCK_PICK_MENU_ME: u32 = 0x011d_a204;
/// `LockPickMenu::iUT_Value` and `iUT_X` (Xbox PDB statics): the constructor's user traits.
const USER_TRAIT_VALUE: u32 = 0x011d_a1f8;
const USER_TRAIT_X: u32 = 0x011d_a1fc;
/// The names of those traits.
const VALUE_TRAIT_NAME: u32 = 0x0106_ed18;
const X_TRAIT_NAME: u32 = 0x0106_ec90;
/// `spLockModel` and `sp3DCamera` (Xbox PDB statics, matched by use).
const LOCK_MODEL: u32 = 0x011d_a24c;
const CAMERA: u32 = 0x011d_a224;
/// The player and the skill's lockpick actor value.
const PLAYER: u32 = 0x011d_ea3c;
const LOCKPICK_ACTOR_VALUE: u32 = 0x24;
/// The lockpick skill scale setting (`011d0de0`; its float is at +4).
const SKILL_SCALE_SETTING: u32 = 0x011d_0de0;
const GET_CLAMPED_ACTOR_VALUE: u32 = 0x0066_ef20;
/// The angle divisor `RotateLock` sets the phase by (`01066808`, a double).
const ANGLE_OFFSET_66808: u32 = 0x0106_6808;
/// The skill table by lock level.
const SKILL_FOR_LEVEL: u32 = 0x011d_a28c;
/// The sweet spot's two widths and the tables their settings come from.
const SWEET_SPOT_WIDTH_A: u32 = 0x011d_a208;
const SWEET_SPOT_WIDTH_B: u32 = 0x011d_a20c;
const SPOT_TABLE_A_LOW: u32 = 0x011a_0328;
const SPOT_TABLE_A_HIGH: u32 = 0x011a_033c;
const SPOT_TABLE_B_LOW: u32 = 0x011a_0350;
const SPOT_TABLE_B_HIGH: u32 = 0x011a_0364;
/// The width step `DoClick` takes.
const SWEET_SPOT_STEP: i32 = 5;
const HANDLE_ENTRY_POINT: u32 = 0x005e_58f0;
const SHOW_MESSAGE: u32 = 0x0070_52f0;
const FORCE_LOCK_ANGLE: u32 = 0x0102_49d8;
const LOCK_BROKEN_TEXT: u32 = 0x0107_4618;
const FORCE_FAIL_SOUND: u32 = 0x0107_4600;
const FORCE_FAIL_ICON: u32 = 0x0104_9638;
const FORCE_FAIL_SETTING: u32 = 0x011d_3e98;
const MESSAGE_SECONDS: u32 = 0x0101_62c0;
const INTEGER_FORMAT: u32 = 0x0102_0764;
const ZERO_DOUBLE: u32 = 0x0101_2060;
const SPOT_SCALE: u32 = 0x0101_1590;
const SPOT_STEPS: u32 = 0x0102_0998;
/// The address `0043d4d0` answers for no setting, after storing 0.
const EMPTY_SETTING_VALUE: u32 = 0x0120_2800;
/// The enter alpha (`01023cd8`, a float) `DoLeave` restores on the root tile.
const ENTER_ALPHA: u32 = 0x0102_3cd8;
/// The pick's start depth and the angles `RotateLockpickModel` reads.
const PICK_START_Z: u32 = 0x0101_8180;
const ANGLE_SCALE_6B160: u32 = 0x0106_b160;
const DEGREES_TO_RADIANS: u32 = 0x0102_3128;
/// Point and matrix helpers of `RotateLockpickModel`.
const POINT_OP_4A0BD0: u32 = 0x004a_0bd0;
const POINT_OP_439EF0: u32 = 0x0043_9ef0;
const MATRIX_TIMES_POINT: u32 = 0x004b_4500;
/// Offsets in `LockPickMenu` (Xbox PDB names, PC offsets).
const LOCK_STATE: u32 = 0x28;
const TILES: u32 = 0x2c;
const LOCK_TARGET: u32 = 0x6c;
const LOCK_LEVEL: u32 = 0x70;
const LOCKPICK_SKILL: u32 = 0x74;
const LOCKPICK_SKILL_FLOAT: u32 = 0x78;
const PREV_IDLE_TICK: u32 = 0x80;
const SWEET_SPOT_RADIUS: u32 = 0x88;
const LOCK_ANGLE: u32 = 0x8c;
const MAX_LOCK_ANGLE: u32 = 0x90;
const PICK_HEALTH: u32 = 0x94;
const FORCE_LOCK_SUCCESS: u32 = 0x98;
const SHOWING_TUTORIAL: u32 = 0x99;
const INTRO_ANIM: u32 = 0x9c;
const LOCK_ROTATE_ANIM: u32 = 0xa0;
const PICK_INTRO_ANIM: u32 = 0xa8;
const PICK_BEND_ANIM: u32 = 0xac;
const PICK_BREAK_ANIM: u32 = 0xb0;
const PICK_ROTATE: u32 = 0xb4;
const PICK_TRANSLATE: u32 = 0xd8;

// The creation's callees.
const PRINT_FORMATTED: u32 = 0x0040_6d00;
const PRINT_MESSAGE: u32 = 0x005b_5e40;
/// The audio object (`BSAudio::GetInstance`: the word at `011f6d98`), the sound lookup and play.
const AUDIO_OBJECT: u32 = 0x011f_6d98;
const GET_SOUND_HANDLE_BY_NAME: u32 = 0x00ad_7550;
// The creation's data.
const MENU_FILE: u32 = 0x0107_44a0;
const CREATION_FAILED_MESSAGE: u32 = 0x0107_4448;
const ROOT_VALUE_A: u32 = 0x0107_04f0;
const ROOT_VALUE_B: u32 = 0x0107_04e8;
const SKILL_TOO_LOW_FORMAT: u32 = 0x011d_1efc;
const SKILL_TOO_LOW_SOUND: u32 = 0x0102_b0d0;
const FAIL_SOUND_NAME: u32 = 0x0102_5cc4;
const TRAIT_NAME_74438: u32 = 0x0107_4438;
const CHANCE_FORMAT: u32 = 0x0107_4430;
const CHANCE_SETTING: u32 = 0x011d_345c;
const PERCENT_TEXT: u32 = 0x0107_442c;
const LEVEL_NAMES: u32 = 0x0118_4a98;
const TEXT_74418: u32 = 0x0107_4418;
const LANGUAGE_SETTING: u32 = 0x011c_3cb4;
const LANGUAGE_TEXT: u32 = 0x0101_8348;
const CAPTIONS: [(u32, u32); 3] = [
    (0x011d_4d2c, 0x0107_4408),
    (0x011d_4360, 0x0107_43f4),
    (0x011d_25bc, 0x0107_43e4),
];
const CAPTION_FOR_TILE_54: u32 = 0x011d_33fc;
const LOCKPICK_ITEM: u32 = 0x011c_a268;

// The 3D elements' callees and data.
const MODEL_LOADER: u32 = 0x011c_3b3c;
const LOCK_MODEL_FILE: u32 = 0x0107_44e4;
const PICK_MODEL_FILE: u32 = 0x0107_44c4;
const PICK_DEPTH: u32 = 0x0107_44c0;
const IDENTITY_MATRIX: u32 = 0x011a_9448;
const LOCK_TILT: u32 = 0x0101_ff38;
const LOCK_MODEL_X: u32 = 0x0103_128c;
const LIGHT_RADIUS_FACTOR: u32 = 0x0102_1928;
const INTRO_NAME: u32 = 0x0104_8458;
const ROTATE_NAME: u32 = 0x0104_844c;
const BREAK_NAME: u32 = 0x0104_8444;
const NODE_SLOT_ATTACH_CHILD: u32 = 0xdc;
const MATRIX_ROTATION_4A0C90: u32 = 0x004a_0c90;
const NODE_SET_TRANSLATE_XYZ: u32 = 0x004b_c1f0;
const GET_CONTROLLER: u32 = 0x00a5_c570;
const CONTROLLER_MANAGER_TYPE: u32 = 0x011f_36ac;
const GET_SEQUENCE_BY_NAME: u32 = 0x0047_a520;
// The 3D camera's callees and data.
const SCENE_SLOT_FAR: u32 = 0x100;
const SCREEN_WIDTH_OVERRIDE_SET: u32 = 0x011f_9426;
const SCREEN_WIDTH_OVERRIDE: u32 = 0x011f_9434;
/// The renderer's width and height words (`004dc1f0`, `004dc200`).
const RENDER_WIDTH_WORD: u32 = 0x0118_947c;
const RENDER_HEIGHT_WORD: u32 = 0x0118_9480;
const NEAR_SETTING: u32 = 0x0120_3144;
const FOV_SETTING: u32 = 0x0120_3150;
const FRUSTUM_SCALE: u32 = 0x0101_6264;
const HALF_70C80: u32 = 0x0107_0c80;
// The sweet spot's callees and data.
const SWEET_SPOT_TEMPLATE: u32 = 0x0107_4648;
const SPOT_COLOR_SCALE: u32 = 0x0101_e568;
const COLOR_SCALE: u32 = 0x0053_2f60;
const SWEET_SPOT: u32 = 0x84;
const PICK_ANIM_MANAGER: u32 = 0xa4;
// The render's callees and data.
const RENDERER_SETTING: u32 = 0x011f_4748;
const RENDER_FOV: u32 = 0x0103_0ff4;
// The pick's turn and the sweet spot's read.
const CONTROLLER_SCALE: u32 = 0x0102_978c;
const DEAD_ZONE_718F0: u32 = 0x0107_18f0;
const TURN_FORMULA_ARG: u32 = 0x0101_7718;
const TURN_SCALE: u32 = 0x0107_2310;
const INTERFACE_SCREEN_WIDTH: u32 = 0x0071_5d40;
const ZERO: u32 = 0x0101_2060;
const CONTROL_MOUSE_AXIS: u32 = 0x00a2_39e0;
const TURN_SOUND: u32 = 0x0107_462c;
const LAST_TURN: u32 = 0x011d_a2c0;
const FAA_OFFSET: u32 = 0x0103_56f8;
const FAA_SCALE: u32 = 0x0103_4208;
const OUTSIDE_SCALE: u32 = 0x0101_5a38;
// `DoIdle`'s statics, callees and data.
const LOOP_SOUND: u32 = 0x011d_a2b0;
const LOOP_SOUND_GUARD: u32 = 0x011d_a2bc;
const LAST_STATE: u32 = 0x011d_a2a8;
const STATE_SECONDS: u32 = 0x011d_a2ac;
const PICK_BROKE: u32 = 0x011d_a2a4;
const SHAKE_SIGN: u32 = 0x011a_0394;
const TICK_SOURCE: u32 = 0x011f_6394;
const TICKS_PER_SECOND: u32 = 0x0101_7b70;
const LOOP_SOUND_EXIT: u32 = 0x00fd_8000;
const INTERFACE_MANAGER_TUTORIALS: u32 = 0x4d4;
const UNLOCK_SOUND: u32 = 0x0102_b13c;
const PLAYER_SLOT_REWARD_XP: u32 = 0x488;
const ALIGNMENT_FOR_KARMA: u32 = 0x0047_e040;
const REWARD_KARMA: u32 = 0x0094_fd30;
const PROCESS_LISTS: u32 = 0x011e_0e80;
const ACTIVATE: u32 = 0x0057_3170;
const PLAYER_SLOT_REMOVE_ITEM: u32 = 0x17c;
const POINT_PERCENT_4BD510: u32 = 0x004b_d510;
const BLOCKED_SOUND: u32 = 0x0107_45e0;
const START_SOUND: u32 = 0x0107_45c4;
const CLICK_ANGLE_A: u32 = 0x0101_db88;
const CLICK_ANGLE_B: u32 = 0x0101_2638;
const CLICK_SOUND_A: u32 = 0x0107_45a4;
const CLICK_SOUND_B: u32 = 0x0107_4584;
const RUMBLE_STRENGTH: u32 = 0x0101_e2bc;
const BEND_SOUND: u32 = 0x0107_4554;
const STRAIN_SOUND: u32 = 0x0107_4538;
const HEALTH_SETTING: u32 = 0x011d_41c8;
const SHAKE_ANGLE: u32 = 0x0102_90b0;
const BEND_RUMBLE: u32 = 0x0101_6248;
const SHAKE_TURN: u32 = 0x0101_8c00;
const HEALTH_PERCENT: u32 = 0x0101_7a40;
const HEALTH_FORMAT: u32 = 0x0107_4524;
const HEALTH_SUFFIX: u32 = 0x0101_2320;
const BREAK_SOUND: u32 = 0x0107_450c;
const ONE: u32 = 0x0101_2070;
const UNLOCKED_TEXT: u32 = 0x0107_4570;
const NO_PICKS_TEXT: u32 = 0x011d_34ec;
const NO_PICKS_SOUND: u32 = 0x0104_9638;
const KARMA_SETTING: u32 = 0x011c_de20;
const STICK_SCALE: u32 = 0x0102_9790;
const NODE_SLOT_DETACH_CHILD: u32 = 0xe8;

fn tile_at(e: &Engine, base: u32, index: u32) -> u32 {
    e.mem.u32(base + TILES + 4 * index)
}

/// `00559450` on the lock model static (in place): its first word.
fn lock_model(e: &Engine) -> u32 {
    e.mem.u32(LOCK_MODEL)
}

/// A child of the lock model.
fn lock_model_child(e: &mut Engine, index: u32) -> u32 {
    let model = lock_model(e);
    typed_call!(
        crate::dispatch::FAMILY,
        0x0043_b4a0,
        crate::dispatch::scene::child(e, crate::word_as(model), crate::word_as(index))
    )
    .addr()
}

fn tile_value(e: &mut Engine, tile: u32, trait_id: u32) -> f64 {
    f64::from(get_float(e, tile, trait_id as i32))
}

fn quiet_field(e: &Engine, address: u32) -> u32 {
    x87_quiet_bits(e.mem.u32(address))
}

fn quiet_global(e: &Engine, address: u32) -> u32 {
    x87_quiet_bits(e.global::<u32>(address))
}

/// `00877720` (in place): the controls object, the word at `011f35cc`.
fn controls_device(e: &Engine) -> u32 {
    e.mem.u32(in_place::CONTROLS)
}

// Typed from 0078d930
/// `LockPickMenu::LockPickMenu` (Xbox PDB): constructs the `Menu` base, stores the vtable, runs
/// the two empty smart pointer constructors (in place: they answer their argument), registers the
/// user traits `_Value` and `_x`, takes the player's lockpick skill (actor value 0x24) as an
/// integer and a float, clears the lock angle, sets the pick health to `skill * <setting> + 1`,
/// and clears the state, the flags, the animations and the idle tick. Returns `this`.
pub fn lock_pick_menu_lock_pick_menu(e: &mut Engine, this: Ptr) -> Ptr {
    let base = this.addr();
    menu_base(e, base);
    e.mem.set_u32(base, LOCK_PICK_MENU_VTABLE);
    let value = u32::from_ne_bytes(
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_0940,
            crate::dispatch::tile_graph::add_user_trait(
                e,
                crate::word_as(VALUE_TRAIT_NAME),
                crate::word_as(0xffff_ffffu32)
            )
        )
        .to_ne_bytes(),
    );
    e.set_global(USER_TRAIT_VALUE, value);
    let x = u32::from_ne_bytes(
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_0940,
            crate::dispatch::tile_graph::add_user_trait(
                e,
                crate::word_as(X_TRAIT_NAME),
                crate::word_as(0xffff_ffffu32)
            )
        )
        .to_ne_bytes(),
    );
    e.set_global(USER_TRAIT_X, x);
    let owner = e.global::<u32>(PLAYER).wrapping_add(0xa4);
    let skill = e
        .call(GET_CLAMPED_ACTOR_VALUE, &args![owner, LOCKPICK_ACTOR_VALUE])
        .u32();
    e.mem.set_u32(base + LOCKPICK_SKILL, skill);
    let skill = e.mem.i32(base + LOCKPICK_SKILL);
    e.mem
        .set_u32(base + LOCKPICK_SKILL_FLOAT, x87_store32(f64::from(skill)));
    e.mem.set_u32(base + LOCK_ANGLE, 0.0f32.to_bits());
    // `00403e20` (in place): a float setting's value is the setting's address +4.
    let scale = e.mem.u32(SKILL_SCALE_SETTING.wrapping_add(4));
    let health = x87_add(
        x87_mul(
            x87_load32(e.mem.u32(base + LOCKPICK_SKILL_FLOAT)),
            x87_m32(scale),
        ),
        1.0,
    );
    e.mem.set_u32(base + PICK_HEALTH, x87_store32(health));
    e.mem.set_u32(base + LOCK_STATE, 0);
    e.mem.set_u8(base + FORCE_LOCK_SUCCESS, 0);
    for offset in [
        INTRO_ANIM,
        LOCK_ROTATE_ANIM,
        PICK_INTRO_ANIM,
        PICK_BEND_ANIM,
        PICK_BREAK_ANIM,
    ] {
        e.mem.set_u32(base + offset, 0);
    }
    e.mem.set_u8(base + SHOWING_TUTORIAL, 0);
    e.mem.set_u32(base + PREV_IDLE_TICK, 0);
    this
}

// Typed from 0078da90
/// `LockPickMenu::GetClass` (Xbox PDB): the menu class id, `0x3f6`.
pub fn lock_pick_menu_get_class(_e: &mut Engine, _this: Ptr) -> u32 {
    LOCK_PICK_MENU_CLASS
}

// Typed from 0078daa0
pub fn lock_pick_menu_attach_tile_by_id(e: &mut Engine, this: Ptr, id: i32, tile: u32) {
    if (0..0x10).contains(&id) {
        e.mem.set_u32(this.addr() + TILES + 4 * id as u32, tile);
    }
}

// Typed from 0078dad0
/// `LockPickMenu::_scalar_deleting_destructor_` (Xbox PDB): runs the destructor and, when bit 0
/// of the flags is set, frees the object. Answers `this`.
pub fn lock_pick_menu_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(super::FAMILY, 0x0078_e0f0, fn_0078e0f0(e, this));
    if flags & 1 != 0 {
        typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, crate::word_as(this))
        );
    }
    this
}

// Typed from 0078e080
pub fn fn_0078e080(_e: &mut Engine) -> u32 {
    LOCK_PICK_MENU_CLASS
}

// Typed from 0078e090
pub fn fn_0078e090(e: &mut Engine, this: Ptr) -> bool {
    (0..0x10).all(|index| tile_at(e, this.addr(), index) != 0)
}

// Typed from 0078e0d0
pub fn fn_0078e0d0(e: &mut Engine) {
    let menu = e.global::<u32>(LOCK_PICK_MENU_ME);
    if menu != 0 {
        e.mem.set_u32(menu.wrapping_add(LOCK_STATE), 7);
    }
}

// Typed from 0078e0f0
pub fn fn_0078e0f0(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.mem.set_u32(base, LOCK_PICK_MENU_VTABLE);
    let root = typed_call!(
        crate::multibound::FAMILY,
        0x0045_0b80,
        crate::multibound::getters::shadow_scene_node(e, 1u32)
    );
    let model = lock_model(e);
    e.vcall(root, NODE_SLOT_DETACH_CHILD, &args![model]);
    let model = lock_model(e);
    typed_call!(
        crate::refr_3d::FAMILY,
        0x0057_2160,
        crate::refr_3d::queries::fn_00572160(e, crate::word_as(model))
    );
    typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(
            e,
            crate::word_as(LOCK_MODEL),
            engine_core::Ptr::new(0)
        )
    );
    typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(e, crate::word_as(CAMERA), engine_core::Ptr::new(0))
    );
    e.set_global(LOCK_PICK_MENU_ME, 0u32);
    let root = typed_call!(
        crate::multibound::FAMILY,
        0x0045_0b80,
        crate::multibound::getters::shadow_scene_node(e, 1u32)
    );
    typed_call!(
        crate::scene_node::FAMILY,
        0x00b5_d180,
        crate::scene_node::lists::queue_all_removals(e, crate::word_as(root))
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a1_c520,
        crate::dispatch::menu_lifetime::destroy(e, crate::word_as(base))
    );
}

// Typed from 00790290
pub fn fn_00790290(e: &mut Engine) -> u32 {
    if typed_call!(
        crate::interface::FAMILY,
        0x0070_9d40,
        crate::interface::interface_cpp_p3::fn_00709d40(e)
    ) {
        0x1c
    } else {
        0x14
    }
}

// Typed from 007902b0
pub fn lock_pick_menu_do_enter(e: &mut Engine, _this: Ptr, id: u32, _tile: u32) {
    if id != 0xd {
        return;
    }
    let manager = in_place::manager(e);
    // `0045cd60` (in place): the manager's word at +0x28.
    let root = e.mem.u32(manager.wrapping_add(0x28));
    set_float(e, root, 0xfa9, 0.0f32.to_bits());
}

// Typed from 00790df0
/// `LockPickMenu::RotateLockpickModel` (Xbox PDB), thiscall `(position)`: turns the pick model
/// (lock model child 1) about the Y axis by `position / width * <0106b160> + <01066808>`, in
/// degrees times the `double` at `01023128`, around the point `(0, 0, <01018180>)` relative to
/// its original translation, applies the original rotation after it and updates the pick.
pub fn lock_pick_menu_rotate_lockpick_model(e: &mut Engine, this: Ptr, position: u32) {
    let base = this.addr();
    e.with_stack(0x24, |e, rotation| {
        let rotation = rotation.addr();
        let pick = lock_model_child(e, 1);
        e.with_stack(0xc, |e, data| {
            let data = data.addr();
            typed_call!(
                crate::game_update::FAMILY,
                0x0043_d410,
                crate::game_update::frame::update_data_new(
                    e,
                    crate::word_as(data),
                    crate::word_as(0.0f32.to_bits()),
                    0u8,
                    0u8
                )
            );
            e.with_stack(0x60, |e, locals| {
                let locals = locals.addr();
                let (centre, negated, offset, turned, moved, sum) = (
                    locals,
                    locals + 0xc,
                    locals + 0x18,
                    locals + 0x24,
                    locals + 0x30,
                    locals + 0x3c,
                );
                let depth = x87_quiet_bits(e.global::<u32>(PICK_START_Z));
                // `00416870` (in place): the point's three stores, each word quieted.
                e.mem.set_u32(centre, x87_quiet_bits(0));
                e.mem.set_u32(centre.wrapping_add(4), x87_quiet_bits(0));
                e.mem.set_u32(centre.wrapping_add(8), x87_quiet_bits(depth));
                let first = e
                    .call(POINT_OP_4A0BD0, &args![base + PICK_TRANSLATE, negated])
                    .u32();
                typed_call!(
                    crate::pathing::FAMILY,
                    0x0043_9e90,
                    crate::pathing::point::add(
                        e,
                        crate::word_as(first),
                        crate::word_as(offset),
                        crate::word_as(centre)
                    )
                );
                let spot = tile_at(e, base, 14);
                let width = f64::from(get_float(e, spot, 0xfb1));
                let scale: f64 = e.global(ANGLE_SCALE_6B160);
                let shift: f64 = e.global(ANGLE_OFFSET_66808);
                let radians: f64 = e.global(DEGREES_TO_RADIANS);
                let angle = x87_mul(
                    x87_add(x87_mul(x87_div(x87_m32(position), width), scale), shift),
                    radians,
                );
                let angle = x87_store32(angle);
                typed_call!(crate::cell_refs::FAMILY, 0x0043_f850, crate::cell_refs::model_requests::ni_matrix3_make_y_rotation(e, Ptr::new(rotation), crate::word_as(x87_quiet_bits(angle))); words rotation, x87_quiet_bits(angle));
                let rotated = e
                    .call(MATRIX_TIMES_POINT, &args![rotation, turned, offset])
                    .u32();
                let difference = typed_call!(
                    crate::pathing::FAMILY,
                    0x0043_9e90,
                    crate::pathing::point::add(
                        e,
                        crate::word_as(base + PICK_TRANSLATE),
                        crate::word_as(moved),
                        crate::word_as(offset)
                    )
                )
                .addr();
                let translate = e
                    .call(POINT_OP_439EF0, &args![difference, sum, rotated])
                    .u32();
                typed_call!(
                    crate::animation::FAMILY,
                    0x0044_0460,
                    crate::animation::bone::set_translate(
                        e,
                        crate::word_as(pick),
                        crate::word_as(translate)
                    )
                );
            });
            e.with_stack(0x24, |e, product| {
                let product = product.addr();
                let combined = typed_call!(
                    crate::dispatch::FAMILY,
                    0x0043_f8d0,
                    crate::dispatch::math::multiply(
                        e,
                        crate::word_as(rotation),
                        crate::word_as(product),
                        crate::word_as(base + PICK_ROTATE)
                    )
                )
                .addr();
                for word in 0..9 {
                    let value = e.mem.u32(combined + 4 * word);
                    e.mem.set_u32(rotation + 4 * word, value);
                }
            });
            engine_core::typed_call!(
                crate::cell_refs::FAMILY,
                0x0043_fa80,
                crate::cell_refs::reference_lifecycle::modelloader_initialize_count(
                    e,
                    crate::word_as(pick),
                    crate::word_as(rotation)
                )
            );
            typed_call!(
                crate::scene::FAMILY,
                0x00a5_9c60,
                crate::scene::walk::update(e, crate::word_as(pick), crate::word_as(data))
            );
        });
    });
}

// Typed from 00790f40
/// `LockPickMenu::RotateLock` (Xbox PDB), thiscall `(extra)`: the lock animation's phase is
/// `((angle + extra) / <01066808>)` of its key range, set on the animation, and the lock (lock
/// model child 0) is updated.
pub fn lock_pick_menu_rotate_lock(e: &mut Engine, this: Ptr, extra: u32) {
    let base = this.addr();
    let open: f64 = e.global(ANGLE_OFFSET_66808);
    let share = x87_store32(x87_div(
        x87_add(x87_load32(e.mem.u32(base + LOCK_ANGLE)), x87_m32(extra)),
        open,
    ));
    e.with_stack(0xc, |e, data| {
        let data = data.addr();
        typed_call!(
            crate::game_update::FAMILY,
            0x0043_d410,
            crate::game_update::frame::update_data_new(
                e,
                crate::word_as(data),
                crate::word_as(0.0f32.to_bits()),
                1u8,
                0u8
            )
        );
        let rotate = e.mem.u32(base + LOCK_ROTATE_ANIM);
        if rotate == 0 {
            return;
        }
        let begin = f64::from(typed_call!(
            crate::interface::FAMILY,
            0x0075_9450,
            crate::interface::fields::computersmenu_read_f32_at_2c(e, crate::word_as(rotate))
        ));
        let rotate = e.mem.u32(base + LOCK_ROTATE_ANIM);
        let end = f64::from(typed_call!(
            crate::forms::FAMILY,
            0x0050_8100,
            crate::forms::fields::read_f32_at_30(e, crate::word_as(rotate))
        ));
        let rotate = e.mem.u32(base + LOCK_ROTATE_ANIM);
        let begin_again = f64::from(typed_call!(
            crate::interface::FAMILY,
            0x0075_9450,
            crate::interface::fields::computersmenu_read_f32_at_2c(e, crate::word_as(rotate))
        ));
        let phase = x87_store32(x87_add(
            x87_mul(x87_sub(end, begin_again), x87_m32(share)),
            begin,
        ));
        let rotate = e.mem.u32(base + LOCK_ROTATE_ANIM);
        typed_call!(
            crate::animation::FAMILY,
            0x00a3_28b0,
            crate::animation::sequence_update::set_phase(
                e,
                crate::word_as(rotate),
                crate::word_as(x87_quiet_bits(phase)),
                0u8
            )
        );
        let child = lock_model_child(e, 0);
        typed_call!(
            crate::scene::FAMILY,
            0x00a5_9c60,
            crate::scene::walk::update(e, crate::word_as(child), crate::word_as(data))
        );
    });
}

// Typed from 007902f0
/// `LockPickMenu::DoLeave` (Xbox PDB; `RET 8`: id, tile): for id 0xd, sets the interface root's
/// (`+0x28`) float trait `0xfa9` to the enter alpha; other ids do nothing.
pub fn lock_pick_menu_do_leave(e: &mut Engine, _this: Ptr, id: u32, _tile: u32) {
    if id != 0xd {
        return;
    }
    let alpha = x87_quiet_bits(e.mem.u32(ENTER_ALPHA));
    let manager = in_place::manager(e);
    // `0045cd60` (in place): the manager's root tile at +0x28.
    let root = e.mem.u32(manager.wrapping_add(0x28));
    set_float(e, root, 0xfa9, alpha);
}

// Typed from 00791540
pub fn fn_00791540(e: &mut Engine, _this: Ptr, state: u32) -> bool {
    for control in [2u32, 3, 0, 1] {
        let device = in_place::controls(e);
        if engine_core::abi::RetVal::into_ret(typed_call!(
            crate::game_update::FAMILY,
            0x00a2_4660,
            crate::game_update::controls::control_state(
                e,
                crate::word_as(device),
                crate::word_as(control),
                crate::word_as(state)
            )
        ))
        .u32()
            != 0
        {
            return true;
        }
    }
    false
}

/// `_ftol2_sse`.
fn ftol(e: &mut Engine, value: f64) -> i32 {
    engine_core::abi::RetVal::into_ret(typed_call!(
        crate::crt::FAMILY,
        0x00ec_62c0,
        crate::crt::math::ftol2_sse(e, value)
    ))
    .i32()
}

/// [`lock_pick_menu_do_click`]'s fraction of the lock level's skill range the player has:
/// `(skill - needed) / (2 * range)`, kept within 0..1, stored as a float.
fn skill_fraction(e: &mut Engine, base: u32) -> u32 {
    let level = e.mem.u32(base + LOCK_LEVEL);
    let needed_at = SKILL_FOR_LEVEL.wrapping_add(level.wrapping_mul(4));
    let range = e
        .mem
        .i32(needed_at.wrapping_add(4))
        .wrapping_sub(e.mem.i32(needed_at));
    let have = e
        .mem
        .i32(base + LOCKPICK_SKILL)
        .wrapping_sub(e.mem.i32(needed_at));
    let range = f64::from(range);
    let doubled = x87_add(range, range);
    let quotient = x87_store32(x87_div(f64::from(have), doubled));
    // `0040ebd0` (in place): the smaller of two floats, `b` for a NaN.
    let low = float_min(x87_quiet_bits(quotient), 1.0f32.to_bits());
    let low = x87_store32(low);
    let fraction = f64::from(typed_call!(
        crate::draw_f::FAMILY,
        0x0040_4010,
        crate::draw_f::helpers::float_max(e, crate::word_as(low), crate::word_as(0.0f32.to_bits()))
    ));
    x87_store32(fraction)
}

/// `0040ebd0`: the smaller of two floats (`a` when `b > a`, else `b`, also when either is NaN).
pub(super) fn float_min(a: u32, b: u32) -> f64 {
    let (a, b) = (x87_load32(a), x87_load32(b));
    if b > a {
        a
    } else {
        b
    }
}

/// Adds the click's share to the two sweet-spot settings of the lock level (`low` table:
/// `step * (1 - fraction)`, `high` table: `step * fraction`, each truncated and added to the
/// setting's value).
fn widen_settings(e: &mut Engine, base: u32, low: u32, high: u32, step: i32, fraction: u32) {
    let level = e.mem.u32(base + LOCK_LEVEL);
    let setting = e.mem.u32(low.wrapping_add(level.wrapping_mul(4)));
    let value = setting_float(e, setting);
    let rest = x87_sub(1.0, x87_load32(fraction));
    let share = ftol(e, x87_mul(f64::from(step), rest));
    let total = share.wrapping_add(e.mem.i32(value));
    let level = e.mem.u32(base + LOCK_LEVEL);
    let setting = e.mem.u32(low.wrapping_add(level.wrapping_mul(4)));
    typed_call!(
        crate::game_update::FAMILY,
        0x0045_ce80,
        crate::game_update::tes_settings::set_word_4_through(
            e,
            crate::word_as(setting),
            crate::word_as(total)
        )
    );
    let level = e.mem.u32(base + LOCK_LEVEL);
    let setting = e.mem.u32(high.wrapping_add(level.wrapping_mul(4)));
    let value = setting_float(e, setting);
    let share = ftol(e, x87_mul(f64::from(step), x87_m32(fraction)));
    let total = share.wrapping_add(e.mem.i32(value));
    let level = e.mem.u32(base + LOCK_LEVEL);
    let setting = e.mem.u32(high.wrapping_add(level.wrapping_mul(4)));
    typed_call!(
        crate::game_update::FAMILY,
        0x0045_ce80,
        crate::game_update::tes_settings::set_word_4_through(
            e,
            crate::word_as(setting),
            crate::word_as(total)
        )
    );
}

/// Shows a sweet-spot width as text `0xfc4` of the tile at `tile_field`.
fn show_width(e: &mut Engine, text: Ptr, tile_field: u32, width: u32) {
    engine_core::typed_call!(crate::magic::FAMILY, 0x0040_6f60, crate::magic::methods::format_string(e, &args![text, INTEGER_FORMAT, width]); words text, INTEGER_FORMAT, width);
    // `00559450` (in place): the string's characters.
    let shown = e.mem.u32(text.addr());
    let tile = e.mem.u32(tile_field);
    typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_1350,
        crate::dispatch::tile::set_string(
            e,
            crate::word_as(tile),
            crate::word_as(0xfc4u32),
            crate::word_as(shown),
            1u8
        )
    );
}

// Typed from 00790330
/// `LockPickMenu::DoClick` (engine map), the sweet-spot tuning and force buttons. 3 and 5
/// (wider, narrower by 5): the width `011da208` and half the step on `iTotalSweetSpotRadius`,
/// the width shown on tile 4, the level's first two width settings shared out by the skill
/// fraction, and the six spot children (ids 0x11 to 0x16 of tile 14) widened (`0xfb1`) and moved
/// back by half the step (`0xfa1`). 6 and 8: the same on `011da20c`, the whole step on the
/// radius, tile 7 and the other two settings; children 1 to 5 by `i * 2 * step / 5` and
/// `i * step / 5`. 9 (force): entry point 0x20 on a stack float; a roll of 100 below the force
/// chance opens the lock; else without a target and a zero entry value the broken text is shown
/// and the state is 6; else the target's lock gets one more try, the force-fail message is shown
/// and the menu closes. 10 closes the menu.
pub fn lock_pick_menu_do_click(e: &mut Engine, this: Ptr, id: u32, _tile: u32) {
    let base = this.addr();
    match id {
        3 | 5 => {
            let fraction = skill_fraction(e, base);
            let sign = if id != 5 { 1 } else { -1 };
            let step = sign * SWEET_SPOT_STEP;
            e.with_stack(8, |e, text| {
                let text = text.addr();
                // `004037b0` (in place): the empty string's three stores.
                in_place::empty_string(e, text);
                let width = e.mem.i32(SWEET_SPOT_WIDTH_A).wrapping_add(step);
                e.mem.set_u32(SWEET_SPOT_WIDTH_A, width as u32);
                let radius = (step / 2).wrapping_add(e.mem.i32(base + SWEET_SPOT_RADIUS));
                e.mem.set_u32(base + SWEET_SPOT_RADIUS, radius as u32);
                let width = e.mem.u32(SWEET_SPOT_WIDTH_A);
                show_width(e, Ptr::new(text), base + TILES + 4 * 4, width);
                widen_settings(e, base, SPOT_TABLE_A_LOW, SPOT_TABLE_A_HIGH, step, fraction);
                for index in 0..6u32 {
                    let parent = e.mem.u32(base + TILES + 4 * 14);
                    let child = engine_core::typed_call!(
                        crate::dispatch::FAMILY,
                        0x00a0_3eb0,
                        crate::dispatch::tile_graph::get_child_by_id(
                            e,
                            crate::word_as(parent),
                            crate::word_as(index + 0x11)
                        )
                    )
                    .addr();
                    let value = f64::from(get_float(e, child, 0xfb1));
                    let wider = x87_store32(x87_add(value, f64::from(step)));
                    set_float(e, child, 0xfb1, wider);
                    let value = f64::from(get_float(e, child, 0xfa1));
                    let moved = x87_store32(x87_sub(value, f64::from(step / 2)));
                    set_float(e, child, 0xfa1, moved);
                }
                typed_call!(
                    crate::magic::FAMILY,
                    0x0040_37d0,
                    crate::magic::lifecycle::destruct(e, crate::word_as(text))
                );
            });
        }
        6 | 8 => {
            let fraction = skill_fraction(e, base);
            let sign = if id != 8 { 1 } else { -1 };
            let step = sign * SWEET_SPOT_STEP;
            e.with_stack(8, |e, text| {
                let text = text.addr();
                in_place::empty_string(e, text);
                let width = e.mem.i32(SWEET_SPOT_WIDTH_B).wrapping_add(step);
                e.mem.set_u32(SWEET_SPOT_WIDTH_B, width as u32);
                let radius = e.mem.i32(base + SWEET_SPOT_RADIUS).wrapping_add(step);
                e.mem.set_u32(base + SWEET_SPOT_RADIUS, radius as u32);
                let width = e.mem.u32(SWEET_SPOT_WIDTH_B);
                show_width(e, Ptr::new(text), base + TILES + 4 * 7, width);
                widen_settings(e, base, SPOT_TABLE_B_LOW, SPOT_TABLE_B_HIGH, step, fraction);
                let two: f64 = e.global(SPOT_SCALE);
                let five: f64 = e.global(SPOT_STEPS);
                for index in 1..6i32 {
                    let parent = e.mem.u32(base + TILES + 4 * 14);
                    let child = engine_core::typed_call!(
                        crate::dispatch::FAMILY,
                        0x00a0_3eb0,
                        crate::dispatch::tile_graph::get_child_by_id(
                            e,
                            crate::word_as(parent),
                            crate::word_as(index + 0x11)
                        )
                    )
                    .addr();
                    let value = f64::from(get_float(e, child, 0xfb1));
                    let scaled = x87_mul(x87_mul(f64::from(index), two), f64::from(step));
                    let wider = x87_store32(x87_add(value, x87_div(scaled, five)));
                    set_float(e, child, 0xfb1, wider);
                    let value = f64::from(get_float(e, child, 0xfa1));
                    let shift = x87_div(f64::from(index.wrapping_mul(step)), five);
                    let moved = x87_store32(x87_sub(value, shift));
                    set_float(e, child, 0xfa1, moved);
                }
                typed_call!(
                    crate::magic::FAMILY,
                    0x0040_37d0,
                    crate::magic::lifecycle::destruct(e, crate::word_as(text))
                );
            });
        }
        9 => lock_pick_menu_force(e, base),
        10 => typed_call!(super::FAMILY, 0x0078_e0d0, fn_0078e0d0(e)),
        _ => {}
    }
}

/// [`lock_pick_menu_do_click`]'s force button (id 9).
fn lock_pick_menu_force(e: &mut Engine, base: u32) {
    e.with_stack(4, |e, chance| {
        let chance = chance.addr();
        e.mem.set_u32(chance, 0.0f32.to_bits());
        let player = e.global::<u32>(PLAYER);
        e.call(HANDLE_ENTRY_POINT, &args![0x20u32, player, chance]);
        let generator = typed_call!(
            crate::forms::FAMILY,
            0x0047_6c00,
            crate::forms::methods::bgsdestructibleobjectform_initialize_globals(e)
        )
        .addr();
        let roll = engine_core::typed_call!(crate::bs_core::FAMILY, 0x00aa_5230, crate::bs_core::bsrandom::bs_random_unsigned_int(e,crate::word_as(generator),crate::word_as(100u32)); registers generator, 100u32).u32();
        let level = e.mem.u32(base + LOCK_LEVEL);
        let needed = e
            .mem
            .u32(SKILL_FOR_LEVEL.wrapping_add(level.wrapping_mul(4)));
        let values = e.global::<u32>(PLAYER).wrapping_add(0xa4);
        let skill = e
            .call(
                GET_CLAMPED_ACTOR_VALUE,
                &args![values, LOCKPICK_ACTOR_VALUE],
            )
            .u32();
        let force = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0064_8d30,
            crate::forms::entry_conditions::game_play_formulas_get_force_lock_chance(
                e,
                crate::word_as(skill),
                crate::word_as(needed)
            )
        );
        if roll < force {
            e.mem.set_u8(base + FORCE_LOCK_SUCCESS, 1);
            let angle = x87_quiet_bits(e.mem.u32(FORCE_LOCK_ANGLE));
            e.mem.set_u32(base + MAX_LOCK_ANGLE, angle);
            e.mem.set_u32(base + LOCK_STATE, 3);
            return;
        }
        let zero: f64 = e.global(ZERO_DOUBLE);
        if e.mem.u32(base + LOCK_TARGET) == 0 && x87_m32(e.mem.u32(chance)) == zero {
            let tile = e.mem.u32(base + TILES + 4 * 11);
            typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_1350,
                crate::dispatch::tile::set_string(
                    e,
                    crate::word_as(tile),
                    crate::word_as(0xfc4u32),
                    crate::word_as(LOCK_BROKEN_TEXT),
                    1u8
                )
            );
            let tile = e.mem.u32(base + TILES + 4 * 11);
            typed_call!(
                crate::dispatch::FAMILY,
                0x0070_0320,
                crate::dispatch::tile::set_int(
                    e,
                    crate::word_as(tile),
                    crate::word_as(0xfa3u32),
                    crate::word_as(1u32)
                )
            );
            e.mem.set_u32(base + LOCK_STATE, 6);
            return;
        }
        let target = e.mem.u32(base + LOCK_TARGET);
        // The seam at this call (`0x00790461`, ADR-0016): the script extender's OnLockBroken.
        e.site(0x0079_0461, &[target]);
        let lock = typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_9160,
            crate::cell_refs::components::tes_object_refr_get_lock(e, crate::word_as(target))
        );
        let tries = e.mem.u32(lock + 0xc).wrapping_add(1);
        e.mem.set_u32(lock + 0xc, tries);
        let target = e.mem.u32(base + LOCK_TARGET);
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0057_89b0,
            crate::cell_refs::operations::tes_object_refr_add_lock_change(
                e,
                crate::word_as(target)
            )
        );
        let seconds = x87_quiet_bits(e.mem.u32(MESSAGE_SECONDS));
        let text = in_place::setting_text(e, FORCE_FAIL_SETTING);
        e.call(
            SHOW_MESSAGE,
            &args![text, 0u32, FORCE_FAIL_ICON, FORCE_FAIL_SOUND, seconds, 0u32],
        );
        typed_call!(super::FAMILY, 0x0078_e0d0, fn_0078e0d0(e));
    });
}

// Typed from 0078db00
/// `LockPickMenu::Create` (Xbox PDB), `cdecl (target, level, flag)`: the lock level is the
/// target's or `level`, clamped to 0..4. With a target and too little skill, shows the "skill too
/// low" message, plays the failure sound and answers 0. Otherwise deletes an open lock pick menu,
/// reads the menu file, makes the menu `pMe`; for a menu of this class checks all sixteen tiles
/// (else prints the failure), resizes the root, sets the captions, skill, chance, level name, pick
/// count and language captions, prepares the 3D elements and the sweet spot and prepares the menu
/// for visibility. Answers the root tile.
pub fn lock_pick_menu_create(e: &mut Engine, target: u32, level: u32, flag: u32) -> u32 {
    let existing = in_place::menu_by_class(e, LOCK_PICK_MENU_CLASS as i32);
    let interface = in_place::manager(e);
    let level = if target != 0 {
        let value = typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_91b0,
            crate::cell_refs::operations::tes_object_refr_get_lock_level(e, crate::word_as(target))
        );
        engine_core::abi::RetVal::into_ret(typed_call!(
            crate::extra_data::FAMILY,
            0x0043_0b40,
            crate::extra_data::objects::lock_bracket(e, crate::word_as(value))
        ))
        .u32()
    } else {
        level
    };
    // `00647b70` and `004a8f20` (in place): the larger of two signed integers, then the smaller.
    let level = (level as i32).max(0) as u32;
    let level = (level as i32).min(4) as u32;
    if target != 0 {
        let owner = e.global::<u32>(PLAYER).wrapping_add(0xa4);
        let skill = e
            .call(GET_CLAMPED_ACTOR_VALUE, &args![owner, LOCKPICK_ACTOR_VALUE])
            .i32();
        if skill < e.mem.i32(SKILL_FOR_LEVEL + 4 * level) {
            let required = e.mem.u32(SKILL_FOR_LEVEL + 4 * level);
            e.with_stack(0x104, |e, text| {
                let format = in_place::setting_text(e, SKILL_TOO_LOW_FORMAT);
                e.call(PRINT_FORMATTED, &args![text, 0x104u32, format, required]);
                let seconds = x87_quiet_bits(e.mem.u32(MESSAGE_SECONDS));
                e.call(
                    SHOW_MESSAGE,
                    &args![text, 0u32, SKILL_TOO_LOW_SOUND, 0u32, seconds, 0u32],
                );
            });
            play_sound(e, FAIL_SOUND_NAME, 0x121);
            return 0;
        }
    }
    if existing != 0 {
        e.vcall(existing, 0, &args![1u32]);
    }
    let reader = in_place::menus_root(e, interface);
    let root = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_1b00,
        crate::dispatch::tile_graph::read_file(
            e,
            crate::word_as(reader),
            crate::word_as(MENU_FILE)
        )
    )
    .addr();
    let menu = engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_3c90,
        crate::dispatch::tile_graph::get_menu(e, crate::word_as(root))
    )
    .addr();
    e.set_global(LOCK_PICK_MENU_ME, menu);
    if menu != 0 {
        let class = e.vcall(menu, 0x34, &args![]).u32();
        if class == typed_call!(super::FAMILY, 0x0078_e080, fn_0078e080(e)) {
            return create_contents(e, root, target, level, flag);
        }
    }
    let menu: u32 = e.global(LOCK_PICK_MENU_ME);
    if menu != 0 && e.mem.u32(menu.wrapping_add(4)) != 0 {
        let menu: u32 = e.global(LOCK_PICK_MENU_ME);
        if menu != 0 {
            e.vcall(menu, 0, &args![1u32]);
        }
    }
    0
}

/// The root's depth is set to the top one when its trait `0xfa7` is either of the two stacking
/// type values.
fn resize_root(e: &mut Engine, root: u32) {
    let first = f64::from(get_float(e, root, 0xfa7));
    let resize = first == e.global::<f64>(ROOT_VALUE_A) || {
        let second = f64::from(get_float(e, root, 0xfa7));
        second == e.global::<f64>(ROOT_VALUE_B)
    };
    if resize {
        let depth = f64::from(engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_1530,
            crate::dispatch::tile_graph::get_maximum_depth(e)
        ));
        set_float(e, root, 0xfad, x87_store32(depth));
    }
}

/// The part of [`lock_pick_menu_create`] once the menu is the lock pick menu.
fn create_contents(e: &mut Engine, root: u32, target: u32, level: u32, flag: u32) -> u32 {
    let menu = e.global::<u32>(LOCK_PICK_MENU_ME);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a1_dc70,
        crate::dispatch::menu_archive::set_tile(
            e,
            crate::word_as(menu),
            crate::word_as(root),
            crate::word_as(0u32)
        );
        words menu, root, 0u32
    );
    let menu = e.global::<u32>(LOCK_PICK_MENU_ME);
    if !typed_call!(super::FAMILY, 0x0078_e090, fn_0078e090(e, Ptr::new(menu))) {
        e.call(PRINT_MESSAGE, &args![CREATION_FAILED_MESSAGE]);
        return 0;
    }
    resize_root(e, root);
    let menu = e.global::<u32>(LOCK_PICK_MENU_ME);
    e.mem.set_u32(menu + LOCK_TARGET, target);
    e.mem.set_u32(menu + LOCK_LEVEL, level);
    let trait_id = u32::from_ne_bytes(
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_1860,
            crate::dispatch::text_traits::lookup(e, crate::word_as(TRAIT_NAME_74438))
        )
        .to_ne_bytes(),
    );
    let menu = e.global::<u32>(LOCK_PICK_MENU_ME);
    let tile = e.mem.u32(menu.wrapping_add(4));
    typed_call!(
        crate::dispatch::FAMILY,
        0x0070_0320,
        crate::dispatch::tile::set_int(
            e,
            crate::word_as(tile),
            crate::word_as(trait_id),
            crate::word_as(flag & 0xff)
        )
    );
    e.with_stack(0x40, |e, text| {
        let menu = e.global::<u32>(LOCK_PICK_MENU_ME);
        let skill = e.mem.u32(menu + LOCKPICK_SKILL);
        e.call(
            PRINT_FORMATTED,
            &args![text, 0x40u32, INTEGER_FORMAT, skill],
        );
        let menu = e.global::<u32>(LOCK_PICK_MENU_ME);
        let value_trait: u32 = e.global(USER_TRAIT_VALUE);
        let tile = tile_at(e, menu, 0);
        typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_1350,
            crate::dispatch::tile::set_string(
                e,
                crate::word_as(tile),
                crate::word_as(value_trait),
                crate::word_as(text),
                1u8
            )
        );
        let menu = e.global::<u32>(LOCK_PICK_MENU_ME);
        let required = e
            .mem
            .u32(SKILL_FOR_LEVEL + 4 * e.mem.u32(menu + LOCK_LEVEL));
        let owner = e.global::<u32>(PLAYER).wrapping_add(0xa4);
        let skill = e
            .call(GET_CLAMPED_ACTOR_VALUE, &args![owner, LOCKPICK_ACTOR_VALUE])
            .u32();
        let chance = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0064_8d30,
            crate::forms::entry_conditions::game_play_formulas_get_force_lock_chance(
                e,
                crate::word_as(skill),
                crate::word_as(required)
            )
        );
        let caption = in_place::setting_text(e, CHANCE_SETTING);
        e.call(
            PRINT_FORMATTED,
            &args![text, 0x40u32, CHANCE_FORMAT, caption, chance],
        );
        typed_call!(
            crate::crt::FAMILY,
            0x0040_6d50,
            crate::crt::game_wrappers::strcat_s(
                e,
                crate::word_as(text),
                0x40u32,
                crate::word_as(PERCENT_TEXT)
            )
        );
        let menu = e.global::<u32>(LOCK_PICK_MENU_ME);
        let tile = tile_at(e, menu, 9);
        typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_1350,
            crate::dispatch::tile::set_string(
                e,
                crate::word_as(tile),
                crate::word_as(0xfc4u32),
                crate::word_as(text),
                1u8
            )
        );
    });
    let menu = e.global::<u32>(LOCK_PICK_MENU_ME);
    let level_setting = e.mem.u32(LEVEL_NAMES + 4 * e.mem.u32(menu + LOCK_LEVEL));
    let level_name = in_place::setting_text(e, level_setting);
    let value_trait: u32 = e.global(USER_TRAIT_VALUE);
    let menu = e.global::<u32>(LOCK_PICK_MENU_ME);
    let tile = tile_at(e, menu, 2);
    typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_1350,
        crate::dispatch::tile::set_string(
            e,
            crate::word_as(tile),
            crate::word_as(value_trait),
            crate::word_as(level_name),
            1u8
        )
    );
    let menu = e.global::<u32>(LOCK_PICK_MENU_ME);
    let tile = tile_at(e, menu, 12);
    typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_1350,
        crate::dispatch::tile::set_string(
            e,
            crate::word_as(tile),
            crate::word_as(0xfc4u32),
            crate::word_as(TEXT_74418),
            1u8
        )
    );
    let value_trait: u32 = e.global(USER_TRAIT_VALUE);
    let menu = e.global::<u32>(LOCK_PICK_MENU_ME);
    let tile = tile_at(e, menu, 1);
    typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_1290,
        crate::dispatch::tile::poke(
            e,
            crate::word_as(tile),
            crate::word_as(value_trait),
            crate::word_as(1.0f32.to_bits())
        )
    );
    let count = if target != 0 {
        let item: u32 = e.global(LOCKPICK_ITEM);
        let player = e.global::<u32>(PLAYER);
        typed_call!(
            crate::ai::FAMILY,
            0x0057_5610,
            crate::ai::actor_core::item_count_in_container(
                e,
                crate::word_as(player),
                crate::word_as(item)
            )
        )
    } else {
        0
    };
    let value_trait: u32 = e.global(USER_TRAIT_VALUE);
    let menu = e.global::<u32>(LOCK_PICK_MENU_ME);
    let tile = tile_at(e, menu, 1);
    typed_call!(
        crate::dispatch::FAMILY,
        0x0070_0320,
        crate::dispatch::tile::set_int(
            e,
            crate::word_as(tile),
            crate::word_as(value_trait),
            crate::word_as(count)
        )
    );
    let language = in_place::setting_text(e, LANGUAGE_SETTING);
    if engine_core::abi::RetVal::into_ret(typed_call!(
        crate::dispatch::FAMILY,
        0x0040_8b20,
        crate::dispatch::forward::forward_strcmp(
            e,
            crate::word_as(language),
            crate::word_as(LANGUAGE_TEXT)
        )
    ))
    .u32()
        != 0
    {
        for (setting, name) in CAPTIONS {
            let text = in_place::setting_text(e, setting);
            let child = typed_call!(
                dispatch::FAMILY,
                0x00a0_3da0,
                dispatch::tile::child_by_name(e, Ptr::new(root), Ptr::new(name))
            )
            .addr();
            typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_1350,
                crate::dispatch::tile::set_string(
                    e,
                    crate::word_as(child),
                    crate::word_as(0xfc4u32),
                    crate::word_as(text),
                    1u8
                )
            );
        }
        let text = in_place::setting_text(e, CAPTION_FOR_TILE_54);
        let menu = e.global::<u32>(LOCK_PICK_MENU_ME);
        let tile = tile_at(e, menu, 10);
        typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_1350,
            crate::dispatch::tile::set_string(
                e,
                crate::word_as(tile),
                crate::word_as(0xfc4u32),
                crate::word_as(text),
                1u8
            )
        );
    }
    let menu = e.global::<u32>(LOCK_PICK_MENU_ME);
    typed_call!(
        super::FAMILY,
        0x0078_e1c0,
        lock_pick_menu_prepare_3d_elements(e, Ptr::new(menu))
    );
    let menu = e.global::<u32>(LOCK_PICK_MENU_ME);
    typed_call!(
        super::FAMILY,
        0x0079_1000,
        lock_pick_menu_create_sweet_spot(e, Ptr::new(menu))
    );
    let menu = e.global::<u32>(LOCK_PICK_MENU_ME);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a1_dc20,
        crate::dispatch::menu_archive::prepare_visibility(
            e,
            crate::word_as(menu),
            crate::word_as(0u32)
        );
        words menu, 0u32
    );
    root
}

// Typed from 0078e1c0
/// `LockPickMenu::Prepare3DElements` (Xbox PDB): loads the lock and pick models, keeps the
/// pick's original rotation (the identity) and translation `(0, 0, depth)` and applies them,
/// makes a new `NiNode` the lock model with both models attached, turns it by the tilt twice,
/// places it at `(x, 0, 0)`, updates it, takes the lock's intro and rotate sequences and the
/// pick's intro, bend and break sequences (activating the intros, cycling the rotate and break
/// ones), starts both models' animations, makes the 3D camera, attaches the lock model to scene
/// root 1 and adds the lights of its bound (radius times the factor).
pub fn lock_pick_menu_prepare_3d_elements(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    let loader: u32 = e.global(MODEL_LOADER);
    let lock = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0044_7080,
        crate::cell_refs::model_requests::model_loader_load_file(
            e,
            crate::word_as(loader),
            crate::word_as(LOCK_MODEL_FILE),
            crate::word_as(0u32),
            crate::word_as(1u32),
            crate::word_as(0u32),
            crate::word_as(0u32),
            crate::word_as(0u32)
        )
    ; words loader, LOCK_MODEL_FILE, 0u32, 1u32, 0u32, 0u32, 0u32))
    .u32();
    let loader: u32 = e.global(MODEL_LOADER);
    let pick = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0044_7080,
        crate::cell_refs::model_requests::model_loader_load_file(
            e,
            crate::word_as(loader),
            crate::word_as(PICK_MODEL_FILE),
            crate::word_as(0u32),
            crate::word_as(1u32),
            crate::word_as(0u32),
            crate::word_as(0u32),
            crate::word_as(0u32)
        )
    ; words loader, PICK_MODEL_FILE, 0u32, 1u32, 0u32, 0u32, 0u32))
    .u32();
    for word in 0..9 {
        let value: u32 = e.global(IDENTITY_MATRIX + 4 * word);
        e.mem.set_u32(base + PICK_ROTATE + 4 * word, value);
    }
    e.with_stack(0xc, |e, point| {
        let depth = x87_quiet_bits(e.global::<u32>(PICK_DEPTH));
        let made = point.addr();
        e.mem.set_u32(made, x87_quiet_bits(0));
        e.mem.set_u32(made.wrapping_add(4), x87_quiet_bits(0));
        e.mem.set_u32(made.wrapping_add(8), x87_quiet_bits(depth));
        for word in 0..3 {
            let value = e.mem.u32(made + 4 * word);
            e.mem.set_u32(base + PICK_TRANSLATE + 4 * word, value);
        }
    });
    typed_call!(
        crate::animation::FAMILY,
        0x0044_0460,
        crate::animation::bone::set_translate(
            e,
            crate::word_as(pick),
            crate::word_as(base + PICK_TRANSLATE)
        )
    );
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_fa80,
        crate::cell_refs::reference_lifecycle::modelloader_initialize_count(
            e,
            crate::word_as(pick),
            crate::word_as(base + PICK_ROTATE)
        )
    );
    let block = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, 0xacu32)
    );
    let node = if block != 0 {
        typed_call!(
            crate::scene::FAMILY,
            0x00a5_ecb0,
            crate::scene::node::node_new(e, crate::word_as(block), 0u32)
        )
        .addr()
    } else {
        0
    };
    typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(e, crate::word_as(LOCK_MODEL), crate::word_as(node))
    );
    for model in [lock, pick] {
        let node = lock_model(e);
        e.vcall(node, NODE_SLOT_ATTACH_CHILD, &args![model, 1u32]);
    }
    e.with_stack(0x24, |e, tilt| {
        e.with_stack(0x24, |e, turn| {
            e.with_stack(0x24, |e, product| {
                let angle = x87_quiet_bits(e.global::<u32>(LOCK_TILT));
                { let arg0 = tilt; let arg1 = angle; engine_core::typed_call!(crate::forms::FAMILY, 0x0052_4ac0, crate::forms::impact_records::nimatrix3_make_x_rotation(e, crate::word_as(arg0), crate::word_as(arg1)); registers arg0, arg1) };
                let angle = x87_quiet_bits(e.global::<u32>(LOCK_TILT));
                engine_core::typed_call!(crate::cell_refs::FAMILY, 0x004a_0c90, crate::cell_refs::bgsdecalmanager::fn_004a0c90(e, crate::word_as(turn), crate::word_as(angle)));
                let rotation = typed_call!(
                    crate::dispatch::FAMILY,
                    0x0043_f8d0,
                    crate::dispatch::math::multiply(
                        e,
                        crate::word_as(tilt),
                        crate::word_as(product),
                        crate::word_as(turn)
                    )
                )
                .addr();
                let node = lock_model(e);
                engine_core::typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0043_fa80,
                    crate::cell_refs::reference_lifecycle::modelloader_initialize_count(
                        e,
                        crate::word_as(node),
                        crate::word_as(rotation)
                    )
                );
            });
        });
    });
    let x = x87_quiet_bits(e.global::<u32>(LOCK_MODEL_X));
    let node = lock_model(e);
    engine_core::typed_call!(
        crate::forms::FAMILY,
        0x004b_c1f0,
        crate::forms::run_004baf10::fn_004bc1f0(
            e,
            crate::word_as(node),
            crate::word_as(x),
            crate::word_as(0.0f32.to_bits()),
            crate::word_as(0.0f32.to_bits())
        )
    );
    e.with_stack(0xc, |e, data| {
        typed_call!(
            crate::game_update::FAMILY,
            0x0043_d410,
            crate::game_update::frame::update_data_new(
                e,
                crate::word_as(data),
                crate::word_as(0.0f32.to_bits()),
                0u8,
                0u8
            )
        );
        let node = lock_model(e);
        typed_call!(
            crate::scene::FAMILY,
            0x00a5_9c60,
            crate::scene::walk::update(e, crate::word_as(node), crate::word_as(data))
        );
    });
    let lock_manager = e
        .call(GET_CONTROLLER, &args![lock, CONTROLLER_MANAGER_TYPE])
        .u32();
    if lock_manager != 0 {
        let intro = sequence_by_name(e, lock_manager, INTRO_NAME);
        e.mem.set_u32(base + INTRO_ANIM, intro);
        let rotate = sequence_by_name(e, lock_manager, ROTATE_NAME);
        e.mem.set_u32(base + LOCK_ROTATE_ANIM, rotate);
        typed_call!(
            crate::animation::FAMILY,
            0x0048_fef0,
            crate::animation::anim_object::deactivate_all(
                e,
                crate::word_as(lock_manager),
                crate::word_as(0.0f32.to_bits())
            )
        );
        if e.mem.u32(base + INTRO_ANIM) != 0 {
            let intro = e.mem.u32(base + INTRO_ANIM);
            activate_sequence(e, lock_manager, intro);
        }
        if e.mem.u32(base + LOCK_ROTATE_ANIM) != 0 {
            let rotate = e.mem.u32(base + LOCK_ROTATE_ANIM);
            typed_call!(
                crate::interface::FAMILY,
                0x0074_08d0,
                crate::interface::caravan_menu::fn_007408d0(
                    e,
                    crate::word_as(rotate),
                    crate::word_as(2u32)
                )
            );
        }
        engine_core::typed_call!(crate::nimain::FAMILY, 0x00a6_d2d0, crate::nimain::time_controller::start_animations(e, crate::word_as(lock)); registers lock);
    }
    let pick_manager = e
        .call(GET_CONTROLLER, &args![pick, CONTROLLER_MANAGER_TYPE])
        .u32();
    if pick_manager != 0 {
        e.mem.set_u32(base + PICK_ANIM_MANAGER, pick_manager);
        for (name, offset) in [
            (INTRO_NAME, PICK_INTRO_ANIM),
            (ROTATE_NAME, PICK_BEND_ANIM),
            (BREAK_NAME, PICK_BREAK_ANIM),
        ] {
            let manager = e.mem.u32(base + PICK_ANIM_MANAGER);
            let sequence = sequence_by_name(e, manager, name);
            e.mem.set_u32(base + offset, sequence);
        }
        let manager = e.mem.u32(base + PICK_ANIM_MANAGER);
        typed_call!(
            crate::animation::FAMILY,
            0x0048_fef0,
            crate::animation::anim_object::deactivate_all(
                e,
                crate::word_as(manager),
                crate::word_as(0.0f32.to_bits())
            )
        );
        if e.mem.u32(base + PICK_INTRO_ANIM) != 0 {
            let manager = e.mem.u32(base + PICK_ANIM_MANAGER);
            let intro = e.mem.u32(base + PICK_INTRO_ANIM);
            activate_sequence(e, manager, intro);
        }
        if e.mem.u32(base + PICK_BREAK_ANIM) != 0 {
            let sequence = e.mem.u32(base + PICK_BREAK_ANIM);
            typed_call!(
                crate::interface::FAMILY,
                0x0074_08d0,
                crate::interface::caravan_menu::fn_007408d0(
                    e,
                    crate::word_as(sequence),
                    crate::word_as(2u32)
                )
            );
        }
        engine_core::typed_call!(crate::nimain::FAMILY, 0x00a6_d2d0, crate::nimain::time_controller::start_animations(e, crate::word_as(pick)); registers pick);
    }
    let camera = typed_call!(
        super::FAMILY,
        0x0078_e900,
        lock_pick_menu_create_3d_camera(e, this)
    );
    typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(e, crate::word_as(CAMERA), crate::word_as(camera))
    );
    let root = typed_call!(
        crate::multibound::FAMILY,
        0x0045_0b80,
        crate::multibound::getters::shadow_scene_node(e, 1u32)
    );
    let node = lock_model(e);
    e.vcall(root, NODE_SLOT_ATTACH_CHILD, &args![node, 1u32]);
    let node = lock_model(e);
    let bound = typed_call!(leaf::FAMILY, 0x0043_d450, leaf::world_bound(e, node));
    let radius = typed_call!(
        crate::scripts::FAMILY,
        0x0084_d030,
        crate::scripts::run::float_at_c(e, crate::word_as(bound))
    );
    let factor: f64 = e.global(LIGHT_RADIUS_FACTOR);
    let radius = x87_store32(x87_mul(radius, factor));
    let node = lock_model(e);
    let root = typed_call!(
        crate::multibound::FAMILY,
        0x0045_0b80,
        crate::multibound::getters::shadow_scene_node(e, 1u32)
    );
    typed_call!(
        crate::scene_node::FAMILY,
        0x00b5_ca70,
        crate::scene_node::lists::add_all_lights_from_node(
            e,
            crate::word_as(root),
            crate::word_as(node),
            crate::word_as(x87_quiet_bits(radius))
        )
    );
}

/// Takes a named sequence of a controller manager (`GetSequenceByName` through a temporary
/// `NiFixedString`, a 4-byte local each).
fn sequence_by_name(e: &mut Engine, manager: u32, name: u32) -> u32 {
    e.with_stack(4, |e, text| {
        let fixed = typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_8170,
            crate::cell_refs::methods::fixed_string_construct(
                e,
                crate::word_as(text),
                crate::word_as(name)
            )
        )
        .addr();
        let sequence = engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0047_a520,
            crate::forms::bgsopencloseform::fn_0047a520(
                e,
                crate::word_as(manager),
                crate::word_as(fixed)
            )
        );
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_81b0,
            crate::cell_refs::operations::fixed_string_destruct(e, crate::word_as(text))
        );
        sequence
    })
}

fn activate_sequence(e: &mut Engine, manager: u32, sequence: u32) {
    typed_call!(crate::forms::FAMILY, 0x0047_aab0, crate::forms::components::bgsopencloseform_invoke_sequence_activate(e, crate::word_as(manager), crate::word_as(sequence), 0u8, 1u8, crate::word_as(1.0f32.to_bits()), crate::word_as(0.0f32.to_bits()), 0u32); words manager, sequence, 0u32, 1u32, 1.0f32.to_bits(), 0.0f32.to_bits(), 0u32);
}

fn deactivate_sequence(e: &mut Engine, manager: u32, sequence: u32) {
    typed_call!(
        crate::game_update::FAMILY,
        0x0047_b220,
        crate::game_update::cell_frame::manager_finish_sequence(
            e,
            crate::word_as(manager),
            crate::word_as(sequence),
            crate::word_as(0.0f32.to_bits())
        )
    );
}

/// A float setting's value address (`00403e20`: its +4; a null setting's a zeroed global).
pub(super) fn setting_float(e: &mut Engine, setting: u32) -> u32 {
    if setting == 0 {
        e.mem.set_u32(EMPTY_SETTING_VALUE, 0);
        EMPTY_SETTING_VALUE
    } else {
        setting.wrapping_add(4)
    }
}

// Typed from 0078e900
/// `LockPickMenu::Create3DCamera` (Xbox PDB): makes a camera (0x114 bytes), gives it the viewport
/// `(0, 1, 1, 0)`, the aspect of the scene's far distance over the near setting, and a frustum
/// (near the setting, far the scene's slot +0x100) from the field of view setting (degrees times
/// the two doubles) and the screen aspect (the override or the renderer's words), looks at
/// `(0, 0, 1)` with up `(0, 0, 1)`, sets its LOD scale to 1.0 and updates it. Answers the camera.
pub fn lock_pick_menu_create_3d_camera(e: &mut Engine, _this: Ptr) -> u32 {
    let block = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, 0x114u32)
    );
    let camera = if block != 0 {
        typed_call!(
            crate::culling::FAMILY,
            0x00a7_12f0,
            crate::culling::camera::camera_new(e, crate::word_as(block))
        )
        .addr()
    } else {
        0
    };
    e.with_stack(0x10, |e, rect| {
        typed_call!(
            crate::extra_data::FAMILY,
            0x0041_4430,
            crate::extra_data::records::color_new(
                e,
                crate::word_as(rect),
                crate::word_as(0.0f32.to_bits()),
                crate::word_as(1.0f32.to_bits()),
                crate::word_as(1.0f32.to_bits()),
                crate::word_as(0.0f32.to_bits())
            )
        );
        typed_call!(
            crate::scene::FAMILY,
            0x0071_2e60,
            crate::scene::frame::set_viewport(e, crate::word_as(camera), crate::word_as(rect))
        );
    });
    e.with_stack(0x1c, |e, frustum| {
        let frustum = frustum.addr();
        // NiFrustum: +0 left, +4 right, +8 top, +0xc bottom, +0x10 near, +0x14 far, +0x18 ortho.
        let scene = typed_call!(
            crate::game_update::FAMILY,
            0x0045_c670,
            crate::game_update::readers::world_root(e)
        );
        let far = e.vcall(scene, SCENE_SLOT_FAR, &args![]).f64();
        e.mem.set_u32(frustum + 0x14, x87_store32(far));
        let near_at = setting_float(e, NEAR_SETTING);
        e.mem
            .set_u32(frustum + 0x10, x87_quiet_bits(e.mem.u32(near_at)));
        let ratio = x87_store32(x87_div(
            x87_load32(e.mem.u32(frustum + 0x14)),
            x87_m32(e.mem.u32(frustum + 0x10)),
        ));
        engine_core::typed_call!(
            crate::forms::FAMILY,
            0x0050_7700,
            crate::forms::unplaced_a_004::set_float_fc(
                e,
                crate::word_as(camera),
                crate::word_as(x87_quiet_bits(ratio))
            )
        );
        let width = if e.global::<u8>(SCREEN_WIDTH_OVERRIDE_SET) != 0 {
            e.global::<i32>(SCREEN_WIDTH_OVERRIDE)
        } else {
            // `004dc200` (in place): the renderer's height word.
            e.mem.i32(RENDER_HEIGHT_WORD)
        };
        let width = f64::from(width);
        // `004dc1f0` (in place): the renderer's width word.
        let height = f64::from(e.mem.i32(RENDER_WIDTH_WORD));
        let aspect = x87_store32(x87_div(width, height));
        let scale = x87_quiet_bits(e.global::<u32>(FRUSTUM_SCALE));
        let fov_at = setting_float(e, FOV_SETTING);
        let first: f64 = e.global(DEGREES_TO_RADIANS);
        let second: f64 = e.global(HALF_70C80);
        let fov = x87_store32(x87_mul(
            x87_mul(x87_load32(e.mem.u32(fov_at)), first),
            second,
        ));
        let tangent = |e: &mut Engine| {
            f64::from(typed_call!(
                crate::forms::FAMILY,
                0x0057_dd70,
                crate::forms::fallout_shared::sqrt_estimate(e, crate::word_as(x87_quiet_bits(fov)))
            ))
        };
        let value = tangent(e);
        e.mem
            .set_u32(frustum, x87_store32(x87_mul(-value, x87_m32(scale))));
        let value = tangent(e);
        e.mem
            .set_u32(frustum + 4, x87_store32(x87_mul(value, x87_m32(scale))));
        let value = tangent(e);
        e.mem.set_u32(
            frustum + 0xc,
            x87_store32(x87_mul(x87_mul(-value, x87_m32(aspect)), x87_m32(scale))),
        );
        let value = tangent(e);
        e.mem.set_u32(
            frustum + 8,
            x87_store32(x87_mul(x87_mul(value, x87_m32(aspect)), x87_m32(scale))),
        );
        e.mem.set_u8(frustum + 0x18, 0);
        typed_call!(
            crate::culling::FAMILY,
            0x00a6_faf0,
            crate::culling::camera::set_view_frustum(
                e,
                crate::word_as(camera),
                crate::word_as(frustum)
            )
        );
    });
    e.with_stack(0xc, |e, up| {
        e.with_stack(0xc, |e, point| {
            // `00416870` (in place): the two points' three stores.
            for (at, value) in [
                (up.addr(), 0),
                (up.addr().wrapping_add(4), 0),
                (up.addr().wrapping_add(8), 1.0f32.to_bits()),
            ] {
                e.mem.set_u32(at, x87_quiet_bits(value));
            }
            for (at, value) in [
                (point.addr(), 0),
                (point.addr().wrapping_add(4), 0),
                (point.addr().wrapping_add(8), 1.0f32.to_bits()),
            ] {
                e.mem.set_u32(at, x87_quiet_bits(value));
            }
            { let arg0 = camera; let arg1 = point; let arg2 = up; engine_core::typed_call!(crate::nimain::FAMILY, 0x00a7_01b0, crate::nimain::camera::look_at_world_point(e, crate::word_as(arg0), crate::word_as(arg1), crate::word_as(arg2)); registers arg0, arg1, arg2) };
        });
    });
    typed_call!(
        crate::interface::FAMILY,
        0x0073_3fd0,
        crate::interface::blackjack_menu::fn_00733fd0(
            e,
            crate::word_as(camera),
            crate::word_as(1.0f32.to_bits())
        )
    );
    e.with_stack(0xc, |e, data| {
        typed_call!(
            crate::game_update::FAMILY,
            0x0043_d410,
            crate::game_update::frame::update_data_new(
                e,
                crate::word_as(data),
                crate::word_as(0.0f32.to_bits()),
                0u8,
                0u8
            )
        );
        typed_call!(
            crate::scene::FAMILY,
            0x00a5_9c60,
            crate::scene::walk::update(e, crate::word_as(camera), crate::word_as(data))
        );
    });
    camera
}

// Typed from 00791000
/// `LockPickMenu::CreateSweetSpot` (Xbox PDB): from how far the skill is into the level's range
/// (clamped to `[0, 1]`), computes the two spot widths from the level's settings, shows them,
/// sets the spot radius (half the first plus the second), places the spot at random inside the
/// width, and builds the six rings (the template under tile +0x64): their ids (0x11 on), widths,
/// starts, depths (6 down) and colours (green to red in six steps).
pub fn lock_pick_menu_create_sweet_spot(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    let level = e.mem.u32(base + LOCK_LEVEL);
    let span = e
        .mem
        .i32(SKILL_FOR_LEVEL + 4 + 4 * level)
        .wrapping_sub(e.mem.i32(SKILL_FOR_LEVEL + 4 * level));
    let into = e.mem.i32(base + LOCKPICK_SKILL).wrapping_sub(
        e.mem
            .i32(SKILL_FOR_LEVEL + 4 * e.mem.u32(base + LOCK_LEVEL)),
    );
    let doubled = x87_add(f64::from(span), f64::from(span));
    let ratio = x87_store32(x87_div(f64::from(into), doubled));
    let low = float_min(x87_quiet_bits(ratio), 1.0f32.to_bits());
    let share = x87_store32(f64::from(typed_call!(
        crate::draw_f::FAMILY,
        0x0040_4010,
        crate::draw_f::helpers::float_max(
            e,
            crate::word_as(x87_store32(low)),
            crate::word_as(0.0f32.to_bits())
        )
    )));
    e.with_stack(0x40, |e, colours| {
        let colours = colours.addr();
        let (start, end, colour) = (colours, colours + 0x10, colours + 0x20);
        typed_call!(
            crate::extra_data::FAMILY,
            0x0041_4430,
            crate::extra_data::records::color_new(
                e,
                crate::word_as(start),
                crate::word_as(0.0f32.to_bits()),
                crate::word_as(1.0f32.to_bits()),
                crate::word_as(0.0f32.to_bits()),
                crate::word_as(1.0f32.to_bits())
            )
        );
        typed_call!(
            crate::extra_data::FAMILY,
            0x0041_4430,
            crate::extra_data::records::color_new(
                e,
                crate::word_as(end),
                crate::word_as(1.0f32.to_bits()),
                crate::word_as(0.0f32.to_bits()),
                crate::word_as(0.0f32.to_bits()),
                crate::word_as(1.0f32.to_bits())
            )
        );
        for word in 0..4 {
            let value = e.mem.u32(start + 4 * word);
            e.mem.set_u32(colour + 4 * word, value);
        }
        let spot = tile_at(e, base, 14);
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_4150,
            crate::dispatch::tile_graph::delete_children(e, crate::word_as(spot))
        );
        e.with_stack(8, |e, text| {
            in_place::empty_string(e, text.addr());
            for (low_table, high_table, target) in [
                (SPOT_TABLE_A_LOW, SPOT_TABLE_A_HIGH, SWEET_SPOT_WIDTH_A),
                (SPOT_TABLE_B_LOW, SPOT_TABLE_B_HIGH, SWEET_SPOT_WIDTH_B),
            ] {
                let level = e.mem.u32(base + LOCK_LEVEL);
                let low_setting = e.mem.u32(low_table + 4 * level);
                let low_at = setting_float(e, low_setting);
                let low_value = f64::from(e.mem.i32(low_at));
                let level = e.mem.u32(base + LOCK_LEVEL);
                let high_setting = e.mem.u32(high_table + 4 * level);
                let high_at = setting_float(e, high_setting);
                let level = e.mem.u32(base + LOCK_LEVEL);
                let low_setting = e.mem.u32(low_table + 4 * level);
                let low_at = setting_float(e, low_setting);
                let range = e.mem.i32(high_at).wrapping_sub(e.mem.i32(low_at));
                let width = x87_add(x87_mul(f64::from(range), x87_m32(share)), low_value);
                let width = ftol(e, width);
                e.set_global(target, width);
            }
            for (width, tile_index) in [(SWEET_SPOT_WIDTH_A, 4u32), (SWEET_SPOT_WIDTH_B, 7)] {
                let value: u32 = e.global(width);
                engine_core::typed_call!(crate::magic::FAMILY, 0x0040_6f60, crate::magic::methods::format_string(e, &args![text, INTEGER_FORMAT, value]); words text, INTEGER_FORMAT, value);
                let shown = e.mem.u32(text.addr());
                let tile = tile_at(e, base, tile_index);
                typed_call!(
                    crate::dispatch::FAMILY,
                    0x00a0_1350,
                    crate::dispatch::tile::set_string(
                        e,
                        crate::word_as(tile),
                        crate::word_as(0xfc4u32),
                        crate::word_as(shown),
                        1u8
                    )
                );
            }
            let radius = (e.global::<i32>(SWEET_SPOT_WIDTH_A) / 2)
                .wrapping_add(e.global::<i32>(SWEET_SPOT_WIDTH_B));
            e.mem.set_i32(base + SWEET_SPOT_RADIUS, radius);
            let spot = tile_at(e, base, 14);
            let width = tile_value(e, spot, 0xfb1);
            let generator = typed_call!(
                crate::forms::FAMILY,
                0x0047_6c00,
                crate::forms::methods::bgsdestructibleobjectform_initialize_globals(e)
            )
            .addr();
            let random = f64::from(engine_core::typed_call!(
                crate::scene::FAMILY,
                0x004d_ff60,
                crate::scene::unplaced_a_004::rng_unit(e, crate::word_as(generator))
            ));
            e.mem
                .set_u32(base + SWEET_SPOT, x87_store32(x87_mul(random, width)));
            let spot = tile_at(e, base, 14);
            let width = tile_value(e, spot, 0xfb1);
            let room = x87_store32(x87_sub(
                width,
                f64::from(e.mem.i32(base + SWEET_SPOT_RADIUS)),
            ));
            let radius_value = x87_store32(f64::from(e.mem.i32(base + SWEET_SPOT_RADIUS)));
            let place = quiet_field(e, base + SWEET_SPOT);
            let low = f64::from(typed_call!(
                crate::draw_f::FAMILY,
                0x0040_4010,
                crate::draw_f::helpers::float_max(
                    e,
                    crate::word_as(place),
                    crate::word_as(radius_value)
                )
            ));
            let place = float_min(x87_store32(low), x87_quiet_bits(room));
            e.mem.set_u32(base + SWEET_SPOT, x87_store32(place));
            let half = e.global::<i32>(SWEET_SPOT_WIDTH_A) / 2;
            let first = x87_sub(x87_m32(e.mem.u32(base + SWEET_SPOT)), f64::from(half));
            let mut start_value = ftol(e, first);
            let mut depth = 6i32;
            e.with_stack(0x30, |e, steps| {
                let steps = steps.addr();
                let (difference, scaled, sum) = (steps, steps + 0x10, steps + 0x20);
                for ring in 0..6u32 {
                    let menu_tile = e.mem.u32(base.wrapping_add(4));
                    let menu = typed_call!(
                        crate::sky::FAMILY,
                        0x0063_9b40,
                        crate::sky::precipitation::word_at_3c(e, crate::word_as(menu_tile))
                    );
                    let spot = tile_at(e, base, 14);
                    let made = engine_core::typed_call!(
                        crate::dispatch::FAMILY,
                        0x00a1_ddb0,
                        crate::dispatch::menu_archive::render_template(
                            e,
                            crate::word_as(menu),
                            crate::word_as(spot),
                            crate::word_as(SWEET_SPOT_TEMPLATE),
                            Ptr::new(0)
                        )
                    )
                    .addr();
                    typed_call!(
                        crate::dispatch::FAMILY,
                        0x0070_0320,
                        crate::dispatch::tile::set_int(
                            e,
                            crate::word_as(made),
                            crate::word_as(0xfaa_u32),
                            crate::word_as(ring + 0x11)
                        )
                    );
                    let offset = x87_sub(
                        x87_m32(e.mem.u32(base + SWEET_SPOT)),
                        f64::from(start_value),
                    );
                    let width = x87_store32(x87_add(offset, offset));
                    set_float(e, made, 0xfb1, x87_quiet_bits(width));
                    typed_call!(
                        crate::dispatch::FAMILY,
                        0x0070_0320,
                        crate::dispatch::tile::set_int(
                            e,
                            crate::word_as(made),
                            crate::word_as(0xfa1u32),
                            crate::word_as(super::bits(start_value))
                        )
                    );
                    typed_call!(
                        crate::dispatch::FAMILY,
                        0x0070_0320,
                        crate::dispatch::tile::set_int(
                            e,
                            crate::word_as(made),
                            crate::word_as(0xfadu32),
                            crate::word_as(super::bits(depth))
                        )
                    );
                    let factor: f64 = e.global(SPOT_COLOR_SCALE);
                    for (word, trait_id) in [0xfb2u32, 0xfb3, 0xfb4].into_iter().enumerate() {
                        let value = x87_store32(x87_mul(
                            x87_load32(e.mem.u32(colour + 4 * super::word(word))),
                            factor,
                        ));
                        set_float(e, made, trait_id as i32, x87_quiet_bits(value));
                    }
                    start_value = start_value.wrapping_sub(e.global::<i32>(SWEET_SPOT_WIDTH_B) / 5);
                    depth -= 1;
                    let steps_value: f64 = e.global(SPOT_STEPS);
                    let fraction = x87_store32(x87_div(f64::from(ring as i32 + 1), steps_value));
                    let first = typed_call!(
                        crate::forms::FAMILY,
                        0x0053_2ec0,
                        crate::forms::fallout_shared::subtract_four(
                            e,
                            crate::word_as(end),
                            crate::word_as(difference),
                            crate::word_as(start)
                        )
                    );
                    let second = e
                        .call(COLOR_SCALE, &args![first, scaled, x87_quiet_bits(fraction)])
                        .u32();
                    let third = typed_call!(
                        crate::forms::FAMILY,
                        0x0053_2e40,
                        crate::forms::fallout_shared::add_four(
                            e,
                            crate::word_as(start),
                            crate::word_as(sum),
                            crate::word_as(second)
                        )
                    );
                    for word in 0..4 {
                        let value = e.mem.u32(third + 4 * word);
                        e.mem.set_u32(colour + 4 * word, value);
                    }
                }
            });
            typed_call!(
                crate::magic::FAMILY,
                0x0040_37d0,
                crate::magic::lifecycle::destruct(e, crate::word_as(text))
            );
        });
    });
}

// Typed from 0078e7c0
/// The lock pick menu's 3D render (unnamed in the engine map; called by the interface): with a
/// lock model, starts the renderer's pass, sets the culling process up for the camera and the
/// interface's rendered texture, accumulates scene root 1 through the camera (or the scene's own
/// when there is none), renders it into the texture, and clears the culling target, the local
/// pointer and the culling process.
pub fn fn_0078e7c0(e: &mut Engine) {
    engine_core::native_draw::pass(e, engine_core::native_draw::Pass::Menu, render_menu_3d);
}

/// [`fn_0078e7c0`]'s draw.
fn render_menu_3d(e: &mut Engine) {
    if lock_model(e) == 0 {
        return;
    }
    // `0043c4b0` (in place): the default texture setting's word.
    let renderer = e.mem.u32(RENDERER_SETTING);
    typed_call!(
        crate::interface::FAMILY,
        0x0071_48c0,
        crate::interface::methods::interfacemanager_invoke_object_is_kind(
            e,
            crate::word_as(renderer),
            0u32,
            4u32
        )
    );
    let scene = typed_call!(
        crate::game_update::FAMILY,
        0x0045_c670,
        crate::game_update::readers::world_root(e)
    );
    let culling = typed_call!(
        crate::ai::FAMILY,
        0x008d_80e0,
        crate::ai::operations::dialogue_package_get_target_of_conversation(
            e,
            crate::word_as(scene)
        )
    )
    .addr();
    engine_core::typed_call!(
        crate::culling::FAMILY,
        0x00c4_f270,
        crate::culling::bscullingprocess::fn_00c4f270(
            e,
            crate::word_as(culling),
            crate::word_as(1u32)
        )
    );
    let camera = e.mem.u32(CAMERA);
    let fov = x87_quiet_bits(e.global::<u32>(RENDER_FOV));
    typed_call!(
        crate::interface::FAMILY,
        0x0070_9d50,
        crate::interface::interface_cpp_p3::fn_00709d50(
            e,
            crate::word_as(camera),
            crate::word_as(fov)
        )
    );
    let interface = in_place::manager(e);
    let texture = typed_call!(
        crate::interface::FAMILY,
        0x007f_d640,
        crate::interface::operations::ni_pointer_get_offset(e, crate::word_as(interface))
    );
    e.with_stack(4, |e, held| {
        // The texture pointer's constructor (`00633c90`, in place): the texture held, one
        // reference more.
        e.mem.set_u32(held.addr(), texture);
        if texture != 0 {
            let count = e.mem.u32(texture.wrapping_add(4));
            e.mem
                .set_u32(texture.wrapping_add(4), count.wrapping_add(1));
        }
        typed_call!(crate::scene::FAMILY, 0x004a_0fd0, crate::scene::frame::set_accumulator(e, crate::word_as(culling), crate::word_as(texture)));
        let source = if camera != 0 {
            camera
        } else {
            typed_call!(crate::multibound::FAMILY, 0x0066_29f0, crate::multibound::getters::multibound_of(e, crate::word_as(scene)))
        };
        let root = typed_call!(crate::multibound::FAMILY, 0x0045_0b80, crate::multibound::getters::shadow_scene_node(e, 1u32));
        engine_core::typed_call!(crate::shader::FAMILY, 0x00b6_bee0, crate::shader::shader_util::accumulate_scene(e, crate::word_as(source), crate::word_as(root), crate::word_as(culling)));
        typed_call!(crate::draw::FAMILY, 0x00b6_c0d0, crate::draw::drivers::scene_draw(e, crate::word_as(source), crate::word_as(texture)); words source, texture; unused 0u32);
        typed_call!(crate::scene::FAMILY, 0x004a_0fd0, crate::scene::frame::set_accumulator(e, crate::word_as(culling), engine_core::Ptr::new(0)));
        typed_call!(crate::scene::FAMILY, 0x0066_b0d0, crate::scene::helpers::pointer_assign(e, crate::word_as(held), engine_core::Ptr::new(0)));
        engine_core::typed_call!(crate::culling::FAMILY, 0x00c4_f2d0, crate::culling::bscullingprocess::fn_00c4f2d0(e,crate::word_as(culling)));
        typed_call!(crate::dispatch::FAMILY, 0x0045_cec0, crate::dispatch::refs::release_held(e, crate::word_as(held)));
    });
}

// Typed from 007908f0
/// `LockPickMenu::RotateLockpick` (Xbox PDB): takes the turn from the gamepad (its axis 7 outside
/// the dead zone, through the turn formula and the scale) or the mouse (axis 1 times the screen
/// width over the mouse scale), adds it to the pick's position (trait `iUT_X` of tile +0x68),
/// clamps it to `[0, width]` (trait 0xfb1 of tile +0x64), plays the turning sound when the pick
/// crossed a whole hundred (or started moving, 1 in 10 at random for a crossing), keeps the
/// position and the turn, moves the pick model, and sets the lock's maximum angle from the
/// distance to the sweet spot.
pub fn lock_pick_menu_rotate_lockpick(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    let scale = x87_quiet_bits(e.global::<u32>(CONTROLLER_SCALE));
    let turn = if typed_call!(
        crate::game_update::FAMILY,
        0x004b_71d0,
        crate::game_update::readers::platform_swap(e)
    ) {
        let device = controls_device(e);
        let mut axis = typed_call!(
            crate::game_update::FAMILY,
            0x00a2_3390,
            crate::game_update::controls::axis_value(
                e,
                crate::word_as(device),
                crate::word_as(0u32),
                7u32
            )
        );
        let magnitude = f64::from(typed_call!(
            crate::animation::FAMILY,
            0x0040_8820,
            crate::animation::bone::abs_of(e, crate::word_as(x87_store32(f64::from(axis))))
        ));
        // JIP LN NVSE's D04 seam (step 3.9): the operand's double.
        let dead_zone = if e.jip_patches() & engine_core::extend::jip_patches::INSTALLED != 0 {
            e.site(0x0079_0966, &[]).unwrap_or(DEAD_ZONE_718F0)
        } else {
            DEAD_ZONE_718F0
        };
        if magnitude <= e.global::<f64>(dead_zone) {
            axis = 0;
        }
        let ratio = x87_store32(x87_div(f64::from(axis), x87_m32(scale)));
        let other = quiet_global(e, TURN_FORMULA_ARG);
        let value = engine_core::typed_call!(
            crate::magic::FAMILY,
            0x0064_94b0,
            crate::magic::effect_processing::magicformulas_query_duration_term(
                e,
                crate::word_as(x87_quiet_bits(ratio)),
                crate::word_as(other)
            )
        );
        let factor: f64 = e.global(TURN_SCALE);
        x87_store32(x87_mul(value, factor))
    } else {
        let device = controls_device(e);
        let axis = e.call(CONTROL_MOUSE_AXIS, &args![device, 1u32]).i32();
        let axis = f64::from(axis);
        let width = engine_core::abi::RetVal::into_ret(engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0071_5d40,
            crate::interface::interface_manager::interface_manager_get_screen_width(e)
        ))
        .f64();
        let mouse = f64::from(typed_call!(
            crate::interface::FAMILY,
            0x0070_6e50,
            crate::interface::interface_cpp_p2::fn_00706e50(e)
        ));
        x87_store32(x87_mul(x87_div(width, mouse), axis))
    };
    let x_trait: u32 = e.global(USER_TRAIT_X);
    let pick_tile = tile_at(e, base, 15);
    let current = tile_value(e, pick_tile, x_trait);
    let mut position = x87_store32(x87_add(current, x87_m32(turn)));
    let x_trait: u32 = e.global(USER_TRAIT_X);
    let pick_tile = tile_at(e, base, 15);
    let current = tile_value(e, pick_tile, x_trait);
    let before = ftol(e, current) % 100;
    let after = ftol(e, x87_load32(position)) % 100;
    position = x87_store32(f64::from(typed_call!(
        crate::draw_f::FAMILY,
        0x0040_4010,
        crate::draw_f::helpers::float_max(
            e,
            crate::word_as(x87_quiet_bits(position)),
            crate::word_as(0.0f32.to_bits())
        )
    )));
    let width_tile = tile_at(e, base, 14);
    let width = x87_store32(tile_value(e, width_tile, 0xfb1));
    position = x87_store32(float_min(x87_quiet_bits(position), width));
    let zero: f64 = e.global(ZERO);
    let turn_value = x87_load32(turn);
    let crossed = (turn_value > zero && before > after) || (turn_value < zero && after > before);
    let mut played = false;
    if crossed {
        let generator = typed_call!(
            crate::forms::FAMILY,
            0x0047_6c00,
            crate::forms::methods::bgsdestructibleobjectform_initialize_globals(e)
        )
        .addr();
        if engine_core::typed_call!(crate::bs_core::FAMILY, 0x00aa_5230, crate::bs_core::bsrandom::bs_random_unsigned_int(e,crate::word_as(generator),crate::word_as(0xau32)); registers generator, 0xau32).u32() == 0 {
            play_sound(e, TURN_SOUND, 0x101);
            played = true;
        }
    }
    if !played && turn_value != zero && x87_load32(e.global::<u32>(LAST_TURN)) == zero {
        play_sound(e, TURN_SOUND, 0x101);
    }
    let x_trait: u32 = e.global(USER_TRAIT_X);
    let pick_tile = tile_at(e, base, 15);
    set_float(e, pick_tile, x_trait as i32, x87_quiet_bits(position));
    e.set_global(LAST_TURN, x87_quiet_bits(turn));
    typed_call!(
        super::FAMILY,
        0x0079_0df0,
        lock_pick_menu_rotate_lockpick_model(e, this, x87_quiet_bits(position))
    );
    let offset = x87_store32(x87_sub(
        x87_load32(position),
        x87_m32(e.mem.u32(base + SWEET_SPOT)),
    ));
    let distance = x87_store32(f64::from(typed_call!(
        crate::animation::FAMILY,
        0x0040_8820,
        crate::animation::bone::abs_of(e, crate::word_as(x87_quiet_bits(offset)))
    )));
    let radius = f64::from(e.mem.i32(base + SWEET_SPOT_RADIUS));
    if x87_load32(distance) < radius {
        inside_sweet_spot(e, base, distance);
    } else {
        outside_sweet_spot(e, base, distance);
    }
}

/// Copies traits 0xfb2 to 0xfb4 of `source` to the pick tile.
fn copy_colour(e: &mut Engine, base: u32, source: u32) {
    for trait_id in [0xfb2u32, 0xfb3, 0xfb4] {
        let value = x87_store32(tile_value(e, source, trait_id));
        let tile = tile_at(e, base, 15);
        set_float(e, tile, trait_id as i32, value);
    }
}

/// The list walk's step (`0057cbe0`, in place): the position's next node set, the old node's item
/// answered.
fn list_step(e: &mut Engine, position: u32) -> u32 {
    let node = e.mem.u32(position);
    let item = node.wrapping_add(8);
    let next = e.mem.u32(node);
    e.mem.set_u32(position, next);
    item
}

/// The sweet spot part of [`lock_pick_menu_rotate_lockpick`], inside the radius: the closest
/// child of the spot narrower than the distance sets the lock's limit from its colour, and the
/// pick tile takes the child's colour.
fn inside_sweet_spot(e: &mut Engine, base: u32, distance: u32) {
    e.with_stack(4, |e, iterator| {
        let spot = tile_at(e, base, 14);
        // `00559450` (in place): the list's head.
        let first = e.mem.u32(spot + 4);
        e.mem.set_u32(iterator.addr(), first);
        let spot = tile_at(e, base, 14);
        let mut best = x87_store32(tile_value(e, spot, 0xfb1));
        let mut best_tile = 0u32;
        while e.mem.u32(iterator.addr()) != 0 {
            let at = list_step(e, iterator.addr());
            let child = e.mem.u32(at);
            let scale: f64 = e.global(SPOT_SCALE);
            let half = x87_store32(x87_div(tile_value(e, child, 0xfb1), scale));
            if x87_load32(best) > x87_load32(half) && x87_load32(half) > x87_load32(distance) {
                best = x87_quiet_bits(half);
                best_tile = child;
            }
        }
        if best_tile == 0 {
            return;
        }
        let colour = tile_value(e, best_tile, 0xfaa);
        let offset: f64 = e.global(FAA_OFFSET);
        let scale: f64 = e.global(FAA_SCALE);
        let open: f64 = e.global(ANGLE_OFFSET_66808);
        let share = x87_div(x87_sub(colour, offset), scale);
        let limit = x87_mul(x87_sub(1.0, share), open);
        e.mem.set_u32(base + MAX_LOCK_ANGLE, x87_store32(limit));
        copy_colour(e, base, best_tile);
    });
}

/// The outside part of [`lock_pick_menu_rotate_lockpick`].
fn outside_sweet_spot(e: &mut Engine, base: u32, distance: u32) {
    let radius = f64::from(e.mem.i32(base + SWEET_SPOT_RADIUS));
    let reach = x87_add(radius, x87_m32(distance));
    let spot = tile_at(e, base, 14);
    let width = tile_value(e, spot, 0xfb1);
    let over = x87_sub(reach, width);
    let scale: f64 = e.global(SPOT_SCALE);
    let span = x87_mul(f64::from(e.mem.i32(base + SWEET_SPOT_RADIUS)), scale);
    let spot = tile_at(e, base, 14);
    let width = tile_value(e, spot, 0xfb1);
    let share = x87_store32(x87_div(over, x87_sub(span, width)));
    let factor: f64 = e.global(OUTSIDE_SCALE);
    let limit = x87_mul(x87_load32(share), factor);
    e.mem.set_u32(base + MAX_LOCK_ANGLE, x87_store32(limit));
    let spot = tile_at(e, base, 14);
    copy_colour(e, base, spot);
}

/// The state of one `DoIdle` call shared by its parts.
struct Idle {
    base: u32,
    /// The ticks since the last idle (`dt`).
    ticks: i32,
    /// The gamepad's turn input (1.0 without a gamepad), as float bits.
    input: u32,
    /// Whether the menu is the top menu.
    top: bool,
}

fn state_seconds(e: &Engine) -> u32 {
    quiet_global(e, STATE_SECONDS)
}

fn seconds_reached(e: &mut Engine, sequence: u32) -> bool {
    let end = f64::from(typed_call!(
        crate::forms::FAMILY,
        0x0050_8100,
        crate::forms::fields::read_f32_at_30(e, crate::word_as(sequence))
    ));
    let seconds = x87_load32(e.global::<u32>(STATE_SECONDS));
    // `TEST AH,1`: the state goes on unless the seconds are below the end (or a NaN).
    seconds >= end
}

// Typed from 0078eb50
/// `LockPickMenu::DoIdle` (Xbox PDB): constructs the looping sound static once, counts the
/// seconds spent in the current state (ticks over the ticks-per-second double, reset when the
/// state changed), keeps the tick and state, waits for the tutorial when it is showing, dims the
/// root when the menu is not on top, reads the gamepad's turn input, then runs the state
/// (`eLockState`): 0 and 1 play the lock and pick intros and go to 2; 2 shows the tutorial or
/// lets the player turn the pick and starts the turning (3) on input, turning the lock back
/// otherwise; 3 turns the lock up to the pick's limit, opens the lock at the end, or starts
/// bending the pick (4); 4 bends the pick, wears its health down and breaks it (5) when the
/// health runs out; 5 waits for the break animation (6); 6 puts a new pick in after a second or
/// ends (1 or 2); 7 closes the menu.
pub fn lock_pick_menu_do_idle(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    let guard: u32 = e.global(LOOP_SOUND_GUARD);
    if guard & 1 == 0 {
        e.set_global(LOOP_SOUND_GUARD, guard | 1);
        // `0041a250` (in place): the handle cleared (no sound, not assumed, state 0).
        e.mem.set_u32(LOOP_SOUND, 0xffff_ffff);
        e.mem.set_u8(LOOP_SOUND + 4, 0);
        e.mem.set_u32(LOOP_SOUND + 8, 0);
        typed_call!(
            crate::crt::FAMILY,
            0x00ec_658f,
            crate::crt::runtime::atexit(e, crate::word_as(LOOP_SOUND_EXIT))
        );
    }
    let class = e.vcall(base, 0x34, &args![]).u32();
    let top = (typed_call!(
        crate::interface::FAMILY,
        0x0070_2450,
        crate::interface::interface_cpp::interface_is_top_menu_id(e, crate::word_as(class))
    ) != 0);
    let mut ticks = 0i32;
    if e.mem.u32(base + PREV_IDLE_TICK) == 0 {
        e.set_global(STATE_SECONDS, 0.0f32.to_bits());
        e.set_global(LAST_STATE, 0u32);
    } else {
        // `00825c00` (in place): the tick source's word at +0x14.
        let now = e.mem.u32(TICK_SOURCE + 0x14);
        ticks = now.wrapping_sub(e.mem.u32(base + PREV_IDLE_TICK)) as i32;
        if e.global::<u32>(LAST_STATE) != e.mem.u32(base + LOCK_STATE) {
            e.set_global(STATE_SECONDS, 0.0f32.to_bits());
        } else {
            let per_second: f64 = e.global(TICKS_PER_SECOND);
            let seconds = x87_add(
                x87_div(f64::from(ticks), per_second),
                x87_m32(e.global::<u32>(STATE_SECONDS)),
            );
            e.set_global(STATE_SECONDS, x87_store32(seconds));
        }
    }
    let now = e.mem.u32(TICK_SOURCE + 0x14);
    e.mem.set_u32(base + PREV_IDLE_TICK, now);
    let state = e.mem.u32(base + LOCK_STATE);
    e.set_global(LAST_STATE, state);
    if e.mem.u8(base + SHOWING_TUTORIAL) != 0 {
        if top && tutorial_seen(e) {
            e.mem.set_u8(base + SHOWING_TUTORIAL, 0);
        } else {
            return;
        }
    }
    if !top {
        set_root_alpha(e);
    }
    let mut input = 1.0f32.to_bits();
    // The interface object is fetched and not used.
    in_place::manager(e);
    if typed_call!(
        crate::game_update::FAMILY,
        0x004b_71d0,
        crate::game_update::readers::platform_swap(e)
    ) {
        let device = controls_device(e);
        let mut axis = typed_call!(
            crate::game_update::FAMILY,
            0x00a2_3390,
            crate::game_update::controls::axis_value(
                e,
                crate::word_as(device),
                crate::word_as(0u32),
                9u32
            )
        );
        let magnitude = f64::from(typed_call!(
            crate::animation::FAMILY,
            0x0040_8820,
            crate::animation::bone::abs_of(e, crate::word_as(x87_store32(f64::from(axis))))
        ));
        // `TEST AH,0x41; JP`: a value at most the dead zone clears the axis.
        if magnitude <= e.global::<f64>(DEAD_ZONE_745F8) {
            axis = 0;
        }
        let scale: f64 = e.global(STICK_SCALE);
        input = x87_store32(x87_div(f64::from(axis.wrapping_neg()), scale));
    }
    let mut idle = Idle {
        base,
        ticks,
        input,
        top,
    };
    match e.mem.u32(base + LOCK_STATE) {
        0 => idle_intro(e, &idle),
        1 => idle_pick_intro(e, &idle),
        2 => idle_ready(e, &idle),
        3 => idle_turning(e, &mut idle),
        4 => idle_bending(e, &idle),
        5 => idle_breaking(e, &idle),
        6 => idle_new_pick(e, &idle),
        7 => idle_closing(e, &idle),
        _ => {}
    }
}

/// The dead zone double at `010745f8` is the exe's `DEAD_ZONE_745F8`.
const DEAD_ZONE_745F8: u32 = 0x0107_45f8;

/// Whether the lock pick tutorial (the message id) was seen.
fn tutorial_seen(e: &mut Engine) -> bool {
    let message = typed_call!(super::FAMILY, 0x0079_0290, fn_00790290(e));
    let interface = in_place::manager(e);
    engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0071_8840,
        crate::interface::menu_navigation::interfacemanager_get_tutorial_message_count(
            e,
            crate::word_as(interface + INTERFACE_MANAGER_TUTORIALS),
            crate::word_as(message)
        )
    )
}

/// Sets the interface root's trait 0xfa9 to the float at `01023cd8`.
fn set_root_alpha(e: &mut Engine) {
    let alpha = quiet_global(e, ENTER_ALPHA);
    let interface = in_place::manager(e);
    // `0045cd60` (in place): the manager's root tile at +0x28.
    let root = e.mem.u32(interface.wrapping_add(0x28));
    set_float(e, root, 0xfa9, alpha);
}

/// The lock picks left, shown in trait `iUT_Value` of tile +0x30.
fn picks_left(e: &mut Engine, base: u32) -> f64 {
    let value_trait: u32 = e.global(USER_TRAIT_VALUE);
    let tile = tile_at(e, base, 1);
    tile_value(e, tile, value_trait)
}

fn show_no_picks(e: &mut Engine) {
    let seconds = quiet_global(e, MESSAGE_SECONDS);
    let text = in_place::setting_text(e, NO_PICKS_TEXT);
    e.call(
        SHOW_MESSAGE,
        &args![text, 0u32, NO_PICKS_SOUND, 0u32, seconds, 0u32],
    );
}

fn update_data(e: &mut Engine, local: u32, value: u32, first: u32, second: u32) {
    typed_call!(
        crate::game_update::FAMILY,
        0x0043_d410,
        crate::game_update::frame::update_data_new(
            e,
            crate::word_as(local),
            crate::word_as(value),
            crate::word_as(first),
            crate::word_as(second)
        )
    );
}

/// State 0: the lock's and the pick's intro animations.
fn idle_intro(e: &mut Engine, idle: &Idle) {
    let base = idle.base;
    if e.mem.u32(base + INTRO_ANIM) == 0 || e.mem.u32(base + PICK_INTRO_ANIM) == 0 {
        return;
    }
    e.with_stack(0xc, |e, lock_data| {
        e.with_stack(0xc, |e, pick_data| {
            let seconds = state_seconds(e);
            update_data(e, lock_data.addr(), seconds, 1, 0);
            let seconds = state_seconds(e);
            update_data(e, pick_data.addr(), seconds, 1, 0);
            let child = lock_model_child(e, 0);
            typed_call!(
                crate::scene::FAMILY,
                0x00a5_9c60,
                crate::scene::walk::update(e, crate::word_as(child), crate::word_as(lock_data))
            );
            let zero: f64 = e.global(ZERO);
            let seconds = x87_load32(e.global::<u32>(STATE_SECONDS));
            let update_pick =
                seconds == zero || e.mem.u32(base + LOCK_TARGET) == 0 || picks_left(e, base) > zero;
            if update_pick {
                let child = lock_model_child(e, 1);
                typed_call!(
                    crate::scene::FAMILY,
                    0x00a5_9c60,
                    crate::scene::walk::update(e, crate::word_as(child), crate::word_as(pick_data))
                );
            }
            let seconds = x87_load32(e.global::<u32>(STATE_SECONDS));
            if seconds == zero && e.mem.u32(base + LOCK_TARGET) != 0 {
                if picks_left(e, base) <= zero {
                    show_no_picks(e);
                } else {
                    play_sound(e, BLOCKED_SOUND, 0x121);
                }
            }
        });
    });
    let intro = e.mem.u32(base + INTRO_ANIM);
    if !seconds_reached(e, intro) {
        return;
    }
    let child = lock_model_child(e, 0);
    let manager = e
        .call(GET_CONTROLLER, &args![child, CONTROLLER_MANAGER_TYPE])
        .u32();
    let model = lock_model(e);
    let first = typed_call!(
        crate::dispatch::FAMILY,
        0x0043_b4a0,
        crate::dispatch::scene::child(e, crate::word_as(model), 0u32)
    )
    .addr();
    let second = typed_call!(
        crate::dispatch::FAMILY,
        0x0043_b4a0,
        crate::dispatch::scene::child(e, crate::word_as(first), 0u32)
    )
    .addr();
    let keyhole = typed_call!(
        crate::dispatch::FAMILY,
        0x0043_b4a0,
        crate::dispatch::scene::child(e, crate::word_as(second), 2u32)
    )
    .addr();
    let point = typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_c490,
        crate::cell_refs::fields::modelloader_member_address_at_58(e, crate::word_as(keyhole))
    )
    .addr();
    e.with_stack(0xc, |e, copy| {
        for word in 0..3 {
            let value = e.mem.u32(point + 4 * word);
            e.mem.set_u32(copy.addr() + 4 * word, value);
        }
    });
    e.mem.set_u32(base + LOCK_STATE, 2);
    let intro = e.mem.u32(base + INTRO_ANIM);
    deactivate_sequence(e, manager, intro);
    let rotate = e.mem.u32(base + LOCK_ROTATE_ANIM);
    activate_sequence(e, manager, rotate);
    let pick_manager = e.mem.u32(base + PICK_ANIM_MANAGER);
    let pick_intro = e.mem.u32(base + PICK_INTRO_ANIM);
    deactivate_sequence(e, pick_manager, pick_intro);
    let pick_manager = e.mem.u32(base + PICK_ANIM_MANAGER);
    let bend = e.mem.u32(base + PICK_BEND_ANIM);
    activate_sequence(e, pick_manager, bend);
}

/// State 1: only the pick's intro animation.
fn idle_pick_intro(e: &mut Engine, idle: &Idle) {
    let base = idle.base;
    if e.mem.u32(base + PICK_INTRO_ANIM) == 0 {
        return;
    }
    e.with_stack(0xc, |e, data| {
        let seconds = state_seconds(e);
        update_data(e, data.addr(), seconds, 1, 0);
        let child = lock_model_child(e, 1);
        typed_call!(
            crate::scene::FAMILY,
            0x00a5_9c60,
            crate::scene::walk::update(e, crate::word_as(child), crate::word_as(data))
        );
    });
    let intro = e.mem.u32(base + PICK_INTRO_ANIM);
    if seconds_reached(e, intro) {
        e.mem.set_u32(base + LOCK_STATE, 2);
        let manager = e.mem.u32(base + PICK_ANIM_MANAGER);
        let intro = e.mem.u32(base + PICK_INTRO_ANIM);
        deactivate_sequence(e, manager, intro);
        let manager = e.mem.u32(base + PICK_ANIM_MANAGER);
        let bend = e.mem.u32(base + PICK_BEND_ANIM);
        activate_sequence(e, manager, bend);
    }
}

/// Plays the click sounds when the lock angle crossed the two click angles
/// from `before` to `after` in the direction `rising`.
fn click_sounds(e: &mut Engine, before: u32, after: u32, rising: bool) {
    for (angle, sound) in [
        (CLICK_ANGLE_A, CLICK_SOUND_A),
        (CLICK_ANGLE_B, CLICK_SOUND_B),
    ] {
        let mark: f64 = e.global(angle);
        let (before, after) = (x87_load32(before), x87_load32(after));
        let crossed = if rising {
            before < mark && after > mark
        } else {
            after < mark && before > mark
        };
        if crossed {
            play_sound(e, sound, 0x101);
        }
    }
}

/// State 2: the pick is ready.
fn idle_ready(e: &mut Engine, idle: &Idle) {
    let base = idle.base;
    if (typed_call!(
        crate::scripts::FAMILY,
        0x005d_4a40,
        crate::scripts::commands::fn_005d4a40(e)
    ) != 0)
        && !tutorial_seen(e)
    {
        let class = typed_call!(super::FAMILY, 0x0078_e080, fn_0078e080(e));
        let message = typed_call!(super::FAMILY, 0x0079_0290, fn_00790290(e));
        let interface = in_place::manager(e);
        let shown = u8::from(engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0071_8630,
            crate::interface::menu_navigation::tutorial_manager_show_message(
                e,
                crate::word_as(interface + INTERFACE_MANAGER_TUTORIALS),
                crate::word_as(message),
                crate::word_as(class),
                crate::word_as(0u32)
            )
        ));
        e.mem.set_u8(base + SHOWING_TUTORIAL, shown);
        return;
    }
    if !idle.top {
        return;
    }
    let zero: f64 = e.global(ZERO);
    let blocked = e.mem.u32(base + LOCK_TARGET) != 0
        && !matches!(
            picks_left(e, base).partial_cmp(&zero),
            Some(std::cmp::Ordering::Greater)
        );
    if !blocked {
        let start = if typed_call!(
            crate::game_update::FAMILY,
            0x004b_71d0,
            crate::game_update::readers::platform_swap(e)
        ) && x87_load32(idle.input) > zero
        {
            true
        } else if typed_call!(
            crate::game_update::FAMILY,
            0x004b_71d0,
            crate::game_update::readers::platform_swap(e)
        ) {
            false
        } else {
            typed_call!(
                super::FAMILY,
                0x0079_1540,
                fn_00791540(e, Ptr::new(base), 1)
            )
        };
        if start {
            play_sound(e, START_SOUND, 0x121);
            e.mem.set_u32(base + LOCK_STATE, 3);
        }
        typed_call!(
            super::FAMILY,
            0x0079_08f0,
            lock_pick_menu_rotate_lockpick(e, Ptr::new(base))
        );
    }
    if !matches!(
        x87_load32(e.mem.u32(base + LOCK_ANGLE)).partial_cmp(&zero),
        Some(std::cmp::Ordering::Greater)
    ) {
        return;
    }
    let before = quiet_field(e, base + LOCK_ANGLE);
    let per_second: f64 = e.global(TICKS_PER_SECOND);
    let turn = x87_div(f64::from(idle.ticks.wrapping_mul(0x5a)), per_second);
    let angle = x87_sub(x87_m32(e.mem.u32(base + LOCK_ANGLE)), turn);
    e.mem.set_u32(base + LOCK_ANGLE, x87_store32(angle));
    let angle = quiet_field(e, base + LOCK_ANGLE);
    let angle = f64::from(typed_call!(
        crate::draw_f::FAMILY,
        0x0040_4010,
        crate::draw_f::helpers::float_max(
            e,
            crate::word_as(angle),
            crate::word_as(0.0f32.to_bits())
        )
    ));
    e.mem.set_u32(base + LOCK_ANGLE, x87_store32(angle));
    typed_call!(
        super::FAMILY,
        0x0079_0f40,
        lock_pick_menu_rotate_lock(e, Ptr::new(base), 0.0f32.to_bits())
    );
    let after = e.mem.u32(base + LOCK_ANGLE);
    click_sounds(e, before, after, false);
}

/// The input test of states 3 and 4: whether the player keeps turning.
fn keeps_turning(e: &mut Engine, idle: &Idle) -> bool {
    if !idle.top {
        return false;
    }
    let zero: f64 = e.global(ZERO);
    if typed_call!(
        crate::game_update::FAMILY,
        0x004b_71d0,
        crate::game_update::readers::platform_swap(e)
    ) && x87_load32(idle.input) <= zero
    {
        return false;
    }
    if typed_call!(
        crate::game_update::FAMILY,
        0x004b_71d0,
        crate::game_update::readers::platform_swap(e)
    ) {
        return true;
    }
    typed_call!(
        super::FAMILY,
        0x0079_1540,
        fn_00791540(e, Ptr::new(idle.base), 0)
    )
}

/// State 3: the lock turns while the player turns it.
fn idle_turning(e: &mut Engine, idle: &mut Idle) {
    let base = idle.base;
    if e.mem.u8(base + FORCE_LOCK_SUCCESS) == 0 && !keeps_turning(e, idle) {
        let device = controls_device(e);
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00a2_5810,
            crate::dispatch::runtime_objects::clear(e, crate::word_as(device))
        );
        e.mem.set_u32(base + LOCK_STATE, 2);
        return;
    }
    let before = quiet_field(e, base + LOCK_ANGLE);
    if e.mem.u8(base + FORCE_LOCK_SUCCESS) != 0 {
        idle.input = 1.0f32.to_bits();
    }
    let angle = x87_load32(e.mem.u32(base + LOCK_ANGLE));
    let limit = x87_load32(e.mem.u32(base + MAX_LOCK_ANGLE));
    if limit >= angle {
        let per_second: f64 = e.global(TICKS_PER_SECOND);
        let turn = x87_div(
            x87_mul(
                f64::from(idle.ticks.wrapping_mul(0x5a)),
                x87_m32(idle.input),
            ),
            per_second,
        );
        let angle = x87_add(turn, x87_m32(e.mem.u32(base + LOCK_ANGLE)));
        e.mem.set_u32(base + LOCK_ANGLE, x87_store32(angle));
        let limit = quiet_field(e, base + MAX_LOCK_ANGLE);
        let angle = quiet_field(e, base + LOCK_ANGLE);
        let angle = float_min(angle, limit);
        e.mem.set_u32(base + LOCK_ANGLE, x87_store32(angle));
    }
    typed_call!(
        super::FAMILY,
        0x0079_0f40,
        lock_pick_menu_rotate_lock(e, Ptr::new(base), 0.0f32.to_bits())
    );
    if typed_call!(
        crate::game_update::FAMILY,
        0x004b_71d0,
        crate::game_update::readers::platform_swap(e)
    ) {
        let strength = quiet_global(e, RUMBLE_STRENGTH);
        let device = controls_device(e);
        engine_core::typed_call!(
            crate::bs_core::FAMILY,
            0x00a2_55b0,
            crate::bs_core::xcontrols::controls_rumble(
                e,
                crate::word_as(device),
                crate::word_as(strength),
                crate::word_as(0.0f32.to_bits()),
                crate::word_as(0xfau32),
                crate::word_as(0x7du32),
                crate::word_as(3u32),
                crate::word_as(1u32),
                crate::word_as(0u32)
            )
        );
    }
    let after = e.mem.u32(base + LOCK_ANGLE);
    click_sounds(e, before, after, true);
    let angle = x87_load32(e.mem.u32(base + LOCK_ANGLE));
    let limit = x87_load32(e.mem.u32(base + MAX_LOCK_ANGLE));
    if matches!(
        limit.partial_cmp(&angle),
        Some(std::cmp::Ordering::Greater) | None
    ) {
        return;
    }
    let open: f64 = e.global(ANGLE_OFFSET_66808);
    if angle >= open {
        if e.mem.u32(base + LOCK_TARGET) != 0 {
            open_lock(e, base);
        } else {
            let tile = tile_at(e, base, 11);
            typed_call!(
                crate::dispatch::FAMILY,
                0x00a0_1350,
                crate::dispatch::tile::set_string(
                    e,
                    crate::word_as(tile),
                    crate::word_as(0xfc4u32),
                    crate::word_as(UNLOCKED_TEXT),
                    1u8
                )
            );
            let tile = tile_at(e, base, 11);
            typed_call!(
                crate::dispatch::FAMILY,
                0x0070_0320,
                crate::dispatch::tile::set_int(
                    e,
                    crate::word_as(tile),
                    crate::word_as(0xfa3u32),
                    crate::word_as(1u32)
                )
            );
            if e.mem.u32(base + LOCK_TARGET) == 0 {
                let value_trait: u32 = e.global(USER_TRAIT_VALUE);
                let tile = tile_at(e, base, 1);
                typed_call!(
                    crate::dispatch::FAMILY,
                    0x0070_0320,
                    crate::dispatch::tile::set_int(
                        e,
                        crate::word_as(tile),
                        crate::word_as(value_trait),
                        crate::word_as(0u32)
                    )
                );
            }
            e.set_global(PICK_BROKE, 1u8);
            e.mem.set_u32(base + LOCK_STATE, 6);
        }
    } else {
        play_sound(e, BEND_SOUND, 0x101);
        e.with_stack(0xc, |e, handle| {
            let audio = e.mem.u32(AUDIO_OBJECT);
            let found = e
                .call(
                    GET_SOUND_HANDLE_BY_NAME,
                    &args![audio, handle, STRAIN_SOUND, 1u32],
                )
                .u32();
            // `00418900` (in place): the handle copied into the looping sound.
            let id = e.mem.u32(found);
            e.mem.set_u32(LOOP_SOUND, id);
            let assume = e.mem.u8(found + 4);
            e.mem.set_u8(LOOP_SOUND + 4, assume);
            let state = e.mem.u32(found + 8);
            e.mem.set_u32(LOOP_SOUND + 8, state);
        });
        engine_core::typed_call!(
            crate::bs_audio::FAMILY,
            0x00ad_8830,
            crate::bs_audio::handle::play(e, crate::word_as(LOOP_SOUND), crate::word_as(1u32))
        );
        e.mem.set_u32(base + LOCK_STATE, 4);
    }
    let device = controls_device(e);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a2_5810,
        crate::dispatch::runtime_objects::clear(e, crate::word_as(device))
    );
}

/// The unlocking of state 3 with a target.
fn open_lock(e: &mut Engine, base: u32) {
    typed_call!(
        crate::forms::FAMILY,
        0x004d_5c60,
        crate::forms::operations::misc_stat_manager_increment(e, crate::word_as(4u32))
    );
    let target = e.mem.u32(base + LOCK_TARGET);
    let lock = typed_call!(
        crate::cell_refs::FAMILY,
        0x0056_9160,
        crate::cell_refs::components::tes_object_refr_get_lock(e, crate::word_as(target))
    );
    if e.mem.u32(lock + 0x10) == 0 {
        let level = e.mem.u32(base + LOCK_LEVEL);
        let experience = (engine_core::typed_call!(
            crate::forms::FAMILY,
            0x006705b0,
            crate::forms::forms_016::experience_points_get_experience_points(
                e,
                crate::word_as(3u32),
                crate::word_as(level)
            )
        )) as u32;
        let player = e.global::<u32>(PLAYER);
        e.vcall(player, PLAYER_SLOT_REWARD_XP, &args![experience]);
        let target = e.mem.u32(base + LOCK_TARGET);
        let lock = typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_9160,
            crate::cell_refs::components::tes_object_refr_get_lock(e, crate::word_as(target))
        );
        let count = e.mem.u32(lock + 0x10).wrapping_add(1);
        e.mem.set_u32(lock + 0x10, count);
        let target = e.mem.u32(base + LOCK_TARGET);
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0057_89b0,
            crate::cell_refs::operations::tes_object_refr_add_lock_change(
                e,
                crate::word_as(target)
            )
        );
    }
    let target = e.mem.u32(base + LOCK_TARGET);
    if typed_call!(
        crate::cell_refs::FAMILY,
        0x0056_7790,
        crate::cell_refs::refr_ownership::owner(e, crate::word_as(target))
    ) != 0
    {
        let target = e.mem.u32(base + LOCK_TARGET);
        let owner = typed_call!(
            crate::cell_refs::FAMILY,
            0x0056_7790,
            crate::cell_refs::refr_ownership::owner(e, crate::word_as(target))
        );
        let actor = if e.mem.u8(owner.wrapping_add(4)) == 8 {
            typed_call!(
                crate::ai::FAMILY,
                0x0097_0b30,
                crate::ai::process_lists::pick_actor_in_faction(
                    e,
                    crate::word_as(PROCESS_LISTS),
                    crate::word_as(owner),
                    1u8,
                    1u8
                )
            )
        } else {
            typed_call!(
                crate::ai::FAMILY,
                0x0097_0a20,
                crate::ai::process_lists::get_actor_ref_in_high(
                    e,
                    crate::word_as(PROCESS_LISTS),
                    crate::word_as(owner),
                    1u32
                )
            )
        };
        if actor != 0 {
            let player = e.global::<u32>(PLAYER);
            typed_call!(
                crate::ai::FAMILY,
                0x0091_5d20,
                crate::ai::fields::middle_high_process_set_want_weapon_drawn(
                    e,
                    crate::word_as(player),
                    1u8
                )
            );
            let player = e.global::<u32>(PLAYER);
            typed_call!(
                crate::ai::FAMILY,
                0x008b_fa40,
                crate::ai::actor_p7::steal_alarm(
                    e,
                    crate::word_as(player),
                    crate::word_as(actor),
                    0u32,
                    0u32,
                    0u32,
                    crate::word_as(owner)
                )
            );
        } else {
            let mut karma = false;
            if owner != 0 && e.mem.u8(owner.wrapping_add(4)) == 8 {
                if !typed_call!(
                    crate::forms::FAMILY,
                    0x0047_d7c0,
                    crate::forms::actor_base_data::faction_flag_2(e, crate::word_as(owner))
                ) {
                    karma = true;
                }
            } else if owner != 0 {
                let value = e.vcall(owner + 0x100, 0xc, &args![0x17u32]).f64();
                let alignment = e
                    .call(ALIGNMENT_FOR_KARMA, &args![x87_store32(value)])
                    .u32();
                if alignment != 2 && alignment != 4 {
                    karma = true;
                }
            }
            if karma {
                let amount_at = setting_float(e, KARMA_SETTING);
                let amount = ftol(e, x87_load32(e.mem.u32(amount_at)));
                let player = e.global::<u32>(PLAYER);
                engine_core::typed_call!(
                    crate::ai::FAMILY,
                    0x0094_fd30,
                    crate::ai::player_character_p2::player_character_reward_karma(
                        e,
                        crate::word_as(player),
                        crate::word_as(super::bits(amount))
                    )
                );
            }
        }
    }
    play_sound(e, UNLOCK_SOUND, 0x101);
    let target = e.mem.u32(base + LOCK_TARGET);
    // The seam at this call (`0x0078F8E5`, ADR-0016): the script extender's OnLockPickSuccess.
    e.site(0x0078_f8e5, &[target]);
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0056_92a0,
        crate::cell_refs::operations::tes_object_refr_un_lock(e, crate::word_as(target))
    );
    let target = e.mem.u32(base + LOCK_TARGET);
    if e.mem.u8(target.wrapping_add(4)) == 0x1c {
        let player = e.global::<u32>(PLAYER);
        e.mem.set_u8(player + 0x20c, 1);
    }
    let target = e.mem.u32(base + LOCK_TARGET);
    // `007a_f430` (in place): the word at +0x20.
    if e.mem.u32(target.wrapping_add(0x20)) != 0 {
        let target = e.mem.u32(base + LOCK_TARGET);
        let linked = e.mem.u32(target.wrapping_add(0x20));
        if e.mem.u8(linked.wrapping_add(4)) == 0x1b {
            typed_call!(crate::interface::FAMILY, 0x0075_b6e0, crate::interface::methods::containermenu_set_flag_holder(e, 1u8); words 1u32);
        }
    }
    let player = e.global::<u32>(PLAYER);
    let target = e.mem.u32(base + LOCK_TARGET);
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0057_3170,
        crate::cell_refs::object_refr_p4::tes_object_refr_activate(
            e,
            crate::word_as(target),
            crate::word_as(player),
            crate::word_as(0u32),
            crate::word_as(0u32),
            crate::word_as(1u32)
        )
    );
    let target = e.mem.u32(base + LOCK_TARGET);
    if e.mem.u8(target.wrapping_add(4)) == 0x1c {
        let player = e.global::<u32>(PLAYER);
        e.mem.set_u8(player + 0x20c, 0);
    }
    typed_call!(super::FAMILY, 0x0078_e0d0, fn_0078e0d0(e));
}

/// State 4: the pick bends while the player keeps turning.
fn idle_bending(e: &mut Engine, idle: &Idle) {
    let base = idle.base;
    if !bending_input(e, idle) {
        engine_core::typed_call!(
            crate::bs_audio::FAMILY,
            0x00ad_8da0,
            crate::bs_audio::handle::fade_out_and_release(
                e,
                crate::word_as(LOOP_SOUND),
                crate::word_as(0x1f4u32)
            )
        );
        let device = controls_device(e);
        engine_core::typed_call!(
            crate::dispatch::FAMILY,
            0x00a2_5810,
            crate::dispatch::runtime_objects::clear(e, crate::word_as(device))
        );
        e.mem.set_u32(base + LOCK_STATE, 2);
        return;
    }
    e.with_stack(0xc, |e, data| {
        update_data(e, data.addr(), 0.0f32.to_bits(), 1, 0);
        let per_second: f64 = e.global(TICKS_PER_SECOND);
        let seconds = x87_store32(x87_div(f64::from(idle.ticks), per_second));
        let zero: f64 = e.global(ZERO);
        let health_at = setting_float(e, HEALTH_SETTING);
        if x87_load32(e.mem.u32(health_at)) != zero {
            let health_at = setting_float(e, HEALTH_SETTING);
            let wear = x87_div(x87_load32(seconds), x87_m32(e.mem.u32(health_at)));
            let health = x87_sub(x87_m32(e.mem.u32(base + PICK_HEALTH)), wear);
            e.mem.set_u32(base + PICK_HEALTH, x87_store32(health));
        }
        let health = quiet_field(e, base + PICK_HEALTH);
        let health = f64::from(typed_call!(
            crate::draw_f::FAMILY,
            0x0040_4010,
            crate::draw_f::helpers::float_max(
                e,
                crate::word_as(health),
                crate::word_as(0.0f32.to_bits())
            )
        ));
        e.mem.set_u32(base + PICK_HEALTH, x87_store32(health));
        let sign = f64::from(e.global::<i32>(SHAKE_SIGN));
        let factor: f64 = e.global(SHAKE_ANGLE);
        let shake = x87_store32(x87_mul(sign, factor));
        typed_call!(
            super::FAMILY,
            0x0079_0f40,
            lock_pick_menu_rotate_lock(e, Ptr::new(base), x87_quiet_bits(shake))
        );
        if typed_call!(
            crate::game_update::FAMILY,
            0x004b_71d0,
            crate::game_update::readers::platform_swap(e)
        ) {
            let strength = quiet_global(e, BEND_RUMBLE);
            let device = controls_device(e);
            engine_core::typed_call!(
                crate::bs_core::FAMILY,
                0x00a2_55b0,
                crate::bs_core::xcontrols::controls_rumble(
                    e,
                    crate::word_as(device),
                    crate::word_as(strength),
                    crate::word_as(0.0f32.to_bits()),
                    crate::word_as(0xfau32),
                    crate::word_as(0u32),
                    crate::word_as(0u32),
                    crate::word_as(0u32),
                    crate::word_as(0u32)
                )
            );
        }
        if e.mem.u32(base + PICK_BEND_ANIM) != 0 {
            let bend = e.mem.u32(base + PICK_BEND_ANIM);
            let begin = f64::from(typed_call!(
                crate::interface::FAMILY,
                0x0075_9450,
                crate::interface::fields::computersmenu_read_f32_at_2c(e, crate::word_as(bend))
            ));
            let worn = x87_sub(1.0, x87_load32(e.mem.u32(base + PICK_HEALTH)));
            let end = f64::from(typed_call!(
                crate::forms::FAMILY,
                0x0050_8100,
                crate::forms::fields::read_f32_at_30(e, crate::word_as(bend))
            ));
            let begin_again = f64::from(typed_call!(
                crate::interface::FAMILY,
                0x0075_9450,
                crate::interface::fields::computersmenu_read_f32_at_2c(e, crate::word_as(bend))
            ));
            let phase = x87_store32(x87_add(x87_mul(x87_sub(end, begin_again), worn), begin));
            typed_call!(
                crate::animation::FAMILY,
                0x00a3_28b0,
                crate::animation::sequence_update::set_phase(
                    e,
                    crate::word_as(bend),
                    crate::word_as(x87_quiet_bits(phase)),
                    0u8
                )
            );
            let model = lock_model(e);
            typed_call!(
                crate::scene::FAMILY,
                0x00a5_9c60,
                crate::scene::walk::update(e, crate::word_as(model), crate::word_as(data))
            );
        }
    });
    let x_trait: u32 = e.global(USER_TRAIT_X);
    let tile = tile_at(e, base, 15);
    let x = tile_value(e, tile, x_trait);
    let factor: f64 = e.global(SHAKE_TURN);
    let turn = x87_mul(f64::from(e.global::<i32>(SHAKE_SIGN)), factor);
    let angle = x87_store32(x87_add(x, turn));
    typed_call!(
        super::FAMILY,
        0x0079_0df0,
        lock_pick_menu_rotate_lockpick_model(e, Ptr::new(base), x87_quiet_bits(angle))
    );
    let sign = e.global::<i32>(SHAKE_SIGN).wrapping_neg();
    e.set_global(SHAKE_SIGN, sign);
    let factor: f64 = e.global(HEALTH_PERCENT);
    let percent = x87_store32(x87_mul(x87_load32(e.mem.u32(base + PICK_HEALTH)), factor));
    let rounded = e
        .call(
            POINT_PERCENT_4BD510,
            &args![x87_quiet_bits(percent), 1.0f32.to_bits()],
        )
        .f64();
    let rounded = ftol(e, rounded);
    e.with_stack(0x20, |e, text| {
        e.call(
            PRINT_FORMATTED,
            &args![text, 0x20u32, HEALTH_FORMAT, rounded as u32, HEALTH_SUFFIX],
        );
        let tile = tile_at(e, base, 12);
        typed_call!(
            crate::dispatch::FAMILY,
            0x00a0_1350,
            crate::dispatch::tile::set_string(
                e,
                crate::word_as(tile),
                crate::word_as(0xfc4u32),
                crate::word_as(text),
                1u8
            )
        );
    });
    let zero: f64 = e.global(ZERO);
    if !matches!(
        x87_load32(e.mem.u32(base + PICK_HEALTH)).partial_cmp(&zero),
        Some(std::cmp::Ordering::Greater) | None
    ) {
        return;
    }
    engine_core::typed_call!(
        crate::bs_audio::FAMILY,
        0x00ad_8da0,
        crate::bs_audio::handle::fade_out_and_release(
            e,
            crate::word_as(LOOP_SOUND),
            crate::word_as(0x64u32)
        )
    );
    play_sound(e, BREAK_SOUND, 0x101);
    // The seam at the sound handle's (empty) release (`0x0078FE24`, ADR-0016): the script
    // extender's OnLockPickBroken, for the menu's target.
    let target = e.mem.u32(base + LOCK_TARGET);
    e.site(0x0078_fe24, &[target]);
    if e.mem.u32(base + LOCK_TARGET) != 0 {
        let item: u32 = e.global(LOCKPICK_ITEM);
        let player = e.global::<u32>(PLAYER);
        e.vcall(
            player,
            PLAYER_SLOT_REMOVE_ITEM,
            &args![item, 0u32, 1u32, 0u32, 0u32, 0u32, 0u32, 0u32, 1u32, 0u32],
        );
    }
    let value_trait: u32 = e.global(USER_TRAIT_VALUE);
    let tile = tile_at(e, base, 1);
    let count = tile_value(e, tile, value_trait);
    let one: f64 = e.global(ONE);
    let count = x87_store32(x87_sub(count, one));
    let value_trait: u32 = e.global(USER_TRAIT_VALUE);
    let tile = tile_at(e, base, 1);
    set_float(e, tile, value_trait as i32, x87_quiet_bits(count));
    let manager = e.mem.u32(base + PICK_ANIM_MANAGER);
    let bend = e.mem.u32(base + PICK_BEND_ANIM);
    deactivate_sequence(e, manager, bend);
    let manager = e.mem.u32(base + PICK_ANIM_MANAGER);
    let broken = e.mem.u32(base + PICK_BREAK_ANIM);
    activate_sequence(e, manager, broken);
    let device = controls_device(e);
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a2_5810,
        crate::dispatch::runtime_objects::clear(e, crate::word_as(device))
    );
    e.mem.set_u32(base + LOCK_STATE, 5);
}

/// The input test of state 4 (the interface object is fetched twice, as the code does).
fn bending_input(e: &mut Engine, idle: &Idle) -> bool {
    if !idle.top {
        return false;
    }
    in_place::manager(e);
    let zero: f64 = e.global(ZERO);
    if typed_call!(
        crate::game_update::FAMILY,
        0x004b_71d0,
        crate::game_update::readers::platform_swap(e)
    ) && x87_load32(idle.input) <= zero
    {
        return false;
    }
    in_place::manager(e);
    if typed_call!(
        crate::game_update::FAMILY,
        0x004b_71d0,
        crate::game_update::readers::platform_swap(e)
    ) {
        return true;
    }
    typed_call!(
        super::FAMILY,
        0x0079_1540,
        fn_00791540(e, Ptr::new(idle.base), 0)
    )
}

/// State 5: the pick's break animation.
fn idle_breaking(e: &mut Engine, idle: &Idle) {
    let base = idle.base;
    if e.mem.u32(base + PICK_BREAK_ANIM) == 0 || !idle.top {
        return;
    }
    e.with_stack(0xc, |e, data| {
        let seconds = state_seconds(e);
        update_data(e, data.addr(), seconds, 1, 0);
        let child = lock_model_child(e, 1);
        typed_call!(
            crate::scene::FAMILY,
            0x00a5_9c60,
            crate::scene::walk::update(e, crate::word_as(child), crate::word_as(data))
        );
    });
    let broken = e.mem.u32(base + PICK_BREAK_ANIM);
    if seconds_reached(e, broken) {
        e.mem.set_u32(base + LOCK_STATE, 6);
    }
}

/// State 6: a new pick after a second.
fn idle_new_pick(e: &mut Engine, idle: &Idle) {
    let base = idle.base;
    let one: f64 = e.global(ONE);
    let seconds = x87_load32(e.global::<u32>(STATE_SECONDS));
    if matches!(
        seconds.partial_cmp(&one),
        Some(std::cmp::Ordering::Less) | None
    ) || !idle.top
    {
        return;
    }
    let tile = tile_at(e, base, 11);
    typed_call!(
        crate::dispatch::FAMILY,
        0x0070_0320,
        crate::dispatch::tile::set_int(
            e,
            crate::word_as(tile),
            crate::word_as(0xfa3u32),
            crate::word_as(0u32)
        )
    );
    let tile = tile_at(e, base, 12);
    typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_1350,
        crate::dispatch::tile::set_string(
            e,
            crate::word_as(tile),
            crate::word_as(0xfc4u32),
            crate::word_as(TEXT_74418),
            1u8
        )
    );
    let scale_at = setting_float(e, SKILL_SCALE_SETTING);
    let health = x87_add(
        x87_mul(
            x87_load32(e.mem.u32(base + LOCKPICK_SKILL_FLOAT)),
            x87_m32(e.mem.u32(scale_at)),
        ),
        1.0,
    );
    e.mem.set_u32(base + PICK_HEALTH, x87_store32(health));
    e.mem.set_u32(base + LOCK_ANGLE, 0.0f32.to_bits());
    typed_call!(
        super::FAMILY,
        0x0079_0f40,
        lock_pick_menu_rotate_lock(e, Ptr::new(base), 0.0f32.to_bits())
    );
    let tile = tile_at(e, base, 14);
    let width = tile_value(e, tile, 0xfb1);
    let scale: f64 = e.global(SPOT_SCALE);
    let middle = x87_store32(x87_div(width, scale));
    let x_trait: u32 = e.global(USER_TRAIT_X);
    let tile = tile_at(e, base, 15);
    set_float(e, tile, x_trait as i32, x87_quiet_bits(middle));
    let child = lock_model_child(e, 1);
    typed_call!(
        crate::animation::FAMILY,
        0x0044_0460,
        crate::animation::bone::set_translate(
            e,
            crate::word_as(child),
            crate::word_as(base + PICK_TRANSLATE)
        )
    );
    let child = lock_model_child(e, 1);
    engine_core::typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_fa80,
        crate::cell_refs::reference_lifecycle::modelloader_initialize_count(
            e,
            crate::word_as(child),
            crate::word_as(base + PICK_ROTATE)
        )
    );
    let manager = e.mem.u32(base + PICK_ANIM_MANAGER);
    typed_call!(
        crate::animation::FAMILY,
        0x0048_fef0,
        crate::animation::anim_object::deactivate_all(
            e,
            crate::word_as(manager),
            crate::word_as(0.0f32.to_bits())
        )
    );
    let manager = e.mem.u32(base + PICK_ANIM_MANAGER);
    let intro = e.mem.u32(base + PICK_INTRO_ANIM);
    activate_sequence(e, manager, intro);
    if e.global::<u8>(PICK_BROKE) != 0 {
        typed_call!(
            super::FAMILY,
            0x0079_1000,
            lock_pick_menu_create_sweet_spot(e, Ptr::new(base))
        );
        e.set_global(PICK_BROKE, 0u8);
    }
    let zero: f64 = e.global(ZERO);
    if e.mem.u32(base + LOCK_TARGET) != 0 && picks_left(e, base) == zero {
        show_no_picks(e);
        let tile = tile_at(e, base, 11);
        typed_call!(
            crate::dispatch::FAMILY,
            0x0070_0320,
            crate::dispatch::tile::set_int(
                e,
                crate::word_as(tile),
                crate::word_as(0xfa3u32),
                crate::word_as(0u32)
            )
        );
        e.with_stack(0xc, |e, data| {
            update_data(e, data.addr(), 0.0f32.to_bits(), 1, 0);
            let child = lock_model_child(e, 1);
            typed_call!(
                crate::scene::FAMILY,
                0x00a5_9c60,
                crate::scene::walk::update(e, crate::word_as(child), crate::word_as(data))
            );
        });
        e.mem.set_u32(base + LOCK_STATE, 2);
    } else {
        e.mem.set_u32(base + LOCK_STATE, 1);
    }
}

/// State 7: closing.
fn idle_closing(e: &mut Engine, idle: &Idle) {
    let base = idle.base;
    // `0059bb30` (in place): the menu's state word at +0x24.
    if e.mem.u32(base + 0x24) == 2 {
        return;
    }
    set_root_alpha(e);
    let interface = in_place::manager(e);
    typed_call!(crate::interface::FAMILY, 0x0071_8930, crate::interface::operations::interfacemanager_invoke_object(e, crate::word_as(interface), 1u8); words interface, 1u32);
    // `00726070` (in place): the menu's tile at +4.
    let tile = e.mem.u32(base.wrapping_add(4));
    typed_call!(
        crate::dispatch::FAMILY,
        0x0070_0320,
        crate::dispatch::tile::set_int(
            e,
            crate::word_as(tile),
            crate::word_as(0x1772u32),
            crate::word_as(1u32)
        )
    );
    engine_core::typed_call!(
        crate::dispatch::FAMILY,
        0x00a1_d910,
        crate::dispatch::menu_archive::start_fade_out(e, crate::word_as(base))
    );
}

/// Plays a sound by name the way the exe does; the handle's empty destructor is done in place.
fn play_sound(e: &mut Engine, name: u32, flags: u32) {
    e.with_stack(0xc, |e, handle| {
        let audio = e.mem.u32(AUDIO_OBJECT);
        let found = e
            .call(GET_SOUND_HANDLE_BY_NAME, &args![audio, handle, name, flags])
            .u32();
        engine_core::typed_call!(
            crate::bs_audio::FAMILY,
            0x00ad_8830,
            crate::bs_audio::handle::play(e, crate::word_as(found), crate::word_as(0u32))
        );
    });
}

/// This unit's native functions, by exe address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0078_d930, lock_pick_menu_lock_pick_menu(Ptr) -> Ptr),
        entry!(0x0078_db00, lock_pick_menu_create(u32, u32, u32) -> u32),
        entry!(0x0078_da90, lock_pick_menu_get_class(Ptr) -> u32),
        entry!(0x0078_daa0, lock_pick_menu_attach_tile_by_id(Ptr, i32, u32)),
        entry!(
            0x0078_dad0,
            lock_pick_menu_scalar_deleting_destructor(Ptr, u32) -> Ptr
        ),
        entry!(0x0078_e080, fn_0078e080() -> u32),
        entry!(0x0078_e090, fn_0078e090(Ptr) -> bool),
        entry!(0x0078_e0d0, fn_0078e0d0()),
        entry!(0x0078_e0f0, fn_0078e0f0(Ptr)),
        entry!(0x0078_e1c0, lock_pick_menu_prepare_3d_elements(Ptr)),
        entry!(0x0078_e7c0, fn_0078e7c0()),
        entry!(0x0078_eb50, lock_pick_menu_do_idle(Ptr)),
        entry!(0x0078_e900, lock_pick_menu_create_3d_camera(Ptr) -> u32),
        entry!(0x0079_0290, fn_00790290() -> u32),
        entry!(0x0079_02b0, lock_pick_menu_do_enter(Ptr, u32, u32)),
        entry!(0x0079_02f0, lock_pick_menu_do_leave(Ptr, u32, u32)),
        entry!(0x0079_0330, lock_pick_menu_do_click(Ptr, u32, u32)),
        entry!(0x0079_08f0, lock_pick_menu_rotate_lockpick(Ptr)),
        entry!(0x0079_0df0, lock_pick_menu_rotate_lockpick_model(Ptr, u32)),
        entry!(0x0079_0f40, lock_pick_menu_rotate_lock(Ptr, u32)),
        entry!(0x0079_1000, lock_pick_menu_create_sweet_spot(Ptr)),
        entry!(0x0079_1540, fn_00791540(Ptr, u32) -> bool),
    ]
}
