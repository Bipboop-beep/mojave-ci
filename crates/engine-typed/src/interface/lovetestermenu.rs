use engine_core::abi::TailWords;
use engine_core::prelude::*;
#[allow(unused_imports)]
use engine_core::{args, entry, layout, typed_call, AbiFn};

/// The `LoveTesterMenu` instance (`LoveTesterMenu *`, `011da2c8`).
const MENU_INSTANCE: u32 = 0x011d_a2c8;
/// The machine's camera (`NiPointer<NiCamera>`, `011da2f4`).
const CAMERA_POINTER: u32 = 0x011d_a2f4;
/// The player (`PlayerCharacter *`, `011dea3c`).
const PLAYER: u32 = 0x011d_ea3c;
/// The direction of the last page turn (a byte, `011a039c`: 1 forward), which is also the
/// start of the table of forward page sequence names (a word per state, `011a039c`); the
/// backward names are at `011a03c0`.
const TURN_FORWARD: u32 = 0x011a_039c;
const BACKWARD_SEQUENCES: u32 = 0x011a_03c0;
/// The menu's class id, `0x432`.
const MENU_ID: u32 = 0x432;

/// `"Data\Menus\CharGen\love_tester_menu.xml"`.
const MENU_FILE: u32 = 0x0107_46dc;
/// `"MENUS:  Special book menu creation failed..."` (the report format, with the index).
const CREATE_FAILED_MESSAGE: u32 = 0x0107_4698;
/// The two machine models (`"Meshes\architecture\Goodsprings\NV_VitoM..."`).
const DYNAMIC_MODEL: u32 = 0x0107_4750;
const CABINET_MODEL: u32 = 0x0107_4708;
/// `"Surgery3DCamera"`.
const CAMERA_NAME: u32 = 0x0107_0c70;
/// Sounds (`BSAudio::GetSoundHandleByName` names): page turn, finish, refused, value up,
/// value down, choice.
const SOUND_PAGE_TURN: u32 = 0x0107_4ba0;
const SOUND_FINISH: u32 = 0x0107_47f4;
const SOUND_REFUSED: u32 = 0x0107_47e0;
const SOUND_VALUE_UP: u32 = 0x0107_47ac;
const SOUND_VALUE_DOWN: u32 = 0x0107_47c4;
const SOUND_CHOICE: u32 = 0x0107_4798;

/// Callees outside this unit, by address (`thiscall` unless noted).
const GLOBAL_004B7210: u32 = 0x004b_7210;
const OBJECT_00586150: u32 = 0x0058_6150;
const TILE_READ_FILE: u32 = 0x00a0_1b00;
const TILE_GET_MENU: u32 = 0x00a0_3c90;
const TILE_GET_MENU_BY_CLASS: u32 = 0x00a0_9030;
const MENU_SET_MENU_TILE: u32 = 0x00a1_dc70;
const MENU_PREP_FOR_VISIBILITY: u32 = 0x00a1_dc20;
const MENU_START_FADE_OUT: u32 = 0x00a1_d910;
const REPORT_005B5E40: u32 = 0x005b_5e40;
const EMERGENCY_CLOSE_ALL_MENUS: u32 = 0x0070_37e0;
const INIT_MACHINE: u32 = 0x0079_28e0;
const POINTER_ASSIGN: u32 = 0x0066_b0d0;
const POINTER_CONSTRUCTOR: u32 = 0x0063_3c90;
const POINTER_DESTRUCTOR: u32 = 0x0045_cec0;
const SCRIPT_005CFCB0: u32 = 0x005c_fcb0;
const MODEL_LOADER: u32 = 0x011c_3b3c;
const RELEASE_MODEL_FILE_0045A5E0: u32 = 0x0045_a5e0;
const SCENE_GRAPH_00450B80: u32 = 0x0045_0b80;
const SCENE_RESET_004DEF90: u32 = 0x004d_ef90;
const SHADOW_SCENE_RESET_00B5D180: u32 = 0x00b5_d180;
const ARRAY_ELEMENT: u32 = 0x006a_7ad0;
const ARRAY_CLEAR: u32 = 0x0084_54f0;
const FREE: u32 = 0x0040_1030;
const TILE_SET_00700320: u32 = 0x0070_0320;
const IS_TOP_MENU_ID: u32 = 0x0070_2450;
const INTERFACE_OBJECT_011DEA0C: u32 = 0x011d_ea0c;
const OBJECT_00877720: u32 = 0x0087_7720;
const SETTING_STRING_00403DF0: u32 = 0x0040_3df0;
const SETTING_011C3CB4: u32 = 0x011c_3cb4;
const COMPARE_00408B20: u32 = 0x0040_8b20;
const COMPARE_STRING_0101FD00: u32 = 0x0101_fd00;
const CONTROL_PRESSED_00A24180: u32 = 0x00a2_4180;
const MODEL_ROOT_0043B230: u32 = 0x0043_b230;
const STRING_CONSTRUCTOR: u32 = 0x0043_8170;
const STRING_DESTRUCTOR: u32 = 0x0043_81b0;
const GET_SEQUENCE_0047A520: u32 = 0x0047_a520;
const FRAME_TIME_0084D030: u32 = 0x0084_d030;
const TIMER_011F6394: u32 = 0x011f_6394;
const SEQUENCE_UPDATE: u32 = 0x00a3_4ba0;
const SEQUENCE_END_00508120: u32 = 0x0050_8120;
const SEQUENCE_TIME_00508100: u32 = 0x0050_8100;
const CONTROLLER_MANAGER_00653270: u32 = 0x0065_3270;
const MANAGER_ARGUMENT_011F36BC: u32 = 0x011f_36bc;
const MANAGER_ARGUMENT_011F36AC: u32 = 0x011f_36ac;
const PARENT_004A8A90: u32 = 0x004a_8a90;
const UPDATE_BLOCK_0043D410: u32 = 0x0043_d410;
const UPDATE_00A59C60: u32 = 0x00a5_9c60;
const GET_TOTAL_POINTS_USED: u32 = 0x0079_4d80;
const AUDIO_INSTANCE: u32 = 0x0045_3a70;
const GET_SOUND_HANDLE_BY_NAME: u32 = 0x00ad_7550;
const SOUND_HANDLE_PLAY: u32 = 0x00ad_8830;
const SOUND_HANDLE_DESTRUCTOR: u32 = 0x0048_3710;
const SOUND_HANDLE_CONSTRUCTOR: u32 = 0x0041_a250;
const SOUND_HANDLE_ASSIGN: u32 = 0x0041_8900;
const MIN_004A8F20: u32 = 0x004a_8f20;
const MAX_00647B70: u32 = 0x0064_7b70;
const SET_ACTOR_BASE_VALUE: u32 = 0x0093_a7c0;
const HARDCORE_004B71D0: u32 = 0x004b_71d0;
const CURSOR_OBJECT_004B7210: u32 = 0x004b_7210;
const CURSOR_X_009A9350: u32 = 0x009a_9350;
const FTOL: u32 = 0x00ec_62c0;
const OBJECT_0043C4B0: u32 = 0x0043_c4b0;
const WIDESCREEN_011F9426: u32 = 0x011f_9426;
const VIEWPORT_011AD840: u32 = 0x011a_d840;
const PICK_CONSTRUCTOR: u32 = 0x00e9_8f20;
const PICK_DESTRUCTOR: u32 = 0x00e9_8fa0;
const PICK_OBJECTS: u32 = 0x00e9_8e20;
const PICK_SET_00458B30: u32 = 0x0045_8b30;
const PICK_SET_TARGET_00705FC0: u32 = 0x0070_5fc0;
const PICK_SET_006ECD40: u32 = 0x006e_cd40;
const PICK_RESULTS_00500940: u32 = 0x0050_0940;
const RESULTS_GET_00968670: u32 = 0x0096_8670;
const CAMERA_WINDOW_POINT_TO_RAY: u32 = 0x00a7_1080;
const ALLOCATE_00AA13E0: u32 = 0x00aa_13e0;
const CAMERA_CONSTRUCTOR: u32 = 0x00a7_12f0;
const MAKE_COLOR_00414430: u32 = 0x0041_4430;
const CAMERA_SET_COLOR_00712E60: u32 = 0x0071_2e60;
const FRUSTUM_CONSTRUCTOR: u32 = 0x00a7_1b70;
const MAIN_CAMERA_0045C670: u32 = 0x0045_c670;
const SETTING_VALUE: u32 = 0x0040_3e20;
const SETTING_01203144: u32 = 0x0120_3144;
const SETTING_01203150: u32 = 0x0120_3150;
const CAMERA_SET_RATIO_00507700: u32 = 0x0050_7700;
const SCREEN_WIDTH_004DC200: u32 = 0x004d_c200;
const SCREEN_HEIGHT_004DC1F0: u32 = 0x004d_c1f0;
const WIDESCREEN_WIDTH_011F9434: u32 = 0x011f_9434;
const FRUSTUM_SCALE_01016264: u32 = 0x0101_6264;
const DEGREES_TO_RADIANS_01023128: u32 = 0x0102_3128;
const HALF_ANGLE_01074B98: u32 = 0x0107_4b98;
const TANGENT_0057DD70: u32 = 0x0057_dd70;
const SET_VIEW_FRUSTUM: u32 = 0x00a6_faf0;
const SET_TRANSLATE_004BC1F0: u32 = 0x004b_c1f0;
const LOOK_AT_WORLD_POINT: u32 = 0x00a7_01b0;
const SET_SCALE_00733FD0: u32 = 0x0073_3fd0;
const SET_NAME_00A5B950: u32 = 0x00a5_b950;
const INTERFACE_007148C0: u32 = 0x0071_48c0;
const SCENE_008D80E0: u32 = 0x008d_80e0;
const SCENE_SET_00C4F270: u32 = 0x00c4_f270;
const SCENE_RESET_00C4F2D0: u32 = 0x00c4_f2d0;
const RENDER_TO_TEXTURE_00709D50: u32 = 0x0070_9d50;
const RENDER_VALUE_01023934: u32 = 0x0102_3934;
const RENDERED_MENU_007FD640: u32 = 0x007f_d640;
const SCENE_SET_NODE_004A0FD0: u32 = 0x004a_0fd0;
const ACCUMULATE_SCENE: u32 = 0x00b6_bee0;
const RENDER_00B6C0D0: u32 = 0x00b6_c0d0;
const GET_CONTROLLER: u32 = 0x00a5_c570;
const DEACTIVATE_ALL: u32 = 0x0048_fef0;
const ACTIVATE_SEQUENCE_0047AAB0: u32 = 0x0047_aab0;
const SET_FLAG_0047AA40: u32 = 0x0047_aa40;
const SEQUENCE_START_004954C0: u32 = 0x0049_54c0;
const GET_PROPERTY: u32 = 0x00a5_9d30;
const PROPERTY_TYPE_00441110: u32 = 0x0044_1110;
const ARRAY_CONSTRUCTOR_00723FA0: u32 = 0x0072_3fa0;
const ARRAY_ADD_007CB2E0: u32 = 0x007c_b2e0;
const SET_CULLED_00450F90: u32 = 0x0045_0f90;
const FORMAT: u32 = 0x0040_6d00;
const SWAP_LANGUAGE_TEXTURE_PATH: u32 = 0x004b_7240;
const CREATE_TEXTURE_IMAGE: u32 = 0x0045_68c0;
const TES_011DEA10: u32 = 0x011d_ea10;
const LANGUAGE_00709D40: u32 = 0x0070_9d40;
const STRING_COPY_00406D30: u32 = 0x0040_6d30;

/// The value of the player's actor value `index` (the object at the player's +0xa4, its
/// slot +0x1c).
fn player_value(e: &mut Engine, index: u32) -> i32 {
    let player = e.mem.u32(PLAYER);
    e.vcall(player.wrapping_add(0xa4), 0x1c, &args![index])
        .i32()
}

/// The menu instance.
fn menu(e: &Engine) -> u32 {
    e.mem.u32(MENU_INSTANCE)
}

/// `0044ddc0`: the size of a `BSSimpleArray` (its word +8).
fn array_size(e: &mut Engine, array: u32) -> u32 {
    typed_call!(leaf::FAMILY, 0x0044_ddc0, leaf::word_at_8(e, array))
}

/// `*006a7ad0(array, index)`: an element of a `BSSimpleArray`.
fn element(e: &mut Engine, array: u32, index: u32) -> u32 {
    let slot = typed_call!(
        crate::pathing::FAMILY,
        0x006a_7ad0,
        crate::pathing::search::element(e, crate::word_as(array), crate::word_as(index))
    )
    .into_ret()
    .u32();
    e.mem.u32(slot)
}

/// Plays a sound once: a 12-byte handle on the stack from
/// `BSAudio::GetSoundHandleByName` (flags 0x121), `Play` (with 0), then destroyed.
fn play_sound(e: &mut Engine, name: u32) {
    e.with_stack(0xc, |e, handle| {
        let audio = typed_call!(
            crate::game_update::FAMILY,
            0x0045_3a70,
            crate::game_update::readers::audio(e)
        )
        .into_ret()
        .u32();
        let filled = e
            .call(
                GET_SOUND_HANDLE_BY_NAME,
                &args![audio, handle, name, 0x121u32],
            )
            .u32();
        typed_call!(
            crate::bs_audio::FAMILY,
            0x00ad_8830,
            crate::bs_audio::handle::play(e, crate::word_as(filled), crate::word_as(0u32))
        );
        typed_call!(
            crate::dispatch::FAMILY,
            0x0048_3710,
            crate::dispatch::refs::nothing_1(e, crate::word_as(handle))
        );
    });
}

/// Plays a sound through a constructed handle (`0041a250`) the found one is assigned to
/// (`00418900`): the found handle is destroyed, the handle played (with 0) and destroyed.
fn play_sound_held(e: &mut Engine, name: u32) {
    e.with_stack(0x18, |e, locals| {
        let handle = locals.addr();
        let found = locals.addr() + 0xc;
        typed_call!(
            crate::extra_data::FAMILY,
            0x0041_a250,
            crate::extra_data::access::sound_handle_init(e, crate::word_as(handle))
        );
        let audio = typed_call!(
            crate::game_update::FAMILY,
            0x0045_3a70,
            crate::game_update::readers::audio(e)
        )
        .into_ret()
        .u32();
        let filled = e
            .call(
                GET_SOUND_HANDLE_BY_NAME,
                &args![audio, found, name, 0x121u32],
            )
            .u32();
        typed_call!(
            crate::extra_data::FAMILY,
            0x0041_8900,
            crate::extra_data::access::sound_handle_copy(
                e,
                crate::word_as(handle),
                crate::word_as(filled)
            )
        );
        typed_call!(
            crate::dispatch::FAMILY,
            0x0048_3710,
            crate::dispatch::refs::nothing_1(e, crate::word_as(found))
        );
        typed_call!(
            crate::bs_audio::FAMILY,
            0x00ad_8830,
            crate::bs_audio::handle::play(e, crate::word_as(handle), crate::word_as(0u32))
        );
        typed_call!(
            crate::dispatch::FAMILY,
            0x0048_3710,
            crate::dispatch::refs::nothing_1(e, crate::word_as(handle))
        );
    });
}

/// The controller sequence of the menu's state for the last turn direction, or null:
/// none when the turn was forward and the state is 0 or less; else the name from the
/// forward (`011a039c`) or backward (`011a03c0`) table, looked up with `0047a520` through a
/// stack string.
fn page_sequence(e: &mut Engine, this: u32, manager: u32) -> u32 {
    let state = e.mem.i32(this + 0x48);
    if e.mem.u8(TURN_FORWARD) != 0 && state <= 0 {
        return 0;
    }
    let table = if e.mem.u8(TURN_FORWARD) != 0 {
        TURN_FORWARD
    } else {
        BACKWARD_SEQUENCES
    };
    let state = e.mem.u32(this + 0x48);
    let name = e.mem.u32(table.wrapping_add(state.wrapping_mul(4)));
    e.with_stack(4, |e, string| {
        let name = typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_8170,
            crate::cell_refs::methods::fixed_string_construct(
                e,
                crate::word_as(string),
                crate::word_as(name)
            )
        )
        .addr();
        let sequence = typed_call!(
            crate::forms::FAMILY,
            0x0047_a520,
            crate::forms::bgsopencloseform::fn_0047a520(
                e,
                crate::word_as(manager),
                crate::word_as(name)
            )
        )
        .into_ret()
        .u32();
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_81b0,
            crate::cell_refs::operations::fixed_string_destruct(e, crate::word_as(string))
        );
        sequence
    })
}

/// The object's shader property: its property 3 (`NiAVObject::GetProperty`) when that
/// exists and its type (`00441110`) is 8 to 12, else null.
fn shader_property(e: &mut Engine, object: u32) -> u32 {
    if typed_call!(
        crate::cell_refs::FAMILY,
        0x00a5_9d30,
        crate::cell_refs::scenegraph::get_property(e, crate::word_as(object), crate::word_as(3u32))
    )
    .into_ret()
    .u32()
        == 0
    {
        return 0;
    }
    let property = typed_call!(
        crate::cell_refs::FAMILY,
        0x00a5_9d30,
        crate::cell_refs::scenegraph::get_property(e, crate::word_as(object), crate::word_as(3u32))
    )
    .into_ret()
    .u32();
    let kind = typed_call!(
        crate::pathing::FAMILY,
        0x0044_1110,
        crate::pathing::location::world_space(e, crate::word_as(property))
    )
    .into_ret()
    .i32();
    if !(8..=0xc).contains(&kind) {
        return 0;
    }
    typed_call!(
        crate::cell_refs::FAMILY,
        0x00a5_9d30,
        crate::cell_refs::scenegraph::get_property(e, crate::word_as(object), crate::word_as(3u32))
    )
    .into_ret()
    .u32()
}

/// The child of `root` named `name` (its slot +0x9c with a stack string).
fn object_by_name(e: &mut Engine, root: u32, name: u32) -> u32 {
    e.with_stack(4, |e, string| {
        let name = typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_8170,
            crate::cell_refs::methods::fixed_string_construct(
                e,
                crate::word_as(string),
                crate::word_as(name)
            )
        )
        .addr();
        let object = e.vcall(root, 0x9c, &args![name]).u32();
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_81b0,
            crate::cell_refs::operations::fixed_string_destruct(e, crate::word_as(string))
        );
        object
    })
}

// Typed from 007915f0
/// `LoveTesterMenu::Create_ov2` (engine map; `cdecl`, one word: the points to spend).
/// Reads the menu file (`Tile::ReadFile` with `"Data\Menus\CharGen\love_tester_menu.xml"`
/// on `00586150` of `004b7210`) and takes its menu (`Tile::GetMenu`). A love tester menu
/// (slot +0x34 answering [`fn_00791740`]) gets its tile (`Menu::SetMenuTile`) and becomes
/// the instance (`011da2c8`); when one of its first eight tiles is missing
/// ([`fn_00791750`]) the failure is reported with the index (`005b5e40`), the tile deleted
/// (slot 0 with 1) and all menus closed (`Interface::EmergencyCloseAllMenusAndBreakStuff`).
/// Otherwise it keeps the points (+0x58), builds the machine (`LoveTesterMenu::InitMachine`,
/// `007928e0`) and its camera ([`love_tester_menu_init_camera`], kept at `011da2f4`), runs
/// `005cfcb0(1)` and is prepared for visibility. Any other menu found is deleted when its
/// word +4 is set.
pub fn love_tester_menu_create(e: &mut Engine, points: u32) {
    let object = typed_call!(
        crate::game_update::FAMILY,
        0x004b_7210,
        crate::game_update::readers::platform_swap_word(e)
    )
    .into_ret()
    .u32();
    let object = typed_call!(
        crate::cell_refs::FAMILY,
        0x0058_6150,
        crate::cell_refs::records::get_tes_world_space_p_music_type(e, crate::word_as(object))
    )
    .addr();
    let tile = typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_1b00,
        crate::dispatch::tile_graph::read_file(
            e,
            crate::word_as(object),
            crate::word_as(MENU_FILE)
        )
    )
    .addr();
    let found = typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_3c90,
        crate::dispatch::tile_graph::get_menu(e, crate::word_as(tile))
    )
    .addr();
    if found != 0
        && e.vcall(found, 0x34, &args![]).u32()
            == engine_core::typed_call!(
                crate::interface::FAMILY,
                0x0079_1740,
                crate::interface::fields::lovetestermenu_return_constant(e)
            )
    {
        typed_call!(
            crate::dispatch::FAMILY,
            0x00a1_dc70,
            crate::dispatch::menu_archive::set_tile(
                e,
                crate::word_as(found),
                crate::word_as(tile),
                crate::word_as(0u32)
            )
        );
        e.mem.set_u32(MENU_INSTANCE, found);
        let (complete, missing) = e.with_stack(4, |e, index| {
            let instance = menu(e);
            let complete = typed_call!(
                crate::interface::FAMILY,
                0x0079_1750,
                crate::interface::lovetestermenu::fn_00791750(
                    e,
                    crate::word_as(Ptr::<()>::new(instance)),
                    crate::word_as(index)
                )
            )
            .into_ret()
            .bool();
            (complete, e.mem.u32(index.addr()))
        });
        if !complete {
            e.call(REPORT_005B5E40, &args![CREATE_FAILED_MESSAGE, missing]);
            if tile != 0 {
                e.vcall(tile, 0, &args![1u32]);
            }
            e.call(EMERGENCY_CLOSE_ALL_MENUS, &args![]);
            return;
        }
        let instance = menu(e);
        e.mem.set_u32(instance + 0x58, points);
        let instance = menu(e);
        typed_call!(
            crate::interface::FAMILY,
            0x0079_28e0,
            crate::interface::lovetestermenu::love_tester_menu_init_machine(
                e,
                crate::word_as(instance)
            )
        );
        let instance = menu(e);
        let camera = typed_call!(
            crate::interface::FAMILY,
            0x0079_45f0,
            crate::interface::lovetestermenu::love_tester_menu_init_camera(
                e,
                crate::word_as(Ptr::<()>::new(instance))
            )
        )
        .into_ret()
        .u32();
        typed_call!(
            crate::scene::FAMILY,
            0x0066_b0d0,
            crate::scene::helpers::pointer_assign(
                e,
                crate::word_as(CAMERA_POINTER),
                crate::word_as(camera)
            )
        );
        typed_call!(
            crate::scripts::FAMILY,
            0x005c_fcb0,
            crate::scripts::methods::hud_main_menu_set_hud_main_menu(e, crate::word_as(1u32))
        );
        typed_call!(
            crate::dispatch::FAMILY,
            0x00a1_dc20,
            crate::dispatch::menu_archive::prepare_visibility(
                e,
                crate::word_as(found),
                crate::word_as(0u32)
            )
        );
        return;
    }
    if found != 0 && typed_call!(leaf::FAMILY, 0x0072_6070, leaf::word_at_4(e, found)) != 0 {
        e.vcall(found, 0, &args![1u32]);
    }
}

// Typed from 00791750
/// Unnamed in the engine map (`thiscall`, `RET 4`: the address of an index word): whether
/// the first eight tiles (`pTiles`, +0x28) are all set, counting in the word; at a missing
/// one the word holds its index and the answer is false.
pub fn fn_00791750(e: &mut Engine, this: Ptr, index: Ptr) -> bool {
    e.mem.set_u32(index.addr(), 0);
    while e.mem.i32(index.addr()) < 8 {
        let i = e.mem.u32(index.addr());
        if e.mem.u32(this.addr() + i.wrapping_mul(4) + 0x28) == 0 {
            return false;
        }
        e.mem.set_u32(index.addr(), i.wrapping_add(1));
    }
    true
}

/// Deletes every button of `buttons` ([`fn_00791a80`] with 1) and frees every text item of
/// `texts`, then clears both arrays (`008454f0` with 1).
fn free_page(e: &mut Engine, buttons: u32, texts: u32) {
    let mut i = 0u32;
    while i < array_size(e, buttons) {
        let button = element(e, buttons, i);
        if button != 0 {
            typed_call!(
                crate::interface::FAMILY,
                0x0079_1a80,
                crate::interface::destroy::love_tester_button_scalar_deleting_destructor(
                    e,
                    crate::word_as(Ptr::<()>::new(button)),
                    crate::word_as(1u32)
                )
            );
        }
        i += 1;
    }
    let mut i = 0u32;
    while i < array_size(e, texts) {
        let text = element(e, texts, i);
        typed_call!(
            crate::draw_f::FAMILY,
            0x0040_1030,
            crate::draw_f::memory::operator_delete(e, crate::word_as(text))
        );
        i += 1;
    }
    typed_call!(
        crate::dispatch::FAMILY,
        0x0084_54f0,
        crate::dispatch::refs::array_clear(e, crate::word_as(buttons), crate::word_as(1u32))
    );
    typed_call!(
        crate::dispatch::FAMILY,
        0x0084_54f0,
        crate::dispatch::refs::array_clear(e, crate::word_as(texts), crate::word_as(1u32))
    );
}

// Typed from 007917a0
/// Unnamed in the engine map (no words): closes the machine. With the menu's tile
/// (`Tile::GetMenuByClass(0x432)`): both machine models are released (`0045a5e0`), the
/// scene graph (`00450b80(1)`) is reset (`004def90`, `00b5d180`), the menu's models (+0x5c,
/// +0x60) and the camera cleared, the nine pages' and the global page's buttons and text
/// items freed, the bulbs and glows cleared, and, while the instance exists, the tile gets
/// `00700320(0x1772, 1)` and the menu fades out (`Menu::StartFadeOut`).
pub fn fn_007917a0(e: &mut Engine) {
    let id = engine_core::typed_call!(
        crate::interface::FAMILY,
        0x0079_1740,
        crate::interface::fields::lovetestermenu_return_constant(e)
    );
    let tile = typed_call!(
        crate::dispatch::FAMILY,
        0x00a0_9030,
        crate::dispatch::tile_graph::get_menu_by_class(e, crate::word_as(id))
    )
    .into_ret()
    .u32();
    if tile == 0 {
        return;
    }
    for model in [DYNAMIC_MODEL, CABINET_MODEL] {
        let loader = e.mem.u32(MODEL_LOADER);
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0045_a5e0,
            crate::cell_refs::tes_p2::fn_0045a5e0(e, crate::word_as(loader), crate::word_as(model))
        );
    }
    let graph = typed_call!(
        crate::multibound::FAMILY,
        0x0045_0b80,
        crate::multibound::getters::shadow_scene_node(e, crate::word_as(1u32))
    )
    .into_ret()
    .u32();
    typed_call!(
        crate::scene::FAMILY,
        0x004d_ef90,
        crate::scene::unplaced_a_004::node_clear_temp_effects(e, crate::word_as(graph))
    );
    let graph = typed_call!(
        crate::multibound::FAMILY,
        0x0045_0b80,
        crate::multibound::getters::shadow_scene_node(e, crate::word_as(1u32))
    )
    .into_ret()
    .u32();
    typed_call!(
        crate::scene_node::FAMILY,
        0x00b5_d180,
        crate::scene_node::lists::queue_all_removals(e, crate::word_as(graph))
    );
    let instance = menu(e);
    e.mem.set_u32(instance + 0x5c, 0);
    let instance = menu(e);
    e.mem.set_u32(instance + 0x60, 0);
    typed_call!(
        crate::scene::FAMILY,
        0x0066_b0d0,
        crate::scene::helpers::pointer_assign(
            e,
            crate::word_as(CAMERA_POINTER),
            crate::word_as(0u32)
        )
    );
    for page in 0..9u32 {
        let buttons = menu(e) + (page << 5) + 0x84;
        let texts = menu(e) + (page << 5) + 0x94;
        free_page(e, buttons, texts);
    }
    let buttons = menu(e) + 0x1a4;
    let texts = menu(e) + 0x1b4;
    free_page(e, buttons, texts);
    for array in [0x64u32, 0x74] {
        let array = menu(e) + array;
        typed_call!(
            crate::dispatch::FAMILY,
            0x0084_54f0,
            crate::dispatch::refs::array_clear(e, crate::word_as(array), crate::word_as(1u32))
        );
    }
    if menu(e) != 0 {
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
        let instance = menu(e);
        typed_call!(
            crate::dispatch::FAMILY,
            0x00a1_d910,
            crate::dispatch::menu_archive::start_fade_out(e, crate::word_as(instance))
        );
    }
}

// Typed from 00791ab0
/// `LoveTesterMenu::DoIdle` (engine map; `thiscall`). Only while the menu is on top
/// (`Interface::IsTopMenuID(0x432)`). When the control 0x1e (0x10 when the string of the
/// `Setting` at `011c3cb4` equals the one at `0101fd00`, `00408b20`) is pressed
/// (`00a24180` on `00877720` of the object at `011dea0c`), the menu's slot +0xc gets 4 and
/// 0 and nothing else happens. Otherwise, with the dynamic model's root (`0043b230`): the
/// page's sequence (see [`page_sequence`]) is advanced to the frame timer (`fFrameAnimTimer`
/// +0x50 plus `0084d030` on `011f6394`, `NiControllerSequence::Update` with 1);
/// `bAnimFinished` (+0x54) is set unless the sequence's time (`00508100`) is past its end
/// (`00508120`) on a state above 0, and set when there is no sequence. The first node up
/// from the root (`004a8a90`) with a controller manager (`00653270` with `011f36bc`) gets
/// an update at the timer (its slot +0x94 with a 12-byte block from `0043d410`). Then the
/// model gets an update at 0.0 (`00a59c60`).
///
/// The exception frame (`FS:[0]`) is not translated.
pub fn love_tester_menu_do_idle(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    if e.call(IS_TOP_MENU_ID, &args![MENU_ID]).u8() == 0 {
        return;
    }
    let interface = e.mem.u32(INTERFACE_OBJECT_011DEA0C);
    let input = typed_call!(
        crate::game_update::FAMILY,
        0x0087_7720,
        crate::game_update::readers::controls(e, crate::word_as(interface))
    )
    .into_ret()
    .u32();
    let mut control = 0x1eu32;
    let setting = typed_call!(
        crate::game_update::FAMILY,
        0x0040_3df0,
        crate::game_update::readers::setting_string(e, crate::word_as(SETTING_011C3CB4))
    )
    .into_ret()
    .u32();
    if typed_call!(
        crate::dispatch::FAMILY,
        0x0040_8b20,
        crate::dispatch::forward::forward_strcmp(
            e,
            crate::word_as(setting),
            crate::word_as(COMPARE_STRING_0101FD00)
        )
    )
    .into_ret()
    .u32()
        == 0
    {
        control = 0x10;
    }
    if typed_call!(
        crate::game_update::FAMILY,
        0x00a2_4180,
        crate::game_update::controls::keyboard_state(
            e,
            crate::word_as(input),
            crate::word_as(control),
            crate::word_as(1u32)
        )
    )
    .into_ret()
    .u32()
        != 0
    {
        e.vcall(base, 0xc, &args![4u32, 0u32]);
        return;
    }
    e.with_stack(0x18, |e, blocks| {
        let model = e.mem.u32(base + 0x5c);
        let root = typed_call!(
            crate::dispatch::FAMILY,
            0x0043_b230,
            crate::dispatch::scene::first_controller(e, crate::word_as(model))
        )
        .addr();
        if root != 0 {
            let sequence = page_sequence(e, base, root);
            let elapsed = typed_call!(
                crate::scripts::FAMILY,
                0x0084_d030,
                crate::scripts::run::float_at_c(e, crate::word_as(TIMER_011F6394))
            )
            .into_ret()
            .f64();
            let timer = x87_store32(x87_add(elapsed, x87_m32(e.mem.u32(base + 0x50))));
            e.mem.set_u32(base + 0x50, timer);
            if sequence != 0 {
                let timer = x87_quiet_bits(e.mem.u32(base + 0x50));
                e.call(SEQUENCE_UPDATE, &args![sequence, timer, 1u32]);
                let end = typed_call!(
                    crate::forms::FAMILY,
                    0x0050_8120,
                    crate::forms::fields::read_f32_at_34(e, crate::word_as(sequence))
                )
                .into_ret()
                .f64();
                let time = typed_call!(
                    crate::forms::FAMILY,
                    0x0050_8100,
                    crate::forms::fields::read_f32_at_30(e, crate::word_as(sequence))
                )
                .into_ret()
                .f64();
                // FCOMP double; TEST AH,0x41; JNZ: finished unless time > end.
                let finished = !(time > end && e.mem.i32(base + 0x48) > 0);
                e.mem.set_u8(base + 0x54, u8::from(finished));
            } else {
                e.mem.set_u8(base + 0x54, 1);
            }
            let mut node = root;
            while node != 0 {
                let manager = typed_call!(
                    crate::dispatch::FAMILY,
                    0x0065_3270,
                    crate::dispatch::scene::cast_if(
                        e,
                        crate::word_as(MANAGER_ARGUMENT_011F36BC),
                        crate::word_as(node)
                    )
                )
                .into_ret()
                .u32();
                if manager != 0 {
                    let timer = x87_quiet_bits(e.mem.u32(base + 0x50));
                    typed_call!(
                        crate::game_update::FAMILY,
                        0x0043_d410,
                        crate::game_update::frame::update_data_new(
                            e,
                            crate::word_as(blocks),
                            crate::word_as(timer),
                            crate::word_as(0u32),
                            crate::word_as(0u32)
                        )
                    );
                    e.vcall(node, 0x94, &args![blocks]);
                    break;
                }
                node = typed_call!(
                    crate::dispatch::FAMILY,
                    0x004a_8a90,
                    crate::dispatch::scene::next_controller(e, crate::word_as(node))
                )
                .into_ret()
                .u32();
            }
        }
        let block = blocks.addr() + 0xc;
        typed_call!(
            crate::game_update::FAMILY,
            0x0043_d410,
            crate::game_update::frame::update_data_new(
                e,
                crate::word_as(block),
                crate::word_as(0.0f32),
                crate::word_as(0u32),
                crate::word_as(0u32)
            )
        );
        let model = e.mem.u32(base + 0x5c);
        typed_call!(
            crate::scene::FAMILY,
            0x00a5_9c60,
            crate::scene::walk::update(e, crate::word_as(model), crate::word_as(block))
        );
    });
}

/// The value buttons' change on a page with a value (`index`, which the code fetches again
/// from [`fn_00794d30`] before each later use): `id` 2 raises it (to at most 10,
/// `004a8f20`) while points remain, 3 lowers it (to at least 1, `00647b70`), through
/// `PlayerCharacter::SetActorBaseValue`; answers the value before and after (the value
/// owner's slot 0).
fn change_value(e: &mut Engine, this: u32, id: u32, index: u32) -> (i32, i32) {
    let before = player_value(e, index);
    if id == 2 {
        let used = typed_call!(
            crate::interface::FAMILY,
            0x0079_4d80,
            crate::interface::control::special_book_menu_get_total_points_used(
                e,
                crate::word_as(this)
            )
        )
        .into_ret()
        .i32();
        if used < e.mem.i32(this + 0x58) {
            let value = typed_call!(
                crate::forms::FAMILY,
                0x004a_8f20,
                crate::forms::methods::object_get_2(
                    e,
                    crate::word_as(before.wrapping_add(1)),
                    crate::word_as(10u32)
                )
            )
            .into_ret()
            .u32();
            let index = e
                .inline_helper()
                .call(0x0079_4d30, &engine_core::args![Ptr::<()>::new(this)])
                .i32() as u32;
            let player = e.mem.u32(PLAYER);
            typed_call!(
                crate::ai::FAMILY,
                0x0093_a7c0,
                crate::ai::player_character::player_character_set_actor_base_value(
                    e,
                    crate::word_as(player),
                    crate::word_as(index),
                    crate::word_as(value)
                )
            );
        }
    } else {
        let value = typed_call!(
            crate::forms::FAMILY,
            0x0064_7b70,
            crate::forms::methods::object_get_3(
                e,
                crate::word_as(before.wrapping_sub(1)),
                crate::word_as(1u32)
            )
        )
        .into_ret()
        .u32();
        let index = e
            .inline_helper()
            .call(0x0079_4d30, &engine_core::args![Ptr::<()>::new(this)])
            .i32() as u32;
        let player = e.mem.u32(PLAYER);
        typed_call!(
            crate::ai::FAMILY,
            0x0093_a7c0,
            crate::ai::player_character::player_character_set_actor_base_value(
                e,
                crate::word_as(player),
                crate::word_as(index),
                crate::word_as(value)
            )
        );
    }
    let index = e
        .inline_helper()
        .call(0x0079_4d30, &engine_core::args![Ptr::<()>::new(this)])
        .i32() as u32;
    let player = e.mem.u32(PLAYER);
    let after = e.vcall(player.wrapping_add(0xa4), 0, &args![index]).i32();
    (before, after)
}

/// Picks the buttons of `buttons` under the cursor point: for each, a stack `NiPick`
/// (`00e98f20(0, 8)`, `00458b30(1)`, the button's object, `006ecd40(0)`, [`fn_00792780`]
/// with 1) gets the camera's ray through the point (`00a71080`); the first button whose
/// object is hit (`NiPick::PickObjects`, a result from `00500940`/`00968670`) is clicked
/// (its `pfButtonClick`, `cdecl`). Each pick is destroyed (`NiPick::~NiPick`).
fn pick_buttons(e: &mut Engine, buttons: impl Fn(&Engine) -> u32, x: i32, y: i32) {
    e.with_stack(0x50, |e, locals| {
        let pick = locals.addr();
        let origin = locals.addr() + 0x38;
        let direction = locals.addr() + 0x44;
        let mut i = 0u32;
        loop {
            let array = buttons(e);
            if i >= array_size(e, array) {
                break;
            }
            typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, origin));
            typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, direction));
            typed_call!(
                crate::collision::FAMILY,
                0x00e9_8f20,
                crate::collision::pick_results::pick_construct(
                    e,
                    crate::word_as(pick),
                    crate::word_as(0u32),
                    crate::word_as(8u32)
                )
            );
            typed_call!(
                crate::cell_refs::FAMILY,
                0x0045_8b30,
                crate::cell_refs::tes_p2::fn_00458b30(
                    e,
                    crate::word_as(pick),
                    crate::word_as(1u32)
                )
            );
            let array = buttons(e);
            let button = element(e, array, i);
            let object = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, button + 8));
            typed_call!(
                crate::interface::FAMILY,
                0x0070_5fc0,
                crate::interface::interface_ranges::fn_00705fc0(
                    e,
                    crate::word_as(pick),
                    crate::word_as(object)
                )
            );
            typed_call!(
                crate::ai::FAMILY,
                0x006e_cd40,
                crate::ai::fields::combatprocedureattackmelee_write_u32_at_4(
                    e,
                    crate::word_as(pick),
                    crate::word_as(0u32)
                )
            );
            typed_call!(
                crate::interface::FAMILY,
                0x0079_2780,
                crate::interface::fields::lovetestermenu_write_u8_at_30(
                    e,
                    crate::word_as(Ptr::<()>::new(pick)),
                    crate::word_as(1u8)
                )
            );
            let camera = typed_call!(
                leaf::FAMILY,
                0x0055_9450,
                leaf::word_at_0(e, CAMERA_POINTER)
            );
            typed_call!(
                crate::nimain::FAMILY,
                0x00a7_1080,
                crate::nimain::camera::window_point_to_ray(
                    e,
                    crate::word_as(camera),
                    crate::word_as(x),
                    crate::word_as(y),
                    crate::word_as(origin),
                    crate::word_as(direction),
                    crate::word_as(0u32)
                )
            );
            if typed_call!(
                crate::collision::FAMILY,
                0x00e9_8e20,
                crate::collision::pick_results::pick_objects(
                    e,
                    crate::word_as(pick),
                    crate::word_as(origin),
                    crate::word_as(direction),
                    crate::word_as(0u32)
                )
            )
            .into_ret()
            .u8()
                != 0
            {
                let results = typed_call!(
                    crate::scripts::FAMILY,
                    0x0050_0940,
                    crate::scripts::run::plus_18(e, crate::word_as(pick))
                )
                .into_ret()
                .u32();
                if typed_call!(
                    crate::dispatch::FAMILY,
                    0x0096_8670,
                    crate::dispatch::refs::array_item(
                        e,
                        crate::word_as(results),
                        crate::word_as(0u32)
                    )
                )
                .into_ret()
                .u32()
                    != 0
                {
                    let array = buttons(e);
                    let button = element(e, array, i);
                    let array = buttons(e);
                    let button_again = element(e, array, i);
                    let click = e.mem.u32(button_again);
                    e.call(click, &args![button]);
                    typed_call!(
                        crate::collision::FAMILY,
                        0x00e9_8fa0,
                        crate::collision::pick_results::pick_destruct(e, crate::word_as(pick))
                    );
                    break;
                }
            }
            typed_call!(
                crate::collision::FAMILY,
                0x00e9_8fa0,
                crate::collision::pick_results::pick_destruct(e, crate::word_as(pick))
            );
            i += 1;
        }
    });
}

// Typed from 00791e40
/// `LoveTesterMenu::DoClick` (engine map; `thiscall`, `RET 8`: the clicked id, an unread
/// word). By id:
///
/// - 0, 1: once the page animation is finished, the page turns (forward for 0,
///   [`love_tester_menu_turn_page`]) and is refreshed;
/// - 2, 3: the page's value (or the summary's chosen value when hardcore applies on the
///   summary page) is raised or lowered ([`change_value`]); a value that went down plays
///   the down sound, one that went up the up sound; the page is refreshed;
/// - 4: with all points spent the finish sound plays and the machine closes
///   ([`fn_007917a0`]), else the refused sound;
/// - 5: on a page (state at most 8) the cursor point (`009a9350` and the float +0x40 of
///   `004b7210`, truncated; in widescreen the y adjusted by the viewport at `011ad840`)
///   picks the page's buttons and then the global page's ([`pick_buttons`]);
/// - 6, 7: on the summary page the chosen value (+0x4c) moves down (above 1) or up (below
///   7) with the choice sound; the page is refreshed;
/// - anything else: nothing.
///
/// The exception frame (`FS:[0]`) is not translated.
pub fn love_tester_menu_do_click(e: &mut Engine, this: Ptr, id: u32, _unused_2: u32) {
    let base = this.addr();
    match id {
        0 | 1 => {
            if e.mem.u8(base + 0x54) != 0 {
                typed_call!(
                    crate::interface::FAMILY,
                    0x0079_49f0,
                    crate::interface::lovetestermenu::love_tester_menu_turn_page(
                        e,
                        crate::word_as(this),
                        crate::word_as(id == 0)
                    )
                )
                .into_ret()
                .bool();
                typed_call!(
                    crate::interface::FAMILY,
                    0x0079_5e20,
                    crate::interface::lovetestermenu::love_tester_menu_refresh_page(
                        e,
                        crate::word_as(this)
                    )
                );
            }
        }
        2 | 3 => {
            let mut values = (0i32, 0i32);
            if e.inline_helper()
                .call(0x0079_4d30, &engine_core::args![this])
                .i32()
                != -1
            {
                let index = e
                    .inline_helper()
                    .call(0x0079_4d30, &engine_core::args![this])
                    .i32() as u32;
                values = change_value(e, base, id, index);
            } else if typed_call!(
                crate::game_update::FAMILY,
                0x004b_71d0,
                crate::game_update::readers::platform_swap(e)
            )
            .into_ret()
            .u8()
                != 0
                && e.mem.i32(base + 0x48) == 8
            {
                let index = e.mem.u32(base + 0x4c).wrapping_add(4);
                values = summary_change(e, base, id, index);
            }
            let (before, after) = values;
            if before > after {
                play_sound(e, SOUND_VALUE_DOWN);
            }
            if before < after {
                play_sound(e, SOUND_VALUE_UP);
            }
            typed_call!(
                crate::interface::FAMILY,
                0x0079_5e20,
                crate::interface::lovetestermenu::love_tester_menu_refresh_page(
                    e,
                    crate::word_as(this)
                )
            );
        }
        4 => {
            let used = typed_call!(
                crate::interface::FAMILY,
                0x0079_4d80,
                crate::interface::control::special_book_menu_get_total_points_used(
                    e,
                    crate::word_as(this)
                )
            )
            .into_ret()
            .u32();
            if used == e.mem.u32(base + 0x58) {
                play_sound(e, SOUND_FINISH);
                typed_call!(
                    crate::interface::FAMILY,
                    0x0079_17a0,
                    crate::interface::lovetestermenu::fn_007917a0(e)
                );
            } else {
                play_sound(e, SOUND_REFUSED);
            }
        }
        5 => {
            if e.mem.i32(base + 0x48) > 8 {
                return;
            }
            let cursor = typed_call!(
                crate::game_update::FAMILY,
                0x004b_7210,
                crate::game_update::readers::platform_swap_word(e)
            )
            .into_ret()
            .u32();
            let x = typed_call!(
                crate::ai::FAMILY,
                0x009a_9350,
                crate::ai::combat_utilities::sectors::float_at_38(e, crate::word_as(cursor))
            )
            .into_ret()
            .f64();
            let x = typed_call!(
                crate::crt::FAMILY,
                0x00ec_62c0,
                crate::crt::math::ftol2_sse(e, x)
            )
            .into_ret()
            .i32();
            let y = e
                .inline_helper()
                .call(0x0079_2760, &engine_core::args![Ptr::<()>::new(cursor)])
                .f64();
            let mut y = typed_call!(
                crate::crt::FAMILY,
                0x00ec_62c0,
                crate::crt::math::ftol2_sse(e, y)
            )
            .into_ret()
            .i32();
            if e.mem.u8(WIDESCREEN_011F9426) != 0 {
                let object = typed_call!(
                    crate::cell_refs::FAMILY,
                    0x0043_c4b0,
                    crate::cell_refs::fields::model_loader_renderer(e)
                )
                .into_ret()
                .u32();
                let top = x87_load32(e.mem.u32(VIEWPORT_011AD840 + 0xc));
                let window = e.vcall(object, 0xd4, &args![]).u32();
                let height = typed_call!(leaf::FAMILY, 0x0084_e3a0, leaf::word_at_c(e, window));
                let scaled = x87_mul(f64::from(height), top);
                let span = x87_sub(
                    x87_m32(e.mem.u32(VIEWPORT_011AD840 + 8)),
                    x87_load32(e.mem.u32(VIEWPORT_011AD840 + 0xc)),
                );
                let span = x87_mul(span, f64::from(y));
                y = typed_call!(
                    crate::crt::FAMILY,
                    0x00ec_62c0,
                    crate::crt::math::ftol2_sse(e, x87_add(scaled, span))
                )
                .into_ret()
                .i32();
            }
            pick_buttons(
                e,
                move |e| base + (e.mem.u32(base + 0x48) << 5) + 0x84,
                x,
                y,
            );
            pick_buttons(e, move |_| base + 0x1a4, x, y);
        }
        6 => {
            if e.mem.i32(base + 0x48) == 8 && e.mem.i32(base + 0x4c) > 1 {
                let chosen = e.mem.u32(base + 0x4c);
                e.mem.set_u32(base + 0x4c, chosen.wrapping_sub(1));
                play_sound(e, SOUND_CHOICE);
            }
            typed_call!(
                crate::interface::FAMILY,
                0x0079_5e20,
                crate::interface::lovetestermenu::love_tester_menu_refresh_page(
                    e,
                    crate::word_as(this)
                )
            );
        }
        7 => {
            if e.mem.i32(base + 0x48) == 8 && e.mem.i32(base + 0x4c) < 7 {
                let chosen = e.mem.u32(base + 0x4c);
                e.mem.set_u32(base + 0x4c, chosen.wrapping_add(1));
                play_sound(e, SOUND_CHOICE);
            }
            typed_call!(
                crate::interface::FAMILY,
                0x0079_5e20,
                crate::interface::lovetestermenu::love_tester_menu_refresh_page(
                    e,
                    crate::word_as(this)
                )
            );
        }
        _ => {}
    }
}

/// [`change_value`] for the summary page's fixed `index` (the code does not fetch it
/// again).
fn summary_change(e: &mut Engine, this: u32, id: u32, index: u32) -> (i32, i32) {
    let before = player_value(e, index);
    let player = e.mem.u32(PLAYER);
    if id == 2 {
        let used = typed_call!(
            crate::interface::FAMILY,
            0x0079_4d80,
            crate::interface::control::special_book_menu_get_total_points_used(
                e,
                crate::word_as(this)
            )
        )
        .into_ret()
        .i32();
        if used < e.mem.i32(this + 0x58) {
            let value = typed_call!(
                crate::forms::FAMILY,
                0x004a_8f20,
                crate::forms::methods::object_get_2(
                    e,
                    crate::word_as(before.wrapping_add(1)),
                    crate::word_as(10u32)
                )
            )
            .into_ret()
            .u32();
            typed_call!(
                crate::ai::FAMILY,
                0x0093_a7c0,
                crate::ai::player_character::player_character_set_actor_base_value(
                    e,
                    crate::word_as(player),
                    crate::word_as(index),
                    crate::word_as(value)
                )
            );
        }
    } else {
        let value = typed_call!(
            crate::forms::FAMILY,
            0x0064_7b70,
            crate::forms::methods::object_get_3(
                e,
                crate::word_as(before.wrapping_sub(1)),
                crate::word_as(1u32)
            )
        )
        .into_ret()
        .u32();
        typed_call!(
            crate::ai::FAMILY,
            0x0093_a7c0,
            crate::ai::player_character::player_character_set_actor_base_value(
                e,
                crate::word_as(player),
                crate::word_as(index),
                crate::word_as(value)
            )
        );
    }
    let player = e.mem.u32(PLAYER);
    let after = e.vcall(player.wrapping_add(0xa4), 0, &args![index]).i32();
    (before, after)
}

// Typed from 007945f0
/// `LoveTesterMenu::InitCamera` (engine map; `thiscall`): makes the machine's camera (0x114
/// bytes, `00a712f0`; null when the allocation fails) and returns it. Its colour is (0, 1,
/// 1, 0) (`00414430`), in widescreen the viewport words at `011ad840` (`00712e60`). The
/// frustum (`00a71b70(0)`): near is the value of the `Setting` at `01203144`, far the main
/// camera's (`0045c670`) slot +0x100, and their ratio is set (`00507700`); the aspect is
/// the screen width (`004dc200`, in widescreen the word at `011f9434`) over the height
/// (`004dc1f0`); from the half angle (the `Setting` at `01203150` times `01023128` and
/// `01074b98`) through `0057dd70` the sides are `-t*s`, `t*s`, `t*aspect*s`, `-t*aspect*s`
/// (left, right, top, bottom; `s` the float at `01016264`), not orthographic
/// (`NiCamera::SetViewFrustum`). It is placed at (0, 0, 1) (`004bc1f0`), updated at 0.0,
/// looks at the origin with up (0, 1, 0) (`NiCamera::LookAtWorldPoint`), gets
/// `00733fd0(1.0)` and the name `"Surgery3DCamera"` (`00a5b950`).
///
/// x87: each instruction is one helper call, in the exe's operand order.
/// The exception frame (`FS:[0]`) is not translated.
pub fn love_tester_menu_init_camera(e: &mut Engine, _this: Ptr) -> u32 {
    let block = typed_call!(
        crate::crt::FAMILY,
        0x00aa_13e0,
        crate::crt::ni_file::allocate(e, crate::word_as(0x114u32))
    )
    .into_ret()
    .u32();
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
    e.with_stack(0x58, |e, locals| {
        let color = locals.addr();
        let frustum = locals.addr() + 0x10;
        let update = locals.addr() + 0x2c;
        let up = locals.addr() + 0x38;
        let target = locals.addr() + 0x44;
        let name = locals.addr() + 0x50;
        typed_call!(
            crate::extra_data::FAMILY,
            0x0041_4430,
            crate::extra_data::records::color_new(
                e,
                crate::word_as(color),
                crate::word_as(0.0f32),
                crate::word_as(1.0f32),
                crate::word_as(1.0f32),
                crate::word_as(0.0f32)
            )
        );
        if e.mem.u8(WIDESCREEN_011F9426) != 0 {
            for i in 0..4 {
                let word = e.mem.u32(VIEWPORT_011AD840 + 4 * i);
                e.mem.set_u32(color + 4 * i, word);
            }
        }
        typed_call!(
            crate::scene::FAMILY,
            0x0071_2e60,
            crate::scene::frame::set_viewport(e, crate::word_as(camera), crate::word_as(color))
        );
        typed_call!(
            crate::culling::FAMILY,
            0x00a7_1b70,
            crate::culling::camera::frustum_new(e, crate::word_as(frustum), crate::word_as(0u32))
        );
        let main = typed_call!(
            crate::game_update::FAMILY,
            0x0045_c670,
            crate::game_update::readers::world_root(e)
        )
        .into_ret()
        .u32();
        let far = x87_store32(e.vcall(main, 0x100, &args![]).f64());
        e.mem.set_u32(frustum + 0x14, far);
        let near = typed_call!(
            crate::game_update::FAMILY,
            0x0040_3e20,
            crate::game_update::readers::setting_float(e, crate::word_as(SETTING_01203144))
        )
        .into_ret()
        .u32();
        let near = x87_quiet_bits(e.mem.u32(near));
        e.mem.set_u32(frustum + 0x10, near);
        let ratio = x87_store32(x87_div(x87_load32(far), x87_m32(near)));
        typed_call!(
            crate::forms::FAMILY,
            0x0050_7700,
            crate::forms::unplaced_a_004::set_float_fc(
                e,
                crate::word_as(camera),
                crate::word_as(ratio)
            )
        );
        let width = if e.mem.u8(WIDESCREEN_011F9426) != 0 {
            e.mem.i32(WIDESCREEN_WIDTH_011F9434)
        } else {
            typed_call!(
                crate::cell_refs::FAMILY,
                0x004d_c200,
                crate::cell_refs::fields::renderer_read_render_height(e)
            )
            .into_ret()
            .i32()
        };
        let height = typed_call!(
            crate::cell_refs::FAMILY,
            0x004d_c1f0,
            crate::cell_refs::fields::renderer_read_render_width(e)
        )
        .into_ret()
        .i32();
        let aspect = x87_store32(x87_div(f64::from(width), f64::from(height)));
        let scale = x87_quiet_bits(e.mem.u32(FRUSTUM_SCALE_01016264));
        let angle = typed_call!(
            crate::game_update::FAMILY,
            0x0040_3e20,
            crate::game_update::readers::setting_float(e, crate::word_as(SETTING_01203150))
        )
        .into_ret()
        .u32();
        let angle = x87_mul(
            x87_load32(e.mem.u32(angle)),
            e.mem.f64(DEGREES_TO_RADIANS_01023128),
        );
        let angle = x87_store32(x87_mul(angle, e.mem.f64(HALF_ANGLE_01074B98)));
        let tangent = |e: &mut Engine| {
            typed_call!(
                crate::forms::FAMILY,
                0x0057_dd70,
                crate::forms::fallout_shared::sqrt_estimate(
                    e,
                    crate::word_as(x87_quiet_bits(angle))
                )
            )
            .into_ret()
            .f64()
        };
        let t = tangent(e);
        let left = x87_store32(x87_mul(-t, x87_m32(scale)));
        e.mem.set_u32(frustum, left);
        let t = tangent(e);
        let right = x87_store32(x87_mul(t, x87_m32(scale)));
        e.mem.set_u32(frustum + 4, right);
        let t = tangent(e);
        let bottom = x87_store32(x87_mul(x87_mul(-t, x87_m32(aspect)), x87_m32(scale)));
        e.mem.set_u32(frustum + 0xc, bottom);
        let t = tangent(e);
        let top = x87_store32(x87_mul(x87_mul(t, x87_m32(aspect)), x87_m32(scale)));
        e.mem.set_u32(frustum + 8, top);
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
        typed_call!(
            crate::forms::FAMILY,
            0x004b_c1f0,
            crate::forms::run_004baf10::fn_004bc1f0(
                e,
                crate::word_as(camera),
                crate::word_as(0.0f32),
                crate::word_as(0.0f32),
                crate::word_as(1.0f32)
            )
        );
        typed_call!(
            crate::game_update::FAMILY,
            0x0043_d410,
            crate::game_update::frame::update_data_new(
                e,
                crate::word_as(update),
                crate::word_as(0.0f32),
                crate::word_as(0u32),
                crate::word_as(0u32)
            )
        );
        typed_call!(
            crate::scene::FAMILY,
            0x00a5_9c60,
            crate::scene::walk::update(e, crate::word_as(camera), crate::word_as(update))
        );
        let up = typed_call!(
            leaf::FAMILY,
            0x0041_6870,
            leaf::point3_new(e, up, 0.0f32, 1.0f32, 0.0f32)
        );
        let target = typed_call!(
            leaf::FAMILY,
            0x0041_6870,
            leaf::point3_new(e, target, 0.0f32, 0.0f32, 0.0f32)
        );
        typed_call!(
            crate::nimain::FAMILY,
            0x00a7_01b0,
            crate::nimain::camera::look_at_world_point(
                e,
                crate::word_as(camera),
                crate::word_as(target),
                crate::word_as(up)
            )
        );
        typed_call!(
            crate::interface::FAMILY,
            0x0073_3fd0,
            crate::interface::blackjack_menu::fn_00733fd0(
                e,
                crate::word_as(camera),
                crate::word_as(1.0f32)
            )
        );
        let string = typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_8170,
            crate::cell_refs::methods::fixed_string_construct(
                e,
                crate::word_as(name),
                crate::word_as(CAMERA_NAME)
            )
        )
        .addr();
        typed_call!(
            crate::nimain::FAMILY,
            0x00a5_b950,
            crate::nimain::object_net::set_name(e, crate::word_as(camera), crate::word_as(string))
        );
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_81b0,
            crate::cell_refs::operations::fixed_string_destruct(e, crate::word_as(name))
        );
    });
    camera
}

// Typed from 007948d0
/// Unnamed in the engine map (no words): renders the machine when the instance and its
/// camera exist: `007148c0(0, 4)` on `0043c4b0`; the scene (`008d80e0` of `0045c670`) gets
/// `00c4f270(1)`; the camera is set up for rendering to a texture (`00709d50` with the float
/// at `01023934`); a stack `NiPointer` holds the rendered menu's node (`007fd640` of
/// `004b7210`), which the scene takes (`004a0fd0`) while the scene is accumulated
/// (`BSShaderUtil::AccumulateScene` with the scene graph `00450b80(1)`) and rendered
/// (`00b6c0d0` with 0), then the scene drops it (`004a0fd0(0)`) and is reset (`00c4f2d0`).
///
/// The exception frame (`FS:[0]`) is not translated.
///
/// Port-added: the whole draw (its clear, its scene) is one native section of a 3D menu when the
/// run asks for them (`NV_NATIVE_DRAW`; `engine_core::native_draw::pass`).
pub fn fn_007948d0(e: &mut Engine) {
    engine_core::native_draw::pass(e, engine_core::native_draw::Pass::Menu, fn_007948d0_in);
}

/// [`fn_007948d0`]'s draw.
fn fn_007948d0_in(e: &mut Engine) {
    if menu(e) == 0
        || typed_call!(
            leaf::FAMILY,
            0x0055_9450,
            leaf::word_at_0(e, CAMERA_POINTER)
        ) == 0
    {
        return;
    }
    let object = typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_c4b0,
        crate::cell_refs::fields::model_loader_renderer(e)
    )
    .into_ret()
    .u32();
    typed_call!(
        crate::interface::FAMILY,
        0x0071_48c0,
        crate::interface::methods::interfacemanager_invoke_object_is_kind(
            e,
            crate::word_as(object),
            crate::word_as(0u32),
            crate::word_as(4u32)
        )
    );
    let main = typed_call!(
        crate::game_update::FAMILY,
        0x0045_c670,
        crate::game_update::readers::world_root(e)
    )
    .into_ret()
    .u32();
    let scene = typed_call!(
        crate::ai::FAMILY,
        0x008d_80e0,
        crate::ai::operations::dialogue_package_get_target_of_conversation(e, crate::word_as(main))
    )
    .addr();
    typed_call!(
        crate::culling::FAMILY,
        0x00c4_f270,
        crate::culling::bscullingprocess::fn_00c4f270(
            e,
            crate::word_as(scene),
            crate::word_as(1u32)
        )
    );
    let camera = typed_call!(
        leaf::FAMILY,
        0x0055_9450,
        leaf::word_at_0(e, CAMERA_POINTER)
    );
    let value = x87_quiet_bits(e.mem.u32(RENDER_VALUE_01023934));
    e.call(RENDER_TO_TEXTURE_00709D50, &args![camera, value]);
    e.with_stack(4, |e, node| {
        let object = typed_call!(
            crate::game_update::FAMILY,
            0x004b_7210,
            crate::game_update::readers::platform_swap_word(e)
        )
        .into_ret()
        .u32();
        let rendered = typed_call!(
            crate::interface::FAMILY,
            0x007f_d640,
            crate::interface::operations::ni_pointer_get_offset(e, crate::word_as(object))
        )
        .into_ret()
        .u32();
        typed_call!(
            crate::animation::FAMILY,
            0x0063_3c90,
            crate::animation::queued::pointer_init(
                e,
                crate::word_as(node),
                crate::word_as(rendered)
            )
        );
        let held = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, node));
        typed_call!(
            crate::scene::FAMILY,
            0x004a_0fd0,
            crate::scene::frame::set_accumulator(e, crate::word_as(scene), crate::word_as(held))
        );
        let graph = typed_call!(
            crate::multibound::FAMILY,
            0x0045_0b80,
            crate::multibound::getters::shadow_scene_node(e, crate::word_as(1u32))
        )
        .into_ret()
        .u32();
        typed_call!(
            crate::shader::FAMILY,
            0x00b6_bee0,
            crate::shader::shader_util::accumulate_scene(
                e,
                crate::word_as(camera),
                crate::word_as(graph),
                crate::word_as(scene)
            )
        );
        let held = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, node));
        engine_core::typed_call!(crate::draw::FAMILY, 0x00b6_c0d0, crate::draw::drivers::scene_draw(e, crate::word_as(camera), crate::word_as(held)); words camera, held ; unused 0u32);
        typed_call!(
            crate::scene::FAMILY,
            0x004a_0fd0,
            crate::scene::frame::set_accumulator(e, crate::word_as(scene), crate::word_as(0u32))
        );
        typed_call!(
            crate::culling::FAMILY,
            0x00c4_f2d0,
            crate::culling::bscullingprocess::fn_00c4f2d0(e, crate::word_as(scene))
        );
        typed_call!(
            crate::dispatch::FAMILY,
            0x0045_cec0,
            crate::dispatch::refs::release_held(e, crate::word_as(node))
        );
    });
}

// Typed from 007949f0
/// `LoveTesterMenu::TurnPage` (engine map; `thiscall`, `RET 4`: forward). Records the
/// direction (`011a039c`). Forward below the summary (state 8) moves to the next state,
/// backward above 0 to the previous, each with the page-turn sound (a held handle); a
/// forward turn on the summary instead plays the finish sound and closes the machine
/// ([`fn_007917a0`]) when all points are spent, or plays the refused sound, and answers
/// false; a backward turn at 0 answers false. After a move the dynamic model's controller
/// manager (`NiObjectNET::GetController` with `011f36ac`) plays the page's sequence (see
/// [`page_sequence`]): `DeactivateAll(0.0)`, `0047aab0(sequence, 0, 1, 1.0, 0.0, 0)`,
/// `0047aa40(1)`, `004954c0`. Answers true.
///
/// The exception frame (`FS:[0]`) is not translated.
pub fn love_tester_menu_turn_page(e: &mut Engine, this: Ptr, forward: bool) -> bool {
    let base = this.addr();
    let moved: bool;
    if forward {
        e.mem.set_u8(TURN_FORWARD, 1);
        if e.mem.i32(base + 0x48) < 8 {
            let state = e.mem.u32(base + 0x48);
            e.mem.set_u32(base + 0x48, state.wrapping_add(1));
            moved = true;
            play_sound_held(e, SOUND_PAGE_TURN);
        } else {
            let used = typed_call!(
                crate::interface::FAMILY,
                0x0079_4d80,
                crate::interface::control::special_book_menu_get_total_points_used(
                    e,
                    crate::word_as(this)
                )
            )
            .into_ret()
            .u32();
            if used == e.mem.u32(base + 0x58) {
                play_sound(e, SOUND_FINISH);
                typed_call!(
                    crate::interface::FAMILY,
                    0x0079_17a0,
                    crate::interface::lovetestermenu::fn_007917a0(e)
                );
            } else {
                play_sound(e, SOUND_REFUSED);
            }
            return false;
        }
    } else {
        e.mem.set_u8(TURN_FORWARD, 0);
        if e.mem.i32(base + 0x48) > 0 {
            let state = e.mem.u32(base + 0x48);
            e.mem.set_u32(base + 0x48, state.wrapping_sub(1));
            moved = true;
            play_sound_held(e, SOUND_PAGE_TURN);
        } else {
            return false;
        }
    }
    if moved {
        let model = e.mem.u32(menu(e) + 0x5c);
        let manager = typed_call!(
            crate::scene::FAMILY,
            0x00a5_c570,
            crate::scene::passes::get_controller(
                e,
                crate::word_as(model),
                crate::word_as(MANAGER_ARGUMENT_011F36AC)
            )
        )
        .addr();
        if manager != 0 {
            let sequence = page_sequence(e, base, manager);
            if sequence != 0 {
                typed_call!(
                    crate::animation::FAMILY,
                    0x0048_fef0,
                    crate::animation::anim_object::deactivate_all(
                        e,
                        crate::word_as(manager),
                        crate::word_as(0.0f32)
                    )
                );
                typed_call!(
                    crate::forms::FAMILY,
                    0x0047_aab0,
                    crate::forms::components::bgsopencloseform_invoke_sequence_activate(
                        e,
                        crate::word_as(manager),
                        crate::word_as(sequence),
                        crate::word_as(0u32),
                        crate::word_as(1u32),
                        crate::word_as(1.0f32),
                        crate::word_as(0.0f32),
                        crate::word_as(0u32)
                    )
                );
                typed_call!(
                    crate::game_update::FAMILY,
                    0x0047_aa40,
                    crate::game_update::cell_frame::manager_set_active(
                        e,
                        crate::word_as(manager),
                        crate::word_as(1u32)
                    )
                );
                typed_call!(
                    crate::animation::FAMILY,
                    0x0049_54c0,
                    crate::animation::anim_object::reset_last_scaled_time(
                        e,
                        crate::word_as(sequence)
                    )
                );
            }
        }
    }
    true
}

// Typed from 00794ff0
/// `LoveTesterMenu::ActorValueButton::ActorValueButton` (engine map; `cdecl` with variable
/// arguments: the button, the click and refresh functions, the object name, the actor
/// value, a count, then that many text items): constructs the button part
/// ([`fn_00794e70`]) and `AffectedFields` (+0x14, `00723fa0`), keeps the actor value
/// (+0x24) and adds each text item (`007cb2e0` with the address of its argument word).
/// Returns the button.
///
/// The exception frame (`FS:[0]`) is not translated.
pub fn love_tester_menu_actor_value_button(e: &mut Engine, words: TailWords) -> u32 {
    let button = words[0];
    typed_call!(
        crate::interface::FAMILY,
        0x0079_4e70,
        crate::interface::menu_navigation::love_tester_button_construct(
            e,
            crate::word_as(button),
            crate::word_as(words[1]),
            crate::word_as(words[2]),
            crate::word_as(words[3])
        )
    );
    typed_call!(
        crate::interface::FAMILY,
        0x0072_3fa0,
        crate::interface::menu_manager_p2::fn_00723fa0(e, crate::word_as(button + 0x14))
    );
    e.mem.set_u32(button + 0x24, words[4]);
    let count = words[5] as i32;
    let extra = (count.max(0) as usize).min(words.len().saturating_sub(6));
    e.with_stack(4 * extra.max(1) as u32, |e, items| {
        for (i, word) in words[6..6 + extra].iter().enumerate() {
            e.mem.set_u32(items.addr() + 4 * i as u32, *word);
        }
        for i in 0..count {
            // The exe reads the argument words in place; past the given words it reads
            // the caller's stack, which this model does not have (it stops loudly).
            let slot = items.addr() + 4 * i as u32;
            assert!(
                (i as usize) < extra,
                "00794ff0: count {count} reads past the {extra} item words given"
            );
            typed_call!(
                crate::ai::FAMILY,
                0x007c_b2e0,
                crate::ai::components::hitdata_update_array_reserve_slot(
                    e,
                    crate::word_as(button + 0x14),
                    crate::word_as(slot)
                )
            );
        }
    });
    button
}

// Typed from 007950b0
/// The `LoveTesterTextItem` setup (unnamed in the engine map; `thiscall`, `RET 0x18`: the
/// refresh function, two object names, the actor value, a byte choosing the dynamic model
/// (+0x5c, set) or the cabinet (+0x60), the threshold): keeps the function, actor value and
/// threshold, takes the first object (`pTextObj[0]`, +0xc) by name and its shader property
/// (`pText[0]`, +4); with a second name the same for `pTextObj[1]` (+0x10) and `pText[1]`
/// (+8), else both null. Returns `this`.
///
/// The exception frame (`FS:[0]`) is not translated.
#[allow(clippy::too_many_arguments)]
pub fn fn_007950b0(
    e: &mut Engine,
    this: Ptr,
    refresh: u32,
    name: u32,
    second_name: u32,
    actor_value: u32,
    dynamic: u8,
    threshold: u32,
) -> Ptr {
    let base = this.addr();
    e.mem.set_u32(base, refresh);
    e.mem.set_u32(base + 0x14, actor_value);
    e.mem.set_u32(base + 0x18, threshold);
    let model_field = if dynamic != 0 { 0x5c } else { 0x60 };
    let model = e.mem.u32(menu(e) + model_field);
    let object = object_by_name(e, model, name);
    e.mem.set_u32(base + 0xc, object);
    let object = e.mem.u32(base + 0xc);
    let property = shader_property(e, object);
    e.mem.set_u32(base + 4, property);
    if second_name != 0 {
        let model = e.mem.u32(menu(e) + model_field);
        let object = object_by_name(e, model, second_name);
        e.mem.set_u32(base + 0x10, object);
        let object = e.mem.u32(base + 0x10);
        let property = shader_property(e, object);
        e.mem.set_u32(base + 8, property);
    } else {
        e.mem.set_u32(base + 0x10, 0);
        e.mem.set_u32(base + 8, 0);
    }
    this
}

/// Shows texture `texture` on the shader property `property` (its slot +0xf0 with 0, 0).
fn show_texture(e: &mut Engine, property: u32, texture: u32) {
    e.vcall(property, 0xf0, &args![0u32, 0u32, texture]);
}

// Typed from 007953f0
/// The points text's refresh (unnamed in the engine map; `cdecl`, the item, which needs
/// both `pText` set): the remaining points (+0x58 minus `GetTotalPointsUsed`) as two digits
/// (tens limited to 9, units 0 for a negative remainder), each shown with the digit's
/// texture (`spAVValues`) after `00450f90(0)` on its object; the tens digit shows the 0
/// texture when it is not above 0.
pub fn fn_007953f0(e: &mut Engine, item: u32) {
    if e.mem.u32(item + 4) == 0 || e.mem.u32(item + 8) == 0 {
        return;
    }
    let instance = menu(e);
    let used = typed_call!(
        crate::interface::FAMILY,
        0x0079_4d80,
        crate::interface::control::special_book_menu_get_total_points_used(
            e,
            crate::word_as(instance)
        )
    )
    .into_ret()
    .i32();
    let remaining = e.mem.i32(menu(e) + 0x58).wrapping_sub(used);
    let capped = if remaining / 10 < 9 {
        remaining / 10
    } else {
        9
    };
    let tens = if capped > 0 {
        if remaining / 10 < 9 {
            remaining / 10
        } else {
            9
        }
    } else {
        0
    };
    let units = if remaining % 10 >= 0 {
        remaining % 10
    } else {
        0
    };
    let object = e.mem.u32(item + 0xc);
    typed_call!(
        crate::scene::FAMILY,
        0x0045_0f90,
        crate::scene::trees::set_app_culled(e, crate::word_as(object), crate::word_as(0u32))
    );
    let slot = if tens > 0 {
        menu(e) + (tens as u32) * 4 + 0x1c4
    } else {
        menu(e) + 0x1c4
    };
    let texture = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, slot));
    let text = e.mem.u32(item + 4);
    show_texture(e, text, texture);
    let object = e.mem.u32(item + 0x10);
    typed_call!(
        crate::scene::FAMILY,
        0x0045_0f90,
        crate::scene::trees::set_app_culled(e, crate::word_as(object), crate::word_as(0u32))
    );
    let slot = menu(e)
        .wrapping_add((units as u32).wrapping_mul(4))
        .wrapping_add(0x1c4);
    let texture = typed_call!(leaf::FAMILY, 0x0055_9450, leaf::word_at_0(e, slot));
    let text = e.mem.u32(item + 8);
    show_texture(e, text, texture);
}

/// Calls the function at `offset` of each element of `array` with the element (`cdecl`).
fn call_each(e: &mut Engine, array: impl Fn(&Engine) -> u32, offset: u32) {
    let mut i = 0u32;
    loop {
        let items = array(e);
        if i >= array_size(e, items) {
            break;
        }
        let items = array(e);
        let item = element(e, items, i);
        let items = array(e);
        let again = element(e, items, i);
        let function = e.mem.u32(again + offset);
        e.call(function, &args![item]);
        i += 1;
    }
}

// Typed from 00795e20
/// `LoveTesterMenu::RefreshPage` (engine map; `thiscall`). Nothing past the summary
/// (state above 8). With an instance: each glow's card (`LightBulbGlows`, +0x74) is hidden
/// (`00450f90`) while the page's value (the player's value of [`fn_00794d30`], 0 without
/// one) is below its `m_nValueToGlowAt`; the bulbs (+0x64) are walked, their threshold read.
/// Then the page's text items and buttons, and the global page's text items and buttons,
/// get their refresh functions (`pfRefreshField`, `pfRefresh`).
pub fn love_tester_menu_refresh_page(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    if e.mem.i32(base + 0x48) > 8 {
        return;
    }
    if menu(e) != 0 {
        let instance = menu(e);
        let mut value = 0i32;
        if e.inline_helper()
            .call(0x0079_4d30, &engine_core::args![Ptr::<()>::new(instance)])
            .i32()
            != -1
        {
            let instance = menu(e);
            let index = e
                .inline_helper()
                .call(0x0079_4d30, &engine_core::args![Ptr::<()>::new(instance)])
                .i32() as u32;
            value = player_value(e, index);
        }
        let mut i = 0u32;
        while i < array_size(e, menu(e) + 0x64) {
            let bulbs = menu(e) + 0x64;
            let bulb = element(e, bulbs, i);
            let _threshold = e.mem.u32(bulb + 0x18);
            let bulbs = menu(e) + 0x64;
            typed_call!(
                crate::pathing::FAMILY,
                0x006a_7ad0,
                crate::pathing::search::element(e, crate::word_as(bulbs), crate::word_as(i))
            );
            i += 1;
        }
        let mut i = 0u32;
        while i < array_size(e, menu(e) + 0x74) {
            let glows = menu(e) + 0x74;
            let glow = element(e, glows, i);
            let threshold = e.mem.i32(glow + 4);
            let glows = menu(e) + 0x74;
            let glow = element(e, glows, i);
            if e.mem.u32(glow) != 0 {
                let culled = u32::from(value < threshold);
                let glows = menu(e) + 0x74;
                let glow = element(e, glows, i);
                let card = e.mem.u32(glow);
                typed_call!(
                    crate::scene::FAMILY,
                    0x0045_0f90,
                    crate::scene::trees::set_app_culled(
                        e,
                        crate::word_as(card),
                        crate::word_as(culled)
                    )
                );
            }
            i += 1;
        }
    }
    call_each(e, move |e| base + (e.mem.u32(base + 0x48) << 5) + 0x94, 0);
    call_each(e, move |e| base + (e.mem.u32(base + 0x48) << 5) + 0x84, 4);
    call_each(e, move |_| base + 0x1b4, 0);
    call_each(e, move |_| base + 0x1a4, 4);
}

/// One texture of [`love_tester_menu_load_button_and_text_images`]: the path formatted
/// into a 0x104-byte buffer (`00406d00` with `format` and `words`), swapped for the
/// platform's language (`SwapPlatformLanguageTexturePath` into a second buffer) and loaded
/// into `slot` (`TES::CreateTextureImage` on the object at `011dea10`, with 0, 0).
fn load_texture(e: &mut Engine, buffers: u32, format: u32, words: &[u32], slot: u32) {
    let path = buffers;
    let swapped = buffers + 0x104;
    let mut call = vec![path, 0x104, format];
    call.extend_from_slice(words);
    e.call(FORMAT, &call);
    typed_call!(
        crate::forms::FAMILY,
        0x004b_7240,
        crate::forms::impact_records::swap_platform_language_texture_path(
            e,
            crate::word_as(path),
            crate::word_as(swapped),
            crate::word_as(0x104u32)
        )
    );
    let tes = e.mem.u32(TES_011DEA10);
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0045_68c0,
        crate::cell_refs::tes::tes_create_texture_image(
            e,
            crate::word_as(tes),
            crate::word_as(swapped),
            crate::word_as(slot),
            crate::word_as(0u32),
            crate::word_as(0u32)
        )
    );
}

// Typed from 00796100
/// `LoveTesterMenu::LoadButtonAndTextImages` (engine map; `thiscall`): loads the machine's
/// textures (see [`load_texture`]): +0x228 and +0x22c (format `0101996c` with `01074c9c`
/// and `01074cc0` / `01074c78`), the eleven value digits +0x1c4.. (`01074c4c` with
/// `01074c58`, `01074c6c` and the index), the four points images +0x1f0.. (`01074c4c` with
/// `01074c9c`, `01074c40` and 1 to 4), then, with the language suffix (`0101fd1c` when
/// `00709d40` answers true, else `0101fd24`, copied into five bytes), the button images
/// +0x204, +0x200, +0x208, +0x210, +0x214 (`01074c2c` with `01074c58`, the suffix and
/// `01074c38`, `01074c24`, `01074c1c`, `01074c00`, `01074bf8`) and +0x20c, +0x218..+0x224
/// (`01074c08` with `01074c9c`/`01074c58` and `01074c14`, `01074be8`, `01074bd8`, `01074bc8`,
/// `01074bb8`).
///
/// The /GS stack cookie check (`00ec408c`) is not translated.
pub fn love_tester_menu_load_button_and_text_images(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.with_stack(0x210, |e, locals| {
        let buffers = locals.addr();
        let suffix = locals.addr() + 0x208;
        load_texture(
            e,
            buffers,
            0x0101_996c,
            &[0x0107_4c9c, 0x0107_4cc0],
            base + 0x228,
        );
        load_texture(
            e,
            buffers,
            0x0101_996c,
            &[0x0107_4c9c, 0x0107_4c78],
            base + 0x22c,
        );
        for i in 0..0xbu32 {
            load_texture(
                e,
                buffers,
                0x0107_4c4c,
                &[0x0107_4c58, 0x0107_4c6c, i],
                base + i * 4 + 0x1c4,
            );
        }
        for i in 1..5u32 {
            load_texture(
                e,
                buffers,
                0x0107_4c4c,
                &[0x0107_4c9c, 0x0107_4c40, i],
                base + i * 4 + 0x1ec,
            );
        }
        let language = if e.call(LANGUAGE_00709D40, &args![]).u8() != 0 {
            0x0101_fd1c
        } else {
            0x0101_fd24
        };
        typed_call!(
            crate::crt::FAMILY,
            0x0040_6d30,
            crate::crt::game_wrappers::strcpy_s(
                e,
                crate::word_as(suffix),
                crate::word_as(5u32),
                crate::word_as(language)
            )
        );
        for (name, slot) in [
            (0x0107_4c38u32, 0x204u32),
            (0x0107_4c24, 0x200),
            (0x0107_4c1c, 0x208),
        ] {
            load_texture(
                e,
                buffers,
                0x0107_4c2c,
                &[0x0107_4c58, suffix, name],
                base + slot,
            );
        }
        load_texture(
            e,
            buffers,
            0x0107_4c08,
            &[0x0107_4c9c, 0x0107_4c14],
            base + 0x20c,
        );
        for (name, slot) in [(0x0107_4c00u32, 0x210u32), (0x0107_4bf8, 0x214)] {
            load_texture(
                e,
                buffers,
                0x0107_4c2c,
                &[0x0107_4c58, suffix, name],
                base + slot,
            );
        }
        for (name, slot) in [
            (0x0107_4be8u32, 0x218u32),
            (0x0107_4bd8, 0x21c),
            (0x0107_4bc8, 0x220),
            (0x0107_4bb8, 0x224),
        ] {
            load_texture(e, buffers, 0x0107_4c08, &[0x0107_4c58, name], base + slot);
        }
    });
}

/// Callees and data of [`love_tester_menu_init_machine`] (`thiscall` unless noted).
/// `ModelLoader::LoadFile` (6 words) on the loader at `011c3b3c`.
const LOAD_FILE: u32 = 0x0044_7080;
/// `SwapPlatformLanguageTextures` (`cdecl`, the model).
const SWAP_LANGUAGE_TEXTURES: u32 = 0x004b_7660;
/// `NiMatrix3::MakeXRotation` (the angle).
const MAKE_X_ROTATION: u32 = 0x0052_4ac0;
/// Unnamed in the engine map: another one-angle matrix setup, on the second matrix.
const ROTATION_004A0C90: u32 = 0x004a_0c90;
/// `NiMatrix3::operator*` (the result's address, the other matrix; answers the result).
const MATRIX_PRODUCT: u32 = 0x0043_f8d0;
/// Unnamed (no words, no `this`): the screen height (`004dc1f0`) loaded into `ST0` (`FILD`).
const SCREEN_HEIGHT_00706E50: u32 = 0x0070_6e50;
/// Unnamed one-word setters of the models: `00440490` (a float), `0043fa80` (a matrix).
const MODEL_SET_00440490: u32 = 0x0044_0490;
const MODEL_SET_MATRIX_0043FA80: u32 = 0x0043_fa80;
/// `NiTimeController::StartAnimations` (`cdecl`, the object).
const START_ANIMATIONS: u32 = 0x00a6_d2d0;
/// The float at `this + 0xc` in `ST0` (`0084d030`, also the frame timer's elapsed time).
const VALUE_AT_12_0084D030: u32 = FRAME_TIME_0084D030;
/// `ShadowSceneNode::AddAllLightsFromNode_Recurse` (the node, a float).
const ADD_ALL_LIGHTS_FROM_NODE: u32 = 0x00b5_ca70;
/// `ShadowSceneNode::AddLight` (the light, a word).
const ADD_LIGHT: u32 = 0x00b5_c940;
/// The light's constructor (`00a7d670`, unnamed; on a 0xfc-byte block).
const LIGHT_CONSTRUCTOR_00A7D670: u32 = 0x00a7_d670;
/// Unnamed one-word setters of the light: two points (`00440460`, `004bc2e0`), a point
/// (`0050dd50`) and a float (`0050dd20`).
const LIGHT_SET_00440460: u32 = 0x0044_0460;
const LIGHT_SET_004BC2E0: u32 = 0x004b_c2e0;
const LIGHT_SET_0050DD50: u32 = 0x0050_dd50;
const LIGHT_SET_0050DD20: u32 = 0x0050_dd20;
/// The allocation `00401000` (`cdecl`, the size).
const ALLOCATE_00401000: u32 = 0x0040_1000;
/// The glow's setup (`004b0680`, unnamed; the card object and the value to glow at).
const GLOW_SETUP_004B0680: u32 = 0x004b_0680;
/// Float constants the code loads: π/2 (`0101ff38`), π (`0102b3c8`), the tilt
/// (`01074b90`), the height limit (a double, 640.0, `01074b88`), the two placements
/// (`01074b7c`, `01074b80`), the light radius scale (a double, `0102fc70`) and the light's
/// grey level (`01019de0`).
const HALF_PI_0101FF38: u32 = 0x0101_ff38;
const PI_0102B3C8: u32 = 0x0102_b3c8;
const TILT_01074B90: u32 = 0x0107_4b90;
const HEIGHT_LIMIT_01074B88: u32 = 0x0107_4b88;
const PLACE_01074B7C: u32 = 0x0107_4b7c;
const PLACE_01074B80: u32 = 0x0107_4b80;
const RADIUS_SCALE_0102FC70: u32 = 0x0102_fc70;
const GREY_01019DE0: u32 = 0x0101_9de0;
/// `"Forward"`.
const FORWARD_SEQUENCE: u32 = 0x0104_8458;
/// The glow name formats: `"P1_PointVal_0%i_GLOW:%i"`, `"P1_PointVal_0%i_GLOW"`,
/// `"P1_PointVal_10_GLOW:%i"`, `"P1_PointVal_10_GLOW"`.
const GLOW_NAME_DIGIT_PART: u32 = 0x0107_4b24;
const GLOW_NAME_DIGIT: u32 = 0x0107_4b0c;
const GLOW_NAME_TEN_PART: u32 = 0x0107_4af4;
const GLOW_NAME_TEN: u32 = 0x0107_4ae0;
/// The click and refresh functions the buttons and text items keep (`cdecl`, the item).
const CLICK_VALUE_DOWN_007958E0: u32 = 0x0079_58e0;
const CLICK_VALUE_UP: u32 = 0x0079_5b30;
const CLICK_NEXT_PAGE: u32 = 0x0079_5c60;
const CLICK_PREVIOUS_PAGE: u32 = 0x0079_5ca0;
const CLICK_CLOSE: u32 = 0x0079_5ce0;
const CLICK_SUMMARY_DOWN_007957C0: u32 = 0x0079_57c0;
const CLICK_SUMMARY_UP_00795A00: u32 = 0x0079_5a00;
const REFRESH_DOWN: u32 = 0x0079_5580;
const REFRESH_UP: u32 = 0x0079_5630;
const REFRESH_NEXT: u32 = 0x0079_5700;
const REFRESH_PREVIOUS: u32 = 0x0079_5780;
const REFRESH_VALUE_TEXT: u32 = 0x0079_5390;
const REFRESH_POINTS_TEXT: u32 = 0x0079_53f0;
/// The summary page's rows: actor value, then the names of its value text, down button and
/// up button (`"Index_StrengthPointVal:0"`, `"Index_StrengthDecrease_Btn:0"`, ...).
const SUMMARY_ROWS: [(u32, u32, u32, u32); 7] = [
    (5, 0x0107_4a80, 0x0107_4a60, 0x0107_4a40),
    (6, 0x0107_4a24, 0x0107_4a04, 0x0107_49e4),
    (7, 0x0107_49c8, 0x0107_49a8, 0x0107_4988),
    (8, 0x0107_496c, 0x0107_494c, 0x0107_492c),
    (9, 0x0107_490c, 0x0107_48e8, 0x0107_48c4),
    (10, 0x0107_48ac, 0x0107_4890, 0x0107_4874),
    (11, 0x0107_485c, 0x0107_4840, 0x0107_4824),
];

/// The size of [`love_tester_menu_init_machine`]'s frame model: a local at `EBP - n` is at
/// `top - n` (see [`Frame`]).
const INIT_FRAME: u32 = 0x3f0;

/// The locals of [`love_tester_menu_init_machine`], at the exe's own `EBP` offsets.
#[derive(Clone, Copy)]
struct Frame {
    top: u32,
}

/// Stores `item` in the stack word `slot` and adds it (through the word's address) to the
/// array (`BSSimpleArray::AddUninitialized`, `007cb2e0`).
fn add_item(e: &mut Engine, array: u32, slot: u32, item: u32) {
    e.mem.set_u32(slot, item);
    typed_call!(
        crate::ai::FAMILY,
        0x007c_b2e0,
        crate::ai::components::hitdata_update_array_reserve_slot(
            e,
            crate::word_as(array),
            crate::word_as(slot)
        )
    );
}

/// A love tester button ([`fn_00794e70`]) in a 0x14-byte block (`00401000`), or null when
/// the allocation fails.
fn new_button(e: &mut Engine, click: u32, refresh: u32, name: u32) -> u32 {
    let block = typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, crate::word_as(0x14u32))
    )
    .into_ret()
    .u32();
    if block == 0 {
        return 0;
    }
    e.inline_helper()
        .call(
            0x0079_4e70,
            &args![Ptr::<()>::new(block), click, refresh, name],
        )
        .ptr::<()>()
        .addr()
}

/// An actor value button ([`love_tester_menu_actor_value_button`] with `words` after the
/// button) in a 0x28-byte block, or null when the allocation fails.
fn new_value_button(e: &mut Engine, words: &[u32]) -> u32 {
    let block = typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, crate::word_as(0x28u32))
    )
    .into_ret()
    .u32();
    if block == 0 {
        return 0;
    }
    let mut all = vec![block];
    all.extend_from_slice(words);
    typed_call!(
        crate::interface::FAMILY,
        0x0079_4ff0,
        crate::interface::lovetestermenu::love_tester_menu_actor_value_button(
            e,
            TailWords::new(&all)
        )
    )
    .into_ret()
    .u32()
}

/// A text item ([`fn_007950b0`]: the refresh function, the names, the actor value, the
/// dynamic model, threshold 0) in a 0x1c-byte block, or null when the allocation fails.
fn new_text_item(e: &mut Engine, refresh: u32, name: u32, second_name: u32, value: u32) -> u32 {
    let block = typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, crate::word_as(0x1cu32))
    )
    .into_ret()
    .u32();
    if block == 0 {
        return 0;
    }
    typed_call!(
        crate::interface::FAMILY,
        0x0079_50b0,
        crate::interface::lovetestermenu::fn_007950b0(
            e,
            crate::word_as(Ptr::<()>::new(block)),
            crate::word_as(refresh),
            crate::word_as(name),
            crate::word_as(second_name),
            crate::word_as(value),
            crate::word_as(1),
            crate::word_as(0)
        )
    )
    .into_ret()
    .ptr::<()>()
    .addr()
}

/// The cabinet's (+0x60 of the instance) object named by the text at `text`, through a
/// string built at `string` (left for the caller to destroy).
fn cabinet_object(e: &mut Engine, string: u32, text: u32) -> u32 {
    let name = typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_8170,
        crate::cell_refs::methods::fixed_string_construct(
            e,
            crate::word_as(string),
            crate::word_as(text)
        )
    )
    .addr();
    let cabinet = e.mem.u32(menu(e) + 0x60);
    e.vcall(cabinet, 0x9c, &args![name]).u32()
}

/// One light bulb glow: when the cabinet has an object named by the text at `text` (looked
/// up through the string at `string`), an 8-byte glow (`00401000`) is set up with the object
/// (looked up again through `second_string`) and `value` (`004b0680`) and added to
/// `LightBulbGlows` (+0x74) through the stack word `slot` (null when the allocation failed).
fn add_glow(e: &mut Engine, text: u32, string: u32, second_string: u32, slot: u32, value: u32) {
    let found = cabinet_object(e, string, text);
    typed_call!(
        crate::cell_refs::FAMILY,
        0x0043_81b0,
        crate::cell_refs::operations::fixed_string_destruct(e, crate::word_as(string))
    );
    if found == 0 {
        return;
    }
    let block = typed_call!(
        crate::crt::FAMILY,
        0x0040_1000,
        crate::crt::crt_a::operator_new(e, crate::word_as(8u32))
    )
    .into_ret()
    .u32();
    let glow = if block != 0 {
        let object = cabinet_object(e, second_string, text);
        typed_call!(
            crate::animation::FAMILY,
            0x004b_0680,
            crate::animation::anim_note_receiver::construct_type(
                e,
                crate::word_as(block),
                crate::word_as(object),
                crate::word_as(value)
            )
        )
        .addr()
    } else {
        0
    };
    if block != 0 {
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_81b0,
            crate::cell_refs::operations::fixed_string_destruct(e, crate::word_as(second_string))
        );
    }
    let glows = menu(e) + 0x74;
    add_item(e, glows, slot, glow);
}

/// The models of [`love_tester_menu_init_machine`]: both are loaded (`ModelLoader::LoadFile`
/// with 0, 1, 0, 0, 0) into the instance (+0x5c, +0x60) and get the platform's language
/// textures. The rotation is `MakeXRotation(π/2)` times `004a0c90(π)`, then times
/// `MakeXRotation` of the tilt (`NiMatrix3::operator*`, each product copied back). Each
/// model gets `00440490(1.0)`, the translation (0, `01074b7c`, `01074b80`) when the screen
/// height (`00706e50`) is at most 640.0, else (0, `01074b7c`, `01074b7c`), and the rotation
/// (`0043fa80`); then each is updated at 0.0 (`0043d410`, `00a59c60`).
fn init_models(e: &mut Engine, frame: Frame) {
    for (field, model) in [(0x5cu32, DYNAMIC_MODEL), (0x60, CABINET_MODEL)] {
        let loader = e.mem.u32(MODEL_LOADER);
        let loaded = typed_call!(
            crate::cell_refs::FAMILY,
            0x0044_7080,
            crate::cell_refs::model_requests::model_loader_load_file(
                e,
                crate::word_as(loader),
                crate::word_as(model),
                crate::word_as(0u32),
                crate::word_as(1u32),
                crate::word_as(0u32),
                crate::word_as(0u32),
                crate::word_as(0u32)
            )
        )
        .addr();
        e.mem.set_u32(menu(e) + field, loaded);
        let loaded = e.mem.u32(menu(e) + field);
        typed_call!(
            crate::forms::FAMILY,
            0x004b_7660,
            crate::forms::impact_records::swap_platform_language_textures(
                e,
                crate::word_as(loaded)
            )
        );
    }
    let rotation = frame.at(0x4c);
    let turn = frame.at(0x9c);
    typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, rotation));
    typed_call!(leaf::FAMILY, 0x0068_15c0, leaf::same_word(e, turn));
    let angle = x87_quiet_bits(e.mem.u32(HALF_PI_0101FF38));
    typed_call!(
        crate::forms::FAMILY,
        0x0052_4ac0,
        crate::forms::impact_records::nimatrix3_make_x_rotation(
            e,
            crate::word_as(rotation),
            crate::word_as(angle)
        )
    );
    let angle = x87_quiet_bits(e.mem.u32(PI_0102B3C8));
    typed_call!(
        crate::cell_refs::FAMILY,
        0x004a_0c90,
        crate::cell_refs::bgsdecalmanager::fn_004a0c90(
            e,
            crate::word_as(turn),
            crate::word_as(angle)
        )
    );
    let product = typed_call!(
        crate::dispatch::FAMILY,
        0x0043_f8d0,
        crate::dispatch::math::multiply(
            e,
            crate::word_as(rotation),
            crate::word_as(frame.at(0x148)),
            crate::word_as(turn)
        )
    )
    .addr();
    copy_matrix(e, product, rotation);
    let angle = x87_quiet_bits(e.mem.u32(TILT_01074B90));
    typed_call!(
        crate::forms::FAMILY,
        0x0052_4ac0,
        crate::forms::impact_records::nimatrix3_make_x_rotation(
            e,
            crate::word_as(turn),
            crate::word_as(angle)
        )
    );
    let product = typed_call!(
        crate::dispatch::FAMILY,
        0x0043_f8d0,
        crate::dispatch::math::multiply(
            e,
            crate::word_as(rotation),
            crate::word_as(frame.at(0x16c)),
            crate::word_as(turn)
        )
    )
    .addr();
    copy_matrix(e, product, rotation);
    let height = e.call(SCREEN_HEIGHT_00706E50, &args![]).f64();
    // FCOMP double; TEST AH,0x41; JP: set when below or equal (not when unordered).
    let small = height <= e.mem.f64(HEIGHT_LIMIT_01074B88);
    let last = if small {
        PLACE_01074B80
    } else {
        PLACE_01074B7C
    };
    for field in [0x5cu32, 0x60] {
        let model = e.mem.u32(menu(e) + field);
        typed_call!(
            crate::animation::FAMILY,
            0x0044_0490,
            crate::animation::bone::set_scale(e, crate::word_as(model), crate::word_as(1.0f32))
        );
        let z = x87_quiet_bits(e.mem.u32(last));
        let y = x87_quiet_bits(e.mem.u32(PLACE_01074B7C));
        let model = e.mem.u32(menu(e) + field);
        typed_call!(
            crate::forms::FAMILY,
            0x004b_c1f0,
            crate::forms::run_004baf10::fn_004bc1f0(
                e,
                crate::word_as(model),
                crate::word_as(0.0f32),
                crate::word_as(y),
                crate::word_as(z)
            )
        );
        let model = e.mem.u32(menu(e) + field);
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_fa80,
            crate::cell_refs::reference_lifecycle::modelloader_initialize_count(
                e,
                crate::word_as(model),
                crate::word_as(rotation)
            )
        );
    }
    let first = frame.at(0x28);
    let second = frame.at(0x1c);
    typed_call!(
        crate::game_update::FAMILY,
        0x0043_d410,
        crate::game_update::frame::update_data_new(
            e,
            crate::word_as(first),
            crate::word_as(0.0f32),
            crate::word_as(0u32),
            crate::word_as(0u32)
        )
    );
    typed_call!(
        crate::game_update::FAMILY,
        0x0043_d410,
        crate::game_update::frame::update_data_new(
            e,
            crate::word_as(second),
            crate::word_as(0.0f32),
            crate::word_as(0u32),
            crate::word_as(0u32)
        )
    );
    let model = e.mem.u32(menu(e) + 0x5c);
    typed_call!(
        crate::scene::FAMILY,
        0x00a5_9c60,
        crate::scene::walk::update(e, crate::word_as(model), crate::word_as(first))
    );
    let model = e.mem.u32(menu(e) + 0x60);
    typed_call!(
        crate::scene::FAMILY,
        0x00a5_9c60,
        crate::scene::walk::update(e, crate::word_as(model), crate::word_as(second))
    );
}

/// `REP MOVSD` of a 3x3 matrix (9 words) from `source` to `destination`.
fn copy_matrix(e: &mut Engine, source: u32, destination: u32) {
    for i in 0..9 {
        let word = e.mem.u32(source + 4 * i);
        e.mem.set_u32(destination + 4 * i, word);
    }
}

/// The animation of [`love_tester_menu_init_machine`]: the frame timer (+0x50) advances by
/// the elapsed time (`0084d030` on `011f6394`); the dynamic model's controller manager
/// (`NiObjectNET::GetController` with `011f36ac`) plays `"Forward"` (`0047a520`;
/// `DeactivateAll(0.0)`, `0047aab0(sequence, 0, 1, 1.0, 0.0, 0)`, `0047aa40(1)`,
/// `004954c0`); the animations start on `this`'s model (`NiTimeController::StartAnimations`).
/// From the manager up (`004a8a90`), the first object with `00653270(011f36bc, ..)` gets an
/// update at 0.0 (its slot +0x94 with a block from `0043d410`). Then `this`'s model is
/// updated at 0.0.
fn start_machine(e: &mut Engine, this: u32, frame: Frame) {
    let elapsed = typed_call!(
        crate::scripts::FAMILY,
        0x0084_d030,
        crate::scripts::run::float_at_c(e, crate::word_as(TIMER_011F6394))
    )
    .into_ret()
    .f64();
    let timer = x87_store32(x87_add(elapsed, x87_m32(e.mem.u32(menu(e) + 0x50))));
    e.mem.set_u32(menu(e) + 0x50, timer);
    let model = e.mem.u32(menu(e) + 0x5c);
    let manager = typed_call!(
        crate::scene::FAMILY,
        0x00a5_c570,
        crate::scene::passes::get_controller(
            e,
            crate::word_as(model),
            crate::word_as(MANAGER_ARGUMENT_011F36AC)
        )
    )
    .addr();
    if manager != 0 {
        let string = frame.at(0x170);
        let name = typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_8170,
            crate::cell_refs::methods::fixed_string_construct(
                e,
                crate::word_as(string),
                crate::word_as(FORWARD_SEQUENCE)
            )
        )
        .addr();
        let sequence = typed_call!(
            crate::forms::FAMILY,
            0x0047_a520,
            crate::forms::bgsopencloseform::fn_0047a520(
                e,
                crate::word_as(manager),
                crate::word_as(name)
            )
        )
        .into_ret()
        .u32();
        typed_call!(
            crate::cell_refs::FAMILY,
            0x0043_81b0,
            crate::cell_refs::operations::fixed_string_destruct(e, crate::word_as(string))
        );
        if sequence != 0 {
            typed_call!(
                crate::animation::FAMILY,
                0x0048_fef0,
                crate::animation::anim_object::deactivate_all(
                    e,
                    crate::word_as(manager),
                    crate::word_as(0.0f32)
                )
            );
            typed_call!(
                crate::forms::FAMILY,
                0x0047_aab0,
                crate::forms::components::bgsopencloseform_invoke_sequence_activate(
                    e,
                    crate::word_as(manager),
                    crate::word_as(sequence),
                    crate::word_as(0u32),
                    crate::word_as(1u32),
                    crate::word_as(1.0f32),
                    crate::word_as(0.0f32),
                    crate::word_as(0u32)
                )
            );
            typed_call!(
                crate::game_update::FAMILY,
                0x0047_aa40,
                crate::game_update::cell_frame::manager_set_active(
                    e,
                    crate::word_as(manager),
                    crate::word_as(1u32)
                )
            );
            typed_call!(
                crate::animation::FAMILY,
                0x0049_54c0,
                crate::animation::anim_object::reset_last_scaled_time(e, crate::word_as(sequence))
            );
        }
    }
    let model = e.mem.u32(this + 0x5c);
    typed_call!(
        crate::nimain::FAMILY,
        0x00a6_d2d0,
        crate::nimain::time_controller::start_animations(e, crate::word_as(model))
    );
    let mut node = manager;
    while node != 0 {
        let found = typed_call!(
            crate::dispatch::FAMILY,
            0x0065_3270,
            crate::dispatch::scene::cast_if(
                e,
                crate::word_as(MANAGER_ARGUMENT_011F36BC),
                crate::word_as(node)
            )
        )
        .into_ret()
        .u32();
        if found != 0 {
            let block = frame.at(0xb4);
            typed_call!(
                crate::game_update::FAMILY,
                0x0043_d410,
                crate::game_update::frame::update_data_new(
                    e,
                    crate::word_as(block),
                    crate::word_as(0.0f32),
                    crate::word_as(0u32),
                    crate::word_as(0u32)
                )
            );
            e.vcall(node, 0x94, &args![block]);
            break;
        }
        node = typed_call!(
            crate::dispatch::FAMILY,
            0x004a_8a90,
            crate::dispatch::scene::next_controller(e, crate::word_as(node))
        )
        .into_ret()
        .u32();
    }
    let block = frame.at(0x70);
    typed_call!(
        crate::game_update::FAMILY,
        0x0043_d410,
        crate::game_update::frame::update_data_new(
            e,
            crate::word_as(block),
            crate::word_as(0.0f32),
            crate::word_as(0u32),
            crate::word_as(0u32)
        )
    );
    let model = e.mem.u32(this + 0x5c);
    typed_call!(
        crate::scene::FAMILY,
        0x00a5_9c60,
        crate::scene::walk::update(e, crate::word_as(model), crate::word_as(block))
    );
}

/// The size [`init_light`] allocates a new point light at (the `PUSH 0xFC` at `0x792DBF`): 0xFC.
/// JIP's H03 (group GL's row and handler) writes 0x110 into the push (its light data after the
/// game's object); the seam `0x792DC0` answers the size (no words). One load while JIP is not
/// installed.
fn point_light_size(e: &mut Engine) -> u32 {
    if e.jip_patches() & engine_core::extend::jip_patches::INSTALLED != 0 {
        e.site(0x0079_2dc0, &[]).unwrap_or(0xfc)
    } else {
        0xfc
    }
}

/// The light of [`love_tester_menu_init_machine`]: the radius is the dynamic model's world
/// bound's float +0xc times 20.0 (`0102fc70`). The scene graph (`00450b80(1)`) takes the
/// lights of the model's node (its slot +0xc; `AddAllLightsFromNode_Recurse` with the
/// radius); when it finds none a light is made (0xfc bytes, `00aa13e0`, `00a7d670`; null when
/// the allocation fails) with (0, 0, 0) (`00440460`), the grey level three times
/// (`004bc2e0`), (radius, 0, 0) (`0050dd50`) and 1.0 (`0050dd20`), updated at 0.0, attached
/// (slot +0xdc with 1) and added (`ShadowSceneNode::AddLight` with 0). Then both models are
/// attached (slot +0xdc with 1).
fn init_light(e: &mut Engine, frame: Frame) {
    let model = e.mem.u32(menu(e) + 0x5c);
    let bound = typed_call!(leaf::FAMILY, 0x0043_d450, leaf::world_bound(e, model));
    let size = typed_call!(
        crate::scripts::FAMILY,
        0x0084_d030,
        crate::scripts::run::float_at_c(e, crate::word_as(bound))
    )
    .into_ret()
    .f64();
    let radius = x87_store32(x87_mul(size, e.mem.f64(RADIUS_SCALE_0102FC70)));
    let model = e.mem.u32(menu(e) + 0x5c);
    let node = e.vcall(model, 0xc, &args![]).u32();
    let graph = typed_call!(
        crate::multibound::FAMILY,
        0x0045_0b80,
        crate::multibound::getters::shadow_scene_node(e, crate::word_as(1u32))
    )
    .into_ret()
    .u32();
    let found = typed_call!(
        crate::scene_node::FAMILY,
        0x00b5_ca70,
        crate::scene_node::lists::add_all_lights_from_node(
            e,
            crate::word_as(graph),
            crate::word_as(node),
            crate::word_as(x87_quiet_bits(radius))
        )
    )
    .into_ret()
    .u32();
    if found == 0 {
        let light_size = point_light_size(e);
        let block = typed_call!(
            crate::crt::FAMILY,
            0x00aa_13e0,
            crate::crt::ni_file::allocate(e, crate::word_as(light_size))
        )
        .into_ret()
        .u32();
        let light = if block != 0 {
            typed_call!(
                crate::geometry::FAMILY,
                0x00a7_d670,
                crate::geometry::nimain_objects::point_light_construct(e, crate::word_as(block))
            )
            .addr()
        } else {
            0
        };
        let point = typed_call!(
            leaf::FAMILY,
            0x0041_6870,
            leaf::point3_new(e, frame.at(0x184), 0.0f32, 0.0f32, 0.0f32)
        );
        typed_call!(
            crate::animation::FAMILY,
            0x0044_0460,
            crate::animation::bone::set_translate(e, crate::word_as(light), crate::word_as(point))
        );
        let grey = x87_quiet_bits(e.mem.u32(GREY_01019DE0));
        let point = typed_call!(
            leaf::FAMILY,
            0x0041_6870,
            leaf::point3_new(e, frame.at(0x190), grey, grey, grey)
        );
        typed_call!(
            crate::game_update::FAMILY,
            0x004b_c2e0,
            crate::game_update::cell_frame::light_set_color(
                e,
                crate::word_as(light),
                crate::word_as(point)
            )
        );
        let point = typed_call!(
            leaf::FAMILY,
            0x0041_6870,
            leaf::point3_new(e, frame.at(0x19c), x87_quiet_bits(radius), 0.0f32, 0.0f32)
        );
        typed_call!(
            crate::forms::FAMILY,
            0x0050_dd50,
            crate::forms::file_records::update_after_change(
                e,
                crate::word_as(light),
                crate::word_as(point)
            )
        );
        typed_call!(
            crate::forms::FAMILY,
            0x0050_dd20,
            crate::forms::methods::update_after_change(
                e,
                crate::word_as(light),
                crate::word_as(1.0f32)
            )
        );
        let block = frame.at(0xc4);
        typed_call!(
            crate::game_update::FAMILY,
            0x0043_d410,
            crate::game_update::frame::update_data_new(
                e,
                crate::word_as(block),
                crate::word_as(0.0f32),
                crate::word_as(0u32),
                crate::word_as(0u32)
            )
        );
        typed_call!(
            crate::scene::FAMILY,
            0x00a5_9c60,
            crate::scene::walk::update(e, crate::word_as(light), crate::word_as(block))
        );
        let graph = typed_call!(
            crate::multibound::FAMILY,
            0x0045_0b80,
            crate::multibound::getters::shadow_scene_node(e, crate::word_as(1u32))
        )
        .into_ret()
        .u32();
        e.vcall(graph, 0xdc, &args![light, 1u32]);
        let graph = typed_call!(
            crate::multibound::FAMILY,
            0x0045_0b80,
            crate::multibound::getters::shadow_scene_node(e, crate::word_as(1u32))
        )
        .into_ret()
        .u32();
        typed_call!(
            crate::scene_node::FAMILY,
            0x00b5_c940,
            crate::scene_node::lists::add_light(
                e,
                crate::word_as(graph),
                crate::word_as(light),
                crate::word_as(0u32)
            )
        );
    }
    for field in [0x5cu32, 0x60] {
        let graph = typed_call!(
            crate::multibound::FAMILY,
            0x0045_0b80,
            crate::multibound::getters::shadow_scene_node(e, crate::word_as(1u32))
        )
        .into_ret()
        .u32();
        let model = e.mem.u32(menu(e) + field);
        e.vcall(graph, 0xdc, &args![model, 1u32]);
    }
}

/// The glows of [`love_tester_menu_init_machine`] (see [`add_glow`]): for each value 1 to 9
/// the parts `"P1_PointVal_0<v>_GLOW:<0..9>"` and then `"P1_PointVal_0<v>_GLOW"`, all glowing
/// at the value; then `"P1_PointVal_10_GLOW:<0..9>"` and `"P1_PointVal_10_GLOW"`, glowing at
/// 10. Each name is formatted into a 0x1e-byte buffer (`00406d00`).
fn init_glows(e: &mut Engine, frame: Frame) {
    let buffer = frame.at(0xec);
    for value in 1..10u32 {
        for part in 0..10u32 {
            e.call(
                FORMAT,
                &args![buffer, 0x1eu32, GLOW_NAME_DIGIT_PART, value, part],
            );
            add_glow(
                e,
                buffer,
                frame.at(0x1cc),
                frame.at(0x1d8),
                frame.at(0xf4),
                value,
            );
        }
        e.call(FORMAT, &args![buffer, 0x1eu32, GLOW_NAME_DIGIT, value]);
        add_glow(
            e,
            buffer,
            frame.at(0x1e0),
            frame.at(0x1ec),
            frame.at(0xf8),
            value,
        );
    }
    let buffer = frame.at(0x118);
    for part in 0..10u32 {
        e.call(FORMAT, &args![buffer, 0x1eu32, GLOW_NAME_TEN_PART, part]);
        add_glow(
            e,
            buffer,
            frame.at(0x1f4),
            frame.at(0x200),
            frame.at(0x120),
            10,
        );
    }
    e.call(FORMAT, &args![buffer, 0x1eu32, GLOW_NAME_TEN]);
    add_glow(
        e,
        buffer,
        frame.at(0x208),
        frame.at(0x214),
        frame.at(0x124),
        10,
    );
}

// Typed from 007928e0
/// `LoveTesterMenu::InitMachine` (Xbox PDB; `thiscall`): builds the machine. The models,
/// their rotation and placement ([`init_models`]), the animation ([`start_machine`]) and the
/// light ([`init_light`]). The global page (the instance's +0x1a4) gets the value down
/// (`007958e0`, refresh `00795580`, `"P1_Decrease_Btn:0"`) and up (`00795b30`, `00795630`,
/// `"P1_Increase_Btn:0"`) buttons without an actor value or text items, and the next
/// (`LoveTesterMenu::NextPage`, `00795700`, `"P1_RT_Btn:0"`) and previous
/// (`LoveTesterMenu::PreviousPage`, `00795780`, `"P1_LT_Btn:0"`) buttons; then the glows
/// ([`init_glows`]). On `this`: the points text (`007953f0`, the two
/// `"P1_PointsRemainDigit"` names, no actor value) on the global page's texts (+0x1b4), the
/// look-inside button (`NextPage`, `00795700`, `"LookInside_Btn:0"`) on page 0 (+0x84), and
/// on the summary page (page 8: texts +0x194, buttons +0x184), for each of the actor values
/// 5 to 11, its value text (`00795390`), its down (`007957c0`, `00795580`) and up
/// (`00795a00`, `00795630`) buttons, each with that text and the points text, and finally
/// the all-done button (`LoveTesterMenu::CloseCallback`, `00795700`, `"AllDone_Btn:0"`).
/// Every button and text item is allocated with `00401000` and added (null when the
/// allocation fails) through a stack word (`007cb2e0`). Then `this`'s images are loaded
/// ([`love_tester_menu_load_button_and_text_images`]), the instance's page refreshed
/// ([`love_tester_menu_refresh_page`]) and the page turned on
/// ([`love_tester_menu_next_page`], `cdecl`, pushed a 0 it does not read).
///
/// The locals passed by address sit at the exe's own frame offsets ([`Frame`]).
/// The exception frame (`FS:[0]`) and the /GS stack cookie check (`00ec408c`) are not
/// translated.
pub fn love_tester_menu_init_machine(e: &mut Engine, this: Ptr) {
    let this = this.addr();
    e.with_stack(INIT_FRAME, |e, locals| {
        let frame = Frame {
            top: locals.addr() + INIT_FRAME,
        };
        init_models(e, frame);
        start_machine(e, this, frame);
        init_light(e, frame);
        let points_slot = frame.at(0x78);
        e.mem.set_u32(points_slot, 0);
        let down = new_value_button(
            e,
            &[
                CLICK_VALUE_DOWN_007958E0,
                REFRESH_DOWN,
                0x0107_4b68,
                u32::MAX,
                0,
            ],
        );
        let global_buttons = menu(e) + 0x1a4;
        add_item(e, global_buttons, frame.at(0x1a8), down);
        let up = new_value_button(e, &[CLICK_VALUE_UP, REFRESH_UP, 0x0107_4b54, u32::MAX, 0]);
        let global_buttons = menu(e) + 0x1a4;
        add_item(e, global_buttons, frame.at(0x1b4), up);
        for (click, refresh, name) in [
            (CLICK_NEXT_PAGE, REFRESH_NEXT, 0x0107_4b48u32),
            (CLICK_PREVIOUS_PAGE, REFRESH_PREVIOUS, 0x0107_4b3c),
        ] {
            let button = new_button(e, click, refresh, name);
            let global_buttons = menu(e) + 0x1a4;
            add_item(e, global_buttons, frame.at(0x5c), button);
        }
        init_glows(e, frame);
        let points = new_text_item(e, REFRESH_POINTS_TEXT, 0x0107_4ab0, 0x0107_4ac8, u32::MAX);
        add_item(e, this + 0x1b4, points_slot, points);
        let look_inside = new_button(e, CLICK_NEXT_PAGE, REFRESH_NEXT, 0x0107_4a9c);
        add_item(e, this + 0x84, frame.at(0x5c), look_inside);
        let text_slot = frame.at(0x10);
        for (row, (value, text_name, down_name, up_name)) in (0u32..).zip(SUMMARY_ROWS) {
            let text = new_text_item(e, REFRESH_VALUE_TEXT, text_name, 0, value);
            add_item(e, this + 0x194, text_slot, text);
            for (click, refresh, name, slot) in [
                (CLICK_SUMMARY_DOWN_007957C0, REFRESH_DOWN, down_name, 0x238),
                (CLICK_SUMMARY_UP_00795A00, REFRESH_UP, up_name, 0x244),
            ] {
                let text = e.mem.u32(text_slot);
                let points = e.mem.u32(points_slot);
                let button = new_value_button(e, &[click, refresh, name, value, 2, text, points]);
                add_item(e, this + 0x184, frame.at(slot + row * 0x20), button);
            }
        }
        let done = new_button(e, CLICK_CLOSE, REFRESH_NEXT, 0x0107_4814);
        add_item(e, this + 0x184, frame.at(0x5c), done);
        typed_call!(
            crate::interface::FAMILY,
            0x0079_6100,
            crate::interface::lovetestermenu::love_tester_menu_load_button_and_text_images(
                e,
                crate::word_as(Ptr::<()>::new(this))
            )
        );
        let instance = menu(e);
        typed_call!(
            crate::interface::FAMILY,
            0x0079_5e20,
            crate::interface::lovetestermenu::love_tester_menu_refresh_page(
                e,
                crate::word_as(Ptr::<()>::new(instance))
            )
        );
        engine_core::typed_call!(
            crate::interface::FAMILY,
            0x0079_5c60,
            crate::interface::operations::love_tester_menu_next_page(e)
        );
    });
}

/// [`love_tester_menu_do_gamepad`]'s and [`love_tester_menu_do_key`]'s raise:
/// with a page value (not -1), points left (`GetTotalPointsUsed` below
/// `iAvailablePoints`, +0x58) and the player's value below 10, clicks up
/// (vtable +0xc with 2). Answers whether it clicked.
fn raise_page_value(e: &mut Engine, this: u32, index: i32) -> bool {
    if index == -1 {
        return false;
    }
    let used = typed_call!(
        crate::interface::FAMILY,
        0x0079_4d80,
        crate::interface::control::special_book_menu_get_total_points_used(e, crate::word_as(this))
    )
    .into_ret()
    .i32();
    if used >= e.mem.i32(this + 0x58) {
        return false;
    }
    if player_value(e, index as u32) >= 10 {
        return false;
    }
    e.vcall(this, 0xc, &args![2u32, 0u32]);
    true
}

/// The lower counterpart: with a page value whose player value is above 1,
/// clicks down (vtable +0xc with 3).
fn lower_page_value(e: &mut Engine, this: u32, index: i32) -> bool {
    if index == -1 {
        return false;
    }
    if player_value(e, index as u32) <= 1 {
        return false;
    }
    e.vcall(this, 0xc, &args![3u32, 0u32]);
    true
}

// Typed from 00791cf0
/// `LoveTesterMenu::DoGamepad` (engine map). Only while the machine is the
/// top menu (`Interface::IsTopMenuID(0x432)`); the page value is
/// [`fn_00794d30`]'s. Buttons 1 and 9 raise the value ([`raise_page_value`]),
/// 2 and 10 lower it, except on the summary (state 8, where 1 and 2 answer
/// 0); 3 and 4 answer 0 in every state (their checks for state 8 lead to
/// the checks of 1 and 2). Buttons that raise or lower answer 1 whether or
/// not they clicked; other buttons 0.
pub fn love_tester_menu_do_gamepad(e: &mut Engine, this: Ptr, button: u32, _unused_1: u32) -> u8 {
    let base = this.addr();
    if !e.call(IS_TOP_MENU_ID, &args![MENU_ID]).bool() {
        return 0;
    }
    let index = e
        .inline_helper()
        .call(0x0079_4d30, &engine_core::args![this])
        .i32();
    match button {
        1 | 3 => {
            if button == 3 && e.mem.u32(base + 0x48) != 8 {
                return 0;
            }
            if e.mem.u32(base + 0x48) == 8 {
                return 0;
            }
            raise_page_value(e, base, index);
            1
        }
        2 | 4 => {
            if button == 4 && e.mem.u32(base + 0x48) != 8 {
                return 0;
            }
            if e.mem.u32(base + 0x48) == 8 {
                return 0;
            }
            lower_page_value(e, base, index);
            1
        }
        9 => {
            raise_page_value(e, base, index);
            1
        }
        10 => {
            lower_page_value(e, base, index);
            1
        }
        _ => 0,
    }
}

impl Frame {
    /// The local at `EBP - offset`.
    fn at(self, offset: u32) -> u32 {
        self.top - offset
    }
}

/// This module's functions by address.
pub fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0079_15f0, love_tester_menu_create(u32)),
        entry!(0x0079_1750, fn_00791750(Ptr, Ptr) -> bool),
        entry!(0x0079_17a0, fn_007917a0()),
        entry!(0x0079_1ab0, love_tester_menu_do_idle(Ptr)),
        entry!(0x0079_1cf0, love_tester_menu_do_gamepad(Ptr, u32, u32) -> u8),
        entry!(0x0079_1e40, love_tester_menu_do_click(Ptr, u32, u32)),
        entry!(0x0079_28e0, love_tester_menu_init_machine(Ptr)),
        entry!(0x0079_45f0, love_tester_menu_init_camera(Ptr) -> u32),
        entry!(0x0079_48d0, fn_007948d0()),
        entry!(0x0079_49f0, love_tester_menu_turn_page(Ptr, bool) -> bool),
        entry!(0x0079_4ff0, love_tester_menu_actor_value_button(TailWords) -> u32),
        entry!(0x0079_50b0, fn_007950b0(Ptr, u32, u32, u32, u32, u8, u32) -> Ptr),
        entry!(0x0079_53f0, fn_007953f0(u32)),
        entry!(0x0079_5e20, love_tester_menu_refresh_page(Ptr)),
        entry!(
            0x0079_6100,
            love_tester_menu_load_button_and_text_images(Ptr)
        ),
    ]
}
